use axum::{extract::State, Json};
use chrono::Duration;
use redis::AsyncCommands;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::{create_token, verify_password, verify_token},
    models::{AuthResponse, AuthUserSummary, LoginRequest, RefreshTokenRequest},
    state::AppState,
};

#[derive(FromRow)]
struct LoginUserRow {
    id: Uuid,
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
    responses(
        (status = 200, description = "Login success", body = AuthResponse),
        (status = 401, description = "Invalid credentials")
    )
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

    let user: Option<LoginUserRow> = sqlx::query_as(
        r#"
        SELECT
            e.id, e.employee_code, e.email, e.password_hash, e.full_name, e.role,
            e.job_title, d.name AS department_name, o.name AS office_name,
            e.avatar_url, e.is_active, e.bound_device_id
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        WHERE LOWER(e.email) = LOWER($1) OR LOWER(e.employee_code) = LOWER($1)
        "#,
    )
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

    // Device Binding: 1 account locked to 1 physical device ID
    if let Some(incoming_device) = payload
        .device_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match user.bound_device_id.as_deref() {
            None => {
                sqlx::query(
                    "UPDATE employees SET bound_device_id = $1, bound_device_name = $2, updated_at = NOW() WHERE id = $3",
                )
                .bind(incoming_device)
                .bind(payload.device_name.as_deref())
                .bind(user.id)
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

    let redis_key = format!("refresh_token:{}", claims.jti);
    let mut redis_conn = state.redis.clone();
    let stored: Option<String> = redis_conn
        .get(&redis_key)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Redis error: {e}")))?;

    if stored.as_deref() != Some(&claims.sub.to_string()) {
        return Err(AppError::Unauthorized(
            "Refresh token sudah dicabut atau kedaluwarsa".into(),
        ));
    }

    // Rotate refresh token: revoke old one
    let _: () = redis_conn
        .del(&redis_key)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Redis error: {e}")))?;

    let user: LoginUserRow = sqlx::query_as(
        r#"
        SELECT
            e.id, e.employee_code, e.email, e.password_hash, e.full_name, e.role,
            e.job_title, d.name AS department_name, o.name AS office_name,
            e.avatar_url, e.is_active, e.bound_device_id
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        WHERE e.id = $1 AND e.is_active = TRUE
        "#,
    )
    .bind(claims.sub)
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
        let redis_key = format!("refresh_token:{}", claims.jti);
        let mut redis_conn = state.redis.clone();
        let _: Result<(), _> = redis_conn.del(&redis_key).await;
    }

    Ok(Json(serde_json::json!({ "message": "Berhasil logout" })))
}

async fn issue_auth_tokens(state: &AppState, user: LoginUserRow) -> AppResult<AuthResponse> {
    let access_ttl = Duration::minutes(state.config.jwt_access_expires_minutes);
    let refresh_ttl = Duration::days(state.config.jwt_refresh_expires_days);

    let (access_token, _) = create_token(
        user.id,
        &user.role,
        "access",
        access_ttl,
        &state.config.jwt_secret,
    )?;

    let (refresh_token, refresh_jti) = create_token(
        user.id,
        &user.role,
        "refresh",
        refresh_ttl,
        &state.config.jwt_secret,
    )?;

    let redis_key = format!("refresh_token:{refresh_jti}");
    let mut redis_conn = state.redis.clone();
    let _: () = redis_conn
        .set_ex(&redis_key, user.id.to_string(), refresh_ttl.num_seconds() as u64)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Redis set_ex error: {e}")))?;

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
