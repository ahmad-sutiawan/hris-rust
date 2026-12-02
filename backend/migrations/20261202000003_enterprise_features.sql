-- Phase 2 Enterprise HRIS Schema Extensions
-- 1. Security: Device Binding, Network Validation, Payslip PIN, Offline Sync
ALTER TABLE employees
    ADD COLUMN IF NOT EXISTS bound_device_id VARCHAR(128),
    ADD COLUMN IF NOT EXISTS bound_device_name VARCHAR(160),
    ADD COLUMN IF NOT EXISTS payslip_pin VARCHAR(16) NOT NULL DEFAULT '123456';

ALTER TABLE office_locations
    ADD COLUMN IF NOT EXISTS location_type VARCHAR(32) NOT NULL DEFAULT 'hq' CHECK (location_type IN ('hq', 'branch', 'project_site')),
    ADD COLUMN IF NOT EXISTS allowed_wifi_bssids TEXT[] NOT NULL DEFAULT '{}';

ALTER TABLE attendance_records
    ADD COLUMN IF NOT EXISTS device_id VARCHAR(128),
    ADD COLUMN IF NOT EXISTS wifi_bssid VARCHAR(64),
    ADD COLUMN IF NOT EXISTS is_rooted_device BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS is_offline_sync BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS offline_id VARCHAR(128) UNIQUE,
    ADD COLUMN IF NOT EXISTS client_captured_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS work_duration_minutes INT;

-- 2. Time Management: Shift Schedules, Shift Swaps, Overtime
CREATE TABLE IF NOT EXISTS shift_schedules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    schedule_date DATE NOT NULL,
    shift_id UUID REFERENCES work_shifts(id),
    is_day_off BOOLEAN NOT NULL DEFAULT FALSE,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_shift_schedule_emp_date UNIQUE (employee_id, schedule_date)
);

CREATE TABLE IF NOT EXISTS shift_swap_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    requester_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    target_employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    schedule_date DATE NOT NULL,
    reason TEXT NOT NULL,
    status VARCHAR(24) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected', 'cancelled')),
    approver_id UUID REFERENCES employees(id),
    approved_at TIMESTAMPTZ,
    rejection_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS overtime_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    work_date DATE NOT NULL,
    start_time TIME NOT NULL,
    end_time TIME NOT NULL,
    duration_minutes INT NOT NULL,
    reason TEXT NOT NULL,
    status VARCHAR(24) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected', 'cancelled')),
    approver_id UUID REFERENCES employees(id),
    approved_at TIMESTAMPTZ,
    rejection_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. Payroll & Benefits: Payslips, Reimbursements, Employee Loans
CREATE TABLE IF NOT EXISTS payslips (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    period_month VARCHAR(7) NOT NULL, -- YYYY-MM
    basic_salary DOUBLE PRECISION NOT NULL,
    allowances DOUBLE PRECISION NOT NULL DEFAULT 0,
    overtime_pay DOUBLE PRECISION NOT NULL DEFAULT 0,
    pph21_tax DOUBLE PRECISION NOT NULL DEFAULT 0,
    bpjs_kesehatan DOUBLE PRECISION NOT NULL DEFAULT 0,
    bpjs_ketenagakerjaan DOUBLE PRECISION NOT NULL DEFAULT 0,
    loan_deduction DOUBLE PRECISION NOT NULL DEFAULT 0,
    net_salary DOUBLE PRECISION NOT NULL,
    status VARCHAR(24) NOT NULL DEFAULT 'published',
    published_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_payslip_emp_period UNIQUE (employee_id, period_month)
);

