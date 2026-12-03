use axum::{
    extract::{Multipart, Query, State},
    Json,
};
use chrono::{DateTime, Datelike, FixedOffset, NaiveTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        enterprise::{
            AttendanceCorrectionDto, CreateAttendanceCorrectionRequest, OfflineSyncRequest,
            OfflineSyncResponse, OfflineSyncResultItem,
        },
        AttendanceHistoryResponse, AttendanceRecordDto, AttendanceSummaryDto, OfficeLocationDto,
        TodayAttendanceResponse, ValidateLocationRequest, ValidateLocationResponse, WorkShiftDto,
    },
    services::{
        geo::find_nearest_office,
        storage::{save_local_file, validate_upload_magic_bytes},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    pub month: Option<String>,
}

fn jakarta_now() -> DateTime<FixedOffset> {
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
        "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE is_active = 1 ORDER BY name ASC",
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
    let today = jakarta_now().date_naive().format("%Y-%m-%d").to_string();

    let shift: WorkShiftDto = sqlx::query_as(
        r#"
        SELECT ws.id, ws.name, ws.start_time, ws.end_time, ws.late_tolerance_minutes
        FROM employees e JOIN work_shifts ws ON ws.id = e.shift_id
        WHERE e.id = ?
        "#,
    )
    .bind(&auth.id)
    .fetch_one(&state.db)
    .await?;

    let assigned_office: OfficeLocationDto = sqlx::query_as(
        r#"
        SELECT o.id, o.name, o.address, o.latitude, o.longitude, o.radius_meters, o.is_active
        FROM employees e JOIN office_locations o ON o.id = e.office_location_id
        WHERE e.id = ?
        "#,
    )
    .bind(&auth.id)
    .fetch_one(&state.db)
    .await?;

    let record = fetch_attendance_by_date(&state, &auth.id, &today).await?;
    let can_clock_in = record.as_ref().and_then(|r| r.clock_in_at.as_ref()).is_none();
    let can_clock_out = record.as_ref().and_then(|r| r.clock_in_at.as_ref()).is_some()
        && record.as_ref().and_then(|r| r.clock_out_at.as_ref()).is_none();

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
    let offices: Vec<OfficeLocationDto> = if let Some(ref office_id) = payload.office_location_id {
        sqlx::query_as(
            "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE id = ? AND is_active = 1",
        )
        .bind(office_id)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE is_active = 1",
        )
        .fetch_all(&state.db)
        .await?
    };

    let (nearest_office, distance_meters) =
        find_nearest_office(payload.latitude, payload.longitude, &offices)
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

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "latitude" => latitude = field.text().await.unwrap_or_default().parse().ok(),
            "longitude" => longitude = field.text().await.unwrap_or_default().parse().ok(),
            "accuracy" => accuracy = field.text().await.unwrap_or_default().parse().unwrap_or(0.0),
            "smile_score" => smile_score = field.text().await.unwrap_or_default().parse().ok(),
            "blink_verified" => {
                let t = field.text().await.unwrap_or_default();
                blink_verified = t == "true" || t == "1";
            }
            "head_turn_verified" => {
                let t = field.text().await.unwrap_or_default();
                head_turn_verified = t == "true" || t == "1";
            }
            "face_detected" => {
                let t = field.text().await.unwrap_or_default();
                face_detected = t == "true" || t == "1";
            }
            "face_count" => face_count = field.text().await.unwrap_or_default().parse().unwrap_or(0),
            "is_mock_location" => {
                let t = field.text().await.unwrap_or_default();
                is_mock_location = t == "true" || t == "1";
            }
            "is_rooted_device" => {
                let t = field.text().await.unwrap_or_default();
                is_rooted_device = t == "true" || t == "1";
            }
            "device_id" => {
                let t = field.text().await.unwrap_or_default();
                if !t.trim().is_empty() {
                    device_id = Some(t.trim().to_string());
                }
            }
            "wifi_bssid" => {
                let t = field.text().await.unwrap_or_default();
                if !t.trim().is_empty() {
                    wifi_bssid = Some(t.trim().to_lowercase());
                }
            }
            "notes" => {
                let t = field.text().await.unwrap_or_default();
                if !t.trim().is_empty() {
                    notes = Some(t.trim().to_string());
                }
            }
            "face_metadata" => {
                let t = field.text().await.unwrap_or_default();
                if let Ok(parsed) = serde_json::from_str(&t) {
                    face_metadata = parsed;
                }
            }
            "selfie" => {
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca file selfie: {e}")))?;
                if data.len() > 8 * 1024 * 1024 {
                    return Err(AppError::BadRequest("Ukuran foto selfie maksimal 8MB".into()));
                }
                selfie_bytes = Some(data.to_vec());
            }
            _ => {}
        }
    }

    let latitude = latitude.ok_or_else(|| AppError::BadRequest("latitude wajib diisi".into()))?;
    let longitude = longitude.ok_or_else(|| AppError::BadRequest("longitude wajib diisi".into()))?;
    let smile_score = smile_score.ok_or_else(|| AppError::BadRequest("smile_score wajib diisi".into()))?;
    let selfie_bytes = selfie_bytes.ok_or_else(|| AppError::BadRequest("Foto selfie wajib diunggah".into()))?;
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
    })
}

