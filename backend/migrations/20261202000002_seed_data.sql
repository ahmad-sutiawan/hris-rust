-- Seed Initial HRIS Master Data & Demo Employees
-- Default password for all seeded demo accounts: password123 (hashed automatically at startup)

-- Departments
INSERT INTO departments (id, code, name, description) VALUES
    ('11111111-1111-1111-1111-111111111101', 'ENG', 'Engineering', 'Software Engineering & Platform Infrastructure'),
    ('11111111-1111-1111-1111-111111111102', 'HRD', 'Human Resources', 'People Operations, Talent & Culture'),
    ('11111111-1111-1111-1111-111111111103', 'PRD', 'Product & Design', 'Product Management & UI/UX Design'),
    ('11111111-1111-1111-1111-111111111104', 'OPS', 'Operations', 'Business Operations & Finance')
ON CONFLICT (code) DO NOTHING;

-- Office Locations (Jakarta HQ & Bandung Branch)
INSERT INTO office_locations (id, name, address, latitude, longitude, radius_meters, is_active) VALUES
    ('22222222-2222-2222-2222-222222222201', 'Headquarters Jakarta (SCBD)', 'Jl. Jend. Sudirman Kav. 52-53, Jakarta Selatan', -6.225014, 106.809570, 150.0, TRUE),
    ('22222222-2222-2222-2222-222222222202', 'Branch Bandung (Dago)', 'Jl. Ir. H. Juanda No. 108, Bandung', -6.891480, 107.610659, 150.0, TRUE)
ON CONFLICT (id) DO NOTHING;

-- Work Shifts
INSERT INTO work_shifts (id, name, start_time, end_time, late_tolerance_minutes) VALUES
    ('33333333-3333-3333-3333-333333333301', 'Regular Office (09:00 - 18:00)', '09:00:00', '18:00:00', 15),
    ('33333333-3333-3333-3333-333333333302', 'Early Shift (08:00 - 17:00)', '08:00:00', '17:00:00', 15)
ON CONFLICT (id) DO NOTHING;

-- Leave Types (Standar Minimum HRIS Indonesia)
INSERT INTO leave_types (id, code, name, description, default_days_per_year, requires_attachment, is_paid) VALUES
    ('44444444-4444-4444-4444-444444444401', 'ANNUAL', 'Cuti Tahunan', 'Hak cuti tahunan karyawan (12 hari kerja/tahun)', 12.0, FALSE, TRUE),
    ('44444444-4444-4444-4444-444444444402', 'SICK', 'Cuti Sakit', 'Izin sakit dengan surat keterangan dokter', 12.0, TRUE, TRUE),
    ('44444444-4444-4444-4444-444444444403', 'SPECIAL', 'Izin Khusus', 'Pernikahan, kelahiran anak, kedukaan keluarga inti', 3.0, FALSE, TRUE),
    ('44444444-4444-4444-4444-444444444404', 'UNPAID', 'Cuti Di Luar Tanggungan', 'Cuti tanpa gaji dengan persetujuan atasan', 30.0, FALSE, FALSE)
ON CONFLICT (code) DO NOTHING;

