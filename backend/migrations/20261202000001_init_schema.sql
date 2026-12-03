-- HRIS Attendance System Portable Schema (SQLite -> MySQL 8 ready)
-- UUIDs stored as CHAR(36)/TEXT, timestamps as ISO-8601 TEXT, booleans as INTEGER (0/1)

CREATE TABLE IF NOT EXISTS departments (
    id TEXT PRIMARY KEY,
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS office_locations (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    address TEXT NOT NULL,
    latitude REAL NOT NULL,
    longitude REAL NOT NULL,
    radius_meters REAL NOT NULL DEFAULT 150.0,
    location_type TEXT NOT NULL DEFAULT 'hq',
    allowed_wifi_bssids TEXT NOT NULL DEFAULT '[]',
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS work_shifts (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    start_time TEXT NOT NULL,
    end_time TEXT NOT NULL,
    late_tolerance_minutes INTEGER NOT NULL DEFAULT 15,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS employees (
    id TEXT PRIMARY KEY,
    employee_code TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'employee',
    full_name TEXT NOT NULL,
    phone TEXT,
    avatar_url TEXT,
    job_title TEXT NOT NULL,
    department_id TEXT NOT NULL REFERENCES departments(id),
    office_location_id TEXT NOT NULL REFERENCES office_locations(id),
    shift_id TEXT NOT NULL REFERENCES work_shifts(id),
    manager_id TEXT REFERENCES employees(id),
    employment_status TEXT NOT NULL DEFAULT 'permanent',
    join_date TEXT NOT NULL,
    date_of_birth TEXT,
    gender TEXT,
    address TEXT,
    emergency_contact_name TEXT,
    emergency_contact_phone TEXT,
    bound_device_id TEXT,
    bound_device_name TEXT,
    payslip_pin TEXT NOT NULL DEFAULT '123456',
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_employees_dept ON employees(department_id);
CREATE INDEX IF NOT EXISTS idx_employees_office ON employees(office_location_id);
CREATE INDEX IF NOT EXISTS idx_employees_manager ON employees(manager_id);

CREATE TABLE IF NOT EXISTS refresh_tokens (
    jti TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS attendance_records (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    work_date TEXT NOT NULL,
    office_location_id TEXT REFERENCES office_locations(id),
    clock_in_at TEXT,
    clock_in_lat REAL,
    clock_in_lng REAL,
    clock_in_accuracy REAL,
    clock_in_distance_meters REAL,
    clock_in_selfie_url TEXT,
    clock_in_smile_score REAL,
    clock_in_is_mock INTEGER NOT NULL DEFAULT 0,
    clock_out_at TEXT,
    clock_out_lat REAL,
    clock_out_lng REAL,
    clock_out_accuracy REAL,
    clock_out_distance_meters REAL,
    clock_out_selfie_url TEXT,
    clock_out_smile_score REAL,
    clock_out_is_mock INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'on_time',
    notes TEXT,
    device_id TEXT,
    wifi_bssid TEXT,
    is_rooted_device INTEGER NOT NULL DEFAULT 0,
    is_offline_sync INTEGER NOT NULL DEFAULT 0,
    offline_id TEXT UNIQUE,
    client_captured_at TEXT,
    work_duration_minutes INTEGER,
    face_metadata TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (employee_id, work_date)
);

CREATE INDEX IF NOT EXISTS idx_attendance_emp_date ON attendance_records(employee_id, work_date);

CREATE TABLE IF NOT EXISTS leave_types (
    id TEXT PRIMARY KEY,
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT,
    default_days_per_year REAL NOT NULL DEFAULT 12.0,
    requires_attachment INTEGER NOT NULL DEFAULT 0,
    is_paid INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS leave_balances (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    leave_type_id TEXT NOT NULL REFERENCES leave_types(id) ON DELETE CASCADE,
    year INTEGER NOT NULL,
    allocated_days REAL NOT NULL DEFAULT 0.0,
    used_days REAL NOT NULL DEFAULT 0.0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (employee_id, leave_type_id, year)
);

CREATE TABLE IF NOT EXISTS leave_requests (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    leave_type_id TEXT NOT NULL REFERENCES leave_types(id),
    start_date TEXT NOT NULL,
    end_date TEXT NOT NULL,
    total_days REAL NOT NULL,
    is_half_day INTEGER NOT NULL DEFAULT 0,
    reason TEXT NOT NULL,
    attachment_url TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    approver_id TEXT REFERENCES employees(id),
    approved_at TEXT,
    rejection_reason TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS shift_schedules (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    schedule_date TEXT NOT NULL,
    shift_id TEXT REFERENCES work_shifts(id),
    is_day_off INTEGER NOT NULL DEFAULT 0,
    notes TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (employee_id, schedule_date)
);

CREATE TABLE IF NOT EXISTS shift_swap_requests (
    id TEXT PRIMARY KEY,
    requester_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    target_employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    schedule_date TEXT NOT NULL,
    reason TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    approver_id TEXT REFERENCES employees(id),
    approved_at TEXT,
    rejection_reason TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS overtime_requests (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    work_date TEXT NOT NULL,
    start_time TEXT NOT NULL,
    end_time TEXT NOT NULL,
    duration_minutes INTEGER NOT NULL,
    reason TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    approver_id TEXT REFERENCES employees(id),
    approved_at TEXT,
    rejection_reason TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS payslips (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    period_month TEXT NOT NULL,
    basic_salary REAL NOT NULL,
    allowances REAL NOT NULL DEFAULT 0,
    overtime_pay REAL NOT NULL DEFAULT 0,
    pph21_tax REAL NOT NULL DEFAULT 0,
    bpjs_kesehatan REAL NOT NULL DEFAULT 0,
    bpjs_ketenagakerjaan REAL NOT NULL DEFAULT 0,
    loan_deduction REAL NOT NULL DEFAULT 0,
    net_salary REAL NOT NULL,
    status TEXT NOT NULL DEFAULT 'published',
    published_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (employee_id, period_month)
);

CREATE TABLE IF NOT EXISTS reimbursement_claims (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    category TEXT NOT NULL,
    title TEXT NOT NULL,
    amount REAL NOT NULL,
    expense_date TEXT NOT NULL,
    receipt_url TEXT,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    approver_id TEXT REFERENCES employees(id),
    approved_at TEXT,
    rejection_reason TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS employee_loans (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    amount REAL NOT NULL,
    tenor_months INTEGER NOT NULL,
    interest_rate REAL NOT NULL DEFAULT 0.0,
    monthly_installment REAL NOT NULL,
    reason TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    approver_id TEXT REFERENCES employees(id),
    approved_at TEXT,
    rejection_reason TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS client_visits (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    client_name TEXT NOT NULL,
    client_address TEXT,
    latitude REAL NOT NULL,
    longitude REAL NOT NULL,
    photo_url TEXT,
    notes TEXT NOT NULL,
    outcome TEXT NOT NULL DEFAULT 'completed',
    visited_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS kpi_targets (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    period TEXT NOT NULL,
    title TEXT NOT NULL,
    metric_unit TEXT NOT NULL DEFAULT '%',
    target_value REAL NOT NULL,
    actual_value REAL NOT NULL DEFAULT 0,
    weight_percent REAL NOT NULL DEFAULT 25.0,
    status TEXT NOT NULL DEFAULT 'on_track',
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS announcements (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    category TEXT NOT NULL DEFAULT 'general',
    content TEXT NOT NULL,
    is_pinned INTEGER NOT NULL DEFAULT 0,
    published_by TEXT REFERENCES employees(id),
    published_at TEXT NOT NULL DEFAULT (datetime('now'))
);
