use axum::{
    extract::{Multipart, Query, State},
    Json,
};
use chrono::{Datelike, FixedOffset, NaiveDate, NaiveTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        enterprise::{OfflineSyncRequest, OfflineSyncResponse, OfflineSyncResultItem},
        AttendanceHistoryResponse, AttendanceRecordDto, AttendanceSummaryDto, OfficeLocationDto,
        TodayAttendanceResponse, ValidateLocationRequest, ValidateLocationResponse, WorkShiftDto,
    },
    services::{geo::find_nearest_office, storage::upload_object},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    /// Format YYYY-MM, defaults to current month
    pub month: Option<String>,
}

/// Helper: Jakarta local date/time (UTC+7) for Indonesia HRIS standard work_date
fn jakarta_now() -> chrono::DateTime<FixedOffset> {
    let wib = FixedOffset::east_opt(7 * 3600).unwrap();
    Utc::now().with_timezone(&wib)
}

#[utoipa::path(
    get,
    path = "/api/v1/attendance/offices",
    tag = "Attendance",
    responses((status = 200, description = "Active office locations", body = Vec<OfficeLocationDto>))
)]
pub async fn list_offices(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<OfficeLocationDto>>> {
    let offices: Vec<OfficeLocationDto> = sqlx::query_as(
        r#"
        SELECT id, name, address, latitude, longitude, radius_meters, is_active
        FROM office_locations
        WHERE is_active = TRUE
        ORDER BY name ASC
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(offices))
}

#[utoipa::path(
    get,
    path = "/api/v1/attendance/today",
    tag = "Attendance",
    responses((status = 200, description = "Today's attendance state", body = TodayAttendanceResponse))
)]
pub async fn get_today(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<TodayAttendanceResponse>> {
    let today = jakarta_now().date_naive();

    let shift: WorkShiftDto = sqlx::query_as(
        r#"
        SELECT ws.id, ws.name, ws.start_time, ws.end_time, ws.late_tolerance_minutes
        FROM employees e
        JOIN work_shifts ws ON ws.id = e.shift_id
        WHERE e.id = $1
        "#,
    )
    .bind(auth.id)
    .fetch_one(&state.db)
    .await?;

    let assigned_office: OfficeLocationDto = sqlx::query_as(
        r#"
        SELECT o.id, o.name, o.address, o.latitude, o.longitude, o.radius_meters, o.is_active
        FROM employees e
        JOIN office_locations o ON o.id = e.office_location_id
        WHERE e.id = $1
        "#,
    )
    .bind(auth.id)
    .fetch_one(&state.db)
    .await?;

    let record = fetch_attendance_by_date(&state, auth.id, today).await?;
    let can_clock_in = record.as_ref().and_then(|r| r.clock_in_at).is_none();
    let can_clock_out = record.as_ref().and_then(|r| r.clock_in_at).is_some()
        && record.as_ref().and_then(|r| r.clock_out_at).is_none();

    Ok(Json(TodayAttendanceResponse {
        work_date: today,
        shift,
        assigned_office,
        record,
        can_clock_in,
        can_clock_out,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/attendance/validate-location",
    tag = "Attendance",
    request_body = ValidateLocationRequest,
    responses((status = 200, description = "Location & radius validation result", body = ValidateLocationResponse))
)]
pub async fn validate_location(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<ValidateLocationRequest>,
) -> AppResult<Json<ValidateLocationResponse>> {
    let offices: Vec<OfficeLocationDto> = if let Some(office_id) = payload.office_location_id {
        sqlx::query_as(
            "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE id = $1 AND is_active = TRUE",
        )
        .bind(office_id)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE is_active = TRUE",
        )
        .fetch_all(&state.db)
        .await?
    };

    let (nearest_office, distance_meters) = find_nearest_office(
        payload.latitude,
        payload.longitude,
        &offices,
    )
    .ok_or_else(|| AppError::NotFound("Lokasi kantor aktif tidak ditemukan".into()))?;

    let is_mock = payload.is_mock_location.unwrap_or(false);
    let poor_accuracy = payload.accuracy_meters.map(|a| a > 150.0).unwrap_or(false);
    let is_within_radius = distance_meters <= nearest_office.radius_meters;
    let is_valid = !is_mock && !poor_accuracy && is_within_radius;

    let message = if is_mock {
        "Fake GPS / Mock Location terdeteksi! Nonaktifkan aplikasi lokasi palsu.".to_string()
    } else if poor_accuracy {
        format!(
            "Akurasi GPS terlalu rendah ({:.0} m). Pindah ke area terbuka lalu coba lagi.",
            payload.accuracy_meters.unwrap_or(0.0)
        )
    } else if is_within_radius {
        format!(
            "Lokasi valid di {} ({:.1} m dari batas {:.0} m)",
            nearest_office.name, distance_meters, nearest_office.radius_meters
        )
    } else {
        format!(
            "Anda berada di luar radius {} ({:.1} m, maksimal {:.0} m)",
            nearest_office.name, distance_meters, nearest_office.radius_meters
        )
    };

    Ok(Json(ValidateLocationResponse {
        is_valid,
        is_within_radius,
        is_mock_location: is_mock,
        distance_meters,
        allowed_radius_meters: nearest_office.radius_meters,
        nearest_office,
        message,
    }))
}

struct ParsedAttendancePayload {
    latitude: f64,
    longitude: f64,
    accuracy: f64,
    smile_score: f64,
    blink_verified: bool,
    head_turn_verified: bool,
    face_detected: bool,
    face_count: i32,
    is_mock_location: bool,
    is_rooted_device: bool,
    device_id: Option<String>,
    wifi_bssid: Option<String>,
    notes: Option<String>,
    face_metadata: serde_json::Value,
    selfie_bytes: Vec<u8>,
    selfie_content_type: String,
}

async fn parse_attendance_multipart(mut multipart: Multipart) -> AppResult<ParsedAttendancePayload> {
    let mut latitude: Option<f64> = None;
    let mut longitude: Option<f64> = None;
    let mut accuracy: f64 = 0.0;
    let mut smile_score: Option<f64> = None;
    let mut blink_verified: bool = false;
    let mut head_turn_verified: bool = false;
    let mut face_detected: bool = false;
    let mut face_count: i32 = 0;
    let mut is_mock_location: bool = false;
    let mut is_rooted_device: bool = false;
    let mut device_id: Option<String> = None;
    let mut wifi_bssid: Option<String> = None;
    let mut notes: Option<String> = None;
    let mut face_metadata: serde_json::Value = serde_json::json!({});
    let mut selfie_bytes: Option<Vec<u8>> = None;
    let mut selfie_content_type = "image/jpeg".to_string();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "latitude" => {
                let text = field.text().await.unwrap_or_default();
                latitude = text.parse().ok();
            }
            "longitude" => {
                let text = field.text().await.unwrap_or_default();
                longitude = text.parse().ok();
            }
            "accuracy" => {
                let text = field.text().await.unwrap_or_default();
                accuracy = text.parse().unwrap_or(0.0);
            }
            "smile_score" => {
                let text = field.text().await.unwrap_or_default();
                smile_score = text.parse().ok();
            }
            "blink_verified" => {
                let text = field.text().await.unwrap_or_default();
                blink_verified = text == "true" || text == "1";
            }
            "head_turn_verified" => {
                let text = field.text().await.unwrap_or_default();
                head_turn_verified = text == "true" || text == "1";
            }
            "is_rooted_device" => {
                let text = field.text().await.unwrap_or_default();
                is_rooted_device = text == "true" || text == "1";
            }
            "device_id" => {
                let text = field.text().await.unwrap_or_default();
                if !text.trim().is_empty() {
                    device_id = Some(text.trim().to_string());
                }
            }
            "wifi_bssid" => {
                let text = field.text().await.unwrap_or_default();
                if !text.trim().is_empty() {
                    wifi_bssid = Some(text.trim().to_lowercase());
                }
            }
            "face_detected" => {
                let text = field.text().await.unwrap_or_default();
                face_detected = text == "true" || text == "1";
            }
            "face_count" => {
                let text = field.text().await.unwrap_or_default();
                face_count = text.parse().unwrap_or(0);
            }
            "is_mock_location" => {
                let text = field.text().await.unwrap_or_default();
                is_mock_location = text == "true" || text == "1";
            }
            "notes" => {
                let text = field.text().await.unwrap_or_default();
                if !text.trim().is_empty() {
                    notes = Some(text.trim().to_string());
                }
            }
            "face_metadata" => {
                let text = field.text().await.unwrap_or_default();
                if let Ok(parsed) = serde_json::from_str(&text) {
                    face_metadata = parsed;
                }
            }
            "selfie" => {
                if let Some(ct) = field.content_type() {
                    selfie_content_type = ct.to_string();
                }
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca file selfie: {e}")))?;
                if data.len() > 8 * 1024 * 1024 {
                    return Err(AppError::BadRequest(
                        "Ukuran foto selfie maksimal 8MB".into(),
                    ));
                }
                selfie_bytes = Some(data.to_vec());
            }
            _ => {}
        }
    }

    let latitude = latitude.ok_or_else(|| AppError::BadRequest("latitude wajib diisi".into()))?;
    let longitude =
        longitude.ok_or_else(|| AppError::BadRequest("longitude wajib diisi".into()))?;
    let smile_score =
        smile_score.ok_or_else(|| AppError::BadRequest("smile_score wajib diisi".into()))?;
    let selfie_bytes =
        selfie_bytes.ok_or_else(|| AppError::BadRequest("Foto selfie wajib diunggah".into()))?;

    if selfie_bytes.is_empty() {
        return Err(AppError::BadRequest("File selfie tidak boleh kosong".into()));
    }

    Ok(ParsedAttendancePayload {
        latitude,
        longitude,
        accuracy,
        smile_score,
        blink_verified,
        head_turn_verified,
        face_detected,
        face_count,
        is_mock_location,
        is_rooted_device,
        device_id,
        wifi_bssid,
        notes,
        face_metadata,
        selfie_bytes,
        selfie_content_type,
    })
}

