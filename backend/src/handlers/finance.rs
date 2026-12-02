use axum::{
    extract::{Multipart, Path, State},
    Json,
};
use chrono::NaiveDate;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::enterprise::{
        CreateLoanRequest, EmployeeLoanDto, PayslipDto, ReimbursementDto, VerifyPinRequest,
    },
    services::storage::upload_object,
    state::AppState,
};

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
    let pin: String = sqlx::query_scalar("SELECT payslip_pin FROM employees WHERE id = $1")
        .bind(auth.id)
        .fetch_one(&state.db)
        .await?;

    if payload.pin.trim() != pin {
        return Err(AppError::Unauthorized(
            "PIN Slip Gaji salah (PIN demo: 123456)".into(),
        ));
    }

    Ok(Json(serde_json::json!({ "verified": true })))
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
        WHERE p.employee_id = $1
        ORDER BY p.period_month DESC
        "#,
    )
    .bind(auth.id)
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
    Path(id): Path<Uuid>,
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
        WHERE p.id = $1 AND p.employee_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.id)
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
    let mut receipt: Option<(Vec<u8>, String, String)> = None;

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
                let ct = field.content_type().unwrap_or("image/jpeg").to_string();
                let fname = field.file_name().unwrap_or("receipt.jpg").to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Gagal membaca struk: {e}")))?;
                if !bytes.is_empty() {
                    receipt = Some((bytes.to_vec(), ct, fname));
                }
            }
            _ => {}
        }
    }

    if title.len() < 3 {
        return Err(AppError::BadRequest("Judul klaim minimal 3 karakter".into()));
    }
    let amount = amount.filter(|a| *a > 0.0).ok_or_else(|| {
        AppError::BadRequest("Nominal klaim harus lebih besar dari 0".into())
    })?;
    let expense_date = expense_date
        .ok_or_else(|| AppError::BadRequest("expense_date wajib format YYYY-MM-DD".into()))?;

    let receipt_url = if let Some((bytes, ct, fname)) = receipt {
        let ext = fname.rsplit('.').next().unwrap_or("jpg");
        let key = format!("reimbursements/{}/{}.{}", auth.id, Uuid::new_v4(), ext);
        Some(upload_object(&state.s3, &state.config, &key, bytes, &ct).await?)
    } else {
        None
    };

    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO reimbursement_claims (employee_id, category, title, amount, expense_date, receipt_url, description)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id
        "#,
    )
    .bind(auth.id)
    .bind(&category)
    .bind(&title)
    .bind(amount)
    .bind(expense_date)
    .bind(&receipt_url)
    .bind(&description)
    .fetch_one(&state.db)
    .await?;

    let dto: ReimbursementDto = sqlx::query_as(
        r#"
        SELECT r.id, r.employee_id, e.full_name AS employee_name, r.category, r.title,
               r.amount, r.expense_date, r.receipt_url, r.description, r.status,
               r.rejection_reason, r.created_at
        FROM reimbursement_claims r
        JOIN employees e ON e.id = r.employee_id
        WHERE r.id = $1
        "#,
    )
    .bind(id)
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
        WHERE r.employee_id = $1
        ORDER BY r.created_at DESC
        "#,
    )
    .bind(auth.id)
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
        return Err(AppError::BadRequest(
            "Nominal pinjaman minimal Rp 100.000".into(),
        ));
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

    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO employee_loans (employee_id, amount, tenor_months, interest_rate, monthly_installment, reason)
        VALUES ($1, $2, $3, 0.0, $4, $5)
        RETURNING id
        "#,
    )
    .bind(auth.id)
    .bind(payload.amount)
    .bind(payload.tenor_months)
    .bind(monthly_installment)
    .bind(payload.reason.trim())
    .fetch_one(&state.db)
    .await?;

    let dto: EmployeeLoanDto = sqlx::query_as(
        r#"
        SELECT l.id, l.employee_id, e.full_name AS employee_name,
               l.amount, l.tenor_months, l.interest_rate, l.monthly_installment,
               l.reason, l.status, l.rejection_reason, l.created_at
        FROM employee_loans l
        JOIN employees e ON e.id = l.employee_id
        WHERE l.id = $1
        "#,
    )
    .bind(id)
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
        WHERE l.employee_id = $1
        ORDER BY l.created_at DESC
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(items))
}
