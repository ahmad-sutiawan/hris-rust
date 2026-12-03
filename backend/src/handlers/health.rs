use axum::{extract::State, Json};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{error::AppResult, state::AppState};

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub database: String,
    pub storage: String,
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
        Ok(_) => "sqlite_ok",
        Err(_) => "error",
    };

    Ok(Json(HealthResponse {
        status: if db_status == "sqlite_ok" {
            "healthy".into()
        } else {
            "degraded".into()
        },
        database: db_status.to_string(),
        storage: "local_volume".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}
