mod config;
mod error;
mod handlers;
mod middleware;
mod models;
mod services;
mod state;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post, put},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    config::AppConfig,
    services::{seed::ensure_demo_passwords, storage::build_s3_client},
    state::AppState,
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "HRIS Attendance API (Rust + Axum)",
        version = "0.1.0",
        description = "Scalable Modern HRIS Mobile Backend with Face+Smile Liveness & Geo-Radius Attendance"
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

    tracing::info!("Connecting to PostgreSQL...");
    let db = PgPoolOptions::new()
        .max_connections(20)
        .connect(&config.database_url)
        .await?;

    tracing::info!("Running SQLx database migrations...");
    sqlx::migrate!("./migrations").run(&db).await?;
    ensure_demo_passwords(&db).await?;

    tracing::info!("Connecting to Redis...");
    let redis_client = redis::Client::open(config.redis_url.clone())?;
    let redis = redis::aio::ConnectionManager::new(redis_client).await?;

    let s3 = build_s3_client(&config);

    let state = AppState {
        db,
        redis,
        s3,
        config: config.clone(),
    };

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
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
        // Leave
        .route("/api/v1/leaves/types", get(handlers::leave::list_leave_types))
        .route("/api/v1/leaves/balances", get(handlers::leave::get_my_balances))
        .route("/api/v1/leaves", post(handlers::leave::submit_leave))
        .route("/api/v1/leaves/my", get(handlers::leave::list_my_leaves))
        .route("/api/v1/leaves/{id}/cancel", post(handlers::leave::cancel_leave))
        .route("/api/v1/leaves/approvals", get(handlers::leave::list_team_approvals))
        .route("/api/v1/leaves/{id}/decision", post(handlers::leave::decide_leave))
        // Employees Directory
        .route(
            "/api/v1/employees/departments",
            get(handlers::employees::list_departments),
        )
        .route("/api/v1/employees", get(handlers::employees::list_employees))
        .route("/api/v1/employees/{id}", get(handlers::employees::get_employee_detail))
        // Personal Profile
        .route("/api/v1/profile/me", get(handlers::profile::get_my_profile))
        .route("/api/v1/profile/me", put(handlers::profile::update_my_profile))
        .route("/api/v1/profile/me/avatar", post(handlers::profile::upload_avatar))
        .route(
            "/api/v1/profile/me/change-password",
            post(handlers::profile::change_password),
        )
        .layer(DefaultBodyLimit::max(12 * 1024 * 1024)) // 12MB max for selfie/attachments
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