async fn validate_attendance_security(
    state: &AppState,
    payload: &ParsedAttendancePayload,
) -> AppResult<(OfficeLocationDto, f64)> {
    // 1. Anti-Mock GPS & Anti-Root/Jailbreak
    if payload.is_mock_location {
        return Err(AppError::unprocessable(
            "MOCK_LOCATION_DETECTED",
            "Fake GPS / Mock Location terdeteksi. Absensi ditolak demi keamanan.",
        ));
    }
    if payload.is_rooted_device {
        return Err(AppError::unprocessable(
            "ROOTED_DEVICE_BLOCKED",
            "Perangkat yang di-root atau di-jailbreak tidak diizinkan melakukan absensi.",
        ));
    }

    // 2. Face Detection & Active Liveness Check (Blink / Head Turn + Smile)
    if !payload.face_detected || payload.face_count != 1 {
        return Err(AppError::unprocessable(
            "INVALID_FACE_DETECTION",
            "Pastikan tepat 1 wajah terdeteksi dengan jelas di dalam bingkai kamera.",
        ));
    }
    if !payload.blink_verified && !payload.head_turn_verified {
        return Err(AppError::unprocessable(
            "ACTIVE_LIVENESS_FAILED",
            "Verifikasi liveness aktif (kedipan mata atau gerakan kepala) belum terpenuhi.",
        ));
    }

    // 3. Smile Liveness Check
    if payload.smile_score < state.config.min_smile_score {
        return Err(AppError::unprocessable_with_details(
            "SMILE_LIVENESS_FAILED",
            "Verifikasi senyum gagal. Mohon tersenyum ke arah kamera saat mengambil foto.",
            serde_json::json!({
                "smile_score": payload.smile_score,
                "required_min_smile_score": state.config.min_smile_score
            }),
        ));
    }

    // 4. Geo-Radius Haversine Check
    let offices: Vec<OfficeLocationDto> = sqlx::query_as(
        "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE is_active = TRUE",
    )
    .fetch_all(&state.db)
    .await?;

    let (nearest_office, distance_meters) =
        find_nearest_office(payload.latitude, payload.longitude, &offices)
            .ok_or_else(|| AppError::NotFound("Tidak ada lokasi kantor aktif".into()))?;

    if state.config.strict_radius_enforcement && distance_meters > nearest_office.radius_meters {
        return Err(AppError::unprocessable_with_details(
            "OUT_OF_RADIUS",
            format!(
                "Lokasi Anda di luar radius {} ({:.1} m, maksimal {:.0} m)",
                nearest_office.name, distance_meters, nearest_office.radius_meters
            ),
            serde_json::json!({
                "distance_meters": distance_meters,
                "allowed_radius_meters": nearest_office.radius_meters,
                "nearest_office": nearest_office.name
            }),
        ));
    }

    Ok((nearest_office, distance_meters))
}

