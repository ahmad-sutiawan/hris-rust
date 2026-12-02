use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{Datelike, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::{hash_password, AuthUser},
    models::{OfficeLocationDto, WorkShiftDto},
    state::AppState,
};

fn jakarta_today() -> NaiveDate {
    let wib = FixedOffset::east_opt(7 * 3600).unwrap();
    Utc::now().with_timezone(&wib).date_naive()
}

fn require_hr_admin(auth: &AuthUser) -> AppResult<()> {
    if auth.role != "hr_admin" {
        return Err(AppError::Forbidden(
            "Akses khusus HR Admin diperlukan untuk aksi ini".into(),
        ));
    }
    Ok(())
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminOverviewResponse {
    pub work_date: NaiveDate,
    pub total_employees: i64,
    pub present_today: i64,
    pub late_today: i64,
    pub on_leave_today: i64,
    pub pending_approvals: i64,
    pub total_offices: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateEmployeeRequest {
    pub employee_code: String,
    pub email: String,
    pub password: String,
    pub role: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub job_title: String,
    pub department_id: Uuid,
    pub office_location_id: Uuid,
    pub shift_id: Uuid,
    pub employment_status: String,
    pub join_date: NaiveDate,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ToggleEmployeeStatusRequest {
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpsertOfficeRequest {
    pub name: String,
    pub address: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: f64,
    pub location_type: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ReportMonthQuery {
    pub month: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AdminAttendanceReportRow {
    pub id: Uuid,
    pub work_date: NaiveDate,
    pub employee_code: String,
    pub full_name: String,
    pub department_name: String,
    pub office_name: Option<String>,
    pub clock_in_at: Option<chrono::DateTime<Utc>>,
    pub clock_out_at: Option<chrono::DateTime<Utc>>,
    pub clock_in_distance_meters: Option<f64>,
    pub clock_in_smile_score: Option<f64>,
    pub work_duration_minutes: Option<i32>,
    pub status: String,
    pub is_offline_sync: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GeneratePayrollRequest {
    /// Format YYYY-MM
    pub period_month: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAnnouncementRequest {
    pub title: String,
    pub category: String,
    pub content: String,
    pub is_pinned: Option<bool>,
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/overview",
    tag = "HR Admin",
    responses((status = 200, description = "HR Admin Dashboard Overview", body = AdminOverviewResponse))
)]
pub async fn get_overview(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<AdminOverviewResponse>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let today = jakarta_today();

    let total_employees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM employees WHERE is_active = TRUE")
            .fetch_one(&state.db)
            .await?;

    let present_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM attendance_records WHERE work_date = $1 AND clock_in_at IS NOT NULL",
    )
    .bind(today)
    .fetch_one(&state.db)
    .await?;

    let late_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM attendance_records WHERE work_date = $1 AND status = 'late'",
    )
    .bind(today)
    .fetch_one(&state.db)
    .await?;

    let on_leave_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM leave_requests WHERE status = 'approved' AND $1 BETWEEN start_date AND end_date",
    )
    .bind(today)
    .fetch_one(&state.db)
    .await?;

    let pending_approvals: i64 = sqlx::query_scalar(
        r#"
        SELECT
            (SELECT COUNT(*) FROM leave_requests WHERE status = 'pending') +
            (SELECT COUNT(*) FROM overtime_requests WHERE status = 'pending') +
            (SELECT COUNT(*) FROM reimbursement_claims WHERE status = 'pending') +
            (SELECT COUNT(*) FROM employee_loans WHERE status = 'pending') +
            (SELECT COUNT(*) FROM shift_swap_requests WHERE status = 'pending')
        "#,
    )
    .fetch_one(&state.db)
    .await?;

    let total_offices: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM office_locations WHERE is_active = TRUE")
            .fetch_one(&state.db)
            .await?;

    Ok(Json(AdminOverviewResponse {
        work_date: today,
        total_employees,
        present_today,
        late_today,
        on_leave_today,
        pending_approvals,
        total_offices,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/shifts",
    tag = "HR Admin",
    responses((status = 200, description = "All work shifts", body = Vec<WorkShiftDto>))
)]
pub async fn list_shifts(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<WorkShiftDto>>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let shifts: Vec<WorkShiftDto> = sqlx::query_as(
        "SELECT id, name, start_time, end_time, late_tolerance_minutes FROM work_shifts ORDER BY start_time ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(shifts))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/employees",
    tag = "HR Admin",
    request_body = CreateEmployeeRequest,
    responses((status = 200, description = "Employee created"))
)]
pub async fn create_employee(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateEmployeeRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;

    if payload.password.len() < 8 {
        return Err(AppError::BadRequest("Password minimal 8 karakter".into()));
    }
    let pw_hash = hash_password(&payload.password)?;

    let new_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO employees (
            employee_code, email, password_hash, role, full_name, phone,
            job_title, department_id, office_location_id, shift_id,
            employment_status, join_date
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)
        RETURNING id
        "#,
    )
    .bind(payload.employee_code.trim())
    .bind(payload.email.trim())
    .bind(&pw_hash)
    .bind(payload.role.trim())
    .bind(payload.full_name.trim())
    .bind(payload.phone.as_deref())
    .bind(payload.job_title.trim())
    .bind(payload.department_id)
    .bind(payload.office_location_id)
    .bind(payload.shift_id)
    .bind(payload.employment_status.trim())
    .bind(payload.join_date)
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::Conflict(format!("Gagal menambah karyawan (Email/NIK duplikat?): {e}")))?;

    // Seed leave balances for current year
    let year = Utc::now().year();
    sqlx::query(
        r#"
        INSERT INTO leave_balances (employee_id, leave_type_id, year, allocated_days, used_days)
        SELECT $1, id, $2, default_days_per_year, 0.0 FROM leave_types
        ON CONFLICT DO NOTHING
        "#,
    )
    .bind(new_id)
    .bind(year)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({
        "id": new_id,
        "message": "Karyawan berhasil ditambahkan"
    })))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/employees/{id}/status",
    tag = "HR Admin",
    request_body = ToggleEmployeeStatusRequest,
    responses((status = 200, description = "Employee status updated"))
)]
pub async fn update_employee_status(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<ToggleEmployeeStatusRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;
    sqlx::query("UPDATE employees SET is_active = $1, updated_at = NOW() WHERE id = $2")
        .bind(payload.is_active)
        .bind(id)
        .execute(&state.db)
        .await?;
    Ok(Json(serde_json::json!({ "id": id, "is_active": payload.is_active })))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/offices",
    tag = "HR Admin",
    request_body = UpsertOfficeRequest,
    responses((status = 200, description = "Office created", body = OfficeLocationDto))
)]
pub async fn create_office(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertOfficeRequest>,
) -> AppResult<Json<OfficeLocationDto>> {
    require_hr_admin(&auth)?;
    let loc_type = payload.location_type.unwrap_or_else(|| "branch".into());
    let office: OfficeLocationDto = sqlx::query_as(
        r#"
        INSERT INTO office_locations (name, address, latitude, longitude, radius_meters, location_type, is_active)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, address, latitude, longitude, radius_meters, is_active
        "#,
    )
    .bind(payload.name.trim())
    .bind(payload.address.trim())
    .bind(payload.latitude)
    .bind(payload.longitude)
    .bind(payload.radius_meters.max(20.0))
    .bind(loc_type)
    .bind(payload.is_active.unwrap_or(true))
    .fetch_one(&state.db)
    .await?;

    Ok(Json(office))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/offices/{id}",
    tag = "HR Admin",
    request_body = UpsertOfficeRequest,
    responses((status = 200, description = "Office updated", body = OfficeLocationDto))
)]
pub async fn update_office(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpsertOfficeRequest>,
) -> AppResult<Json<OfficeLocationDto>> {
    require_hr_admin(&auth)?;
    let office: OfficeLocationDto = sqlx::query_as(
        r#"
        UPDATE office_locations
        SET name = $1, address = $2, latitude = $3, longitude = $4,
            radius_meters = $5, is_active = COALESCE($6, is_active), updated_at = NOW()
        WHERE id = $7
        RETURNING id, name, address, latitude, longitude, radius_meters, is_active
        "#,
    )
    .bind(payload.name.trim())
    .bind(payload.address.trim())
    .bind(payload.latitude)
    .bind(payload.longitude)
    .bind(payload.radius_meters.max(20.0))
    .bind(payload.is_active)
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(office))
}

