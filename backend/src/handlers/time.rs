use axum::{
    extract::{Query, State},
    Json,
};
use chrono::{Datelike, NaiveDate, NaiveTime, Utc, Weekday};
use serde::Deserialize;
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        enterprise::{
            CreateOvertimeRequest, CreateShiftSwapRequest, OvertimeRequestDto,
            ShiftScheduleDayDto, ShiftSwapDto,
        },
        WorkShiftDto,
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct ScheduleMonthQuery {
    pub month: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/time/schedules",
    tag = "Time Management",
    responses((status = 200, description = "Monthly shift calendar", body = Vec<ShiftScheduleDayDto>))
)]
pub async fn get_monthly_schedules(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<ScheduleMonthQuery>,
) -> AppResult<Json<Vec<ShiftScheduleDayDto>>> {
    let now = Utc::now().date_naive();
    let month_str = query
        .month
        .unwrap_or_else(|| format!("{:04}-{:02}", now.year(), now.month()));
    let parts: Vec<&str> = month_str.split('-').collect();
    if parts.len() != 2 {
        return Err(AppError::BadRequest("Format month harus YYYY-MM".into()));
    }
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| AppError::BadRequest("Tahun tidak valid".into()))?;
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| AppError::BadRequest("Bulan tidak valid".into()))?;

    let start = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| AppError::BadRequest("Tanggal tidak valid".into()))?;
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };

    let default_shift: WorkShiftDto = sqlx::query_as(
        r#"
        SELECT ws.id, ws.name, ws.start_time, ws.end_time, ws.late_tolerance_minutes
        FROM employees e
        JOIN work_shifts ws ON ws.id = e.shift_id
        WHERE e.id = ?
        "#,
    )
    .bind(&auth.id)
    .fetch_one(&state.db)
    .await?;

    let prefix = format!("{month_str}%");
    let custom_rows: Vec<(String, Option<String>, Option<String>, Option<String>, bool)> =
        sqlx::query_as(
            r#"
            SELECT ss.schedule_date, ws.name, ws.start_time, ws.end_time, ss.is_day_off
            FROM shift_schedules ss
            LEFT JOIN work_shifts ws ON ws.id = ss.shift_id
            WHERE ss.employee_id = ? AND ss.schedule_date LIKE ?
            "#,
        )
        .bind(&auth.id)
        .bind(&prefix)
        .fetch_all(&state.db)
        .await?;

    let custom_map: HashMap<String, _> = custom_rows
        .into_iter()
        .map(|r| (r.0.clone(), r))
        .collect();

    let mut days = Vec::new();
    let mut cur = start;
    while cur < next_month {
        let cur_str = cur.format("%Y-%m-%d").to_string();
        if let Some((_, s_name, s_start, s_end, is_off)) = custom_map.get(&cur_str) {
            days.push(ShiftScheduleDayDto {
                date: cur_str,
                shift_name: if *is_off {
                    "Libur (Day Off)".to_string()
                } else {
                    s_name.clone().unwrap_or_else(|| default_shift.name.clone())
                },
                start_time: s_start.clone().unwrap_or_else(|| default_shift.start_time.clone()),
                end_time: s_end.clone().unwrap_or_else(|| default_shift.end_time.clone()),
                is_day_off: *is_off,
                is_custom: true,
            });
        } else {
            let is_weekend = matches!(cur.weekday(), Weekday::Sat | Weekday::Sun);
            days.push(ShiftScheduleDayDto {
                date: cur_str,
                shift_name: if is_weekend {
                    "Akhir Pekan (Libur)".to_string()
                } else {
                    default_shift.name.clone()
                },
                start_time: default_shift.start_time.clone(),
                end_time: default_shift.end_time.clone(),
                is_day_off: is_weekend,
                is_custom: false,
            });
        }
        cur = cur.succ_opt().unwrap();
    }

    Ok(Json(days))
}

