use std::path::PathBuf;

use crate::{config::AppConfig, error::AppError};

/// Validates real file magic bytes (JPEG, PNG, WebP, or PDF) to prevent disguised malicious uploads.
pub fn validate_upload_magic_bytes(bytes: &[u8], allow_pdf: bool) -> Result<&'static str, AppError> {
    if bytes.len() < 8 {
        return Err(AppError::BadRequest("File upload tidak valid atau rusak".into()));
    }
    // JPEG: FF D8 FF
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Ok("jpg");
    }
    // PNG: 89 50 4E 47 0D 0A 1A 0A
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Ok("png");
    }
    // WebP: RIFF....WEBP
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Ok("webp");
    }
    // PDF: %PDF-
    if allow_pdf && bytes.starts_with(b"%PDF-") {
        return Ok("pdf");
    }

    Err(AppError::BadRequest(
        if allow_pdf {
            "Format file ditolak: hanya menerima gambar asli (JPG/PNG/WebP) atau dokumen PDF.".into()
        } else {
            "Format file ditolak: hanya menerima foto asli (JPG/PNG/WebP).".into()
        },
    ))
}

/// Saves a validated uploaded file into the local UPLOAD_DIR (sanitizing path traversal)
/// and returns its public URL under `/uploads/<key>`.
pub async fn save_local_file(
    config: &AppConfig,
    key: &str,
    bytes: Vec<u8>,
) -> Result<String, AppError> {
    if key.contains("..") || key.starts_with('/') || key.contains('\\') {
        return Err(AppError::BadRequest("Nama path file tidak aman".into()));
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magic_bytes_validation() {
        let jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 0, 0, 0];
        assert_eq!(validate_upload_magic_bytes(&jpeg, false).unwrap(), "jpg");

        let pdf = b"%PDF-1.7 sample content".to_vec();
        assert!(validate_upload_magic_bytes(&pdf, false).is_err());
        assert_eq!(validate_upload_magic_bytes(&pdf, true).unwrap(), "pdf");

        let fake_exe = b"MZ\x90\x00\x03\x00\x00\x00\x04\x00".to_vec();
        assert!(validate_upload_magic_bytes(&fake_exe, true).is_err());
    }
}
