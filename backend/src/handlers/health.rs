use axum::{extract::State, Json};
use redis::AsyncCommands;
use serde::Serialize;
use utoipa::ToSchema;

use crate::{error::AppResult, state::AppState};

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub database: String,
    pub redis: String,
    pub version: String,
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    responses((status = 200, description = "Service health status", body = HealthResponse))
)]
pub async fn health_check(State(state): State<AppState>) -> AppResult<Json<HealthResponse>> {
    let db_status = match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.db)
        .await
    {
        Ok(_) => "ok",
        Err(_) => "error",
    };

    let mut redis_conn = state.redis.clone();
    let redis_status = match redis_conn.get::<_, Option<String>>("health:ping").await {
        Ok(_) => "ok",
        Err(_) => "error",
    };

    let overall = if db_status == "ok" && redis_status == "ok" {
        "healthy"
    } else {
        "degraded"
    };

    Ok(Json(HealthResponse {
        status: overall.to_string(),
        database: db_status.to_string(),
        redis: redis_status.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}
