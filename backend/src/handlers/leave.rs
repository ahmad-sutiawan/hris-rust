use axum::{
    extract::{Multipart, Path, Query, State},
    Json,
};
use chrono::{Datelike, NaiveDate, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{LeaveBalanceDto, LeaveDecisionRequest, LeaveRequestDto, LeaveTypeDto},
    services::{leave::calculate_leave_days, storage::upload_object},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct LeaveListQuery {
    pub status: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/leaves/types",
    tag = "Leave",
    responses((status = 200, description = "Available leave types", body = Vec<LeaveTypeDto>))
)]
pub async fn list_leave_types(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<LeaveTypeDto>>> {
    let items: Vec<LeaveTypeDto> = sqlx::query_as(
        "SELECT id, code, name, description, default_days_per_year, requires_attachment, is_paid FROM leave_types ORDER BY code ASC",
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    get,
    path = "/api/v1/leaves/balances",
    tag = "Leave",
    responses((status = 200, description = "Employee leave balances for current year", body = Vec<LeaveBalanceDto>))
)]
pub async fn get_my_balances(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<LeaveBalanceDto>>> {
    let year = Utc::now().year();

    // Ensure balances exist for current year
    sqlx::query(
        r#"
        INSERT INTO leave_balances (employee_id, leave_type_id, year, allocated_days, used_days)
        SELECT $1, lt.id, $2, lt.default_days_per_year, 0.0
        FROM leave_types lt
        ON CONFLICT (employee_id, leave_type_id, year) DO NOTHING
        "#,
    )
    .bind(auth.id)
    .bind(year)
    .execute(&state.db)
    .await?;

    let balances: Vec<LeaveBalanceDto> = sqlx::query_as(
        r#"
        SELECT
            lb.id,
            lb.leave_type_id,
            lt.code AS leave_type_code,
            lt.name AS leave_type_name,
            lb.year,
            lb.allocated_days,
            lb.used_days,
            GREATEST(lb.allocated_days - lb.used_days, 0.0) AS remaining_days,
            lt.requires_attachment,
            lt.is_paid
        FROM leave_balances lb
        JOIN leave_types lt ON lt.id = lb.leave_type_id
        WHERE lb.employee_id = $1 AND lb.year = $2
        ORDER BY lt.code ASC
        "#,
    )
    .bind(auth.id)
    .bind(year)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(balances))
}

#[utoipa::path(
    post,
    path = "/api/v1/leaves",
    tag = "Leave",
    responses((status = 200, description = "Leave request submitted", body = LeaveRequestDto))
)]
pub async fn submit_leave(
    auth: AuthUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> AppResult<Json<LeaveRequestDto>> {
    let mut leave_type_id: Option<Uuid> = None;
    let mut start_date: Option<NaiveDate> = None;
    let mut end_date: Option<NaiveDate> = None;
    let mut is_half_day: bool = false;
    let mut reason: String = String::new();
    let mut attachment_bytes: Option<(Vec<u8>, String, String)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "leave_type_id" => {
                let text = field.text().await.unwrap_or_default();
                leave_type_id = Uuid::parse_str(text.trim()).ok();
            }
            "start_date" => {
                let text = field.text().await.unwrap_or_default();
                start_date = NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").ok();
            }
            "end_date" => {
                let text = field.text().await.unwrap_or_default();
                end_date = NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").ok();
            }
            "is_half_day" => {
                let text = field.text().await.unwrap_or_default();
                is_half_day = text == "true" || text == "1";
            }
            "reason" => {
                reason = field.text().await.unwrap_or_default().trim().to_string();
            }
            "attachment" => {
                let ct = field
                    .content_type()
                    .unwrap_or("application/octet-stream")
                    .to_string();
                let filename = field.file_name().unwrap_or("attachment").to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca lampiran: {e}")))?;
                if !bytes.is_empty() {
                    if bytes.len() > 10 * 1024 * 1024 {
                        return Err(AppError::BadRequest("Lampiran maksimal 10MB".into()));
                    }
                    attachment_bytes = Some((bytes.to_vec(), ct, filename));
                }
            }
            _ => {}
        }
    }

    let leave_type_id =
        leave_type_id.ok_or_else(|| AppError::BadRequest("leave_type_id wajib valid".into()))?;
    let start_date =
        start_date.ok_or_else(|| AppError::BadRequest("start_date wajib format YYYY-MM-DD".into()))?;
    let end_date =
        end_date.ok_or_else(|| AppError::BadRequest("end_date wajib format YYYY-MM-DD".into()))?;

    if end_date < start_date {
        return Err(AppError::BadRequest(
            "Tanggal selesai tidak boleh sebelum tanggal mulai".into(),
        ));
    }
    if reason.len() < 5 {
        return Err(AppError::BadRequest(
            "Alasan cuti minimal 5 karakter".into(),
        ));
    }

    let leave_type: LeaveTypeDto = sqlx::query_as(
        "SELECT id, code, name, description, default_days_per_year, requires_attachment, is_paid FROM leave_types WHERE id = $1",
    )
    .bind(leave_type_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Jenis cuti tidak ditemukan".into()))?;

    let total_days = calculate_leave_days(start_date, end_date, is_half_day);
    let year = start_date.year();

    // Check overlapping pending/approved leaves
    let overlap_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*) FROM leave_requests
        WHERE employee_id = $1
          AND status IN ('pending', 'approved')
          AND daterange(start_date, end_date, '[]') && daterange($2, $3, '[]')
        "#,
    )
    .bind(auth.id)
    .bind(start_date)
    .bind(end_date)
    .fetch_one(&state.db)
    .await?;

    if overlap_count > 0 {
        return Err(AppError::Conflict(
            "Tanggal cuti bertabrakan dengan pengajuan cuti lain yang masih aktif".into(),
        ));
    }

    // Check remaining quota (for paid leave types)
    if leave_type.is_paid {
        let balance: Option<(f64, f64)> = sqlx::query_as(
            "SELECT allocated_days, used_days FROM leave_balances WHERE employee_id = $1 AND leave_type_id = $2 AND year = $3",
        )
        .bind(auth.id)
        .bind(leave_type_id)
        .bind(year)
        .fetch_optional(&state.db)
        .await?;

        if let Some((allocated, used)) = balance {
            let remaining = (allocated - used).max(0.0);
            if total_days > remaining {
                return Err(AppError::unprocessable(
                    "INSUFFICIENT_LEAVE_BALANCE",
                    format!(
                        "Saldo {} tidak mencukupi (tersisa {:.1} hari, diajukan {:.1} hari)",
                        leave_type.name, remaining, total_days
                    ),
                ));
            }
        }
    }

    let attachment_url = if let Some((bytes, content_type, filename)) = attachment_bytes {
        let ext = filename.rsplit('.').next().unwrap_or("bin");
        let key = format!("leaves/{}/{}.{}", auth.id, Uuid::new_v4(), ext);
        Some(upload_object(&state.s3, &state.config, &key, bytes, &content_type).await?)
    } else {
        None
    };

    let request_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO leave_requests (
            employee_id, leave_type_id, start_date, end_date,
            total_days, is_half_day, reason, attachment_url, status
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending')
        RETURNING id
        "#,
    )
    .bind(auth.id)
    .bind(leave_type_id)
    .bind(start_date)
    .bind(end_date)
    .bind(total_days)
    .bind(is_half_day)
    .bind(&reason)
    .bind(&attachment_url)
    .fetch_one(&state.db)
    .await?;

    let created = fetch_leave_by_id(&state, request_id).await?;
    Ok(Json(created))
}

