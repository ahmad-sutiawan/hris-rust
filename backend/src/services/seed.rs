use sqlx::SqlitePool;

use crate::middleware::auth::hash_password;

/// Ensures all seeded demo accounts have a real Argon2 password hash ("password123").
pub async fn ensure_demo_passwords(pool: &SqlitePool) -> anyhow::Result<()> {
    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT id FROM employees WHERE password_hash = '__SEED_PASSWORD__'")
            .fetch_all(pool)
            .await?;

    if rows.is_empty() {
        return Ok(());
    }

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
    Ok(())
}
