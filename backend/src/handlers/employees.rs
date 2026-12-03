use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{FixedOffset, Utc};
use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        DepartmentDto, EmployeeDirectoryItemDto, EmployeePublicDetailDto,
        PaginatedEmployeesResponse,
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct EmployeeDirectoryQuery {
    pub search: Option<String>,
    pub department_id: Option<String>,
    pub office_id: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

fn jakarta_today() -> String {
    let wib = FixedOffset::east_opt(7 * 3600).unwrap();
    Utc::now().with_timezone(&wib).date_naive().format("%Y-%m-%d").to_string()
}

#[utoipa::path(
    get,
    path = "/api/v1/employees/departments",
    tag = "Employees",
    responses((status = 200, description = "List of departments", body = Vec<DepartmentDto>))
)]
pub async fn list_departments(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<DepartmentDto>>> {
    let items: Vec<DepartmentDto> =
        sqlx::query_as("SELECT id, code, name, description FROM departments ORDER BY name ASC")
            .fetch_all(&state.db)
            .await?;
    Ok(Json(items))
}

#[utoipa::path(
    get,
    path = "/api/v1/employees",
    tag = "Employees",
    responses((status = 200, description = "Paginated employee directory", body = PaginatedEmployeesResponse))
)]
pub async fn list_employees(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<EmployeeDirectoryQuery>,
) -> AppResult<Json<PaginatedEmployeesResponse>> {
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1) * per_page;
    let search_pattern = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let dept_id = query.department_id.as_deref().filter(|s| !s.is_empty());
    let office_id = query.office_id.as_deref().filter(|s| !s.is_empty());
    let today = jakarta_today();

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        WHERE e.is_active = 1
          AND (? IS NULL OR LOWER(e.full_name) LIKE ? OR LOWER(e.job_title) LIKE ? OR LOWER(e.employee_code) LIKE ? OR LOWER(d.name) LIKE ?)
          AND (? IS NULL OR e.department_id = ?)
          AND (? IS NULL OR e.office_location_id = ?)
        "#,
    )
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(dept_id)
    .bind(dept_id)
    .bind(office_id)
    .bind(office_id)
    .fetch_one(&state.db)
    .await?;

    let items: Vec<EmployeeDirectoryItemDto> = sqlx::query_as(
        r#"
        SELECT
            e.id, e.employee_code, e.full_name, e.email, e.phone, e.avatar_url,
            e.job_title, e.department_id, d.name AS department_name,
            e.office_location_id, o.name AS office_name, e.employment_status,
            EXISTS(
                SELECT 1 FROM attendance_records ar
                WHERE ar.employee_id = e.id AND ar.work_date = ? AND ar.clock_in_at IS NOT NULL
            ) AS is_present_today
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        WHERE e.is_active = 1
          AND (? IS NULL OR LOWER(e.full_name) LIKE ? OR LOWER(e.job_title) LIKE ? OR LOWER(e.employee_code) LIKE ? OR LOWER(d.name) LIKE ?)
          AND (? IS NULL OR e.department_id = ?)
          AND (? IS NULL OR e.office_location_id = ?)
        ORDER BY e.full_name ASC
        LIMIT ? OFFSET ?
        "#,
    )
    .bind(&today)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(dept_id)
    .bind(dept_id)
    .bind(office_id)
    .bind(office_id)
    .bind(per_page)
    .bind(offset)
    .fetch_all(&state.db)
    .await?;

    let total_pages = (total + per_page - 1) / per_page;

    Ok(Json(PaginatedEmployeesResponse {
        items,
        total,
        page,
        per_page,
        total_pages,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/employees/{id}",
    tag = "Employees",
    responses((status = 200, description = "Public detail of an employee", body = EmployeePublicDetailDto))
)]
pub async fn get_employee_detail(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<EmployeePublicDetailDto>> {
    let today = jakarta_today();
    let detail: Option<EmployeePublicDetailDto> = sqlx::query_as(
        r#"
        SELECT
            e.id, e.employee_code, e.full_name, e.email, e.phone, e.avatar_url,
            e.job_title, d.name AS department_name, o.name AS office_name, o.address AS office_address,
            m.full_name AS manager_name, m.job_title AS manager_job_title,
            e.employment_status, e.join_date,
            EXISTS(
                SELECT 1 FROM attendance_records ar
                WHERE ar.employee_id = e.id AND ar.work_date = ? AND ar.clock_in_at IS NOT NULL
            ) AS is_present_today
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        LEFT JOIN employees m ON m.id = e.manager_id
        WHERE e.id = ? AND e.is_active = 1
        "#,
    )
    .bind(&today)
    .bind(&id)
    .fetch_optional(&state.db)
    .await?;

    let detail = detail.ok_or_else(|| AppError::NotFound("Karyawan tidak ditemukan".into()))?;
    Ok(Json(detail))
}
