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
    services::{
        leave::calculate_leave_days,
        storage::{save_local_file, validate_upload_magic_bytes},
    },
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
    responses((status = 200, description = "Employee leave balances", body = Vec<LeaveBalanceDto>))
)]
pub async fn get_my_balances(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<LeaveBalanceDto>>> {
    let year = Utc::now().year();
    let leave_types: Vec<LeaveTypeDto> = sqlx::query_as(
        "SELECT id, code, name, description, default_days_per_year, requires_attachment, is_paid FROM leave_types",
    )
    .fetch_all(&state.db)
    .await?;

    for lt in leave_types {
        let new_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT OR IGNORE INTO leave_balances (id, employee_id, leave_type_id, year, allocated_days, used_days) VALUES (?, ?, ?, ?, ?, 0.0)",
        )
        .bind(&new_id)
        .bind(&auth.id)
        .bind(&lt.id)
        .bind(year)
        .bind(lt.default_days_per_year)
        .execute(&state.db)
        .await?;
    }

    let balances: Vec<LeaveBalanceDto> = sqlx::query_as(
        r#"
        SELECT
            lb.id, lb.leave_type_id, lt.code AS leave_type_code, lt.name AS leave_type_name,
            lb.year, lb.allocated_days, lb.used_days,
            MAX(lb.allocated_days - lb.used_days, 0.0) AS remaining_days,
            lt.requires_attachment, lt.is_paid
        FROM leave_balances lb
        JOIN leave_types lt ON lt.id = lb.leave_type_id
        WHERE lb.employee_id = ? AND lb.year = ?
        ORDER BY lt.code ASC
        "#,
    )
    .bind(&auth.id)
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
    let mut leave_type_id = String::new();
    let mut start_date: Option<NaiveDate> = None;
    let mut end_date: Option<NaiveDate> = None;
    let mut is_half_day = false;
    let mut reason = String::new();
    let mut attachment_bytes: Option<(Vec<u8>, String)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "leave_type_id" => leave_type_id = field.text().await.unwrap_or_default().trim().to_string(),
            "start_date" => {
                start_date = NaiveDate::parse_from_str(field.text().await.unwrap_or_default().trim(), "%Y-%m-%d").ok();
            }
            "end_date" => {
                end_date = NaiveDate::parse_from_str(field.text().await.unwrap_or_default().trim(), "%Y-%m-%d").ok();
            }
            "is_half_day" => {
                let t = field.text().await.unwrap_or_default();
                is_half_day = t == "true" || t == "1";
            }
            "reason" => reason = field.text().await.unwrap_or_default().trim().to_string(),
            "attachment" => {
                let filename = field.file_name().unwrap_or("attachment.jpg").to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca lampiran: {e}")))?;
                if !bytes.is_empty() {
                    attachment_bytes = Some((bytes.to_vec(), filename));
                }
            }
            _ => {}
        }
    }

    if leave_type_id.is_empty() {
        return Err(AppError::BadRequest("leave_type_id wajib diisi".into()));
    }
    let start_date = start_date.ok_or_else(|| AppError::BadRequest("start_date wajib format YYYY-MM-DD".into()))?;
    let end_date = end_date.ok_or_else(|| AppError::BadRequest("end_date wajib format YYYY-MM-DD".into()))?;
    if end_date < start_date {
        return Err(AppError::BadRequest("Tanggal selesai tidak boleh sebelum tanggal mulai".into()));
    }
    if reason.len() < 5 {
        return Err(AppError::BadRequest("Alasan cuti minimal 5 karakter".into()));
    }

    let leave_type: LeaveTypeDto = sqlx::query_as(
        "SELECT id, code, name, description, default_days_per_year, requires_attachment, is_paid FROM leave_types WHERE id = ?",
    )
    .bind(&leave_type_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Jenis cuti tidak ditemukan".into()))?;

    let start_str = start_date.format("%Y-%m-%d").to_string();
    let end_str = end_date.format("%Y-%m-%d").to_string();
    let total_days = calculate_leave_days(start_date, end_date, is_half_day);
    let year = start_date.year();

    let overlap_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM leave_requests WHERE employee_id = ? AND status IN ('pending', 'approved') AND start_date <= ? AND end_date >= ?",
    )
    .bind(&auth.id)
    .bind(&end_str)
    .bind(&start_str)
    .fetch_one(&state.db)
    .await?;

    if overlap_count > 0 {
        return Err(AppError::Conflict("Tanggal cuti bertabrakan dengan pengajuan cuti lain".into()));
    }

    if leave_type.is_paid {
        let balance: Option<(f64, f64)> = sqlx::query_as(
            "SELECT allocated_days, used_days FROM leave_balances WHERE employee_id = ? AND leave_type_id = ? AND year = ?",
        )
        .bind(&auth.id)
        .bind(&leave_type_id)
        .bind(year)
        .fetch_optional(&state.db)
        .await?;

        if let Some((allocated, used)) = balance {
            let remaining = (allocated - used).max(0.0);
            if total_days > remaining {
                return Err(AppError::unprocessable(
                    "INSUFFICIENT_LEAVE_BALANCE",
                    format!("Saldo {} tidak mencukupi (tersisa {:.1} hr)", leave_type.name, remaining),
                ));
            }
        }
    }

    let attachment_url = if let Some((bytes, _filename)) = attachment_bytes {
        let ext = validate_upload_magic_bytes(&bytes, true)?;
        let key = format!("leaves/{}/{}.{}", auth.id, Uuid::new_v4(), ext);
        Some(save_local_file(&state.config, &key, bytes).await?)
    } else {
        None
    };

    let req_id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO leave_requests (
            id, employee_id, leave_type_id, start_date, end_date,
            total_days, is_half_day, reason, attachment_url, status
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'pending')
        "#,
    )
    .bind(&req_id)
    .bind(&auth.id)
    .bind(&leave_type_id)
    .bind(&start_str)
    .bind(&end_str)
    .bind(total_days)
    .bind(is_half_day)
    .bind(&reason)
    .bind(&attachment_url)
    .execute(&state.db)
    .await?;

    let created = fetch_leave_by_id(&state, &req_id).await?;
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
    let status = query.status.as_deref().filter(|s| !s.is_empty());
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
        WHERE lr.employee_id = ? AND (? IS NULL OR lr.status = ?)
        ORDER BY lr.created_at DESC
        "#,
    )
    .bind(&auth.id)
    .bind(status)
    .bind(status)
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
    Path(id): Path<String>,
) -> AppResult<Json<LeaveRequestDto>> {
    let updated = sqlx::query(
        "UPDATE leave_requests SET status = 'cancelled', updated_at = datetime('now') WHERE id = ? AND employee_id = ? AND status = 'pending'",
    )
    .bind(&id)
    .bind(&auth.id)
    .execute(&state.db)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(AppError::BadRequest("Pengajuan cuti tidak ditemukan atau tidak pending".into()));
    }
    let dto = fetch_leave_by_id(&state, &id).await?;
    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/leaves/approvals",
    tag = "Leave",
    responses((status = 200, description = "Team leave requests", body = Vec<LeaveRequestDto>))
)]
pub async fn list_team_approvals(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<LeaveListQuery>,
) -> AppResult<Json<Vec<LeaveRequestDto>>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let status = query.status.as_deref().filter(|s| !s.is_empty());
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
        WHERE lr.employee_id <> ?
          AND (? = 'hr_admin' OR e.manager_id = ?)
          AND (? IS NULL OR lr.status = ?)
        ORDER BY lr.created_at DESC
        "#,
    )
    .bind(&auth.id)
    .bind(&auth.role)
    .bind(&auth.id)
    .bind(status)
    .bind(status)
    .fetch_all(&state.db)
    .await?;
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
    Path(id): Path<String>,
    Json(payload): Json<LeaveDecisionRequest>,
) -> AppResult<Json<LeaveRequestDto>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let action = payload.action.to_lowercase();
    if action != "approve" && action != "reject" {
        return Err(AppError::BadRequest("action harus 'approve' atau 'reject'".into()));
    }

    let mut tx = state.db.begin().await?;
    let row: Option<(String, String, String, f64, String)> = sqlx::query_as(
        "SELECT employee_id, leave_type_id, start_date, total_days, status FROM leave_requests WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&mut *tx)
    .await?;

    let (emp_id, leave_type_id, start_date, total_days, current_status) =
        row.ok_or_else(|| AppError::NotFound("Pengajuan cuti tidak ditemukan".into()))?;
    if current_status != "pending" {
        return Err(AppError::BadRequest("Pengajuan cuti sudah diproses".into()));
    }

    let year: i32 = start_date.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(2026);
    if action == "approve" {
        sqlx::query("UPDATE leave_requests SET status = 'approved', approver_id = ?, approved_at = datetime('now'), updated_at = datetime('now') WHERE id = ?")
            .bind(&auth.id)
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE leave_balances SET used_days = used_days + ?, updated_at = datetime('now') WHERE employee_id = ? AND leave_type_id = ? AND year = ?")
            .bind(total_days)
            .bind(&emp_id)
            .bind(&leave_type_id)
            .bind(year)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query("UPDATE leave_requests SET status = 'rejected', approver_id = ?, approved_at = datetime('now'), rejection_reason = ?, updated_at = datetime('now') WHERE id = ?")
            .bind(&auth.id)
            .bind(payload.rejection_reason.as_deref().unwrap_or("Ditolak oleh atasan"))
            .bind(&id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    let updated = fetch_leave_by_id(&state, &id).await?;
    Ok(Json(updated))
}

async fn fetch_leave_by_id(state: &AppState, id: &str) -> AppResult<LeaveRequestDto> {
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
        WHERE lr.id = ?
        "#,
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok(dto)
}