CREATE TABLE IF NOT EXISTS reimbursement_claims (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    category VARCHAR(48) NOT NULL, -- transport, medical, meal, operational
    title VARCHAR(160) NOT NULL,
    amount DOUBLE PRECISION NOT NULL,
    expense_date DATE NOT NULL,
    receipt_url TEXT,
    description TEXT,
    status VARCHAR(24) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected', 'disbursed')),
    approver_id UUID REFERENCES employees(id),
    approved_at TIMESTAMPTZ,
    rejection_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS employee_loans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    amount DOUBLE PRECISION NOT NULL,
    tenor_months INT NOT NULL CHECK (tenor_months BETWEEN 1 AND 36),
    interest_rate DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    monthly_installment DOUBLE PRECISION NOT NULL,
    reason TEXT NOT NULL,
    status VARCHAR(24) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected', 'active', 'paid_off')),
    approver_id UUID REFERENCES employees(id),
    approved_at TIMESTAMPTZ,
    rejection_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 4. Performance & Operations: Client Visits, KPIs, HRD Announcements
CREATE TABLE IF NOT EXISTS client_visits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    client_name VARCHAR(160) NOT NULL,
    client_address TEXT,
    latitude DOUBLE PRECISION NOT NULL,
    longitude DOUBLE PRECISION NOT NULL,
    photo_url TEXT,
    notes TEXT NOT NULL,
    outcome VARCHAR(64) NOT NULL DEFAULT 'completed',
    visited_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS kpi_targets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    period VARCHAR(32) NOT NULL, -- e.g. Q4 2026
    title VARCHAR(160) NOT NULL,
    metric_unit VARCHAR(32) NOT NULL DEFAULT '%',
    target_value DOUBLE PRECISION NOT NULL,
    actual_value DOUBLE PRECISION NOT NULL DEFAULT 0,
    weight_percent DOUBLE PRECISION NOT NULL DEFAULT 25.0,
    status VARCHAR(24) NOT NULL DEFAULT 'on_track',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS announcements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title VARCHAR(200) NOT NULL,
    category VARCHAR(48) NOT NULL DEFAULT 'general',
    content TEXT NOT NULL,
    is_pinned BOOLEAN NOT NULL DEFAULT FALSE,
    published_by UUID REFERENCES employees(id),
    published_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed Project Site Office + Demo Payslips + KPIs + Announcements
INSERT INTO office_locations (id, name, address, latitude, longitude, radius_meters, is_active, location_type)
VALUES (
    '22222222-2222-2222-2222-222222222203',
    'Project Site Surabaya (Tunjungan)',
    'Jl. Basuki Rahmat No. 8, Surabaya',
    -7.262432, 112.739990, 250.0, TRUE, 'project_site'
) ON CONFLICT (id) DO NOTHING;

-- Seed 2 months of realistic Indonesia e-Payslips for all demo employees
INSERT INTO payslips (
    employee_id, period_month, basic_salary, allowances, overtime_pay,
    pph21_tax, bpjs_kesehatan, bpjs_ketenagakerjaan, loan_deduction, net_salary
)
SELECT
    e.id,
    p.period_month,
    CASE WHEN e.role = 'hr_admin' THEN 18000000 WHEN e.role = 'manager' THEN 22000000 ELSE 12500000 END AS basic_salary,
    2500000 AS allowances,
    CASE WHEN p.period_month = '2026-11' THEN 750000 ELSE 450000 END AS overtime_pay,
    CASE WHEN e.role = 'manager' THEN 1450000 ELSE 620000 END AS pph21_tax,
    120000 AS bpjs_kesehatan,
    375000 AS bpjs_ketenagakerjaan,
    0 AS loan_deduction,
    (CASE WHEN e.role = 'hr_admin' THEN 18000000 WHEN e.role = 'manager' THEN 22000000 ELSE 12500000 END
     + 2500000
     + CASE WHEN p.period_month = '2026-11' THEN 750000 ELSE 450000 END
     - CASE WHEN e.role = 'manager' THEN 1450000 ELSE 620000 END
     - 120000 - 375000) AS net_salary
FROM employees e
CROSS JOIN (VALUES ('2026-11'), ('2026-10')) AS p(period_month)
ON CONFLICT (employee_id, period_month) DO NOTHING;

-- Seed KPI Targets for all employees
INSERT INTO kpi_targets (employee_id, period, title, metric_unit, target_value, actual_value, weight_percent, status)
SELECT e.id, 'Q4 2026', 'Ketepatan Waktu Kehadiran & Disiplin', '%', 95.0, 96.5, 30.0, 'achieved'
FROM employees e
WHERE NOT EXISTS (SELECT 1 FROM kpi_targets k WHERE k.employee_id = e.id AND k.title = 'Ketepatan Waktu Kehadiran & Disiplin');

INSERT INTO kpi_targets (employee_id, period, title, metric_unit, target_value, actual_value, weight_percent, status)
SELECT e.id, 'Q4 2026', 'Penyelesaian Deliverable Sprint / Proyek', '%', 100.0, 88.0, 45.0, 'on_track'
FROM employees e
WHERE NOT EXISTS (SELECT 1 FROM kpi_targets k WHERE k.employee_id = e.id AND k.title = 'Penyelesaian Deliverable Sprint / Proyek');

INSERT INTO kpi_targets (employee_id, period, title, metric_unit, target_value, actual_value, weight_percent, status)
SELECT e.id, 'Q4 2026', 'Kolaborasi & Review Tim', 'skor', 5.0, 4.4, 25.0, 'on_track'
FROM employees e
WHERE NOT EXISTS (SELECT 1 FROM kpi_targets k WHERE k.employee_id = e.id AND k.title = 'Kolaborasi & Review Tim');

-- Seed Official HRD Announcements
INSERT INTO announcements (id, title, category, content, is_pinned, published_by)
VALUES
    (
        '77777777-7777-7777-7777-777777777701',
        'Kebijakan Absensi Biometrik & Keamanan Perangkat',
        'policy',
        'Mulai bulan ini, seluruh absensi Clock In & Clock Out menggunakan verifikasi liveness aktif (kedipan mata, gerakan kepala, dan senyum) serta penguncian 1 perangkat per akun. Hubungi HRD jika mengganti HP baru.',
        TRUE,
        '55555555-5555-5555-5555-555555555501'
    ),
    (
        '77777777-7777-7777-7777-777777777702',
        'Jadwal Libur Nasional & Cuti Bersama Akhir Tahun 2026',
        'holiday',
        'Pengajuan cuti tahunan untuk periode libur akhir tahun diharapkan sudah dikirim maksimal 7 hari sebelum tanggal cuti melalui menu Cuti di aplikasi mobile HRIS.',
        FALSE,
        '55555555-5555-5555-5555-555555555501'
    )
ON CONFLICT (id) DO NOTHING;
