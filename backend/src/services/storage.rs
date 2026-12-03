use std::path::PathBuf;

use crate::{config::AppConfig, error::AppError};

/// Saves an uploaded file into the local UPLOAD_DIR (mounted as a Docker volume)
/// and returns its public URL under `/uploads/<key>`.
pub async fn save_local_file(
    config: &AppConfig,
    key: &str,
    bytes: Vec<u8>,
) -> Result<String, AppError> {
    let full_path = PathBuf::from(&config.upload_dir).join(key);
    if let Some(parent) = full_path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Gagal membuat folder upload: {e}")))?;
    }

    tokio::fs::write(&full_path, bytes)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Gagal menyimpan file: {e}")))?;

    let base = config.public_base_url.trim_end_matches('/');
    Ok(format!("{}/uploads/{}", base, key))
}
