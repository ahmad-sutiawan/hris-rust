use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub jwt_access_expires_minutes: i64,
    pub jwt_refresh_expires_days: i64,
    pub s3_endpoint: String,
    pub s3_public_endpoint: String,
    pub s3_region: String,
    pub s3_bucket: String,
    pub s3_access_key: String,
    pub s3_secret_key: String,
    pub min_smile_score: f64,
    pub strict_radius_enforcement: bool,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let _ = dotenvy::dotenv();

        Ok(Self {
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()?,
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://hris:hris_secret_password@localhost:5432/hris_db".to_string()),
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "dev-secret-key-change-me-in-production-32chars".to_string()),
            jwt_access_expires_minutes: env::var("JWT_ACCESS_EXPIRES_MINUTES")
                .unwrap_or_else(|_| "60".to_string())
                .parse()?,
            jwt_refresh_expires_days: env::var("JWT_REFRESH_EXPIRES_DAYS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()?,
            s3_endpoint: env::var("S3_ENDPOINT")
                .unwrap_or_else(|_| "http://localhost:9000".to_string()),
            s3_public_endpoint: env::var("S3_PUBLIC_ENDPOINT")
                .unwrap_or_else(|_| "http://localhost:9000".to_string()),
            s3_region: env::var("S3_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
            s3_bucket: env::var("S3_BUCKET").unwrap_or_else(|_| "hris-uploads".to_string()),
            s3_access_key: env::var("S3_ACCESS_KEY").unwrap_or_else(|_| "minioadmin".to_string()),
            s3_secret_key: env::var("S3_SECRET_KEY").unwrap_or_else(|_| "minioadmin123".to_string()),
            min_smile_score: env::var("MIN_SMILE_SCORE")
                .unwrap_or_else(|_| "0.70".to_string())
                .parse()?,
            strict_radius_enforcement: env::var("STRICT_RADIUS_ENFORCEMENT")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
        })
    }
}