#[utoipa::path(
    post,
    path = "/api/v1/attendance/clock-in",
    tag = "Attendance",
    responses((status = 200, description = "Clock-in recorded", body = AttendanceRecordDto))
)]
pub async fn clock_in(
    auth: AuthUser,
    State(state): State<AppState>,
    multipart: Multipart,
) -> AppResult<Json<AttendanceRecordDto>> {
    let payload = parse_attendance_multipart(multipart).await?;
    let (office, distance_meters) = validate_attendance_security(&state, &payload).await?;

    let now_local = jakarta_now();
    let today = now_local.date_naive();
    let now_utc = Utc::now();

    if let Some(existing) = fetch_attendance_by_date(&state, auth.id, today).await? {
        if existing.clock_in_at.is_some() {
            return Err(AppError::Conflict(
                "Anda sudah melakukan Clock In hari ini".into(),
            ));
        }
    }

    // Determine on_time vs late based on employee shift
    let shift: WorkShiftDto = sqlx::query_as(
        r#"
        SELECT ws.id, ws.name, ws.start_time, ws.end_time, ws.late_tolerance_minutes
        FROM employees e
        JOIN work_shifts ws ON ws.id = e.shift_id
        WHERE e.id = $1
        "#,
    )
    .bind(auth.id)
    .fetch_one(&state.db)
    .await?;

    let status = compute_clock_in_status(
        now_local.time(),
        shift.start_time,
        shift.late_tolerance_minutes,
    );

    // Upload selfie to MinIO/S3
    let ext = if payload.selfie_content_type.contains("png") {
        "png"
    } else {
        "jpg"
    };
    let object_key = format!(
        "attendance/{}/{}_in_{}.{}",
        auth.id,
        today,
        Uuid::new_v4(),
        ext
    );
    let selfie_url = upload_object(
        &state.s3,
        &state.config,
        &object_key,
        payload.selfie_bytes,
        &payload.selfie_content_type,
    )
    .await?;

    let metadata = serde_json::json!({
        "clock_in": {
            "face_detected": payload.face_detected,
            "face_count": payload.face_count,
            "smile_score": payload.smile_score,
            "blink_verified": payload.blink_verified,
            "head_turn_verified": payload.head_turn_verified,
            "device_id": payload.device_id,
            "wifi_bssid": payload.wifi_bssid,
            "client_metadata": payload.face_metadata
        }
    });

    sqlx::query(
        r#"
        INSERT INTO attendance_records (
            employee_id, work_date, office_location_id,
            clock_in_at, clock_in_lat, clock_in_lng, clock_in_accuracy,
            clock_in_distance_meters, clock_in_selfie_url, clock_in_smile_score,
            clock_in_is_mock, is_rooted_device, device_id, wifi_bssid,
            status, notes, face_metadata
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        "#,
    )
    .bind(auth.id)
    .bind(today)
    .bind(office.id)
    .bind(now_utc)
    .bind(payload.latitude)
    .bind(payload.longitude)
    .bind(payload.accuracy)
    .bind(distance_meters)
    .bind(&selfie_url)
    .bind(payload.smile_score)
    .bind(payload.is_mock_location)
    .bind(payload.is_rooted_device)
    .bind(&payload.device_id)
    .bind(&payload.wifi_bssid)
    .bind(status)
    .bind(&payload.notes)
    .bind(&metadata)
    .execute(&state.db)
    .await?;

    let record = fetch_attendance_by_date(&state, auth.id, today)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Failed to reload attendance record")))?;

    Ok(Json(record))
}

#[utoipa::path(
    post,
    path = "/api/v1/attendance/clock-out",
    tag = "Attendance",
    responses((status = 200, description = "Clock-out recorded", body = AttendanceRecordDto))
)]
pub async fn clock_out(
    auth: AuthUser,
    State(state): State<AppState>,
    multipart: Multipart,
) -> AppResult<Json<AttendanceRecordDto>> {
    let payload = parse_attendance_multipart(multipart).await?;
    let (_office, distance_meters) = validate_attendance_security(&state, &payload).await?;

    let now_local = jakarta_now();
    let today = now_local.date_naive();
    let now_utc = Utc::now();

    let existing = fetch_attendance_by_date(&state, auth.id, today)
        .await?
        .ok_or_else(|| {
            AppError::BadRequest("Anda belum melakukan Clock In hari ini".into())
        })?;

    if existing.clock_out_at.is_some() {
        return Err(AppError::Conflict(
            "Anda sudah melakukan Clock Out hari ini".into(),
        ));
    }

    let ext = if payload.selfie_content_type.contains("png") {
        "png"
    } else {
        "jpg"
    };
    let object_key = format!(
        "attendance/{}/{}_out_{}.{}",
        auth.id,
        today,
        Uuid::new_v4(),
        ext
    );
    let selfie_url = upload_object(
        &state.s3,
        &state.config,
        &object_key,
        payload.selfie_bytes,
        &payload.selfie_content_type,
    )
    .await?;

    let clock_out_meta = serde_json::json!({
        "clock_out": {
            "face_detected": payload.face_detected,
            "face_count": payload.face_count,
            "smile_score": payload.smile_score,
            "client_metadata": payload.face_metadata
        }
    });

    let work_duration_minutes = existing
        .clock_in_at
        .map(|in_at| (now_utc - in_at).num_minutes().max(0) as i32);

    sqlx::query(
        r#"
        UPDATE attendance_records
        SET
            clock_out_at = $1,
            clock_out_lat = $2,
            clock_out_lng = $3,
            clock_out_accuracy = $4,
            clock_out_distance_meters = $5,
            clock_out_selfie_url = $6,
            clock_out_smile_score = $7,
            clock_out_is_mock = $8,
            work_duration_minutes = $9,
            face_metadata = face_metadata || $10::jsonb,
            updated_at = NOW()
        WHERE id = $11
        "#,
    )
    .bind(now_utc)
    .bind(payload.latitude)
    .bind(payload.longitude)
    .bind(payload.accuracy)
    .bind(distance_meters)
    .bind(&selfie_url)
    .bind(payload.smile_score)
    .bind(payload.is_mock_location)
    .bind(work_duration_minutes)
    .bind(&clock_out_meta)
    .bind(existing.id)
    .execute(&state.db)
    .await?;

    let record = fetch_attendance_by_date(&state, auth.id, today)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Failed to reload attendance record")))?;

    Ok(Json(record))
}

