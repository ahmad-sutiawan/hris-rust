use axum::{
    extract::{Multipart, Path, State},
    Json,
};
use chrono::NaiveDate;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::{hash_password, verify_password, AuthUser},
    models::enterprise::{
        ChangePinRequest, CreateLoanRequest, EmployeeLoanDto, PayslipDto, ReimbursementDto,
        VerifyPinRequest,
    },
    services::storage::{save_local_file, validate_upload_magic_bytes},
    state::AppState,
};

fn check_pin_value(input_pin: &str, stored_pin: &str) -> bool {
    if stored_pin.starts_with("$argon2") {
        verify_password(input_pin, stored_pin)
    } else {
        input_pin == stored_pin
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/payroll/pin/verify",
    tag = "Payroll & Finance",
    request_body = VerifyPinRequest,
    responses((status = 200, description = "PIN verification result"))
)]
pub async fn verify_payslip_pin(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<VerifyPinRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let rate_key = format!("pin:{}", auth.id);
    if !state.auth_limiter.check(&rate_key) {
        return Err(AppError::Unprocessable {
            code: "RATE_LIMIT_EXCEEDED".into(),
            message: "Terlalu banyak percobaan PIN. Tunggu 1 menit lalu coba lagi.".into(),
            details: None,
        });
    }

    let pin_stored: String =
        sqlx::query_scalar("SELECT payslip_pin FROM employees WHERE id = ?")
            .bind(&auth.id)
            .fetch_one(&state.db)
            .await?;

    if !check_pin_value(payload.pin.trim(), &pin_stored) {
        return Err(AppError::Unauthorized(
            "PIN Slip Gaji salah (PIN demo: 123456)".into(),
        ));
    }

    Ok(Json(serde_json::json!({ "verified": true })))
}