async fn validate_attendance_security(
    state: &AppState,
    employee_id: &str,
    payload: &ParsedAttendancePayload,
) -> AppResult<(OfficeLocationDto, f64)> {
    // Verify bound physical device ID if set
    let bound_device: Option<Option<String>> =
        sqlx::query_scalar("SELECT bound_device_id FROM employees WHERE id = ?")
            .bind(employee_id)
            .fetch_optional(&state.db)
            .await?;
    if let Some(Some(expected_dev)) = bound_device {
        if let Some(ref actual_dev) = payload.device_id {
            if actual_dev != &expected_dev {
                return Err(AppError::Forbidden(
                    "Perangkat tidak sesuai dengan Device Binding akun Anda. Hubungi HRD.".into(),
                ));
            }
        }
    }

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

    let offices: Vec<OfficeLocationDto> = sqlx::query_as(
        "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE is_active = 1",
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
    let ext = validate_upload_magic_bytes(&payload.selfie_bytes, false)?;
    let (office, distance_meters) =
        validate_attendance_security(&state, &auth.id, &payload).await?;

    let now_local = jakarta_now();
    let today = now_local.date_naive().format("%Y-%m-%d").to_string();
    let now_utc = Utc::now().to_rfc3339();

    if let Some(existing) = fetch_attendance_by_date(&state, &auth.id, &today).await? {
        if existing.clock_in_at.is_some() {
            return Err(AppError::Conflict("Anda sudah melakukan Clock In hari ini".into()));
        }
    }

    let shift: WorkShiftDto = sqlx::query_as(
        "SELECT ws.id, ws.name, ws.start_time, ws.end_time, ws.late_tolerance_minutes FROM employees e JOIN work_shifts ws ON ws.id = e.shift_id WHERE e.id = ?",
    )
    .bind(&auth.id)
    .fetch_one(&state.db)
    .await?;

    let shift_start = NaiveTime::parse_from_str(&shift.start_time, "%H:%M:%S")
        .unwrap_or_else(|_| NaiveTime::from_hms_opt(9, 0, 0).unwrap());
    let status = compute_clock_in_status(now_local.time(), shift_start, shift.late_tolerance_minutes);

    let key = format!("attendance/{}/{}_in_{}.{}", auth.id, today, Uuid::new_v4(), ext);
    let selfie_url = save_local_file(&state.config, &key, payload.selfie_bytes).await?;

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
    })
    .to_string();

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO attendance_records (
            id, employee_id, work_date, office_location_id,
            clock_in_at, clock_in_lat, clock_in_lng, clock_in_accuracy,
            clock_in_distance_meters, clock_in_selfie_url, clock_in_smile_score,
            clock_in_is_mock, is_rooted_device, device_id, wifi_bssid,
            status, notes, face_metadata
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(&today)
    .bind(&office.id)
    .bind(&now_utc)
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

    let record = fetch_attendance_by_date(&state, &auth.id, &today)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Failed to reload attendance")))?;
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
    let ext = validate_upload_magic_bytes(&payload.selfie_bytes, false)?;
    let (_office, distance_meters) =
        validate_attendance_security(&state, &auth.id, &payload).await?;

    let today = jakarta_now().date_naive().format("%Y-%m-%d").to_string();
    let now_utc = Utc::now();
    let now_utc_str = now_utc.to_rfc3339();

    let existing = fetch_attendance_by_date(&state, &auth.id, &today)
        .await?
        .ok_or_else(|| AppError::BadRequest("Anda belum melakukan Clock In hari ini".into()))?;
    if existing.clock_out_at.is_some() {
        return Err(AppError::Conflict("Anda sudah melakukan Clock Out hari ini".into()));
    }

    let key = format!("attendance/{}/{}_out_{}.{}", auth.id, today, Uuid::new_v4(), ext);
    let selfie_url = save_local_file(&state.config, &key, payload.selfie_bytes).await?;

    let work_duration_minutes = existing
        .clock_in_at
        .as_deref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|in_at| (now_utc - in_at.with_timezone(&Utc)).num_minutes().max(0) as i32);

    sqlx::query(
        r#"
        UPDATE attendance_records
        SET clock_out_at = ?, clock_out_lat = ?, clock_out_lng = ?,
            clock_out_accuracy = ?, clock_out_distance_meters = ?,
            clock_out_selfie_url = ?, clock_out_smile_score = ?,
            clock_out_is_mock = ?, work_duration_minutes = ?,
            updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(&now_utc_str)
    .bind(payload.latitude)
    .bind(payload.longitude)
    .bind(payload.accuracy)
    .bind(distance_meters)
    .bind(&selfie_url)
    .bind(payload.smile_score)
    .bind(payload.is_mock_location)
    .bind(work_duration_minutes)
    .bind(&existing.id)
    .execute(&state.db)
    .await?;

    let record = fetch_attendance_by_date(&state, &auth.id, &today)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Failed to reload attendance")))?;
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
    let prefix = format!("{month_str}%");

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
        WHERE ar.employee_id = ? AND ar.work_date LIKE ?
        ORDER BY ar.work_date DESC
        "#,
    )
    .bind(&auth.id)
    .bind(&prefix)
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
        "SELECT id, name, address, latitude, longitude, radius_meters, is_active FROM office_locations WHERE is_active = 1",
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

        let captured_dt = DateTime::parse_from_rfc3339(&item.client_captured_at)
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());
        let work_date = captured_dt.with_timezone(&wib).date_naive().format("%Y-%m-%d").to_string();

        let existing_offline: Option<(String,)> =
            sqlx::query_as("SELECT id FROM attendance_records WHERE offline_id = ?")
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
            let new_id = Uuid::new_v4().to_string();
            let res = sqlx::query(
                r#"
                INSERT OR IGNORE INTO attendance_records (
                    id, employee_id, work_date, office_location_id,
                    clock_in_at, clock_in_lat, clock_in_lng, clock_in_accuracy,
                    clock_in_distance_meters, clock_in_smile_score, clock_in_is_mock,
                    is_rooted_device, is_offline_sync, offline_id, client_captured_at,
                    device_id, wifi_bssid, status, notes
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0, 0, 1, ?, ?, ?, ?, 'on_time', ?)
                "#,
            )
            .bind(&new_id)
            .bind(&auth.id)
            .bind(&work_date)
            .bind(&office.id)
            .bind(&item.client_captured_at)
            .bind(item.latitude)
            .bind(item.longitude)
            .bind(item.accuracy)
            .bind(dist)
            .bind(item.smile_score)
            .bind(&item.offline_id)
            .bind(&item.client_captured_at)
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
                SET clock_out_at = ?, clock_out_lat = ?, clock_out_lng = ?,
                    clock_out_accuracy = ?, clock_out_distance_meters = ?,
                    clock_out_smile_score = ?, is_offline_sync = 1,
                    updated_at = datetime('now')
                WHERE employee_id = ? AND work_date = ? AND clock_out_at IS NULL
                "#,
            )
            .bind(&item.client_captured_at)
            .bind(item.latitude)
            .bind(item.longitude)
            .bind(item.accuracy)
            .bind(dist)
            .bind(item.smile_score)
            .bind(&auth.id)
            .bind(&work_date)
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

