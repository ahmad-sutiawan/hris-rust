use std::collections::HashMap;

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
    models::{
        enterprise::{PayslipDto, ShiftSwapDto},
        OfficeLocationDto,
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

fn require_hr_admin(auth: &AuthUser) -> AppResult<()> {
    if auth.role != "hr_admin" {
        return Err(AppError::Forbidden(
            "Akses khusus HR Admin diperlukan untuk aksi ini".into(),
        ));
    }
    Ok(())
}

// ========================
// Dashboard & Analytics DTOs
// ========================

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct DepartmentMetricDto {
    pub id: String,
    pub code: String,
    pub name: String,
    pub total_employees: i64,
    pub present_today: i64,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AdminShiftDto {
    pub id: String,
    pub code: String,
    pub name: String,
    pub start_time: String,
    pub end_time: String,
    pub break_minutes: i32,
    pub late_tolerance_minutes: i32,
    pub early_leave_tolerance_minutes: i32,
    pub is_overnight: bool,
    pub work_days: String,
    pub color_hex: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub assigned_employees_count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminOverviewResponse {
    pub work_date: String,
    pub total_employees: i64,
    pub inactive_employees: i64,
    pub present_today: i64,
    pub late_today: i64,
    pub on_leave_today: i64,
    pub pending_approvals: i64,
    pub total_offices: i64,
    pub total_shifts: i64,
    pub monthly_payroll_estimate: f64,
    pub departments: Vec<DepartmentMetricDto>,
    pub shifts: Vec<AdminShiftDto>,
}

// ========================
// Shift & Roster Management DTOs
// ========================

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpsertShiftRequest {
    pub code: String,
    pub name: String,
    pub start_time: String,
    pub end_time: String,
    pub break_minutes: Option<i32>,
    pub late_tolerance_minutes: i32,
    pub early_leave_tolerance_minutes: Option<i32>,
    pub is_overnight: Option<bool>,
    pub work_days: Option<String>,
    pub color_hex: Option<String>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct RosterQuery {
    pub month: Option<String>,
    pub department_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RosterCellDto {
    pub date: String,
    pub shift_id: Option<String>,
    pub shift_code: String,
    pub color_hex: String,
    pub is_day_off: bool,
    pub is_override: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RosterEmployeeRowDto {
    pub employee_id: String,
    pub employee_code: String,
    pub full_name: String,
    pub job_title: String,
    pub department_name: String,
    pub default_shift_id: String,
    pub default_shift_code: String,
    pub cells: Vec<RosterCellDto>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ShiftRosterMatrixResponse {
    pub month: String,
    pub dates: Vec<String>,
    pub shifts: Vec<AdminShiftDto>,
    pub rows: Vec<RosterEmployeeRowDto>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignRosterRequest {
    pub employee_ids: Vec<String>,
    pub start_date: String,
    pub end_date: String,
    pub shift_id: Option<String>,
    pub is_day_off: Option<bool>,
    /// Optional ISO weekday numbers (1=Mon..7=Sun)
    pub weekdays: Option<Vec<u32>>,
    pub reset_to_default: Option<bool>,
    pub notes: Option<String>,
}

// ========================
// Complete Employee Master Data DTOs
// ========================

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AdminEmployeeDto {
    pub id: String,
    pub employee_code: String,
    pub email: String,
    pub role: String,
    pub full_name: String,
    pub national_id: Option<String>,
    pub npwp: Option<String>,
    pub gender: Option<String>,
    pub place_of_birth: Option<String>,
    pub date_of_birth: Option<String>,
    pub marital_status: Option<String>,
    pub religion: Option<String>,
    pub blood_type: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_relation: Option<String>,
    pub emergency_contact_phone: Option<String>,
    pub job_title: String,
    pub job_level: String,
    pub department_id: String,
    pub department_name: String,
    pub office_location_id: String,
    pub office_name: String,
    pub shift_id: String,
    pub shift_code: String,
    pub shift_name: String,
    pub manager_id: Option<String>,
    pub manager_name: Option<String>,
    pub employment_status: String,
    pub join_date: String,
    pub contract_end_date: Option<String>,
    pub basic_salary: f64,
    pub fixed_allowance: f64,
    pub ptkp_status: String,
    pub bank_name: Option<String>,
    pub bank_account_number: Option<String>,
    pub bank_account_holder: Option<String>,
    pub bpjs_kesehatan_no: Option<String>,
    pub bpjs_tk_no: Option<String>,
    pub bound_device_name: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateEmployeeRequest {
    pub employee_code: String,
    pub email: String,
    pub password: String,
    pub role: String,
    pub full_name: String,
    pub national_id: Option<String>,
    pub npwp: Option<String>,
    pub gender: Option<String>,
    pub place_of_birth: Option<String>,
    pub date_of_birth: Option<String>,
    pub marital_status: Option<String>,
    pub religion: Option<String>,
    pub blood_type: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_relation: Option<String>,
    pub emergency_contact_phone: Option<String>,
    pub job_title: String,
    pub job_level: Option<String>,
    pub department_id: String,
    pub office_location_id: String,
    pub shift_id: String,
    pub manager_id: Option<String>,
    pub employment_status: String,
    pub join_date: String,
    pub contract_end_date: Option<String>,
    pub basic_salary: Option<f64>,
    pub fixed_allowance: Option<f64>,
    pub ptkp_status: Option<String>,
    pub bank_name: Option<String>,
    pub bank_account_number: Option<String>,
    pub bank_account_holder: Option<String>,
    pub bpjs_kesehatan_no: Option<String>,
    pub bpjs_tk_no: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateEmployeeAdminRequest {
    pub email: Option<String>,
    pub role: String,
    pub full_name: String,
    pub national_id: Option<String>,
    pub npwp: Option<String>,
    pub gender: Option<String>,
    pub place_of_birth: Option<String>,
    pub date_of_birth: Option<String>,
    pub marital_status: Option<String>,
    pub religion: Option<String>,
    pub blood_type: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_relation: Option<String>,
    pub emergency_contact_phone: Option<String>,
    pub job_title: String,
    pub job_level: Option<String>,
    pub department_id: String,
    pub office_location_id: String,
    pub shift_id: String,
    pub manager_id: Option<String>,
    pub employment_status: String,
    pub join_date: Option<String>,
    pub contract_end_date: Option<String>,
    pub basic_salary: Option<f64>,
    pub fixed_allowance: Option<f64>,
    pub ptkp_status: Option<String>,
    pub bank_name: Option<String>,
    pub bank_account_number: Option<String>,
    pub bank_account_holder: Option<String>,
    pub bpjs_kesehatan_no: Option<String>,
    pub bpjs_tk_no: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdminResetPasswordRequest {
    pub new_password: String,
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

// ========================
// Handlers
// ========================

async fn fetch_all_shifts_internal(state: &AppState) -> AppResult<Vec<AdminShiftDto>> {
    let shifts: Vec<AdminShiftDto> = sqlx::query_as(
        r#"
        SELECT
            ws.id, ws.code, ws.name, ws.start_time, ws.end_time,
            ws.break_minutes, ws.late_tolerance_minutes, ws.early_leave_tolerance_minutes,
            ws.is_overnight, ws.work_days, ws.color_hex, ws.description, ws.is_active,
            (SELECT COUNT(*) FROM employees e WHERE e.shift_id = ws.id AND e.is_active = 1) AS assigned_employees_count
        FROM work_shifts ws
        ORDER BY ws.is_active DESC, ws.start_time ASC
        "#,
    )
    .fetch_all(&state.db)
    .await?;
    Ok(shifts)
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
    let inactive_employees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM employees WHERE is_active = 0")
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
    let monthly_payroll_estimate: f64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(basic_salary + fixed_allowance), 0.0) FROM employees WHERE is_active = 1",
    )
    .fetch_one(&state.db)
    .await?;

    let departments: Vec<DepartmentMetricDto> = sqlx::query_as(
        r#"
        SELECT
            d.id, d.code, d.name,
            (SELECT COUNT(*) FROM employees e WHERE e.department_id = d.id AND e.is_active = 1) AS total_employees,
            (SELECT COUNT(*) FROM attendance_records ar
             JOIN employees e ON e.id = ar.employee_id
             WHERE e.department_id = d.id AND ar.work_date = ? AND ar.clock_in_at IS NOT NULL) AS present_today
        FROM departments d
        ORDER BY d.code ASC
        "#,
    )
    .bind(&today)
    .fetch_all(&state.db)
    .await?;

    let shifts = fetch_all_shifts_internal(&state).await?;
    let total_shifts = shifts.iter().filter(|s| s.is_active).count() as i64;

    Ok(Json(AdminOverviewResponse {
        work_date: today,
        total_employees,
        inactive_employees,
        present_today,
        late_today,
        on_leave_today,
        pending_approvals,
        total_offices,
        total_shifts,
        monthly_payroll_estimate,
        departments,
        shifts,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/shifts",
    tag = "HR Admin",
    responses((status = 200, description = "All work shifts with ERP details", body = Vec<AdminShiftDto>))
)]
pub async fn list_shifts(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<AdminShiftDto>>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let shifts = fetch_all_shifts_internal(&state).await?;
    Ok(Json(shifts))
}

fn normalize_hms(raw: &str) -> String {
    let t = raw.trim();
    if t.len() == 5 {
        format!("{t}:00")
    } else {
        t.to_string()
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/shifts",
    tag = "HR Admin",
    request_body = UpsertShiftRequest,
    responses((status = 200, description = "Work shift created", body = AdminShiftDto))
)]
pub async fn create_shift(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertShiftRequest>,
) -> AppResult<Json<AdminShiftDto>> {
    require_hr_admin(&auth)?;
    if payload.code.trim().is_empty() || payload.name.trim().is_empty() {
        return Err(AppError::BadRequest("Kode dan nama shift wajib diisi".into()));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO work_shifts (
            id, code, name, start_time, end_time, break_minutes,
            late_tolerance_minutes, early_leave_tolerance_minutes,
            is_overnight, work_days, color_hex, description, is_active
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(payload.code.trim().to_uppercase())
    .bind(payload.name.trim())
    .bind(normalize_hms(&payload.start_time))
    .bind(normalize_hms(&payload.end_time))
    .bind(payload.break_minutes.unwrap_or(60).max(0))
    .bind(payload.late_tolerance_minutes.max(0))
    .bind(payload.early_leave_tolerance_minutes.unwrap_or(0).max(0))
    .bind(payload.is_overnight.unwrap_or(false))
    .bind(payload.work_days.unwrap_or_else(|| "1,2,3,4,5".into()))
    .bind(payload.color_hex.unwrap_or_else(|| "#0070F2".into()))
    .bind(payload.description.as_deref())
    .bind(payload.is_active.unwrap_or(true))
    .execute(&state.db)
    .await?;

    let all = fetch_all_shifts_internal(&state).await?;
    let created = all
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| AppError::NotFound("Shift tidak ditemukan".into()))?;
    Ok(Json(created))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/shifts/{id}",
    tag = "HR Admin",
    request_body = UpsertShiftRequest,
    responses((status = 200, description = "Work shift updated", body = AdminShiftDto))
)]
pub async fn update_shift(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpsertShiftRequest>,
) -> AppResult<Json<AdminShiftDto>> {
    require_hr_admin(&auth)?;
    sqlx::query(
        r#"
        UPDATE work_shifts
        SET code = ?, name = ?, start_time = ?, end_time = ?,
            break_minutes = COALESCE(?, break_minutes),
            late_tolerance_minutes = ?,
            early_leave_tolerance_minutes = COALESCE(?, early_leave_tolerance_minutes),
            is_overnight = COALESCE(?, is_overnight),
            work_days = COALESCE(?, work_days),
            color_hex = COALESCE(?, color_hex),
            description = ?,
            is_active = COALESCE(?, is_active),
            updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(payload.code.trim().to_uppercase())
    .bind(payload.name.trim())
    .bind(normalize_hms(&payload.start_time))
    .bind(normalize_hms(&payload.end_time))
    .bind(payload.break_minutes)
    .bind(payload.late_tolerance_minutes.max(0))
    .bind(payload.early_leave_tolerance_minutes)
    .bind(payload.is_overnight)
    .bind(payload.work_days)
    .bind(payload.color_hex)
    .bind(payload.description.as_deref())
    .bind(payload.is_active)
    .bind(&id)
    .execute(&state.db)
    .await?;

    let all = fetch_all_shifts_internal(&state).await?;
    let updated = all
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| AppError::NotFound("Shift tidak ditemukan".into()))?;
    Ok(Json(updated))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/shifts/{id}",
    tag = "HR Admin",
    responses((status = 200, description = "Work shift deleted"))
)]
pub async fn delete_shift(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM employees WHERE shift_id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;
    if count > 0 {
        return Err(AppError::Conflict(format!(
            "Shift ini masih digunakan sebagai shift default oleh {count} karyawan. Pindahkan karyawan terlebih dahulu atau nonaktifkan shift."
        )));
    }
    sqlx::query("DELETE FROM shift_schedules WHERE shift_id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;
    sqlx::query("DELETE FROM work_shifts WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;
    Ok(Json(serde_json::json!({ "id": id, "message": "Shift berhasil dihapus" })))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/shift-roster",
    tag = "HR Admin",
    responses((status = 200, description = "Monthly employee x day shift roster matrix", body = ShiftRosterMatrixResponse))
)]
pub async fn get_shift_roster(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<RosterQuery>,
) -> AppResult<Json<ShiftRosterMatrixResponse>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let now = Utc::now().date_naive();
    let month_str = query
        .month
        .unwrap_or_else(|| format!("{:04}-{:02}", now.year(), now.month()));
    let parts: Vec<&str> = month_str.split('-').collect();
    if parts.len() != 2 {
        return Err(AppError::BadRequest("Format month harus YYYY-MM".into()));
    }
    let year: i32 = parts[0].parse().map_err(|_| AppError::BadRequest("Tahun tidak valid".into()))?;
    let month: u32 = parts[1].parse().map_err(|_| AppError::BadRequest("Bulan tidak valid".into()))?;

    let start = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| AppError::BadRequest("Bulan tidak valid".into()))?;
    let end = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };

    let mut dates = Vec::new();
    let mut d_iter = start;
    while d_iter < end {
        dates.push(d_iter);
        d_iter = d_iter.succ_opt().unwrap();
    }

    let shifts = fetch_all_shifts_internal(&state).await?;
    let shift_map: HashMap<String, AdminShiftDto> =
        shifts.iter().cloned().map(|s| (s.id.clone(), s)).collect();

    let dept = query.department_id.as_deref().filter(|s| !s.is_empty());
    let employees: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
        r#"
        SELECT e.id, e.employee_code, e.full_name, e.job_title, d.name, e.shift_id
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        WHERE e.is_active = 1 AND (? IS NULL OR e.department_id = ?)
        ORDER BY d.code ASC, e.full_name ASC
        "#,
    )
    .bind(dept)
    .bind(dept)
    .fetch_all(&state.db)
    .await?;

    let prefix = format!("{month_str}%");
    let overrides: Vec<(String, String, Option<String>, bool)> = sqlx::query_as(
        "SELECT employee_id, schedule_date, shift_id, is_day_off FROM shift_schedules WHERE schedule_date LIKE ?",
    )
    .bind(&prefix)
    .fetch_all(&state.db)
    .await?;

    let mut override_map: HashMap<(String, String), (Option<String>, bool)> = HashMap::new();
    for (emp_id, sdate, sid, is_off) in overrides {
        override_map.insert((emp_id, sdate), (sid, is_off));
    }

    let mut rows = Vec::new();
    for (emp_id, emp_code, full_name, job_title, dept_name, def_shift_id) in employees {
        let def_shift = shift_map.get(&def_shift_id);
        let def_code = def_shift.map(|s| s.code.clone()).unwrap_or_else(|| "REG".into());
        let def_color = def_shift.map(|s| s.color_hex.clone()).unwrap_or_else(|| "#0070F2".into());
        let def_work_days = def_shift.map(|s| s.work_days.as_str()).unwrap_or("1,2,3,4,5");

        let mut cells = Vec::with_capacity(dates.len());
        for d in &dates {
            let d_str = d.format("%Y-%m-%d").to_string();
            let iso_wd = d.weekday().number_from_monday().to_string();

            if let Some((ov_sid, ov_off)) = override_map.get(&(emp_id.clone(), d_str.clone())) {
                if *ov_off {
                    cells.push(RosterCellDto {
                        date: d_str,
                        shift_id: None,
                        shift_code: "OFF".into(),
                        color_hex: "#64748B".into(),
                        is_day_off: true,
                        is_override: true,
                    });
                } else if let Some(sid) = ov_sid.as_ref().and_then(|id| shift_map.get(id)) {
                    cells.push(RosterCellDto {
                        date: d_str,
                        shift_id: Some(sid.id.clone()),
                        shift_code: sid.code.clone(),
                        color_hex: sid.color_hex.clone(),
                        is_day_off: false,
                        is_override: true,
                    });
                } else {
                    cells.push(RosterCellDto {
                        date: d_str,
                        shift_id: Some(def_shift_id.clone()),
                        shift_code: def_code.clone(),
                        color_hex: def_color.clone(),
                        is_day_off: false,
                        is_override: true,
                    });
                }
            } else {
                let is_working_day = def_work_days.split(',').any(|w| w.trim() == iso_wd);
                if is_working_day {
                    cells.push(RosterCellDto {
                        date: d_str,
                        shift_id: Some(def_shift_id.clone()),
                        shift_code: def_code.clone(),
                        color_hex: def_color.clone(),
                        is_day_off: false,
                        is_override: false,
                    });
                } else {
                    cells.push(RosterCellDto {
                        date: d_str,
                        shift_id: None,
                        shift_code: "OFF".into(),
                        color_hex: "#94A3B8".into(),
                        is_day_off: true,
                        is_override: false,
                    });
                }
            }
        }

        rows.push(RosterEmployeeRowDto {
            employee_id: emp_id,
            employee_code: emp_code,
            full_name,
            job_title,
            department_name: dept_name,
            default_shift_id: def_shift_id,
            default_shift_code: def_code,
            cells,
        });
    }

    Ok(Json(ShiftRosterMatrixResponse {
        month: month_str,
        dates: dates.iter().map(|d| d.format("%Y-%m-%d").to_string()).collect(),
        shifts,
        rows,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/shift-roster/assign",
    tag = "HR Admin",
    request_body = AssignRosterRequest,
    responses((status = 200, description = "Roster schedules assigned"))
)]
pub async fn assign_shift_roster(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<AssignRosterRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    if payload.employee_ids.is_empty() {
        return Err(AppError::BadRequest("Pilih minimal 1 karyawan".into()));
    }

    let start = NaiveDate::parse_from_str(payload.start_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::BadRequest("start_date tidak valid".into()))?;
    let end = NaiveDate::parse_from_str(payload.end_date.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::BadRequest("end_date tidak valid".into()))?;
    if end < start {
        return Err(AppError::BadRequest("end_date sebelum start_date".into()));
    }

    let reset = payload.reset_to_default.unwrap_or(false);
    let is_off = payload.is_day_off.unwrap_or(false);
    let mut tx = state.db.begin().await?;
    let mut affected_cells = 0usize;

    for emp_id in &payload.employee_ids {
        let mut cur = start;
        while cur <= end {
            let wd = cur.weekday().number_from_monday();
            let wd_ok = payload
                .weekdays
                .as_ref()
                .map(|w| w.is_empty() || w.contains(&wd))
                .unwrap_or(true);

            if wd_ok {
                let d_str = cur.format("%Y-%m-%d").to_string();
                sqlx::query("DELETE FROM shift_schedules WHERE employee_id = ? AND schedule_date = ?")
                    .bind(emp_id)
                    .bind(&d_str)
                    .execute(&mut *tx)
                    .await?;

                if !reset {
                    let new_id = Uuid::new_v4().to_string();
                    sqlx::query(
                        "INSERT INTO shift_schedules (id, employee_id, schedule_date, shift_id, is_day_off, notes) VALUES (?, ?, ?, ?, ?, ?)",
                    )
                    .bind(&new_id)
                    .bind(emp_id)
                    .bind(&d_str)
                    .bind(if is_off { None } else { payload.shift_id.as_deref() })
                    .bind(is_off)
                    .bind(payload.notes.as_deref())
                    .execute(&mut *tx)
                    .await?;
                }
                affected_cells += 1;
            }
            if let Some(nxt) = cur.succ_opt() {
                cur = nxt;
            } else {
                break;
            }
        }
    }

    tx.commit().await?;
    Ok(Json(serde_json::json!({
        "affected_cells": affected_cells,
        "message": format!("Berhasil memperbarui {affected_cells} sel jadwal roster")
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/shift-swaps",
    tag = "HR Admin",
    responses((status = 200, description = "All shift swap requests", body = Vec<ShiftSwapDto>))
)]
pub async fn list_all_shift_swaps(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<ShiftSwapDto>>> {
    if !auth.is_manager_or_hr() {
        return Err(AppError::Forbidden("Akses ditolak".into()));
    }
    let items: Vec<ShiftSwapDto> = sqlx::query_as(
        r#"
        SELECT s.id, s.requester_id, r.full_name AS requester_name,
               s.target_employee_id, t.full_name AS target_employee_name,
               s.schedule_date, s.reason, s.status, s.rejection_reason, s.created_at
        FROM shift_swap_requests s
        JOIN employees r ON r.id = s.requester_id
        JOIN employees t ON t.id = s.target_employee_id
        ORDER BY s.created_at DESC
        "#,
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/employees",
    tag = "HR Admin",
    responses((status = 200, description = "All employees with full SAP HRIS Master Data", body = Vec<AdminEmployeeDto>))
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
            e.id, e.employee_code, e.email, e.role, e.full_name,
            e.national_id, e.npwp, e.gender, e.place_of_birth, e.date_of_birth,
            e.marital_status, e.religion, e.blood_type, e.phone, e.address,
            e.emergency_contact_name, e.emergency_contact_relation, e.emergency_contact_phone,
            e.job_title, e.job_level,
            e.department_id, d.name AS department_name,
            e.office_location_id, o.name AS office_name,
            e.shift_id, ws.code AS shift_code, ws.name AS shift_name,
            e.manager_id, m.full_name AS manager_name,
            e.employment_status, e.join_date, e.contract_end_date,
            e.basic_salary, e.fixed_allowance, e.ptkp_status,
            e.bank_name, e.bank_account_number, e.bank_account_holder,
            e.bpjs_kesehatan_no, e.bpjs_tk_no,
            e.bound_device_name, e.is_active
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        JOIN work_shifts ws ON ws.id = e.shift_id
        LEFT JOIN employees m ON m.id = e.manager_id
        ORDER BY e.is_active DESC, e.employee_code ASC
        "#,
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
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
            id, employee_code, email, password_hash, role, full_name,
            national_id, npwp, gender, place_of_birth, date_of_birth,
            marital_status, religion, blood_type, phone, address,
            emergency_contact_name, emergency_contact_relation, emergency_contact_phone,
            job_title, job_level, department_id, office_location_id, shift_id, manager_id,
            employment_status, join_date, contract_end_date,
            basic_salary, fixed_allowance, ptkp_status,
            bank_name, bank_account_number, bank_account_holder,
            bpjs_kesehatan_no, bpjs_tk_no, payslip_pin
        ) VALUES (
            ?, ?, ?, ?, ?, ?,
            ?, ?, ?, ?, ?,
            ?, ?, ?, ?, ?,
            ?, ?, ?,
            ?, ?, ?, ?, ?, ?,
            ?, ?, ?,
            ?, ?, ?,
            ?, ?, ?,
            ?, ?, ?
        )
        "#,
    )
    .bind(&new_id)
    .bind(payload.employee_code.trim())
    .bind(payload.email.trim())
    .bind(&pw_hash)
    .bind(payload.role.trim())
    .bind(payload.full_name.trim())
    .bind(payload.national_id.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.npwp.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.gender.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.place_of_birth.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.date_of_birth.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.marital_status.as_deref().unwrap_or("Single"))
    .bind(payload.religion.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.blood_type.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.phone.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.address.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.emergency_contact_name.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.emergency_contact_relation.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.emergency_contact_phone.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.job_title.trim())
    .bind(payload.job_level.as_deref().unwrap_or("Staff"))
    .bind(payload.department_id.trim())
    .bind(payload.office_location_id.trim())
    .bind(payload.shift_id.trim())
    .bind(payload.manager_id.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.employment_status.trim())
    .bind(payload.join_date.trim())
    .bind(payload.contract_end_date.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.basic_salary.unwrap_or(10_000_000.0))
    .bind(payload.fixed_allowance.unwrap_or(2_000_000.0))
    .bind(payload.ptkp_status.as_deref().unwrap_or("TK/0"))
    .bind(payload.bank_name.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.bank_account_number.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.bank_account_holder.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.bpjs_kesehatan_no.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.bpjs_tk_no.as_deref().filter(|s| !s.is_empty()))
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
        "message": "Master data karyawan berhasil ditambahkan"
    })))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/employees/{id}",
    tag = "HR Admin",
    request_body = UpdateEmployeeAdminRequest,
    responses((status = 200, description = "Employee master data updated"))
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
        SET email = COALESCE(?, email),
            role = ?,
            full_name = ?,
            national_id = ?,
            npwp = ?,
            gender = ?,
            place_of_birth = ?,
            date_of_birth = ?,
            marital_status = COALESCE(?, marital_status),
            religion = ?,
            blood_type = ?,
            phone = ?,
            address = ?,
            emergency_contact_name = ?,
            emergency_contact_relation = ?,
            emergency_contact_phone = ?,
            job_title = ?,
            job_level = COALESCE(?, job_level),
            department_id = ?,
            office_location_id = ?,
            shift_id = ?,
            manager_id = ?,
            employment_status = ?,
            join_date = COALESCE(?, join_date),
            contract_end_date = ?,
            basic_salary = COALESCE(?, basic_salary),
            fixed_allowance = COALESCE(?, fixed_allowance),
            ptkp_status = COALESCE(?, ptkp_status),
            bank_name = ?,
            bank_account_number = ?,
            bank_account_holder = ?,
            bpjs_kesehatan_no = ?,
            bpjs_tk_no = ?,
            updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(payload.email.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.role.trim())
    .bind(payload.full_name.trim())
    .bind(payload.national_id.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.npwp.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.gender.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.place_of_birth.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.date_of_birth.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.marital_status.as_deref())
    .bind(payload.religion.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.blood_type.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.phone.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.address.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.emergency_contact_name.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.emergency_contact_relation.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.emergency_contact_phone.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.job_title.trim())
    .bind(payload.job_level.as_deref())
    .bind(payload.department_id.trim())
    .bind(payload.office_location_id.trim())
    .bind(payload.shift_id.trim())
    .bind(payload.manager_id.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.employment_status.trim())
    .bind(payload.join_date.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.contract_end_date.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.basic_salary)
    .bind(payload.fixed_allowance)
    .bind(payload.ptkp_status.as_deref())
    .bind(payload.bank_name.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.bank_account_number.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.bank_account_holder.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.bpjs_kesehatan_no.as_deref().filter(|s| !s.is_empty()))
    .bind(payload.bpjs_tk_no.as_deref().filter(|s| !s.is_empty()))
    .bind(&id)
    .execute(&state.db)
    .await?;
    Ok(Json(serde_json::json!({ "id": id, "message": "Master data karyawan berhasil diperbarui" })))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/employees/{id}/reset-password",
    tag = "HR Admin",
    request_body = AdminResetPasswordRequest,
    responses((status = 200, description = "Employee password reset by HR"))
)]
pub async fn reset_employee_password(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<AdminResetPasswordRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_hr_admin(&auth)?;
    if payload.new_password.len() < 8 {
        return Err(AppError::BadRequest("Password baru minimal 8 karakter".into()));
    }
    let pw_hash = hash_password(&payload.new_password)?;
    sqlx::query("UPDATE employees SET password_hash = ?, updated_at = datetime('now') WHERE id = ?")
        .bind(&pw_hash)
        .bind(&id)
        .execute(&state.db)
        .await?;
    Ok(Json(serde_json::json!({ "id": id, "message": "Password karyawan berhasil direset" })))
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
        ORDER BY p.period_month DESC, e.employee_code ASC
        "#,
    )
    .bind(month)
    .bind(month)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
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

    let active_employees: Vec<(String, f64, f64)> = sqlx::query_as(
        "SELECT id, basic_salary, fixed_allowance FROM employees WHERE is_active = 1",
    )
    .fetch_all(&state.db)
    .await?;

    let prefix = format!("{period}%");
    let mut generated_count = 0u64;

    for (emp_id, basic, allowances) in active_employees {
        let ot_minutes: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(duration_minutes), 0) FROM overtime_requests WHERE employee_id = ? AND status = 'approved' AND work_date LIKE ?",
        )
        .bind(&emp_id)
        .bind(&prefix)
        .fetch_one(&state.db)
        .await?;
        let overtime_pay = (ot_minutes as f64 / 60.0) * 75_000.0;

        let gross = basic + allowances + overtime_pay;
        let pph21 = (gross * 0.05).round();
        let bpjs_kes = (basic.min(12_000_000.0) * 0.01).round();
        let bpjs_tk = (basic * 0.03).round();
        let loan_deduction: f64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(monthly_installment), 0.0) FROM employee_loans WHERE employee_id = ? AND status IN ('approved', 'active')",
        )
        .bind(&emp_id)
        .fetch_one(&state.db)
        .await?;

        let net_salary = (gross - pph21 - bpjs_kes - bpjs_tk - loan_deduction).max(0.0);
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
        "message": format!("Berhasil generate {} slip gaji periode {} dari Master Kompensasi Karyawan", generated_count, period)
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
