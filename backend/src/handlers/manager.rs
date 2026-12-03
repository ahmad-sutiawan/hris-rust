use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{FixedOffset, Utc};

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        enterprise::{TeamMemberLiveStatusDto, TeamMonitoringResponse, UnifiedApprovalItemDto},
        LeaveDecisionRequest,
    },
    state::AppState,
};

fn jakarta_today() -> String {
    let wib = FixedOffset::east_opt(7 * 3600).unwrap();
    Utc::now()
        .with_timezone(&wib)
        .date_naive()
        .format("%Y-%m-%d")
        .to_string()
}

#[utoipa::path(
    get,
    path = "/api/v1/manager/team-monitoring",
    tag = "Manager Self-Service",
    responses((status = 200, description = "Live team attendance monitoring", body = TeamMonitoringResponse))
)]
pub async fn live_team_monitoring(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<TeamMonitoringResponse>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden(
            "Hanya Manager atau HR Admin yang dapat melihat monitoring tim".into(),
        ));
    }

    let today = jakarta_today();

    let members: Vec<TeamMemberLiveStatusDto> = sqlx::query_as(
        r#"
        SELECT
            e.id AS employee_id,
            e.employee_code,
            e.full_name,
            e.job_title,
            d.name AS department_name,
            e.avatar_url,
            CASE
                WHEN EXISTS(
                    SELECT 1 FROM leave_requests lr
                    WHERE lr.employee_id = e.id AND lr.status = 'approved'
                      AND ? BETWEEN lr.start_date AND lr.end_date
                ) THEN 'on_leave'
                WHEN ar.clock_in_at IS NOT NULL AND ar.status = 'late' THEN 'late'
                WHEN ar.clock_in_at IS NOT NULL THEN 'present'
                ELSE 'not_clocked_in'
            END AS live_status,
            ar.clock_in_at,
            ar.clock_out_at,
            o.name AS office_name
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        LEFT JOIN attendance_records ar ON ar.employee_id = e.id AND ar.work_date = ?
        LEFT JOIN office_locations o ON o.id = COALESCE(ar.office_location_id, e.office_location_id)
        WHERE e.is_active = 1
          AND (? = 'hr_admin' OR e.manager_id = ?)
        ORDER BY e.full_name ASC
        "#,
    )
    .bind(&today)
    .bind(&today)
    .bind(&auth.role)
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    let total_members = members.len() as i64;
    let present_on_time = members.iter().filter(|m| m.live_status == "present").count() as i64;
    let late = members.iter().filter(|m| m.live_status == "late").count() as i64;
    let on_leave = members.iter().filter(|m| m.live_status == "on_leave").count() as i64;
    let not_clocked_in = members
        .iter()
        .filter(|m| m.live_status == "not_clocked_in")
        .count() as i64;

    Ok(Json(TeamMonitoringResponse {
        work_date: today,
        total_members,
        present_on_time,
        late,
        on_leave,
        not_clocked_in,
        members,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/manager/approvals",
    tag = "Manager Self-Service",
    responses((status = 200, description = "Unified approval queue", body = Vec<UnifiedApprovalItemDto>))
)]
pub async fn list_unified_approvals(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<UnifiedApprovalItemDto>>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden(
            "Hanya Manager atau HR Admin yang dapat mengakses Approval Center".into(),
        ));
    }

    let mut all_items: Vec<UnifiedApprovalItemDto> = Vec::new();

    // 1. Leaves
    let leaves: Vec<(String, String, String, String, String, String, String, String)> =
        sqlx::query_as(
            r#"
            SELECT lr.id, e.full_name, e.employee_code, lt.name,
                   (lr.start_date || ' s/d ' || lr.end_date || ' (' || lr.total_days || ' hr)'),
                   lr.reason, lr.status, lr.created_at
            FROM leave_requests lr
            JOIN employees e ON e.id = lr.employee_id
            JOIN leave_types lt ON lt.id = lr.leave_type_id
            WHERE lr.status = 'pending' AND lr.employee_id <> ?
              AND (? = 'hr_admin' OR e.manager_id = ?)
            "#,
        )
        .bind(&auth.id)
        .bind(&auth.role)
        .bind(&auth.id)
        .fetch_all(&state.db)
        .await?;

    for (id, emp, code, title, sub, reason, status, created_at) in leaves {
        all_items.push(UnifiedApprovalItemDto {
            id,
            kind: "leave".into(),
            employee_name: emp,
            employee_code: code,
            title,
            subtitle: sub,
            reason,
            status,
            created_at,
        });
    }

    // 2. Overtime
    let overtimes: Vec<(String, String, String, String, String, String, String)> =
        sqlx::query_as(
            r#"
            SELECT o.id, e.full_name, e.employee_code,
                   (o.work_date || ' (' || o.duration_minutes || ' menit)'),
                   o.reason, o.status, o.created_at
            FROM overtime_requests o
            JOIN employees e ON e.id = o.employee_id
            WHERE o.status = 'pending' AND o.employee_id <> ?
              AND (? = 'hr_admin' OR e.manager_id = ?)
            "#,
        )
        .bind(&auth.id)
        .bind(&auth.role)
        .bind(&auth.id)
        .fetch_all(&state.db)
        .await?;

    for (id, emp, code, sub, reason, status, created_at) in overtimes {
        all_items.push(UnifiedApprovalItemDto {
            id,
            kind: "overtime".into(),
            employee_name: emp,
            employee_code: code,
            title: "Pengajuan Lembur".into(),
            subtitle: sub,
            reason,
            status,
            created_at,
        });
    }

    // 3. Reimbursements
    let claims: Vec<(String, String, String, String, f64, String, String, String)> =
        sqlx::query_as(
            r#"
            SELECT r.id, e.full_name, e.employee_code, r.title, r.amount,
                   COALESCE(r.description, r.category), r.status, r.created_at
            FROM reimbursement_claims r
            JOIN employees e ON e.id = r.employee_id
            WHERE r.status = 'pending' AND r.employee_id <> ?
              AND (? = 'hr_admin' OR e.manager_id = ?)
            "#,
        )
        .bind(&auth.id)
        .bind(&auth.role)
        .bind(&auth.id)
        .fetch_all(&state.db)
        .await?;

    for (id, emp, code, title, amount, reason, status, created_at) in claims {
        all_items.push(UnifiedApprovalItemDto {
            id,
            kind: "reimbursement".into(),
            employee_name: emp,
            employee_code: code,
            title,
            subtitle: format!("Rp {:.0}", amount),
            reason,
            status,
            created_at,
        });
    }

    // 4. Loans
    let loans: Vec<(String, String, String, f64, i32, String, String, String)> =
        sqlx::query_as(
            r#"
            SELECT l.id, e.full_name, e.employee_code, l.amount, l.tenor_months,
                   l.reason, l.status, l.created_at
            FROM employee_loans l
            JOIN employees e ON e.id = l.employee_id
            WHERE l.status = 'pending' AND l.employee_id <> ?
              AND (? = 'hr_admin' OR e.manager_id = ?)
            "#,
        )
        .bind(&auth.id)
        .bind(&auth.role)
        .bind(&auth.id)
        .fetch_all(&state.db)
        .await?;

    for (id, emp, code, amount, tenor, reason, status, created_at) in loans {
        all_items.push(UnifiedApprovalItemDto {
            id,
            kind: "loan".into(),
            employee_name: emp,
            employee_code: code,
            title: "Pinjaman Karyawan".into(),
            subtitle: format!("Rp {:.0} • {} bulan", amount, tenor),
            reason,
            status,
            created_at,
        });
    }

    // 5. Shift Swaps
    let swaps: Vec<(String, String, String, String, String, String, String)> =
        sqlx::query_as(
            r#"
            SELECT s.id, r.full_name, r.employee_code,
                   ('Tukar dgn ' || t.full_name || ' tgl ' || s.schedule_date),
                   s.reason, s.status, s.created_at
            FROM shift_swap_requests s
            JOIN employees r ON r.id = s.requester_id
            JOIN employees t ON t.id = s.target_employee_id
            WHERE s.status = 'pending' AND s.requester_id <> ?
              AND (? = 'hr_admin' OR r.manager_id = ?)
            "#,
        )
        .bind(&auth.id)
        .bind(&auth.role)
        .bind(&auth.id)
        .fetch_all(&state.db)
        .await?;

    for (id, emp, code, sub, reason, status, created_at) in swaps {
        all_items.push(UnifiedApprovalItemDto {
            id,
            kind: "shift_swap".into(),
            employee_name: emp,
            employee_code: code,
            title: "Tukar Shift".into(),
            subtitle: sub,
            reason,
            status,
            created_at,
        });
    }

    // 6. Attendance Corrections
    let corrections: Vec<(String, String, String, String, Option<String>, Option<String>, String, String, String)> =
        sqlx::query_as(
            r#"
            SELECT c.id, e.full_name, e.employee_code, c.work_date,
                   c.requested_clock_in, c.requested_clock_out, c.reason, c.status, c.created_at
            FROM attendance_corrections c
            JOIN employees e ON e.id = c.employee_id
            WHERE c.status = 'pending' AND c.employee_id <> ?
              AND (? = 'hr_admin' OR e.manager_id = ?)
            "#,
        )
        .bind(&auth.id)
        .bind(&auth.role)
        .bind(&auth.id)
        .fetch_all(&state.db)
        .await?;

    for (id, emp, code, wdate, cin, cout, reason, status, created_at) in corrections {
        let sub = format!(
            "{} (In: {} / Out: {})",
            wdate,
            cin.unwrap_or_else(|| "-".into()),
            cout.unwrap_or_else(|| "-".into())
        );
        all_items.push(UnifiedApprovalItemDto {
            id,
            kind: "attendance_correction".into(),
            employee_name: emp,
            employee_code: code,
            title: "Koreksi Absensi".into(),
            subtitle: sub,
            reason,
            status,
            created_at,
        });
    }

    all_items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(Json(all_items))
}

