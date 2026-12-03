use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{Datelike, FixedOffset, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::{hash_password, AuthUser},
    models::{enterprise::PayslipDto, OfficeLocationDto, WorkShiftDto},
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
    pub work_date: String,
    pub total_employees: i64,
    pub present_today: i64,
    pub late_today: i64,
    pub on_leave_today: i64,
    pub pending_approvals: i64,
    pub total_offices: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AdminEmployeeDto {
    pub id: String,
    pub employee_code: String,
    pub email: String,
    pub role: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub job_title: String,
    pub department_id: String,
    pub department_name: String,
    pub office_location_id: String,
    pub office_name: String,
    pub shift_id: String,
    pub shift_name: String,
    pub employment_status: String,
    pub join_date: String,
    pub bound_device_name: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateEmployeeAdminRequest {
    pub full_name: String,
    pub job_title: String,
    pub role: String,
    pub department_id: String,
    pub office_location_id: String,
    pub shift_id: String,
    pub employment_status: String,
    pub phone: Option<String>,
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
    pub department_id: String,
    pub office_location_id: String,
    pub shift_id: String,
    pub employment_status: String,
    pub join_date: String,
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
    pub id: String,
    pub work_date: String,
    pub employee_code: String,
    pub full_name: String,
    pub department_name: String,
    pub office_name: Option<String>,
    pub clock_in_at: Option<String>,
    pub clock_out_at: Option<String>,
    pub clock_in_distance_meters: Option<f64>,
    pub clock_in_smile_score: Option<f64>,
    pub work_duration_minutes: Option<i32>,
    pub status: String,
    pub is_offline_sync: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GeneratePayrollRequest {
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
        sqlx::query_scalar("SELECT COUNT(*) FROM employees WHERE is_active = 1")
            .fetch_one(&state.db)
            .await?;

    let present_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM attendance_records WHERE work_date = ? AND clock_in_at IS NOT NULL",
    )
    .bind(&today)
    .fetch_one(&state.db)
    .await?;

    let late_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM attendance_records WHERE work_date = ? AND status = 'late'",
    )
    .bind(&today)
    .fetch_one(&state.db)
    .await?;

    let on_leave_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM leave_requests WHERE status = 'approved' AND ? BETWEEN start_date AND end_date",
    )
    .bind(&today)
    .fetch_one(&state.db)
    .await?;

    let pending_approvals: i64 = sqlx::query_scalar(
        r#"
        SELECT
            (SELECT COUNT(*) FROM leave_requests WHERE status = 'pending') +
            (SELECT COUNT(*) FROM overtime_requests WHERE status = 'pending') +
            (SELECT COUNT(*) FROM reimbursement_claims WHERE status = 'pending') +
            (SELECT COUNT(*) FROM employee_loans WHERE status = 'pending') +
            (SELECT COUNT(*) FROM shift_swap_requests WHERE status = 'pending') +
            (SELECT COUNT(*) FROM attendance_corrections WHERE status = 'pending')
        "#,
    )
    .fetch_one(&state.db)
    .await?;

    let total_offices: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM office_locations WHERE is_active = 1")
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
    let default_pin_hash = hash_password("123456")?;
    let new_id = Uuid::new_v4().to_string();

    sqlx::query(
        r#"
        INSERT INTO employees (
            id, employee_code, email, password_hash, role, full_name, phone,
            job_title, department_id, office_location_id, shift_id,
            employment_status, join_date, payslip_pin
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&new_id)
    .bind(payload.employee_code.trim())
    .bind(payload.email.trim())
    .bind(&pw_hash)
    .bind(payload.role.trim())
    .bind(payload.full_name.trim())
    .bind(payload.phone.as_deref())
    .bind(payload.job_title.trim())
    .bind(payload.department_id.trim())
    .bind(payload.office_location_id.trim())
    .bind(payload.shift_id.trim())
    .bind(payload.employment_status.trim())
    .bind(payload.join_date.trim())
    .bind(&default_pin_hash)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Conflict(format!("Gagal menambah karyawan (Email/NIK duplikat?): {e}")))?;

    let year = Utc::now().year();
    let leave_types: Vec<(String, f64)> =
        sqlx::query_as("SELECT id, default_days_per_year FROM leave_types")
            .fetch_all(&state.db)
            .await?;

    for (lt_id, days) in leave_types {
        let lb_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT OR IGNORE INTO leave_balances (id, employee_id, leave_type_id, year, allocated_days, used_days) VALUES (?, ?, ?, ?, ?, 0.0)",
        )
        .bind(&lb_id)
        .bind(&new_id)
        .bind(&lt_id)
        .bind(year)
        .bind(days)
        .execute(&state.db)
        .await?;
    }

    Ok(Json(serde_json::json!({
        "id": new_id,
        "message": "Karyawan berhasil ditambahkan"
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/employees",
    tag = "HR Admin",
    responses((status = 200, description = "All employees including inactive", body = Vec<AdminEmployeeDto>))
)]
pub async fn list_all_employees(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<AdminEmployeeDto>>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let items: Vec<AdminEmployeeDto> = sqlx::query_as(
        r#"
        SELECT
            e.id, e.employee_code, e.email, e.role, e.full_name, e.phone,
            e.job_title, e.department_id, d.name AS department_name,
            e.office_location_id, o.name AS office_name,
            e.shift_id, ws.name AS shift_name,
            e.employment_status, e.join_date, e.bound_device_name, e.is_active
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        JOIN work_shifts ws ON ws.id = e.shift_id
        ORDER BY e.is_active DESC, e.full_name ASC
        "#,
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/employees/{id}",
    tag = "HR Admin",
    request_body = UpdateEmployeeAdminRequest,
    responses((status = 200, description = "Employee updated"))
)]
pub async fn update_employee_admin(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateEmployeeAdminRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;
    sqlx::query(
        r#"
        UPDATE employees
        SET full_name = ?, job_title = ?, role = ?, department_id = ?,
            office_location_id = ?, shift_id = ?, employment_status = ?,
            phone = ?, updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(payload.full_name.trim())
    .bind(payload.job_title.trim())
    .bind(payload.role.trim())
    .bind(payload.department_id.trim())
    .bind(payload.office_location_id.trim())
    .bind(payload.shift_id.trim())
    .bind(payload.employment_status.trim())
    .bind(payload.phone.as_deref())
    .bind(&id)
    .execute(&state.db)
    .await?;
    Ok(Json(serde_json::json!({ "id": id, "message": "Data karyawan diperbarui" })))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/payslips",
    tag = "HR Admin",
    responses((status = 200, description = "All generated payslips for period", body = Vec<PayslipDto>))
)]
pub async fn list_admin_payslips(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<ReportMonthQuery>,
) -> AppResult<Json<Vec<PayslipDto>>> {
    require_hr_admin(&auth)?;
    let month = query.month.as_deref().filter(|s| !s.is_empty());
    let items: Vec<PayslipDto> = sqlx::query_as(
        r#"
        SELECT p.id, p.employee_id, e.full_name AS employee_name, e.employee_code,
               e.job_title, d.name AS department_name, p.period_month,
               p.basic_salary, p.allowances, p.overtime_pay,
               p.pph21_tax, p.bpjs_kesehatan, p.bpjs_ketenagakerjaan,
               p.loan_deduction, p.net_salary, p.status, p.published_at
        FROM payslips p
        JOIN employees e ON e.id = p.employee_id
        JOIN departments d ON d.id = e.department_id
        WHERE (? IS NULL OR p.period_month = ?)
        ORDER BY p.period_month DESC, e.full_name ASC
        "#,
    )
    .bind(month)
    .bind(month)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/announcements/{id}",
    tag = "HR Admin",
    responses((status = 200, description = "Announcement deleted"))
)]
pub async fn delete_announcement(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;
    sqlx::query("DELETE FROM announcements WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;
    Ok(Json(serde_json::json!({ "id": id, "message": "Pengumuman dihapus" })))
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
    Path(id): Path<String>,
    Json(payload): Json<ToggleEmployeeStatusRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;
    sqlx::query("UPDATE employees SET is_active = ?, updated_at = datetime('now') WHERE id = ?")
        .bind(payload.is_active)
        .bind(&id)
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
    let id = Uuid::new_v4().to_string();
    let loc_type = payload.location_type.unwrap_or_else(|| "branch".into());
    let is_active = payload.is_active.unwrap_or(true);

    sqlx::query(
        r#"
        INSERT INTO office_locations (id, name, address, latitude, longitude, radius_meters, location_type, is_active)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(payload.name.trim())
    .bind(payload.address.trim())
    .bind(payload.latitude)
    .bind(payload.longitude)
    .bind(payload.radius_meters.max(20.0))
    .bind(&loc_type)
    .bind(is_active)
    .execute(&state.db)
    .await?;

    let office: OfficeLocationDto = sqlx::query_as(
        "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE id = ?",
    )
    .bind(&id)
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
    Path(id): Path<String>,
    Json(payload): Json<UpsertOfficeRequest>,
) -> AppResult<Json<OfficeLocationDto>> {
    require_hr_admin(&auth)?;
    sqlx::query(
        r#"
        UPDATE office_locations
        SET name = ?, address = ?, latitude = ?, longitude = ?,
            radius_meters = ?, is_active = COALESCE(?, is_active), updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(payload.name.trim())
    .bind(payload.address.trim())
    .bind(payload.latitude)
    .bind(payload.longitude)
    .bind(payload.radius_meters.max(20.0))
    .bind(payload.is_active)
    .bind(&id)
    .execute(&state.db)
    .await?;

    let office: OfficeLocationDto = sqlx::query_as(
        "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(office))
}

async fn query_attendance_report(
    state: &AppState,
    month_opt: Option<String>,
) -> AppResult<(String, Vec<AdminAttendanceReportRow>)> {
    let now = Utc::now().date_naive();
    let month_str = month_opt.unwrap_or_else(|| format!("{:04}-{:02}", now.year(), now.month()));
    let prefix = format!("{month_str}%");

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
        WHERE ar.work_date LIKE ?
        ORDER BY ar.work_date DESC, e.full_name ASC
        "#,
    )
    .bind(&prefix)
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
        csv.push_str(&format!(
            "{},{},\"{}\",\"{}\",\"{}\",{},{},{:.1},{:.2},{},{},{}\n",
            r.work_date,
            r.employee_code,
            r.full_name.replace('"', "\"\""),
            r.department_name.replace('"', "\"\""),
            r.office_name.unwrap_or_default().replace('"', "\"\""),
            r.clock_in_at.unwrap_or_default(),
            r.clock_out_at.unwrap_or_default(),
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
        return Err(AppError::BadRequest("Format period_month harus YYYY-MM".into()));
    }

    let active_employees: Vec<(String, String)> =
        sqlx::query_as("SELECT id, role FROM employees WHERE is_active = 1")
            .fetch_all(&state.db)
            .await?;

    let prefix = format!("{period}%");
    let mut generated_count = 0u64;

    for (emp_id, role) in active_employees {
        let basic = match role.as_str() {
            "hr_admin" => 18_000_000.0,
            "manager" => 22_000_000.0,
            _ => 12_500_000.0,
        };
        let allowances = 2_500_000.0;
        let ot_minutes: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(duration_minutes), 0) FROM overtime_requests WHERE employee_id = ? AND status = 'approved' AND work_date LIKE ?",
        )
        .bind(&emp_id)
        .bind(&prefix)
        .fetch_one(&state.db)
        .await?;
        let overtime_pay = (ot_minutes as f64 / 60.0) * 75_000.0;

        let pph21 = if role == "manager" { 1_450_000.0 } else { 620_000.0 };
        let bpjs_kes = 120_000.0;
        let bpjs_tk = 375_000.0;
        let loan_deduction: f64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(monthly_installment), 0.0) FROM employee_loans WHERE employee_id = ? AND status IN ('approved', 'active')",
        )
        .bind(&emp_id)
        .fetch_one(&state.db)
        .await?;

        let net_salary = (basic + allowances + overtime_pay - pph21 - bpjs_kes - bpjs_tk - loan_deduction).max(0.0);
        let pid = Uuid::new_v4().to_string();

        let res = sqlx::query(
            r#"
            INSERT OR IGNORE INTO payslips (
                id, employee_id, period_month, basic_salary, allowances, overtime_pay,
                pph21_tax, bpjs_kesehatan, bpjs_ketenagakerjaan, loan_deduction, net_salary
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&pid)
        .bind(&emp_id)
        .bind(period)
        .bind(basic)
        .bind(allowances)
        .bind(overtime_pay)
        .bind(pph21)
        .bind(bpjs_kes)
        .bind(bpjs_tk)
        .bind(loan_deduction)
        .bind(net_salary)
        .execute(&state.db)
        .await?;

        generated_count += res.rows_affected();
    }

    Ok(Json(serde_json::json!({
        "period_month": period,
        "generated_count": generated_count,
        "message": format!("Berhasil generate {} slip gaji untuk periode {}", generated_count, period)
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
        return Err(AppError::BadRequest("Judul dan isi pengumuman wajib diisi".into()));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO announcements (id, title, category, content, is_pinned, published_by) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(payload.title.trim())
    .bind(payload.category.trim())
    .bind(payload.content.trim())
    .bind(payload.is_pinned.unwrap_or(false))
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({
        "id": id,
        "message": "Pengumuman HRD berhasil dipublikasikan"
    })))
}
