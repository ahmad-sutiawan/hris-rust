mod config;
mod error;
mod handlers;
mod middleware;
mod models;
mod services;
mod state;

use std::{net::SocketAddr, path::Path, str::FromStr, sync::Arc, time::Duration};

use axum::{
    extract::DefaultBodyLimit,
    middleware as axum_mw,
    routing::{delete, get, post, put},
    Router,
};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    services::ServeDir,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    config::AppConfig,
    middleware::security::{security_headers_middleware, RateLimiter},
    services::seed::ensure_demo_passwords,
    state::AppState,
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "HRIS Attendance API (Rust + Axum + SQLite/MySQL)",
        version = "0.2.0",
        description = "Scalable Modern HRIS Backend with Active Face Liveness, Geo-Radius, Payroll, Operations & HR Admin Portal"
    ),
    paths(
        handlers::health::health_check,
        handlers::auth::login,
        handlers::auth::refresh_token,
        handlers::auth::logout,
        handlers::attendance::list_offices,
        handlers::attendance::get_today,
        handlers::attendance::validate_location,
        handlers::attendance::clock_in,
        handlers::attendance::clock_out,
        handlers::attendance::get_history,
        handlers::attendance::sync_offline,
        handlers::attendance::create_correction,
        handlers::attendance::list_my_corrections,
        handlers::leave::list_leave_types,
        handlers::leave::get_my_balances,
        handlers::leave::submit_leave,
        handlers::leave::list_my_leaves,
        handlers::leave::cancel_leave,
        handlers::leave::list_team_approvals,
        handlers::leave::decide_leave,
        handlers::employees::list_departments,
        handlers::employees::list_employees,
        handlers::employees::get_employee_detail,
        handlers::profile::get_my_profile,
        handlers::profile::update_my_profile,
        handlers::profile::upload_avatar,
        handlers::profile::change_password,
        handlers::time::get_monthly_schedules,
        handlers::time::create_shift_swap,
        handlers::time::list_my_shift_swaps,
        handlers::time::create_overtime,
        handlers::time::list_my_overtime,
        handlers::finance::verify_payslip_pin,
        handlers::finance::change_payslip_pin,
        handlers::finance::list_my_payslips,
        handlers::finance::get_payslip_detail,
        handlers::finance::submit_reimbursement,
        handlers::finance::list_my_reimbursements,
        handlers::finance::submit_loan,
        handlers::finance::list_my_loans,
        handlers::operations::create_client_visit,
        handlers::operations::list_my_client_visits,
        handlers::operations::list_my_kpis,
        handlers::operations::update_kpi_progress,
        handlers::operations::list_announcements,
        handlers::manager::live_team_monitoring,
        handlers::manager::list_unified_approvals,
        handlers::manager::decide_unified_approval,
        handlers::manager::reset_employee_device,
        handlers::admin::get_overview,
        handlers::admin::list_shifts,
        handlers::admin::create_shift,
        handlers::admin::update_shift,
        handlers::admin::delete_shift,
        handlers::admin::get_shift_roster,
        handlers::admin::assign_shift_roster,
        handlers::admin::list_all_shift_swaps,
        handlers::admin::list_all_employees,
        handlers::admin::create_employee,
        handlers::admin::update_employee_admin,
        handlers::admin::reset_employee_password,
        handlers::admin::update_employee_status,
        handlers::admin::create_office,
        handlers::admin::update_office,
        handlers::admin::get_attendance_report,
        handlers::admin::export_attendance_csv,
        handlers::admin::list_admin_payslips,
        handlers::admin::generate_monthly_payslips,
        handlers::admin::create_announcement,
        handlers::admin::delete_announcement,
    ),
    components(schemas(
        error::ErrorBody,
        handlers::health::HealthResponse,
        models::LoginRequest,
        models::RefreshTokenRequest,
        models::AuthResponse,
        models::AuthUserSummary,
        models::DepartmentDto,
        models::OfficeLocationDto,
        models::WorkShiftDto,
        models::ValidateLocationRequest,
        models::ValidateLocationResponse,
        models::AttendanceRecordDto,
        models::TodayAttendanceResponse,
        models::AttendanceSummaryDto,
        models::AttendanceHistoryResponse,
        models::LeaveTypeDto,
        models::LeaveBalanceDto,
        models::LeaveRequestDto,
        models::LeaveDecisionRequest,
        models::EmployeeDirectoryItemDto,
        models::PaginatedEmployeesResponse,
        models::EmployeePublicDetailDto,
        models::PersonalProfileDto,
        models::UpdateProfileRequest,
        models::ChangePasswordRequest,
        models::enterprise::OfflineAttendanceItem,
        models::enterprise::OfflineSyncRequest,
        models::enterprise::OfflineSyncResultItem,
        models::enterprise::OfflineSyncResponse,
        models::enterprise::ShiftScheduleDayDto,
        models::enterprise::CreateShiftSwapRequest,
        models::enterprise::ShiftSwapDto,
        models::enterprise::CreateOvertimeRequest,
        models::enterprise::OvertimeRequestDto,
        models::enterprise::VerifyPinRequest,
        models::enterprise::ChangePinRequest,
        models::enterprise::CreateAttendanceCorrectionRequest,
        models::enterprise::AttendanceCorrectionDto,
        models::enterprise::PayslipDto,
        models::enterprise::ReimbursementDto,
        models::enterprise::CreateLoanRequest,
        models::enterprise::EmployeeLoanDto,
        models::enterprise::ClientVisitDto,
        models::enterprise::KpiTargetDto,
        models::enterprise::UpdateKpiProgressRequest,
        models::enterprise::AnnouncementDto,
        models::enterprise::UnifiedApprovalItemDto,
        models::enterprise::TeamMemberLiveStatusDto,
        models::enterprise::TeamMonitoringResponse,
        handlers::admin::AdminOverviewResponse,
        handlers::admin::DepartmentMetricDto,
        handlers::admin::AdminShiftDto,
        handlers::admin::UpsertShiftRequest,
        handlers::admin::RosterCellDto,
        handlers::admin::RosterEmployeeRowDto,
        handlers::admin::ShiftRosterMatrixResponse,
        handlers::admin::AssignRosterRequest,
        handlers::admin::AdminEmployeeDto,
        handlers::admin::CreateEmployeeRequest,
        handlers::admin::UpdateEmployeeAdminRequest,
        handlers::admin::AdminResetPasswordRequest,
        handlers::admin::ToggleEmployeeStatusRequest,
        handlers::admin::UpsertOfficeRequest,
        handlers::admin::AdminAttendanceReportRow,
        handlers::admin::GeneratePayrollRequest,
        handlers::admin::CreateAnnouncementRequest,
    ))
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "hris_backend=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Arc::new(AppConfig::from_env()?);

    // Ensure SQLite data dir & upload dir exist
    if let Some(db_file) = config.database_url.strip_prefix("sqlite://") {
        let clean_path = db_file.split('?').next().unwrap_or(db_file);
        if let Some(parent) = Path::new(clean_path).parent() {
            if !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await?;
            }
        }
    }
    tokio::fs::create_dir_all(&config.upload_dir).await?;

    tracing::info!("Connecting to SQLite database ({})...", config.database_url);
    let connect_opts = SqliteConnectOptions::from_str(&config.database_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true);

    let db = SqlitePoolOptions::new()
        .max_connections(10)
        .connect_with(connect_opts)
        .await?;

    tracing::info!("Running SQLx database migrations...");
    sqlx::migrate!("./migrations").run(&db).await?;
    ensure_demo_passwords(&db).await?;

    let state = AppState {
        db,
        config: config.clone(),
        auth_limiter: Arc::new(RateLimiter::new(10, Duration::from_secs(60))),
    };

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest_service("/uploads", ServeDir::new(&config.upload_dir))
        .route("/health", get(handlers::health::health_check))
        // Auth
        .route("/api/v1/auth/login", post(handlers::auth::login))
        .route("/api/v1/auth/refresh", post(handlers::auth::refresh_token))
        .route("/api/v1/auth/logout", post(handlers::auth::logout))
        // Attendance
        .route("/api/v1/attendance/offices", get(handlers::attendance::list_offices))
        .route("/api/v1/attendance/today", get(handlers::attendance::get_today))
        .route(
            "/api/v1/attendance/validate-location",
            post(handlers::attendance::validate_location),
        )
        .route("/api/v1/attendance/clock-in", post(handlers::attendance::clock_in))
        .route("/api/v1/attendance/clock-out", post(handlers::attendance::clock_out))
        .route("/api/v1/attendance/history", get(handlers::attendance::get_history))
        .route("/api/v1/attendance/sync-offline", post(handlers::attendance::sync_offline))
        .route("/api/v1/attendance/corrections", post(handlers::attendance::create_correction))
        .route("/api/v1/attendance/corrections/my", get(handlers::attendance::list_my_corrections))
        // Leave
        .route("/api/v1/leaves/types", get(handlers::leave::list_leave_types))
        .route("/api/v1/leaves/balances", get(handlers::leave::get_my_balances))
        .route("/api/v1/leaves", post(handlers::leave::submit_leave))
        .route("/api/v1/leaves/my", get(handlers::leave::list_my_leaves))
        .route("/api/v1/leaves/{id}/cancel", post(handlers::leave::cancel_leave))
        .route("/api/v1/leaves/approvals", get(handlers::leave::list_team_approvals))
        .route("/api/v1/leaves/{id}/decision", post(handlers::leave::decide_leave))
        // Employees Directory
        .route("/api/v1/employees/departments", get(handlers::employees::list_departments))
        .route("/api/v1/employees", get(handlers::employees::list_employees))
        .route("/api/v1/employees/{id}", get(handlers::employees::get_employee_detail))
        // Personal Profile
        .route("/api/v1/profile/me", get(handlers::profile::get_my_profile))
        .route("/api/v1/profile/me", put(handlers::profile::update_my_profile))
        .route("/api/v1/profile/me/avatar", post(handlers::profile::upload_avatar))
        .route("/api/v1/profile/me/change-password", post(handlers::profile::change_password))
        // Time Management
        .route("/api/v1/time/schedules", get(handlers::time::get_monthly_schedules))
        .route("/api/v1/time/shift-swaps", post(handlers::time::create_shift_swap))
        .route("/api/v1/time/shift-swaps", get(handlers::time::list_my_shift_swaps))
        .route("/api/v1/time/overtime", post(handlers::time::create_overtime))
        .route("/api/v1/time/overtime/my", get(handlers::time::list_my_overtime))
        // Payroll, Reimbursements & Loans
        .route("/api/v1/payroll/pin/verify", post(handlers::finance::verify_payslip_pin))
        .route("/api/v1/payroll/pin/change", post(handlers::finance::change_payslip_pin))
        .route("/api/v1/payroll/payslips", get(handlers::finance::list_my_payslips))
        .route("/api/v1/payroll/payslips/{id}", get(handlers::finance::get_payslip_detail))
        .route("/api/v1/finance/reimbursements", post(handlers::finance::submit_reimbursement))
        .route("/api/v1/finance/reimbursements/my", get(handlers::finance::list_my_reimbursements))
        .route("/api/v1/finance/loans", post(handlers::finance::submit_loan))
        .route("/api/v1/finance/loans/my", get(handlers::finance::list_my_loans))
        // Operations, KPI & Announcements
        .route("/api/v1/operations/client-visits", post(handlers::operations::create_client_visit))
        .route("/api/v1/operations/client-visits/my", get(handlers::operations::list_my_client_visits))
        .route("/api/v1/operations/kpis", get(handlers::operations::list_my_kpis))
        .route("/api/v1/operations/kpis/{id}", put(handlers::operations::update_kpi_progress))
        .route("/api/v1/announcements", get(handlers::operations::list_announcements))
        // Manager Self-Service
        .route("/api/v1/manager/team-monitoring", get(handlers::manager::live_team_monitoring))
        .route("/api/v1/manager/approvals", get(handlers::manager::list_unified_approvals))
        .route(
            "/api/v1/manager/approvals/{kind}/{id}/decision",
            post(handlers::manager::decide_unified_approval),
        )
        .route("/api/v1/employees/{id}/reset-device", post(handlers::manager::reset_employee_device))
        // HR Admin Panel APIs
        .route("/api/v1/admin/overview", get(handlers::admin::get_overview))
        .route("/api/v1/admin/shifts", get(handlers::admin::list_shifts))
        .route("/api/v1/admin/shifts", post(handlers::admin::create_shift))
        .route("/api/v1/admin/shifts/{id}", put(handlers::admin::update_shift))
        .route("/api/v1/admin/shifts/{id}", delete(handlers::admin::delete_shift))
        .route("/api/v1/admin/shift-roster", get(handlers::admin::get_shift_roster))
        .route("/api/v1/admin/shift-roster/assign", post(handlers::admin::assign_shift_roster))
        .route("/api/v1/admin/shift-swaps", get(handlers::admin::list_all_shift_swaps))
        .route("/api/v1/admin/employees", get(handlers::admin::list_all_employees))
        .route("/api/v1/admin/employees", post(handlers::admin::create_employee))
        .route("/api/v1/admin/employees/{id}", put(handlers::admin::update_employee_admin))
        .route("/api/v1/admin/employees/{id}/reset-password", post(handlers::admin::reset_employee_password))
        .route("/api/v1/admin/employees/{id}/status", put(handlers::admin::update_employee_status))
        .route("/api/v1/admin/offices", post(handlers::admin::create_office))
        .route("/api/v1/admin/offices/{id}", put(handlers::admin::update_office))
        .route("/api/v1/admin/attendance-report", get(handlers::admin::get_attendance_report))
        .route("/api/v1/admin/attendance-report/csv", get(handlers::admin::export_attendance_csv))
        .route("/api/v1/admin/payslips", get(handlers::admin::list_admin_payslips))
        .route("/api/v1/admin/payslips/generate", post(handlers::admin::generate_monthly_payslips))
        .route("/api/v1/admin/announcements", post(handlers::admin::create_announcement))
        .route("/api/v1/admin/announcements/{id}", delete(handlers::admin::delete_announcement))
        .layer(axum_mw::from_fn(security_headers_middleware))
        .layer(DefaultBodyLimit::max(12 * 1024 * 1024))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", config.server_host, config.server_port).parse()?;
    tracing::info!("HRIS Rust API listening on http://{}", addr);
    tracing::info!("Swagger UI available at http://{}/swagger-ui", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
