use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct OfflineAttendanceItem {
    pub offline_id: String,
    pub action: String,
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy: f64,
    pub smile_score: f64,
    pub blink_verified: bool,
    pub head_turn_verified: bool,
    pub is_mock_location: bool,
    pub is_rooted_device: bool,
    pub device_id: Option<String>,
    pub wifi_bssid: Option<String>,
    pub client_captured_at: String,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct OfflineSyncRequest {
    pub items: Vec<OfflineAttendanceItem>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OfflineSyncResultItem {
    pub offline_id: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OfflineSyncResponse {
    pub synced_count: usize,
    pub results: Vec<OfflineSyncResultItem>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ShiftScheduleDayDto {
    pub date: String,
    pub shift_name: String,
    pub start_time: String,
    pub end_time: String,
    pub is_day_off: bool,
    pub is_custom: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateShiftSwapRequest {
    pub target_employee_id: String,
    pub schedule_date: String,
    pub reason: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ShiftSwapDto {
    pub id: String,
    pub requester_id: String,
    pub requester_name: String,
    pub target_employee_id: String,
    pub target_employee_name: String,
    pub schedule_date: String,
    pub reason: String,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateOvertimeRequest {
    pub work_date: String,
    pub start_time: String,
    pub end_time: String,
    pub reason: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct OvertimeRequestDto {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub work_date: String,
    pub start_time: String,
    pub end_time: String,
    pub duration_minutes: i32,
    pub reason: String,
    pub status: String,
    pub approver_name: Option<String>,
    pub rejection_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyPinRequest {
    pub pin: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChangePinRequest {
    pub current_pin: String,
    pub new_pin: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAttendanceCorrectionRequest {
    pub work_date: String,
    pub requested_clock_in: Option<String>,
    pub requested_clock_out: Option<String>,
    pub reason: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AttendanceCorrectionDto {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub work_date: String,
    pub requested_clock_in: Option<String>,
    pub requested_clock_out: Option<String>,
    pub reason: String,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PayslipDto {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub employee_code: String,
    pub job_title: String,
    pub department_name: String,
    pub period_month: String,
    pub basic_salary: f64,
    pub allowances: f64,
    pub overtime_pay: f64,
    pub pph21_tax: f64,
    pub bpjs_kesehatan: f64,
    pub bpjs_ketenagakerjaan: f64,
    pub loan_deduction: f64,
    pub net_salary: f64,
    pub status: String,
    pub published_at: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ReimbursementDto {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub category: String,
    pub title: String,
    pub amount: f64,
    pub expense_date: String,
    pub receipt_url: Option<String>,
    pub description: Option<String>,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateLoanRequest {
    pub amount: f64,
    pub tenor_months: i32,
    pub reason: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct EmployeeLoanDto {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub amount: f64,
    pub tenor_months: i32,
    pub interest_rate: f64,
    pub monthly_installment: f64,
    pub reason: String,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ClientVisitDto {
    pub id: String,
    pub employee_id: String,
    pub client_name: String,
    pub client_address: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub photo_url: Option<String>,
    pub notes: String,
    pub outcome: String,
    pub visited_at: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct KpiTargetDto {
    pub id: String,
    pub employee_id: String,
    pub period: String,
    pub title: String,
    pub metric_unit: String,
    pub target_value: f64,
    pub actual_value: f64,
    pub weight_percent: f64,
    pub status: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateKpiProgressRequest {
    pub actual_value: f64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AnnouncementDto {
    pub id: String,
    pub title: String,
    pub category: String,
    pub content: String,
    pub is_pinned: bool,
    pub author_name: Option<String>,
    pub published_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UnifiedApprovalItemDto {
    pub id: String,
    pub kind: String,
    pub employee_name: String,
    pub employee_code: String,
    pub title: String,
    pub subtitle: String,
    pub reason: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct TeamMemberLiveStatusDto {
    pub employee_id: String,
    pub employee_code: String,
    pub full_name: String,
    pub job_title: String,
    pub department_name: String,
    pub avatar_url: Option<String>,
    pub live_status: String,
    pub clock_in_at: Option<String>,
    pub clock_out_at: Option<String>,
    pub office_name: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TeamMonitoringResponse {
    pub work_date: String,
    pub total_members: i64,
    pub present_on_time: i64,
    pub late: i64,
    pub on_leave: i64,
    pub not_clocked_in: i64,
    pub members: Vec<TeamMemberLiveStatusDto>,
}
