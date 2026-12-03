use axum::{
    extract::{Multipart, Path, State},
    Json,
};
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::enterprise::{
        AnnouncementDto, ClientVisitDto, KpiTargetDto, UpdateKpiProgressRequest,
    },
    services::storage::{save_local_file, validate_upload_magic_bytes},
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/api/v1/operations/client-visits",
    tag = "Operations & Performance",
    responses((status = 200, description = "Client visit logged", body = ClientVisitDto))
)]
pub async fn create_client_visit(
    auth: AuthUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> AppResult<Json<ClientVisitDto>> {
    let mut client_name = String::new();
    let mut client_address: Option<String> = None;
    let mut latitude: Option<f64> = None;
    let mut longitude: Option<f64> = None;
    let mut notes = String::new();
    let mut outcome = String::from("completed");
    let mut photo: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "client_name" => client_name = field.text().await.unwrap_or_default().trim().to_string(),
            "client_address" => {
                let txt = field.text().await.unwrap_or_default().trim().to_string();
                if !txt.is_empty() {
                    client_address = Some(txt);
                }
            }
            "latitude" => latitude = field.text().await.unwrap_or_default().trim().parse().ok(),
            "longitude" => longitude = field.text().await.unwrap_or_default().trim().parse().ok(),
            "notes" => notes = field.text().await.unwrap_or_default().trim().to_string(),
            "outcome" => {
                let txt = field.text().await.unwrap_or_default().trim().to_string();
                if !txt.is_empty() {
                    outcome = txt;
                }
            }
            "photo" => {
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca foto kunjungan: {e}")))?;
                if !bytes.is_empty() {
                    photo = Some(bytes.to_vec());
                }
            }
            _ => {}
        }
    }

    if client_name.len() < 2 {
        return Err(AppError::BadRequest("Nama klien wajib diisi".into()));
    }
    let latitude = latitude.ok_or_else(|| AppError::BadRequest("latitude wajib diisi".into()))?;
    let longitude = longitude.ok_or_else(|| AppError::BadRequest("longitude wajib diisi".into()))?;
    if notes.len() < 3 {
        return Err(AppError::BadRequest("Catatan hasil kunjungan wajib diisi".into()));
    }

    let photo_url = if let Some(bytes) = photo {
        let ext = validate_upload_magic_bytes(&bytes, false)?;
        let key = format!("visits/{}/{}.{}", auth.id, Uuid::new_v4(), ext);
        Some(save_local_file(&state.config, &key, bytes).await?)
    } else {
        None
    };

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO client_visits (id, employee_id, client_name, client_address, latitude, longitude, photo_url, notes, outcome)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(&client_name)
    .bind(&client_address)
    .bind(latitude)
    .bind(longitude)
    .bind(&photo_url)
    .bind(&notes)
    .bind(&outcome)
    .execute(&state.db)
    .await?;

    let dto: ClientVisitDto = sqlx::query_as(
        "SELECT id, employee_id, client_name, client_address, latitude, longitude, photo_url, notes, outcome, visited_at FROM client_visits WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/operations/client-visits/my",
    tag = "Operations & Performance",
    responses((status = 200, description = "My client visits", body = Vec<ClientVisitDto>))
)]
pub async fn list_my_client_visits(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<ClientVisitDto>>> {
    let items: Vec<ClientVisitDto> = sqlx::query_as(
        r#"
        SELECT id, employee_id, client_name, client_address, latitude, longitude,
               photo_url, notes, outcome, visited_at
        FROM client_visits
        WHERE employee_id = ?
        ORDER BY visited_at DESC
        "#,
    )
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    get,
    path = "/api/v1/operations/kpis",
    tag = "Operations & Performance",
    responses((status = 200, description = "My KPI targets", body = Vec<KpiTargetDto>))
)]
pub async fn list_my_kpis(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<KpiTargetDto>>> {
    let items: Vec<KpiTargetDto> = sqlx::query_as(
        r#"
        SELECT id, employee_id, period, title, metric_unit, target_value,
               actual_value, weight_percent, status, updated_at
        FROM kpi_targets
        WHERE employee_id = ?
        ORDER BY weight_percent DESC
        "#,
    )
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    put,
    path = "/api/v1/operations/kpis/{id}",
    tag = "Operations & Performance",
    request_body = UpdateKpiProgressRequest,
    responses((status = 200, description = "Updated KPI target", body = KpiTargetDto))
)]
pub async fn update_kpi_progress(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateKpiProgressRequest>,
) -> AppResult<Json<KpiTargetDto>> {
    let res = sqlx::query(
        r#"
        UPDATE kpi_targets
        SET actual_value = ?,
            status = CASE WHEN ? >= target_value THEN 'achieved' ELSE 'on_track' END,
            updated_at = datetime('now')
        WHERE id = ? AND employee_id = ?
        "#,
    )
    .bind(payload.actual_value)
    .bind(payload.actual_value)
    .bind(&id)
    .bind(&auth.id)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("KPI tidak ditemukan".into()));
    }

    let updated: KpiTargetDto = sqlx::query_as(
        "SELECT id, employee_id, period, title, metric_unit, target_value, actual_value, weight_percent, status, updated_at FROM kpi_targets WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(updated))
}

#[utoipa::path(
    get,
    path = "/api/v1/announcements",
    tag = "Operations & Performance",
    responses((status = 200, description = "Official HRD announcements", body = Vec<AnnouncementDto>))
)]
pub async fn list_announcements(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<AnnouncementDto>>> {
    let items: Vec<AnnouncementDto> = sqlx::query_as(
        r#"
        SELECT a.id, a.title, a.category, a.content, a.is_pinned,
               e.full_name AS author_name, a.published_at
        FROM announcements a
        LEFT JOIN employees e ON e.id = a.published_by
        ORDER BY a.is_pinned DESC, a.published_at DESC
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}