#[utoipa::path(
    get,
    path = "/api/v1/attendance/history",
    tag = "Attendance",
    responses((status = 200, description = "Monthly attendance history", body = AttendanceHistoryResponse))
)]
pub async fn get_history(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<HistoryQuery>,
) -> AppResult<Json<AttendanceHistoryResponse>> {
    let now_local = jakarta_now().date_naive();
    let month_str = query
        .month
        .unwrap_or_else(|| format!("{:04}-{:02}", now_local.year(), now_local.month()));

    let parts: Vec<&str> = month_str.split('-').collect();
    if parts.len() != 2 {
        return Err(AppError::BadRequest(
            "Format month harus YYYY-MM (contoh: 2026-12)".into(),
        ));
    }
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| AppError::BadRequest("Tahun tidak valid".into()))?;
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| AppError::BadRequest("Bulan tidak valid".into()))?;

    let start_date = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| AppError::BadRequest("Tanggal awal bulan tidak valid".into()))?;
    let end_date = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };

    let records: Vec<AttendanceRecordDto> = sqlx::query_as(
        r#"
        SELECT
            ar.id, ar.employee_id, ar.work_date, ar.office_location_id,
            o.name AS office_name,
            ar.clock_in_at, ar.clock_in_lat, ar.clock_in_lng,
            ar.clock_in_distance_meters, ar.clock_in_selfie_url, ar.clock_in_smile_score,
            ar.clock_out_at, ar.clock_out_lat, ar.clock_out_lng,
            ar.clock_out_distance_meters, ar.clock_out_selfie_url, ar.clock_out_smile_score,
            ar.status, ar.notes, ar.work_duration_minutes, ar.is_offline_sync
        FROM attendance_records ar
        LEFT JOIN office_locations o ON o.id = ar.office_location_id
        WHERE ar.employee_id = $1 AND ar.work_date >= $2 AND ar.work_date < $3
        ORDER BY ar.work_date DESC
        "#,
    )
    .bind(auth.id)
    .bind(start_date)
    .bind(end_date)
    .fetch_all(&state.db)
    .await?;

    let total_present = records.len() as i64;
    let total_on_time = records.iter().filter(|r| r.status == "on_time").count() as i64;
    let total_late = records.iter().filter(|r| r.status == "late").count() as i64;
    let total_early_leave = records.iter().filter(|r| r.status == "early_leave").count() as i64;

    Ok(Json(AttendanceHistoryResponse {
        summary: AttendanceSummaryDto {
            month: month_str,
            total_present,
            total_on_time,
            total_late,
            total_early_leave,
        },
        records,
    }))
}