-- Demo Employees
INSERT INTO employees (
    id, employee_code, email, password_hash, role, full_name, phone, job_title,
    department_id, office_location_id, shift_id, manager_id, employment_status,
    join_date, date_of_birth, gender, address, emergency_contact_name, emergency_contact_phone
) VALUES
    (
        '55555555-5555-5555-5555-555555555501', 'EMP-001', 'hr@hris.local', '__SEED_PASSWORD__', 'hr_admin',
        'Siti Rahmawati', '+6281234567801', 'Head of People & HR',
        '11111111-1111-1111-1111-111111111102', '22222222-2222-2222-2222-222222222201',
        '33333333-3333-3333-3333-333333333301', NULL, 'permanent',
        '2022-01-10', '1991-05-14', 'Female', 'Jl. Kemang Raya No. 12, Jakarta Selatan',
        'Budi Rahmawan', '+6281234567901'
    ),
    (
        '55555555-5555-5555-5555-555555555502', 'EMP-002', 'manager@hris.local', '__SEED_PASSWORD__', 'manager',
        'Andi Pratama', '+6281234567802', 'Engineering Manager',
        '11111111-1111-1111-1111-111111111101', '22222222-2222-2222-2222-222222222201',
        '33333333-3333-3333-3333-333333333301', '55555555-5555-5555-5555-555555555501', 'permanent',
        '2022-06-01', '1990-08-22', 'Male', 'Jl. Tebet Barat Dalam No. 45, Jakarta Selatan',
        'Dewi Pratama', '+6281234567902'
    ),
    (
        '55555555-5555-5555-5555-555555555503', 'EMP-003', 'employee@hris.local', '__SEED_PASSWORD__', 'employee',
        'Rizky Ramadhan', '+6281234567803', 'Senior Mobile Engineer (Flutter)',
        '11111111-1111-1111-1111-111111111101', '22222222-2222-2222-2222-222222222201',
        '33333333-3333-3333-3333-333333333301', '55555555-5555-5555-5555-555555555502', 'permanent',
        '2023-03-15', '1995-11-03', 'Male', 'Jl. Gandaria Tengah III No. 8, Jakarta Selatan',
        'Hendra Ramadhan', '+6281234567903'
    ),
    (
        '55555555-5555-5555-5555-555555555504', 'EMP-004', 'nadia@hris.local', '__SEED_PASSWORD__', 'employee',
        'Nadia Kusuma', '+6281234567804', 'Rust Backend Engineer',
        '11111111-1111-1111-1111-111111111101', '22222222-2222-2222-2222-222222222201',
        '33333333-3333-3333-3333-333333333301', '55555555-5555-5555-5555-555555555502', 'permanent',
        '2023-07-01', '1996-02-19', 'Female', 'Jl. Bintaro Utama Sektor 9, Tangerang Selatan',
        'Rini Kusuma', '+6281234567904'
    ),
    (
        '55555555-5555-5555-5555-555555555505', 'EMP-005', 'dimas@hris.local', '__SEED_PASSWORD__', 'employee',
        'Dimas Saputra', '+6281234567805', 'Product Designer (UI/UX)',
        '11111111-1111-1111-1111-111111111103', '22222222-2222-2222-2222-222222222202',
        '33333333-3333-3333-3333-333333333302', '55555555-5555-5555-5555-555555555501', 'permanent',
        '2023-09-12', '1994-04-28', 'Male', 'Jl. Tubagus Ismail No. 21, Bandung',
        'Surya Saputra', '+6281234567905'
    ),
    (
        '55555555-5555-5555-5555-555555555506', 'EMP-006', 'clara@hris.local', '__SEED_PASSWORD__', 'employee',
        'Clara Wijaya', '+6281234567806', 'People Operations Specialist',
        '11111111-1111-1111-1111-111111111102', '22222222-2222-2222-2222-222222222201',
        '33333333-3333-3333-3333-333333333301', '55555555-5555-5555-5555-555555555501', 'contract',
        '2024-02-05', '1997-09-11', 'Female', 'Jl. Pluit Karang Utara No. 5, Jakarta Utara',
        'Wijaya Santoso', '+6281234567906'
    ),
    (
        '55555555-5555-5555-5555-555555555507', 'EMP-007', 'fajar@hris.local', '__SEED_PASSWORD__', 'employee',
        'Fajar Nugroho', '+6281234567807', 'Finance & Operations Analyst',
        '11111111-1111-1111-1111-111111111104', '22222222-2222-2222-2222-222222222202',
        '33333333-3333-3333-3333-333333333302', '55555555-5555-5555-5555-555555555501', 'probation',
        '2026-09-01', '1998-01-25', 'Male', 'Jl. Buah Batu No. 77, Bandung',
        'Agus Nugroho', '+6281234567907'
    )
ON CONFLICT (employee_code) DO NOTHING;

-- Seed Leave Balances for current year (2026) for all seeded employees
INSERT INTO leave_balances (employee_id, leave_type_id, year, allocated_days, used_days)
SELECT e.id, lt.id, EXTRACT(YEAR FROM CURRENT_DATE)::INT, lt.default_days_per_year,
    CASE WHEN lt.code = 'ANNUAL' AND e.employee_code = 'EMP-003' THEN 2.0 ELSE 0.0 END
FROM employees e
CROSS JOIN leave_types lt
ON CONFLICT (employee_id, leave_type_id, year) DO NOTHING;