async fn query_attendance_report(
    state: &AppState,
    month_opt: Option<String>,
) -> AppResult<(String, Vec<AdminAttendanceReportRow>)> {
    let now = jakarta_today();
    let month_str = month_opt.unwrap_or_else(|| format!("{:04}-{:02}", now.year(), now.month()));
    let parts: Vec<&str> = month_str.split('-').collect();
    if parts.len() != 2 {
        return Err(AppError::BadRequest("Format month harus YYYY-MM".into()));
    }
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| AppError::BadRequest("Tahun tidak valid".into()))?;
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| AppError::BadRequest("Bulan tidak valid".into()))?;
    let start = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| AppError::BadRequest("Bulan tidak valid".into()))?;
    let end = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };

    let rows: Vec<AdminAttendanceReportRow> = sqlx::query_as(
        r#"
        SELECT
            ar.id, ar.work_date, e.employee_code, e.full_name,
            d.name AS department_name, o.name AS office_name,
            ar.clock_in_at, ar.clock_out_at,
            ar.clock_in_distance_meters, ar.clock_in_smile_score,
            ar.work_duration_minutes, ar.status, ar.is_offline_sync
        FROM attendance_records ar
        JOIN employees e ON e.id = ar.employee_id
        JOIN departments d ON d.id = e.department_id
        LEFT JOIN office_locations o ON o.id = ar.office_location_id
        WHERE ar.work_date >= $1 AND ar.work_date < $2
        ORDER BY ar.work_date DESC, e.full_name ASC
        "#,
    )
    .bind(start)
    .bind(end)
    .fetch_all(&state.db)
    .await?;

    Ok((month_str, rows))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/attendance-report",
    tag = "HR Admin",
    responses((status = 200, description = "Company-wide monthly attendance report", body = Vec<AdminAttendanceReportRow>))
)]
pub async fn get_attendance_report(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<ReportMonthQuery>,
) -> AppResult<Json<Vec<AdminAttendanceReportRow>>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let (_, rows) = query_attendance_report(&state, query.month).await?;
    Ok(Json(rows))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/attendance-report/csv",
    tag = "HR Admin",
    responses((status = 200, description = "CSV download of monthly attendance report"))
)]
pub async fn export_attendance_csv(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<ReportMonthQuery>,
) -> AppResult<impl IntoResponse> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let (month_str, rows) = query_attendance_report(&state, query.month).await?;

    let mut csv = String::from(
        "Tanggal,NIK,Nama,Departemen,Kantor,Clock In,Clock Out,Jarak(m),Skor Senyum,Durasi(mnt),Status,Offline Sync\n",
    );
    for r in rows {
        let cin = r.clock_in_at.map(|t| t.to_rfc3339()).unwrap_or_default();
        let cout = r.clock_out_at.map(|t| t.to_rfc3339()).unwrap_or_default();
        csv.push_str(&format!(
            "{},{},\"{}\",\"{}\",\"{}\",{},{},{:.1},{:.2},{},{},{}\n",
            r.work_date,
            r.employee_code,
            r.full_name.replace('"', "\"\""),
            r.department_name.replace('"', "\"\""),
            r.office_name.unwrap_or_default().replace('"', "\"\""),
            cin,
            cout,
            r.clock_in_distance_meters.unwrap_or(0.0),
            r.clock_in_smile_score.unwrap_or(0.0),
            r.work_duration_minutes.unwrap_or(0),
            r.status,
            r.is_offline_sync,
        ));
    }

    let filename = format!("attachment; filename=\"hris-attendance-{month_str}.csv\"");
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, filename),
        ],
        csv,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/payslips/generate",
    tag = "HR Admin",
    request_body = GeneratePayrollRequest,
    responses((status = 200, description = "Monthly payslips generated"))
)]
pub async fn generate_monthly_payslips(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<GeneratePayrollRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;
    let period = payload.period_month.trim();
    if period.len() != 7 || !period.contains('-') {
        return Err(AppError::BadRequest(
            "Format period_month harus YYYY-MM".into(),
        ));
    }

    let inserted = sqlx::query(
        r#"
        INSERT INTO payslips (
            employee_id, period_month, basic_salary, allowances, overtime_pay,
            pph21_tax, bpjs_kesehatan, bpjs_ketenagakerjaan, loan_deduction, net_salary
        )
        SELECT
            e.id,
            $1,
            CASE WHEN e.role = 'hr_admin' THEN 18000000 WHEN e.role = 'manager' THEN 22000000 ELSE 12500000 END,
            2500000,
            COALESCE((
                SELECT SUM(duration_minutes) / 60.0 * 75000.0
                FROM overtime_requests o
                WHERE o.employee_id = e.id AND o.status = 'approved'
                  AND TO_CHAR(o.work_date, 'YYYY-MM') = $1
            ), 0.0),
            CASE WHEN e.role = 'manager' THEN 1450000 ELSE 620000 END,
            120000,
            375000,
            COALESCE((
                SELECT SUM(monthly_installment)
                FROM employee_loans l
                WHERE l.employee_id = e.id AND l.status IN ('approved', 'active')
            ), 0.0),
            (CASE WHEN e.role = 'hr_admin' THEN 18000000 WHEN e.role = 'manager' THEN 22000000 ELSE 12500000 END
             + 2500000
             + COALESCE((
                SELECT SUM(duration_minutes) / 60.0 * 75000.0
                FROM overtime_requests o
                WHERE o.employee_id = e.id AND o.status = 'approved'
                  AND TO_CHAR(o.work_date, 'YYYY-MM') = $1
             ), 0.0)
             - CASE WHEN e.role = 'manager' THEN 1450000 ELSE 620000 END
             - 120000 - 375000
             - COALESCE((
                SELECT SUM(monthly_installment)
                FROM employee_loans l
                WHERE l.employee_id = e.id AND l.status IN ('approved', 'active')
             ), 0.0))
        FROM employees e
        WHERE e.is_active = TRUE
        ON CONFLICT (employee_id, period_month) DO NOTHING
        "#,
    )
    .bind(period)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({
        "period_month": period,
        "generated_count": inserted.rows_affected(),
        "message": format!("Berhasil generate {} slip gaji untuk periode {}", inserted.rows_affected(), period)
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/announcements",
    tag = "HR Admin",
    request_body = CreateAnnouncementRequest,
    responses((status = 200, description = "Announcement published"))
)]
pub async fn create_announcement(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateAnnouncementRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;
    if payload.title.trim().len() < 3 || payload.content.trim().len() < 5 {
        return Err(AppError::BadRequest(
            "Judul dan isi pengumuman wajib diisi".into(),
        ));
    }

    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO announcements (title, category, content, is_pinned, published_by)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id
        "#,
    )
    .bind(payload.title.trim())
    .bind(payload.category.trim())
    .bind(payload.content.trim())
    .bind(payload.is_pinned.unwrap_or(false))
    .bind(auth.id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(serde_json::json!({
        "id": id,
        "message": "Pengumuman HRD berhasil dipublikasikan"
    })))
}
