use std::sync::Arc;

use sqlx::SqlitePool;

use crate::{config::AppConfig, middleware::security::RateLimiter};

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub config: Arc<AppConfig>,
    pub auth_limiter: Arc<RateLimiter>,
}
