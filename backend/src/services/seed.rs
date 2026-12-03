use sqlx::SqlitePool;

use crate::middleware::auth::hash_password;

/// Ensures all seeded demo accounts have real Argon2 hashes for both password ("password123")
/// and payslip PIN ("123456").
pub async fn ensure_demo_passwords(pool: &SqlitePool) -> anyhow::Result<()> {
    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT id FROM employees WHERE password_hash = '__SEED_PASSWORD__'")
            .fetch_all(pool)
            .await?;

    if !rows.is_empty() {
        let hashed = hash_password("password123")
            .map_err(|e| anyhow::anyhow!("Failed to hash demo password: {e}"))?;

        sqlx::query("UPDATE employees SET password_hash = ? WHERE password_hash = '__SEED_PASSWORD__'")
            .bind(&hashed)
            .execute(pool)
            .await?;

        tracing::info!(
            "Initialized Argon2 password hashes for {} seeded demo accounts",
            rows.len()
        );
    }

    // Upgrade any plaintext default '123456' payslip PINs to Argon2 hashes
    let plain_pins: Vec<(String,)> =
        sqlx::query_as("SELECT id FROM employees WHERE payslip_pin = '123456'")
            .fetch_all(pool)
            .await?;

    if !plain_pins.is_empty() {
        let pin_hash = hash_password("123456")
            .map_err(|e| anyhow::anyhow!("Failed to hash demo payslip PIN: {e}"))?;
        sqlx::query("UPDATE employees SET payslip_pin = ? WHERE payslip_pin = '123456'")
            .bind(&pin_hash)
            .execute(pool)
            .await?;
        tracing::info!(
            "Upgraded {} plaintext payslip PINs to Argon2 hashes",
            plain_pins.len()
        );
    }

    Ok(())
}
