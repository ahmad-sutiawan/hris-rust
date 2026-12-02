use aws_sdk_s3::{
    config::{BehaviorVersion, Credentials, Region},
    primitives::ByteStream,
    Client as S3Client,
};

use crate::{config::AppConfig, error::AppError};

pub fn build_s3_client(config: &AppConfig) -> S3Client {
    let creds = Credentials::new(
        &config.s3_access_key,
        &config.s3_secret_key,
        None,
        None,
        "hris-static",
    );

    let s3_config = aws_sdk_s3::Config::builder()
        .behavior_version(BehaviorVersion::latest())
        .region(Region::new(config.s3_region.clone()))
        .endpoint_url(&config.s3_endpoint)
        .credentials_provider(creds)
        .force_path_style(true)
        .build();

    S3Client::from_conf(s3_config)
}

pub async fn ensure_bucket_exists(client: &S3Client, config: &AppConfig) {
    let head = client.head_bucket().bucket(&config.s3_bucket).send().await;
    if head.is_ok() {
        return;
    }

    match client.create_bucket().bucket(&config.s3_bucket).send().await {
        Ok(_) => tracing::info!("Created S3/MinIO bucket '{}'", config.s3_bucket),
        Err(e) => tracing::warn!(
            "Could not auto-create S3 bucket '{}' (may already exist): {}",
            config.s3_bucket,
            e
        ),
    }
}

pub async fn upload_object(
    client: &S3Client,
    config: &AppConfig,
    key: &str,
    bytes: Vec<u8>,
    content_type: &str,
) -> Result<String, AppError> {
    client
        .put_object()
        .bucket(&config.s3_bucket)
        .key(key)
        .content_type(content_type)
        .body(ByteStream::from(bytes))
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("S3 upload gagal: {e}")))?;

    let public_base = config.s3_public_endpoint.trim_end_matches('/');
    Ok(format!("{}/{}/{}", public_base, config.s3_bucket, key))
}