#[utoipa::path(
    post,
    path = "/api/v1/attendance/corrections",
    tag = "Attendance",
    request_body = CreateAttendanceCorrectionRequest,
    responses((status = 200, description = "Attendance correction submitted", body = AttendanceCorrectionDto))
)]
pub async fn create_correction(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateAttendanceCorrectionRequest>,
) -> AppResult<Json<AttendanceCorrectionDto>> {
    if payload.work_date.trim().len() != 10 {
        return Err(AppError::BadRequest("work_date wajib format YYYY-MM-DD".into()));
    }
    if payload.requested_clock_in.is_none() && payload.requested_clock_out.is_none() {
        return Err(AppError::BadRequest(
            "Isi minimal salah satu jam koreksi (Clock In atau Clock Out)".into(),
        ));
    }
    if payload.reason.trim().len() < 5 {
        return Err(AppError::BadRequest("Alasan koreksi minimal 5 karakter".into()));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO attendance_corrections (id, employee_id, work_date, requested_clock_in, requested_clock_out, reason)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(payload.work_date.trim())
    .bind(payload.requested_clock_in.as_deref())
    .bind(payload.requested_clock_out.as_deref())
    .bind(payload.reason.trim())
    .execute(&state.db)
    .await?;

    let dto: AttendanceCorrectionDto = sqlx::query_as(
        r#"
        SELECT c.id, c.employee_id, e.full_name AS employee_name, c.work_date,
               c.requested_clock_in, c.requested_clock_out, c.reason, c.status,
               c.rejection_reason, c.created_at
        FROM attendance_corrections c
        JOIN employees e ON e.id = c.employee_id
        WHERE c.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/attendance/corrections/my",
    tag = "Attendance",
    responses((status = 200, description = "My attendance correction requests", body = Vec<AttendanceCorrectionDto>))
)]
pub async fn list_my_corrections(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<AttendanceCorrectionDto>>> {
    let items: Vec<AttendanceCorrectionDto> = sqlx::query_as(
        r#"
        SELECT c.id, c.employee_id, e.full_name AS employee_name, c.work_date,
               c.requested_clock_in, c.requested_clock_out, c.reason, c.status,
               c.rejection_reason, c.created_at
        FROM attendance_corrections c
        JOIN employees e ON e.id = c.employee_id
        WHERE c.employee_id = ?
        ORDER BY c.created_at DESC
        "#,
    )
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

async fn fetch_attendance_by_date(
    state: &AppState,
    employee_id: &str,
    work_date: &str,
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
        WHERE ar.employee_id = ? AND ar.work_date = ?
        "#,
    )
    .bind(employee_id)
    .bind(work_date)
    .fetch_optional(&state.db)
    .await?;

    Ok(record)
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