#[utoipa::path(
    get,
    path = "/api/v1/leaves/my",
    tag = "Leave",
    responses((status = 200, description = "My leave requests", body = Vec<LeaveRequestDto>))
)]
pub async fn list_my_leaves(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<LeaveListQuery>,
) -> AppResult<Json<Vec<LeaveRequestDto>>> {
    let items: Vec<LeaveRequestDto> = sqlx::query_as(
        r#"
        SELECT
            lr.id, lr.employee_id,
            e.full_name AS employee_name, e.employee_code, e.job_title AS employee_job_title, e.avatar_url AS employee_avatar_url,
            lr.leave_type_id, lt.code AS leave_type_code, lt.name AS leave_type_name,
            lr.start_date, lr.end_date, lr.total_days, lr.is_half_day, lr.reason,
            lr.attachment_url, lr.status,
            ap.full_name AS approver_name, lr.approved_at, lr.rejection_reason, lr.created_at
        FROM leave_requests lr
        JOIN employees e ON e.id = lr.employee_id
        JOIN leave_types lt ON lt.id = lr.leave_type_id
        LEFT JOIN employees ap ON ap.id = lr.approver_id
        WHERE lr.employee_id = $1
          AND ($2::text IS NULL OR lr.status = $2)
        ORDER BY lr.created_at DESC
        "#,
    )
    .bind(auth.id)
    .bind(query.status.as_deref().filter(|s| !s.is_empty()))
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/leaves/{id}/cancel",
    tag = "Leave",
    responses((status = 200, description = "Leave cancelled", body = LeaveRequestDto))
)]
pub async fn cancel_leave(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<LeaveRequestDto>> {
    let updated = sqlx::query(
        "UPDATE leave_requests SET status = 'cancelled', updated_at = NOW() WHERE id = $1 AND employee_id = $2 AND status = 'pending'",
    )
    .bind(id)
    .bind(auth.id)
    .execute(&state.db)
    .await?;

    if updated.rows_affected() == 0 {
        return Err(AppError::BadRequest(
            "Pengajuan cuti tidak ditemukan atau tidak berstatus pending".into(),
        ));
    }

    let dto = fetch_leave_by_id(&state, id).await?;
    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/leaves/approvals",
    tag = "Leave",
    responses((status = 200, description = "Team leave requests pending approval", body = Vec<LeaveRequestDto>))
)]
pub async fn list_team_approvals(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<LeaveListQuery>,
) -> AppResult<Json<Vec<LeaveRequestDto>>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden(
            "Hanya Manager atau HR Admin yang dapat mengakses persetujuan cuti".into(),
        ));
    }

    let items: Vec<LeaveRequestDto> = if auth.role == "hr_admin" {
        sqlx::query_as(
            r#"
            SELECT
                lr.id, lr.employee_id,
                e.full_name AS employee_name, e.employee_code, e.job_title AS employee_job_title, e.avatar_url AS employee_avatar_url,
                lr.leave_type_id, lt.code AS leave_type_code, lt.name AS leave_type_name,
                lr.start_date, lr.end_date, lr.total_days, lr.is_half_day, lr.reason,
                lr.attachment_url, lr.status,
                ap.full_name AS approver_name, lr.approved_at, lr.rejection_reason, lr.created_at
            FROM leave_requests lr
            JOIN employees e ON e.id = lr.employee_id
            JOIN leave_types lt ON lt.id = lr.leave_type_id
            LEFT JOIN employees ap ON ap.id = lr.approver_id
            WHERE lr.employee_id <> $1
              AND ($2::text IS NULL OR lr.status = $2)
            ORDER BY lr.created_at DESC
            "#,
        )
        .bind(auth.id)
        .bind(query.status.as_deref().filter(|s| !s.is_empty()))
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as(
            r#"
            SELECT
                lr.id, lr.employee_id,
                e.full_name AS employee_name, e.employee_code, e.job_title AS employee_job_title, e.avatar_url AS employee_avatar_url,
                lr.leave_type_id, lt.code AS leave_type_code, lt.name AS leave_type_name,
                lr.start_date, lr.end_date, lr.total_days, lr.is_half_day, lr.reason,
                lr.attachment_url, lr.status,
                ap.full_name AS approver_name, lr.approved_at, lr.rejection_reason, lr.created_at
            FROM leave_requests lr
            JOIN employees e ON e.id = lr.employee_id
            JOIN leave_types lt ON lt.id = lr.leave_type_id
            LEFT JOIN employees ap ON ap.id = lr.approver_id
            WHERE e.manager_id = $1
              AND ($2::text IS NULL OR lr.status = $2)
            ORDER BY lr.created_at DESC
            "#,
        )
        .bind(auth.id)
        .bind(query.status.as_deref().filter(|s| !s.is_empty()))
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/leaves/{id}/decision",
    tag = "Leave",
    request_body = LeaveDecisionRequest,
    responses((status = 200, description = "Leave decision recorded", body = LeaveRequestDto))
)]
pub async fn decide_leave(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<LeaveDecisionRequest>,
) -> AppResult<Json<LeaveRequestDto>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden(
            "Hanya Manager atau HR Admin yang dapat menyetujui/menolak cuti".into(),
        ));
    }

    let action = payload.action.to_lowercase();
    if action != "approve" && action != "reject" {
        return Err(AppError::BadRequest(
            "action harus bernilai 'approve' atau 'reject'".into(),
        ));
    }

    let mut tx = state.db.begin().await?;

    let row: Option<(Uuid, Uuid, NaiveDate, f64, String)> = sqlx::query_as(
        "SELECT employee_id, leave_type_id, start_date, total_days, status FROM leave_requests WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;

    let (emp_id, leave_type_id, start_date, total_days, current_status) =
        row.ok_or_else(|| AppError::NotFound("Pengajuan cuti tidak ditemukan".into()))?;

    if current_status != "pending" {
        return Err(AppError::BadRequest(
            "Pengajuan cuti ini sudah diproses sebelumnya".into(),
        ));
    }

    if action == "approve" {
        sqlx::query(
            "UPDATE leave_requests SET status = 'approved', approver_id = $1, approved_at = NOW(), updated_at = NOW() WHERE id = $2",
        )
        .bind(auth.id)
        .bind(id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            UPDATE leave_balances
            SET used_days = used_days + $1, updated_at = NOW()
            WHERE employee_id = $2 AND leave_type_id = $3 AND year = $4
            "#,
        )
        .bind(total_days)
        .bind(emp_id)
        .bind(leave_type_id)
        .bind(start_date.year())
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE leave_requests SET status = 'rejected', approver_id = $1, approved_at = NOW(), rejection_reason = $2, updated_at = NOW() WHERE id = $3",
        )
        .bind(auth.id)
        .bind(payload.rejection_reason.as_deref().unwrap_or("Ditolak oleh atasan"))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let updated = fetch_leave_by_id(&state, id).await?;
    Ok(Json(updated))
}

async fn fetch_leave_by_id(state: &AppState, id: Uuid) -> AppResult<LeaveRequestDto> {
    let dto: LeaveRequestDto = sqlx::query_as(
        r#"
        SELECT
            lr.id, lr.employee_id,
            e.full_name AS employee_name, e.employee_code, e.job_title AS employee_job_title, e.avatar_url AS employee_avatar_url,
            lr.leave_type_id, lt.code AS leave_type_code, lt.name AS leave_type_name,
            lr.start_date, lr.end_date, lr.total_days, lr.is_half_day, lr.reason,
            lr.attachment_url, lr.status,
            ap.full_name AS approver_name, lr.approved_at, lr.rejection_reason, lr.created_at
        FROM leave_requests lr
        JOIN employees e ON e.id = lr.employee_id
        JOIN leave_types lt ON lt.id = lr.leave_type_id
        LEFT JOIN employees ap ON ap.id = lr.approver_id
        WHERE lr.id = $1
        "#,
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    Ok(dto)
}
