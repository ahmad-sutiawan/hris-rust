pub mod enterprise;

use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

// ========================
// Auth DTOs
// ========================

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    /// Email or Employee Code (e.g., employee@hris.local or EMP-003)
    pub identifier: String,
    pub password: String,
    /// Optional physical device ID for Device Binding
    pub device_id: Option<String>,
    pub device_name: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in_seconds: i64,
    pub user: AuthUserSummary,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthUserSummary {
    pub id: Uuid,
    pub employee_code: String,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub job_title: String,
    pub department_name: String,
    pub office_name: String,
    pub avatar_url: Option<String>,
}

// ========================
// Master Data DTOs
// ========================

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct DepartmentDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct OfficeLocationDto {
    pub id: Uuid,
    pub name: String,
    pub address: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: f64,
    pub is_active: bool,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct WorkShiftDto {
    pub id: Uuid,
    pub name: String,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub late_tolerance_minutes: i32,
}

// ========================
// Attendance DTOs
// ========================

#[derive(Debug, Deserialize, ToSchema)]
pub struct ValidateLocationRequest {
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy_meters: Option<f64>,
    pub is_mock_location: Option<bool>,
    pub office_location_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ValidateLocationResponse {
    pub is_valid: bool,
    pub is_within_radius: bool,
    pub is_mock_location: bool,
    pub distance_meters: f64,
    pub allowed_radius_meters: f64,
    pub nearest_office: OfficeLocationDto,
    pub message: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AttendanceRecordDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub work_date: NaiveDate,
    pub office_location_id: Option<Uuid>,
    pub office_name: Option<String>,
    pub clock_in_at: Option<DateTime<Utc>>,
    pub clock_in_lat: Option<f64>,
    pub clock_in_lng: Option<f64>,
    pub clock_in_distance_meters: Option<f64>,
    pub clock_in_selfie_url: Option<String>,
    pub clock_in_smile_score: Option<f64>,
    pub clock_out_at: Option<DateTime<Utc>>,
    pub clock_out_lat: Option<f64>,
    pub clock_out_lng: Option<f64>,
    pub clock_out_distance_meters: Option<f64>,
    pub clock_out_selfie_url: Option<String>,
    pub clock_out_smile_score: Option<f64>,
    pub status: String,
    pub notes: Option<String>,
    pub work_duration_minutes: Option<i32>,
    pub is_offline_sync: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TodayAttendanceResponse {
    pub work_date: NaiveDate,
    pub shift: WorkShiftDto,
    pub assigned_office: OfficeLocationDto,
    pub record: Option<AttendanceRecordDto>,
    pub can_clock_in: bool,
    pub can_clock_out: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AttendanceSummaryDto {
    pub month: String,
    pub total_present: i64,
    pub total_on_time: i64,
    pub total_late: i64,
    pub total_early_leave: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AttendanceHistoryResponse {
    pub summary: AttendanceSummaryDto,
    pub records: Vec<AttendanceRecordDto>,
}

// ========================
// Leave DTOs
// ========================

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct LeaveTypeDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub default_days_per_year: f64,
    pub requires_attachment: bool,
    pub is_paid: bool,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct LeaveBalanceDto {
    pub id: Uuid,
    pub leave_type_id: Uuid,
    pub leave_type_code: String,
    pub leave_type_name: String,
    pub year: i32,
    pub allocated_days: f64,
    pub used_days: f64,
    pub remaining_days: f64,
    pub requires_attachment: bool,
    pub is_paid: bool,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct LeaveRequestDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub employee_name: String,
    pub employee_code: String,
    pub employee_job_title: String,
    pub employee_avatar_url: Option<String>,
    pub leave_type_id: Uuid,
    pub leave_type_code: String,
    pub leave_type_name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub total_days: f64,
    pub is_half_day: bool,
    pub reason: String,
    pub attachment_url: Option<String>,
    pub status: String,
    pub approver_name: Option<String>,
    pub approved_at: Option<DateTime<Utc>>,
    pub rejection_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LeaveDecisionRequest {
    /// "approve" or "reject"
    pub action: String,
    pub rejection_reason: Option<String>,
}

// ========================
// Employee Directory & Profile DTOs
// ========================

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct EmployeeDirectoryItemDto {
    pub id: Uuid,
    pub employee_code: String,
    pub full_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub avatar_url: Option<String>,
    pub job_title: String,
    pub department_id: Uuid,
    pub department_name: String,
    pub office_location_id: Uuid,
    pub office_name: String,
    pub employment_status: String,
    pub is_present_today: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedEmployeesResponse {
    pub items: Vec<EmployeeDirectoryItemDto>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct EmployeePublicDetailDto {
    pub id: Uuid,
    pub employee_code: String,
    pub full_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub avatar_url: Option<String>,
    pub job_title: String,
    pub department_name: String,
    pub office_name: String,
    pub office_address: String,
    pub manager_name: Option<String>,
    pub manager_job_title: Option<String>,
    pub employment_status: String,
    pub join_date: NaiveDate,
    pub is_present_today: bool,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PersonalProfileDto {
    pub id: Uuid,
    pub employee_code: String,
    pub email: String,
    pub role: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub avatar_url: Option<String>,
    pub job_title: String,
    pub department_name: String,
    pub office_name: String,
    pub office_address: String,
    pub shift_name: String,
    pub shift_start_time: NaiveTime,
    pub shift_end_time: NaiveTime,
    pub manager_name: Option<String>,
    pub employment_status: String,
    pub join_date: NaiveDate,
    pub date_of_birth: Option<NaiveDate>,
    pub gender: Option<String>,
    pub address: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_phone: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateProfileRequest {
    pub phone: Option<String>,
    pub address: Option<String>,
    pub date_of_birth: Option<NaiveDate>,
    pub gender: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_phone: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}
