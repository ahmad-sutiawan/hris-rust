use std::sync::Arc;

use aws_sdk_s3::Client as S3Client;
use redis::aio::ConnectionManager;
use sqlx::PgPool;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: ConnectionManager,
    pub s3: S3Client,
    pub config: Arc<AppConfig>,
}