#[utoipa::path(
    post,
    path = "/api/v1/manager/approvals/{kind}/{id}/decision",
    tag = "Manager Self-Service",
    request_body = LeaveDecisionRequest,
    responses((status = 200, description = "Approval decision recorded"))
)]
pub async fn decide_unified_approval(
    auth: AuthUser,
    State(state): State<AppState>,
    Path((kind, id)): Path<(String, String)>,
    Json(payload): Json<LeaveDecisionRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }

    let action = payload.action.to_lowercase();
    if action != "approve" && action != "reject" {
        return Err(AppError::BadRequest(
            "action harus 'approve' atau 'reject'".into(),
        ));
    }

    let new_status = if action == "approve" { "approved" } else { "rejected" };
    let rej_reason = if action == "reject" {
        Some(payload.rejection_reason.unwrap_or_else(|| "Ditolak oleh atasan".into()))
    } else {
        None
    };

    // If approving leave, also deduct leave balance cleanly inside transaction
    if kind == "leave" && action == "approve" {
        let mut tx = state.db.begin().await?;
        let row: Option<(String, String, String, f64)> = sqlx::query_as(
            "SELECT employee_id, leave_type_id, start_date, total_days FROM leave_requests WHERE id = ? AND status = 'pending'",
        )
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await?;

        let (emp_id, lt_id, sdate, total_days) =
            row.ok_or_else(|| AppError::NotFound("Pengajuan tidak ditemukan atau sudah diproses".into()))?;
        let year: i32 = sdate.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(2026);

        sqlx::query("UPDATE leave_requests SET status = 'approved', approver_id = ?, approved_at = datetime('now'), updated_at = datetime('now') WHERE id = ?")
            .bind(&auth.id)
            .bind(&id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("UPDATE leave_balances SET used_days = used_days + ?, updated_at = datetime('now') WHERE employee_id = ? AND leave_type_id = ? AND year = ?")
            .bind(total_days)
            .bind(&emp_id)
            .bind(&lt_id)
            .bind(year)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        return Ok(Json(serde_json::json!({ "id": id, "kind": kind, "status": "approved" })));
    }

    // If approving attendance_correction, upsert/update attendance_records
    if kind == "attendance_correction" && action == "approve" {
        let mut tx = state.db.begin().await?;
        let row: Option<(String, String, Option<String>, Option<String>, String)> = sqlx::query_as(
            "SELECT employee_id, work_date, requested_clock_in, requested_clock_out, reason FROM attendance_corrections WHERE id = ? AND status = 'pending'",
        )
        .bind(&id)
        .fetch_optional(&mut *tx)
        .await?;

        let (emp_id, wdate, req_in, req_out, reason) =
            row.ok_or_else(|| AppError::NotFound("Pengajuan tidak ditemukan atau sudah diproses".into()))?;

        let cin_iso = req_in.map(|hm| format!("{}T{}:00+07:00", wdate, hm));
        let cout_iso = req_out.map(|hm| format!("{}T{}:00+07:00", wdate, hm));

        let existing_att: Option<(String,)> = sqlx::query_as(
            "SELECT id FROM attendance_records WHERE employee_id = ? AND work_date = ?",
        )
        .bind(&emp_id)
        .bind(&wdate)
        .fetch_optional(&mut *tx)
        .await?;

        if let Some((att_id,)) = existing_att {
            sqlx::query(
                r#"
                UPDATE attendance_records
                SET clock_in_at = COALESCE(?, clock_in_at),
                    clock_out_at = COALESCE(?, clock_out_at),
                    notes = ?,
                    updated_at = datetime('now')
                WHERE id = ?
                "#,
            )
            .bind(&cin_iso)
            .bind(&cout_iso)
            .bind(format!("Koreksi disetujui: {reason}"))
            .bind(&att_id)
            .execute(&mut *tx)
            .await?;
        } else {
            let new_att_id = uuid::Uuid::new_v4().to_string();
            sqlx::query(
                r#"
                INSERT INTO attendance_records (id, employee_id, work_date, clock_in_at, clock_out_at, status, notes)
                VALUES (?, ?, ?, ?, ?, 'on_time', ?)
                "#,
            )
            .bind(&new_att_id)
            .bind(&emp_id)
            .bind(&wdate)
            .bind(&cin_iso)
            .bind(&cout_iso)
            .bind(format!("Koreksi disetujui: {reason}"))
            .execute(&mut *tx)
            .await?;
        }

        sqlx::query("UPDATE attendance_corrections SET status = 'approved', approver_id = ?, approved_at = datetime('now'), updated_at = datetime('now') WHERE id = ?")
            .bind(&auth.id)
            .bind(&id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        return Ok(Json(serde_json::json!({ "id": id, "kind": kind, "status": "approved" })));
    }

    let table = match kind.as_str() {
        "leave" => "leave_requests",
        "overtime" => "overtime_requests",
        "reimbursement" => "reimbursement_claims",
        "loan" => "employee_loans",
        "shift_swap" => "shift_swap_requests",
        "attendance_correction" => "attendance_corrections",
        _ => return Err(AppError::BadRequest("Jenis approval tidak valid".into())),
    };

    let query_str = format!(
        "UPDATE {table} SET status = ?, approver_id = ?, approved_at = datetime('now'), rejection_reason = ? WHERE id = ? AND status = 'pending'"
    );
    let res = sqlx::query(&query_str)
        .bind(new_status)
        .bind(&auth.id)
        .bind(rej_reason)
        .bind(&id)
        .execute(&state.db)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "Pengajuan tidak ditemukan atau sudah diproses".into(),
        ));
    }

    Ok(Json(serde_json::json!({
        "id": id,
        "kind": kind,
        "status": new_status
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/employees/{id}/reset-device",
    tag = "Manager Self-Service",
    responses((status = 200, description = "Device binding reset"))
)]
pub async fn reset_employee_device(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != "hr_admin" {
        return Err(AppError::Forbidden(
            "Hanya HR Admin yang dapat mereset Device Binding karyawan".into(),
        ));
    }

    sqlx::query("UPDATE employees SET bound_device_id = NULL, bound_device_name = NULL, updated_at = datetime('now') WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;

    Ok(Json(serde_json::json!({
        "message": "Device binding berhasil direset"
    })))
}
