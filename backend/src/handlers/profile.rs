use axum::{
    extract::{Multipart, State},
    Json,
};
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::{hash_password, verify_password, AuthUser},
    models::{ChangePasswordRequest, PersonalProfileDto, UpdateProfileRequest},
    services::storage::upload_object,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/profile/me",
    tag = "Profile",
    responses((status = 200, description = "Personal & employment profile", body = PersonalProfileDto))
)]
pub async fn get_my_profile(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<PersonalProfileDto>> {
    let profile = fetch_profile(&state, auth.id).await?;
    Ok(Json(profile))
}

#[utoipa::path(
    put,
    path = "/api/v1/profile/me",
    tag = "Profile",
    request_body = UpdateProfileRequest,
    responses((status = 200, description = "Updated profile", body = PersonalProfileDto))
)]
pub async fn update_my_profile(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpdateProfileRequest>,
) -> AppResult<Json<PersonalProfileDto>> {
    sqlx::query(
        r#"
        UPDATE employees
        SET
            phone = COALESCE($1, phone),
            address = COALESCE($2, address),
            date_of_birth = COALESCE($3, date_of_birth),
            gender = COALESCE($4, gender),
            emergency_contact_name = COALESCE($5, emergency_contact_name),
            emergency_contact_phone = COALESCE($6, emergency_contact_phone),
            updated_at = NOW()
        WHERE id = $7
        "#,
    )
    .bind(payload.phone)
    .bind(payload.address)
    .bind(payload.date_of_birth)
    .bind(payload.gender)
    .bind(payload.emergency_contact_name)
    .bind(payload.emergency_contact_phone)
    .bind(auth.id)
    .execute(&state.db)
    .await?;

    let profile = fetch_profile(&state, auth.id).await?;
    Ok(Json(profile))
}

#[utoipa::path(
    post,
    path = "/api/v1/profile/me/avatar",
    tag = "Profile",
    responses((status = 200, description = "Updated profile with new avatar", body = PersonalProfileDto))
)]
pub async fn upload_avatar(
    auth: AuthUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> AppResult<Json<PersonalProfileDto>> {
    let mut avatar_bytes: Option<Vec<u8>> = None;
    let mut content_type = "image/jpeg".to_string();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?
    {
        if field.name() == Some("avatar") {
            if let Some(ct) = field.content_type() {
                content_type = ct.to_string();
            }
            let bytes = field
                .bytes()
                .await
                .map_err(|e| AppError::BadRequest(format!("Gagal membaca file avatar: {e}")))?;
            if bytes.len() > 5 * 1024 * 1024 {
                return Err(AppError::BadRequest("Ukuran avatar maksimal 5MB".into()));
            }
            avatar_bytes = Some(bytes.to_vec());
        }
    }

    let bytes = avatar_bytes.ok_or_else(|| AppError::BadRequest("File avatar wajib diunggah".into()))?;
    let ext = if content_type.contains("png") { "png" } else { "jpg" };
    let key = format!("avatars/{}/{}.{}", auth.id, Uuid::new_v4(), ext);
    let avatar_url = upload_object(&state.s3, &state.config, &key, bytes, &content_type).await?;

    sqlx::query("UPDATE employees SET avatar_url = $1, updated_at = NOW() WHERE id = $2")
        .bind(&avatar_url)
        .bind(auth.id)
        .execute(&state.db)
        .await?;

    let profile = fetch_profile(&state, auth.id).await?;
    Ok(Json(profile))
}

#[utoipa::path(
    post,
    path = "/api/v1/profile/me/change-password",
    tag = "Profile",
    request_body = ChangePasswordRequest,
    responses((status = 200, description = "Password updated"))
)]
pub async fn change_password(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<ChangePasswordRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if payload.new_password.len() < 8 {
        return Err(AppError::BadRequest(
            "Password baru minimal 8 karakter".into(),
        ));
    }

    let current_hash: String =
        sqlx::query_scalar("SELECT password_hash FROM employees WHERE id = $1")
            .bind(auth.id)
            .fetch_one(&state.db)
            .await?;

    if !verify_password(&payload.current_password, &current_hash) {
        return Err(AppError::Unauthorized("Password saat ini salah".into()));
    }

    let new_hash = hash_password(&payload.new_password)?;
    sqlx::query("UPDATE employees SET password_hash = $1, updated_at = NOW() WHERE id = $2")
        .bind(&new_hash)
        .bind(auth.id)
        .execute(&state.db)
        .await?;

    Ok(Json(serde_json::json!({
        "message": "Password berhasil diperbarui"
    })))
}

async fn fetch_profile(state: &AppState, employee_id: Uuid) -> AppResult<PersonalProfileDto> {
    let profile: PersonalProfileDto = sqlx::query_as(
        r#"
        SELECT
            e.id, e.employee_code, e.email, e.role, e.full_name, e.phone, e.avatar_url,
            e.job_title, d.name AS department_name,
            o.name AS office_name, o.address AS office_address,
            ws.name AS shift_name, ws.start_time AS shift_start_time, ws.end_time AS shift_end_time,
            m.full_name AS manager_name,
            e.employment_status, e.join_date, e.date_of_birth, e.gender,
            e.address, e.emergency_contact_name, e.emergency_contact_phone
        FROM employees e
        JOIN departments d ON d.id = e.department_id
        JOIN office_locations o ON o.id = e.office_location_id
        JOIN work_shifts ws ON ws.id = e.shift_id
        LEFT JOIN employees m ON m.id = e.manager_id
        WHERE e.id = $1
        "#,
    )
    .bind(employee_id)
    .fetch_one(&state.db)
    .await?;

    Ok(profile)
}