#[utoipa::path(
    post,
    path = "/api/v1/time/shift-swaps",
    tag = "Time Management",
    request_body = CreateShiftSwapRequest,
    responses((status = 200, description = "Shift swap created", body = ShiftSwapDto))
)]
pub async fn create_shift_swap(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateShiftSwapRequest>,
) -> AppResult<Json<ShiftSwapDto>> {
    if payload.target_employee_id.trim() == auth.id {
        return Err(AppError::BadRequest(
            "Tidak bisa menukar shift dengan diri sendiri".into(),
        ));
    }
    if payload.reason.trim().len() < 5 {
        return Err(AppError::BadRequest("Alasan tukar shift minimal 5 karakter".into()));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO shift_swap_requests (id, requester_id, target_employee_id, schedule_date, reason)
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(payload.target_employee_id.trim())
    .bind(payload.schedule_date.trim())
    .bind(payload.reason.trim())
    .execute(&state.db)
    .await?;

    let dto: ShiftSwapDto = sqlx::query_as(
        r#"
        SELECT s.id, s.requester_id, r.full_name AS requester_name,
               s.target_employee_id, t.full_name AS target_employee_name,
               s.schedule_date, s.reason, s.status, s.rejection_reason, s.created_at
        FROM shift_swap_requests s
        JOIN employees r ON r.id = s.requester_id
        JOIN employees t ON t.id = s.target_employee_id
        WHERE s.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/time/shift-swaps",
    tag = "Time Management",
    responses((status = 200, description = "My shift swap requests", body = Vec<ShiftSwapDto>))
)]
pub async fn list_my_shift_swaps(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<ShiftSwapDto>>> {
    let items: Vec<ShiftSwapDto> = sqlx::query_as(
        r#"
        SELECT s.id, s.requester_id, r.full_name AS requester_name,
               s.target_employee_id, t.full_name AS target_employee_name,
               s.schedule_date, s.reason, s.status, s.rejection_reason, s.created_at
        FROM shift_swap_requests s
        JOIN employees r ON r.id = s.requester_id
        JOIN employees t ON t.id = s.target_employee_id
        WHERE s.requester_id = ? OR s.target_employee_id = ?
        ORDER BY s.created_at DESC
        "#,
    )
    .bind(&auth.id)
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

fn parse_hm_or_hms(raw: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(raw.trim(), "%H:%M:%S")
        .or_else(|_| NaiveTime::parse_from_str(raw.trim(), "%H:%M"))
        .ok()
}

#[utoipa::path(
    post,
    path = "/api/v1/time/overtime",
    tag = "Time Management",
    request_body = CreateOvertimeRequest,
    responses((status = 200, description = "Overtime request created", body = OvertimeRequestDto))
)]
pub async fn create_overtime(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateOvertimeRequest>,
) -> AppResult<Json<OvertimeRequestDto>> {
    let st = parse_hm_or_hms(&payload.start_time)
        .ok_or_else(|| AppError::BadRequest("Format jam mulai tidak valid (HH:MM)".into()))?;
    let et = parse_hm_or_hms(&payload.end_time)
        .ok_or_else(|| AppError::BadRequest("Format jam selesai tidak valid (HH:MM)".into()))?;

    let duration_minutes = (et - st).num_minutes() as i32;
    if duration_minutes <= 0 {
        return Err(AppError::BadRequest(
            "Jam selesai lembur harus setelah jam mulai".into(),
        ));
    }
    if payload.reason.trim().len() < 5 {
        return Err(AppError::BadRequest("Alasan lembur minimal 5 karakter".into()));
    }

    let id = Uuid::new_v4().to_string();
    let start_str = st.format("%H:%M:%S").to_string();
    let end_str = et.format("%H:%M:%S").to_string();

    sqlx::query(
        r#"
        INSERT INTO overtime_requests (id, employee_id, work_date, start_time, end_time, duration_minutes, reason)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(payload.work_date.trim())
    .bind(&start_str)
    .bind(&end_str)
    .bind(duration_minutes)
    .bind(payload.reason.trim())
    .execute(&state.db)
    .await?;

    let dto: OvertimeRequestDto = sqlx::query_as(
        r#"
        SELECT o.id, o.employee_id, e.full_name AS employee_name,
               o.work_date, o.start_time, o.end_time, o.duration_minutes,
               o.reason, o.status, ap.full_name AS approver_name,
               o.rejection_reason, o.created_at
        FROM overtime_requests o
        JOIN employees e ON e.id = o.employee_id
        LEFT JOIN employees ap ON ap.id = o.approver_id
        WHERE o.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/time/overtime/my",
    tag = "Time Management",
    responses((status = 200, description = "My overtime requests", body = Vec<OvertimeRequestDto>))
)]
pub async fn list_my_overtime(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<OvertimeRequestDto>>> {
    let items: Vec<OvertimeRequestDto> = sqlx::query_as(
        r#"
        SELECT o.id, o.employee_id, e.full_name AS employee_name,
               o.work_date, o.start_time, o.end_time, o.duration_minutes,
               o.reason, o.status, ap.full_name AS approver_name,
               o.rejection_reason, o.created_at
        FROM overtime_requests o
        JOIN employees e ON e.id = o.employee_id
        LEFT JOIN employees ap ON ap.id = o.approver_id
        WHERE o.employee_id = ?
        ORDER BY o.created_at DESC
        "#,
    )
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}