async fn fetch_attendance_by_date(
    state: &AppState,
    employee_id: Uuid,
    work_date: NaiveDate,
) -> AppResult<Option<AttendanceRecordDto>> {
    let record: Option<AttendanceRecordDto> = sqlx::query_as(
        r#"
        SELECT
            ar.id, ar.employee_id, ar.work_date, ar.office_location_id,
            o.name AS office_name,
            ar.clock_in_at, ar.clock_in_lat, ar.clock_in_lng,
            ar.clock_in_distance_meters, ar.clock_in_selfie_url, ar.clock_in_smile_score,
            ar.clock_out_at, ar.clock_out_lat, ar.clock_out_lng,
            ar.clock_out_distance_meters, ar.clock_out_selfie_url, ar.clock_out_smile_score,
            ar.status, ar.notes, ar.work_duration_minutes, ar.is_offline_sync
        FROM attendance_records ar
        LEFT JOIN office_locations o ON o.id = ar.office_location_id
        WHERE ar.employee_id = $1 AND ar.work_date = $2
        "#,
    )
    .bind(employee_id)
    .bind(work_date)
    .fetch_optional(&state.db)
    .await?;

    Ok(record)
}

#[utoipa::path(
    post,
    path = "/api/v1/attendance/sync-offline",
    tag = "Attendance",
    request_body = OfflineSyncRequest,
    responses((status = 200, description = "Offline attendance logs synced", body = OfflineSyncResponse))
)]
pub async fn sync_offline(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<OfflineSyncRequest>,
) -> AppResult<Json<OfflineSyncResponse>> {
    let offices: Vec<OfficeLocationDto> = sqlx::query_as(
        "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE is_active = TRUE",
    )
    .fetch_all(&state.db)
    .await?;

    let wib = FixedOffset::east_opt(7 * 3600).unwrap();
    let mut results = Vec::new();
    let mut synced_count = 0usize;

    for item in req.items {
        if item.is_mock_location || item.is_rooted_device {
            results.push(OfflineSyncResultItem {
                offline_id: item.offline_id,
                status: "rejected".into(),
                message: "Fake GPS atau perangkat root terdeteksi".into(),
            });
            continue;
        }
        if item.smile_score < state.config.min_smile_score
            || (!item.blink_verified && !item.head_turn_verified)
        {
            results.push(OfflineSyncResultItem {
                offline_id: item.offline_id,
                status: "rejected".into(),
                message: "Verifikasi liveness wajah tidak valid".into(),
            });
            continue;
        }

        let Some((office, dist)) = find_nearest_office(item.latitude, item.longitude, &offices) else {
            results.push(OfflineSyncResultItem {
                offline_id: item.offline_id,
                status: "rejected".into(),
                message: "Kantor aktif tidak ditemukan".into(),
            });
            continue;
        };

        if state.config.strict_radius_enforcement && dist > office.radius_meters {
            results.push(OfflineSyncResultItem {
                offline_id: item.offline_id,
                status: "rejected".into(),
                message: format!("Di luar radius kantor ({:.1} m)", dist),
            });
            continue;
        }

        let work_date = item.client_captured_at.with_timezone(&wib).date_naive();
        let existing_offline: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM attendance_records WHERE offline_id = $1")
                .bind(&item.offline_id)
                .fetch_optional(&state.db)
                .await?;
        if existing_offline.is_some() {
            results.push(OfflineSyncResultItem {
                offline_id: item.offline_id,
                status: "duplicate".into(),
                message: "Sudah pernah disinkronkan".into(),
            });
            continue;
        }

        if item.action == "clock_in" {
            let res = sqlx::query(
                r#"
                INSERT INTO attendance_records (
                    employee_id, work_date, office_location_id,
                    clock_in_at, clock_in_lat, clock_in_lng, clock_in_accuracy,
                    clock_in_distance_meters, clock_in_smile_score, clock_in_is_mock,
                    is_rooted_device, is_offline_sync, offline_id, client_captured_at,
                    device_id, wifi_bssid, status, notes
                ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,FALSE,FALSE,TRUE,$10,$11,$12,$13,'on_time',$14)
                ON CONFLICT (employee_id, work_date) DO NOTHING
                "#,
            )
            .bind(auth.id)
            .bind(work_date)
            .bind(office.id)
            .bind(item.client_captured_at)
            .bind(item.latitude)
            .bind(item.longitude)
            .bind(item.accuracy)
            .bind(dist)
            .bind(item.smile_score)
            .bind(&item.offline_id)
            .bind(item.client_captured_at)
            .bind(&item.device_id)
            .bind(&item.wifi_bssid)
            .bind(&item.notes)
            .execute(&state.db)
            .await?;

            if res.rows_affected() > 0 {
                synced_count += 1;
                results.push(OfflineSyncResultItem {
                    offline_id: item.offline_id,
                    status: "synced".into(),
                    message: "Clock In offline berhasil disinkronkan".into(),
                });
            } else {
                results.push(OfflineSyncResultItem {
                    offline_id: item.offline_id,
                    status: "duplicate".into(),
                    message: "Clock In pada tanggal tersebut sudah tercatat".into(),
                });
            }
        } else {
            let res = sqlx::query(
                r#"
                UPDATE attendance_records
                SET clock_out_at = $1, clock_out_lat = $2, clock_out_lng = $3,
                    clock_out_accuracy = $4, clock_out_distance_meters = $5,
                    clock_out_smile_score = $6, is_offline_sync = TRUE,
                    work_duration_minutes = GREATEST(EXTRACT(EPOCH FROM ($1 - clock_in_at))::INT / 60, 0),
                    updated_at = NOW()
                WHERE employee_id = $7 AND work_date = $8 AND clock_out_at IS NULL
                "#,
            )
            .bind(item.client_captured_at)
            .bind(item.latitude)
            .bind(item.longitude)
            .bind(item.accuracy)
            .bind(dist)
            .bind(item.smile_score)
            .bind(auth.id)
            .bind(work_date)
            .execute(&state.db)
            .await?;

            if res.rows_affected() > 0 {
                synced_count += 1;
                results.push(OfflineSyncResultItem {
                    offline_id: item.offline_id,
                    status: "synced".into(),
                    message: "Clock Out offline berhasil disinkronkan".into(),
                });
            } else {
                results.push(OfflineSyncResultItem {
                    offline_id: item.offline_id,
                    status: "rejected".into(),
                    message: "Tidak ada Clock In yang cocok atau sudah Clock Out".into(),
                });
            }
        }
    }

    Ok(Json(OfflineSyncResponse {
        synced_count,
        results,
    }))
}

pub fn compute_clock_in_status(
    actual_time: NaiveTime,
    shift_start: NaiveTime,
    tolerance_minutes: i32,
) -> &'static str {
    let deadline = shift_start + chrono::Duration::minutes(tolerance_minutes as i64);
    if actual_time > deadline {
        "late"
    } else {
        "on_time"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_clock_in_status() {
        let shift_start = NaiveTime::from_hms_opt(9, 0, 0).unwrap();
        let on_time = NaiveTime::from_hms_opt(9, 10, 0).unwrap();
        let late = NaiveTime::from_hms_opt(9, 20, 0).unwrap();

        assert_eq!(compute_clock_in_status(on_time, shift_start, 15), "on_time");
        assert_eq!(compute_clock_in_status(late, shift_start, 15), "late");
    }
}
