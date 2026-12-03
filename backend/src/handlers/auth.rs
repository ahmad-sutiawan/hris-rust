use axum::{extract::State, Json};
use chrono::{Duration, Utc};
use sqlx::FromRow;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::{create_token, verify_password, verify_token},
    models::{AuthResponse, AuthUserSummary, LoginRequest, RefreshTokenRequest},
    state::AppState,
};

#[derive(FromRow)]
struct LoginUserRow {
    id: String,
    employee_code: String,
    email: String,
    password_hash: String,
    full_name: String,
    role: String,
    job_title: String,
    department_name: String,
    office_name: String,
    avatar_url: Option<String>,
    is_active: bool,
    bound_device_id: Option<String>,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses((status = 200, description = "Login success", body = AuthResponse))
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let identifier = payload.identifier.trim();
    if identifier.is_empty() || payload.password.is_empty() {
        return Err(AppError::BadRequest(
            "Email/NIK dan password wajib diisi".into(),
        ));
    }

    // Brute-force protection per identifier
    let rate_key = format!("login:{}", identifier.to_lowercase());
    if !state.auth_limiter.check(&rate_key) {
        return Err(AppError::Unprocessable {
            code: "RATE_LIMIT_EXCEEDED".into(),
            message: "Terlalu banyak percobaan login. Tunggu 1 menit lalu coba lagi.".into(),
            details: None,
        });
    }

    let user: Option<LoginUserRow> = sqlx::query_as(
        r#"
        SELECT
            e.id, e.employee_code, e.email, e.password_hash, e.full_name, e.role,
            e.job_title, d.name AS department_name, o.name AS office_name,
            e.avatar_url, e.is_active, e.bound_device_id
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        WHERE LOWER(e.email) = LOWER(?) OR LOWER(e.employee_code) = LOWER(?)
        "#,
    )
    .bind(identifier)
    .bind(identifier)
    .fetch_optional(&state.db)
    .await?;

    let user = user.ok_or_else(|| AppError::Unauthorized("Email/NIK atau password salah".into()))?;
    if !user.is_active {
        return Err(AppError::Forbidden("Akun karyawan tidak aktif".into()));
    }
    if !verify_password(&payload.password, &user.password_hash) {
        return Err(AppError::Unauthorized("Email/NIK atau password salah".into()));
    }

    if let Some(incoming_device) = payload
        .device_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match user.bound_device_id.as_deref() {
            None => {
                sqlx::query(
                    "UPDATE employees SET bound_device_id = ?, bound_device_name = ?, updated_at = datetime('now') WHERE id = ?",
                )
                .bind(incoming_device)
                .bind(payload.device_name.as_deref())
                .bind(&user.id)
                .execute(&state.db)
                .await?;
            }
            Some(bound) if bound != incoming_device => {
                return Err(AppError::Forbidden(
                    "Akun ini terkunci pada perangkat lain (Device Binding). Hubungi HRD untuk reset perangkat.".into(),
                ));
            }
            _ => {}
        }
    }

    issue_auth_tokens(&state, user).await.map(Json)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "Auth",
    request_body = RefreshTokenRequest,
    responses((status = 200, description = "Token refreshed", body = AuthResponse))
)]
pub async fn refresh_token(
    State(state): State<AppState>,
    Json(payload): Json<RefreshTokenRequest>,
) -> AppResult<Json<AuthResponse>> {
    let claims = verify_token(&payload.refresh_token, &state.config.jwt_secret)?;
    if claims.token_type != "refresh" {
        return Err(AppError::Unauthorized("Token bukan refresh token".into()));
    }

    // Purge expired tokens & verify token exists + has not expired
    let now_iso = Utc::now().to_rfc3339();
    let _ = sqlx::query("DELETE FROM refresh_tokens WHERE expires_at <= ?")
        .bind(&now_iso)
        .execute(&state.db)
        .await;

    let stored: Option<(String, String)> =
        sqlx::query_as("SELECT employee_id, expires_at FROM refresh_tokens WHERE jti = ?")
            .bind(&claims.jti)
            .fetch_optional(&state.db)
            .await?;

    let Some((emp_id, expires_at)) = stored else {
        return Err(AppError::Unauthorized(
            "Refresh token sudah dicabut atau kedaluwarsa".into(),
        ));
    };

    if emp_id != claims.sub || expires_at <= now_iso {
        let _ = sqlx::query("DELETE FROM refresh_tokens WHERE jti = ?")
            .bind(&claims.jti)
            .execute(&state.db)
            .await;
        return Err(AppError::Unauthorized(
            "Refresh token tidak valid atau kedaluwarsa".into(),
        ));
    }

    sqlx::query("DELETE FROM refresh_tokens WHERE jti = ?")
        .bind(&claims.jti)
        .execute(&state.db)
        .await?;

    let user: LoginUserRow = sqlx::query_as(
        r#"
        SELECT
            e.id, e.employee_code, e.email, e.password_hash, e.full_name, e.role,
            e.job_title, d.name AS department_name, o.name AS office_name,
            e.avatar_url, e.is_active, e.bound_device_id
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        WHERE e.id = ? AND e.is_active = 1
        "#,
    )
    .bind(&claims.sub)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Akun tidak ditemukan atau tidak aktif".into()))?;

    issue_auth_tokens(&state, user).await.map(Json)
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth",
    request_body = RefreshTokenRequest,
    responses((status = 200, description = "Logged out"))
)]
pub async fn logout(
    State(state): State<AppState>,
    Json(payload): Json<RefreshTokenRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if let Ok(claims) = verify_token(&payload.refresh_token, &state.config.jwt_secret) {
        let _ = sqlx::query("DELETE FROM refresh_tokens WHERE jti = ?")
            .bind(&claims.jti)
            .execute(&state.db)
            .await;
    }
    Ok(Json(serde_json::json!({ "message": "Berhasil logout" })))
}

async fn issue_auth_tokens(state: &AppState, user: LoginUserRow) -> AppResult<AuthResponse> {
    let access_ttl = Duration::minutes(state.config.jwt_access_expires_minutes);
    let refresh_ttl = Duration::days(state.config.jwt_refresh_expires_days);

    let (access_token, _) = create_token(
        &user.id,
        &user.role,
        "access",
        access_ttl,
        &state.config.jwt_secret,
    )?;

    let (refresh_token, refresh_jti) = create_token(
        &user.id,
        &user.role,
        "refresh",
        refresh_ttl,
        &state.config.jwt_secret,
    )?;

    let expires_at = (Utc::now() + refresh_ttl).to_rfc3339();
    sqlx::query("INSERT INTO refresh_tokens (jti, employee_id, expires_at) VALUES (?, ?, ?)")
        .bind(&refresh_jti)
        .bind(&user.id)
        .bind(&expires_at)
        .execute(&state.db)
        .await?;

    Ok(AuthResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in_seconds: access_ttl.num_seconds(),
        user: AuthUserSummary {
            id: user.id,
            employee_code: user.employee_code,
            email: user.email,
            full_name: user.full_name,
            role: user.role,
            job_title: user.job_title,
            department_name: user.department_name,
            office_name: user.office_name,
            avatar_url: user.avatar_url,
        },
    })
}