#[utoipa::path(
    post,
    path = "/api/v1/payroll/pin/change",
    tag = "Payroll & Finance",
    request_body = ChangePinRequest,
    responses((status = 200, description = "Payslip PIN updated"))
)]
pub async fn change_payslip_pin(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<ChangePinRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let new_pin = payload.new_pin.trim();
    if new_pin.len() != 6 || !new_pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::BadRequest(
            "PIN baru harus terdiri dari 6 digit angka".into(),
        ));
    }

    let pin_stored: String =
        sqlx::query_scalar("SELECT payslip_pin FROM employees WHERE id = ?")
            .bind(&auth.id)
            .fetch_one(&state.db)
            .await?;

    if !check_pin_value(payload.current_pin.trim(), &pin_stored) {
        return Err(AppError::Unauthorized("PIN saat ini salah".into()));
    }

    let new_hash = hash_password(new_pin)?;
    sqlx::query("UPDATE employees SET payslip_pin = ?, updated_at = datetime('now') WHERE id = ?")
        .bind(&new_hash)
        .bind(&auth.id)
        .execute(&state.db)
        .await?;

    Ok(Json(serde_json::json!({
        "message": "PIN Slip Gaji berhasil diperbarui"
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/payroll/payslips",
    tag = "Payroll & Finance",
    responses((status = 200, description = "Employee digital payslips", body = Vec<PayslipDto>))
)]
pub async fn list_my_payslips(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<PayslipDto>>> {
    let items: Vec<PayslipDto> = sqlx::query_as(
        r#"
        SELECT p.id, p.employee_id, e.full_name AS employee_name, e.employee_code,
               e.job_title, d.name AS department_name, p.period_month,
               p.basic_salary, p.allowances, p.overtime_pay,
               p.pph21_tax, p.bpjs_kesehatan, p.bpjs_ketenagakerjaan,
               p.loan_deduction, p.net_salary, p.status, p.published_at
        FROM payslips p
        JOIN employees e ON e.id = p.employee_id
        JOIN departments d ON d.id = e.department_id
        WHERE p.employee_id = ?
        ORDER BY p.period_month DESC
        "#,
    )
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    get,
    path = "/api/v1/payroll/payslips/{id}",
    tag = "Payroll & Finance",
    responses((status = 200, description = "Single payslip detail", body = PayslipDto))
)]
pub async fn get_payslip_detail(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<PayslipDto>> {
    let item: Option<PayslipDto> = sqlx::query_as(
        r#"
        SELECT p.id, p.employee_id, e.full_name AS employee_name, e.employee_code,
               e.job_title, d.name AS department_name, p.period_month,
               p.basic_salary, p.allowances, p.overtime_pay,
               p.pph21_tax, p.bpjs_kesehatan, p.bpjs_ketenagakerjaan,
               p.loan_deduction, p.net_salary, p.status, p.published_at
        FROM payslips p
        JOIN employees e ON e.id = p.employee_id
        JOIN departments d ON d.id = e.department_id
        WHERE p.id = ? AND p.employee_id = ?
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .fetch_optional(&state.db)
    .await?;

    let item = item.ok_or_else(|| AppError::NotFound("Slip gaji tidak ditemukan".into()))?;
    Ok(Json(item))
}

#[utoipa::path(
    post,
    path = "/api/v1/finance/reimbursements",
    tag = "Payroll & Finance",
    responses((status = 200, description = "Reimbursement submitted", body = ReimbursementDto))
)]
pub async fn submit_reimbursement(
    auth: AuthUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> AppResult<Json<ReimbursementDto>> {
    let mut category = String::from("operational");
    let mut title = String::new();
    let mut amount: Option<f64> = None;
    let mut expense_date: Option<NaiveDate> = None;
    let mut description: Option<String> = None;
    let mut receipt: Option<(Vec<u8>, String)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "category" => category = field.text().await.unwrap_or_default().trim().to_string(),
            "title" => title = field.text().await.unwrap_or_default().trim().to_string(),
            "amount" => amount = field.text().await.unwrap_or_default().trim().parse().ok(),
            "expense_date" => {
                expense_date =
                    NaiveDate::parse_from_str(field.text().await.unwrap_or_default().trim(), "%Y-%m-%d").ok();
            }
            "description" => {
                let txt = field.text().await.unwrap_or_default().trim().to_string();
                if !txt.is_empty() {
                    description = Some(txt);
                }
            }
            "receipt" => {
                let fname = field.file_name().unwrap_or("receipt.jpg").to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca struk: {e}")))?;
                if !bytes.is_empty() {
                    receipt = Some((bytes.to_vec(), fname));
                }
            }
            _ => {}
        }
    }

    if title.len() < 3 {
        return Err(AppError::BadRequest("Judul klaim minimal 3 karakter".into()));
    }
    let amount = amount
        .filter(|a| *a > 0.0)
        .ok_or_else(|| AppError::BadRequest("Nominal klaim harus lebih besar dari 0".into()))?;
    let expense_date = expense_date
        .ok_or_else(|| AppError::BadRequest("expense_date wajib format YYYY-MM-DD".into()))?
        .format("%Y-%m-%d")
        .to_string();

    let receipt_url = if let Some((bytes, _fname)) = receipt {
        let ext = validate_upload_magic_bytes(&bytes, true)?;
        let key = format!("reimbursements/{}/{}.{}", auth.id, Uuid::new_v4(), ext);
        Some(save_local_file(&state.config, &key, bytes).await?)
    } else {
        None
    };

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO reimbursement_claims (id, employee_id, category, title, amount, expense_date, receipt_url, description)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(&category)
    .bind(&title)
    .bind(amount)
    .bind(&expense_date)
    .bind(&receipt_url)
    .bind(&description)
    .execute(&state.db)
    .await?;

    let dto: ReimbursementDto = sqlx::query_as(
        r#"
        SELECT r.id, r.employee_id, e.full_name AS employee_name, r.category, r.title,
               r.amount, r.expense_date, r.receipt_url, r.description, r.status,
               r.rejection_reason, r.created_at
        FROM reimbursement_claims r
        JOIN employees e ON e.id = r.employee_id
        WHERE r.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/finance/reimbursements/my",
    tag = "Payroll & Finance",
    responses((status = 200, description = "My reimbursement claims", body = Vec<ReimbursementDto>))
)]
pub async fn list_my_reimbursements(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<ReimbursementDto>>> {
    let items: Vec<ReimbursementDto> = sqlx::query_as(
        r#"
        SELECT r.id, r.employee_id, e.full_name AS employee_name, r.category, r.title,
               r.amount, r.expense_date, r.receipt_url, r.description, r.status,
               r.rejection_reason, r.created_at
        FROM reimbursement_claims r
        JOIN employees e ON e.id = r.employee_id
        WHERE r.employee_id = ?
        ORDER BY r.created_at DESC
        "#,
    )
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/finance/loans",
    tag = "Payroll & Finance",
    request_body = CreateLoanRequest,
    responses((status = 200, description = "Employee loan submitted", body = EmployeeLoanDto))
)]
pub async fn submit_loan(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateLoanRequest>,
) -> AppResult<Json<EmployeeLoanDto>> {
    if payload.amount < 100_000.0 {
        return Err(AppError::BadRequest("Nominal pinjaman minimal Rp 100.000".into()));
    }
    if !(1..=36).contains(&payload.tenor_months) {
        return Err(AppError::BadRequest(
            "Tenor cicilan harus antara 1 sampai 36 bulan".into(),
        ));
    }
    if payload.reason.trim().len() < 5 {
        return Err(AppError::BadRequest("Alasan pinjaman minimal 5 karakter".into()));
    }

    let monthly_installment = (payload.amount / payload.tenor_months as f64).ceil();
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        r#"
        INSERT INTO employee_loans (id, employee_id, amount, tenor_months, interest_rate, monthly_installment, reason)
        VALUES (?, ?, ?, ?, 0.0, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&auth.id)
    .bind(payload.amount)
    .bind(payload.tenor_months)
    .bind(monthly_installment)
    .bind(payload.reason.trim())
    .execute(&state.db)
    .await?;

    let dto: EmployeeLoanDto = sqlx::query_as(
        r#"
        SELECT l.id, l.employee_id, e.full_name AS employee_name,
               l.amount, l.tenor_months, l.interest_rate, l.monthly_installment,
               l.reason, l.status, l.rejection_reason, l.created_at
        FROM employee_loans l
        JOIN employees e ON e.id = l.employee_id
        WHERE l.id = ?
        "#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/finance/loans/my",
    tag = "Payroll & Finance",
    responses((status = 200, description = "My employee loans", body = Vec<EmployeeLoanDto>))
)]
pub async fn list_my_loans(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<EmployeeLoanDto>>> {
    let items: Vec<EmployeeLoanDto> = sqlx::query_as(
        r#"
        SELECT l.id, l.employee_id, e.full_name AS employee_name,
               l.amount, l.tenor_months, l.interest_rate, l.monthly_installment,
               l.reason, l.status, l.rejection_reason, l.created_at
        FROM employee_loans l
        JOIN employees e ON e.id = l.employee_id
        WHERE l.employee_id = ?
        ORDER BY l.created_at DESC
        "#,
    )
    .bind(&auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}
