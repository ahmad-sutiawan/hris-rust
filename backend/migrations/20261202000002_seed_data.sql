-- Seed Initial HRIS Master Data & Demo Employees (SQLite / MySQL portable)
-- Default password for all demo accounts: password123

INSERT OR IGNORE INTO departments (id, code, name, description) VALUES
    ('11111111-1111-1111-1111-111111111101', 'ENG', 'Engineering', 'Software Engineering & Platform Infrastructure'),
    ('11111111-1111-1111-1111-111111111102', 'HRD', 'Human Resources', 'People Operations, Talent & Culture'),
    ('11111111-1111-1111-1111-111111111103', 'PRD', 'Product & Design', 'Product Management & UI/UX Design'),
    ('11111111-1111-1111-1111-111111111104', 'OPS', 'Operations', 'Business Operations & Finance');

INSERT OR IGNORE INTO office_locations (id, name, address, latitude, longitude, radius_meters, location_type, is_active) VALUES
    ('22222222-2222-2222-2222-222222222201', 'Headquarters Jakarta (SCBD)', 'Jl. Jend. Sudirman Kav. 52-53, Jakarta Selatan', -6.225014, 106.809570, 150.0, 'hq', 1),
    ('22222222-2222-2222-2222-222222222202', 'Branch Bandung (Dago)', 'Jl. Ir. H. Juanda No. 108, Bandung', -6.891480, 107.610659, 150.0, 'branch', 1),
    ('22222222-2222-2222-2222-222222222203', 'Project Site Surabaya (Tunjungan)', 'Jl. Basuki Rahmat No. 8, Surabaya', -7.262432, 112.739990, 250.0, 'project_site', 1);

INSERT OR IGNORE INTO work_shifts (id, name, start_time, end_time, late_tolerance_minutes) VALUES
    ('33333333-3333-3333-3333-333333333301', 'Regular Office (09:00 - 18:00)', '09:00:00', '18:00:00', 15),
    ('33333333-3333-3333-3333-333333333302', 'Early Shift (08:00 - 17:00)', '08:00:00', '17:00:00', 15);

INSERT OR IGNORE INTO leave_types (id, code, name, description, default_days_per_year, requires_attachment, is_paid) VALUES
    ('44444444-4444-4444-4444-444444444401', 'ANNUAL', 'Cuti Tahunan', 'Hak cuti tahunan karyawan (12 hari kerja/tahun)', 12.0, 0, 1),
    ('44444444-4444-4444-4444-444444444402', 'SICK', 'Cuti Sakit', 'Izin sakit dengan surat keterangan dokter', 12.0, 1, 1),
    ('44444444-4444-4444-4444-444444444403', 'SPECIAL', 'Izin Khusus', 'Pernikahan, kelahiran anak, kedukaan keluarga inti', 3.0, 0, 1),
    ('44444444-4444-4444-4444-444444444404', 'UNPAID', 'Cuti Di Luar Tanggungan', 'Cuti tanpa gaji dengan persetujuan atasan', 30.0, 0, 0);

INSERT OR IGNORE INTO employees (
    id, employee_code, email, password_hash, role, full_name, phone, job_title,
    department_id, office_location_id, shift_id, manager_id, employment_status,
    join_date, date_of_birth, gender, address, emergency_contact_name, emergency_contact_phone
) VALUES
    ('55555555-5555-5555-5555-555555555501', 'EMP-001', 'hr@hris.local', '__SEED_PASSWORD__', 'hr_admin',
     'Siti Rahmawati', '+6281234567801', 'Head of People & HR',
     '11111111-1111-1111-1111-111111111102', '22222222-2222-2222-2222-222222222201',
     '33333333-3333-3333-3333-333333333301', NULL, 'permanent',
     '2022-01-10', '1991-05-14', 'Female', 'Jl. Kemang Raya No. 12, Jakarta Selatan', 'Budi Rahmawan', '+6281234567901'),
    ('55555555-5555-5555-5555-555555555502', 'EMP-002', 'manager@hris.local', '__SEED_PASSWORD__', 'manager',
     'Andi Pratama', '+6281234567802', 'Engineering Manager',
     '11111111-1111-1111-1111-111111111101', '22222222-2222-2222-2222-222222222201',
     '33333333-3333-3333-3333-333333333301', '55555555-5555-5555-5555-555555555501', 'permanent',
     '2022-06-01', '1990-08-22', 'Male', 'Jl. Tebet Barat Dalam No. 45, Jakarta Selatan', 'Dewi Pratama', '+6281234567902'),
    ('55555555-5555-5555-5555-555555555503', 'EMP-003', 'employee@hris.local', '__SEED_PASSWORD__', 'employee',
     'Rizky Ramadhan', '+6281234567803', 'Senior Mobile Engineer (Flutter)',
     '11111111-1111-1111-1111-111111111101', '22222222-2222-2222-2222-222222222201',
     '33333333-3333-3333-3333-333333333301', '55555555-5555-5555-5555-555555555502', 'permanent',
     '2023-03-15', '1995-11-03', 'Male', 'Jl. Gandaria Tengah III No. 8, Jakarta Selatan', 'Hendra Ramadhan', '+6281234567903'),
    ('55555555-5555-5555-5555-555555555504', 'EMP-004', 'nadia@hris.local', '__SEED_PASSWORD__', 'employee',
     'Nadia Kusuma', '+6281234567804', 'Rust Backend Engineer',
     '11111111-1111-1111-1111-111111111101', '22222222-2222-2222-2222-222222222201',
     '33333333-3333-3333-3333-333333333301', '55555555-5555-5555-5555-555555555502', 'permanent',
     '2023-07-01', '1996-02-19', 'Female', 'Jl. Bintaro Utama Sektor 9, Tangerang Selatan', 'Rini Kusuma', '+6281234567904'),
    ('55555555-5555-5555-5555-555555555505', 'EMP-005', 'dimas@hris.local', '__SEED_PASSWORD__', 'employee',
     'Dimas Saputra', '+6281234567805', 'Product Designer (UI/UX)',
     '11111111-1111-1111-1111-111111111103', '22222222-2222-2222-2222-222222222202',
     '33333333-3333-3333-3333-333333333302', '55555555-5555-5555-5555-555555555501', 'permanent',
     '2023-09-12', '1994-04-28', 'Male', 'Jl. Tubagus Ismail No. 21, Bandung', 'Surya Saputra', '+6281234567905'),
    ('55555555-5555-5555-5555-555555555506', 'EMP-006', 'clara@hris.local', '__SEED_PASSWORD__', 'employee',
     'Clara Wijaya', '+6281234567806', 'People Operations Specialist',
     '11111111-1111-1111-1111-111111111102', '22222222-2222-2222-2222-222222222201',
     '33333333-3333-3333-3333-333333333301', '55555555-5555-5555-5555-555555555501', 'contract',
     '2024-02-05', '1997-09-11', 'Female', 'Jl. Pluit Karang Utara No. 5, Jakarta Utara', 'Wijaya Santoso', '+6281234567906'),
    ('55555555-5555-5555-5555-555555555507', 'EMP-007', 'fajar@hris.local', '__SEED_PASSWORD__', 'employee',
     'Fajar Nugroho', '+6281234567807', 'Finance & Operations Analyst',
     '11111111-1111-1111-1111-111111111104', '22222222-2222-2222-2222-222222222202',
     '33333333-3333-3333-3333-333333333302', '55555555-5555-5555-5555-555555555501', 'probation',
     '2026-09-01', '1998-01-25', 'Male', 'Jl. Buah Batu No. 77, Bandung', 'Agus Nugroho', '+6281234567907');

INSERT OR IGNORE INTO leave_balances (id, employee_id, leave_type_id, year, allocated_days, used_days)
SELECT lower(hex(randomblob(16))), e.id, lt.id, CAST(strftime('%Y', 'now') AS INTEGER), lt.default_days_per_year,
    CASE WHEN lt.code = 'ANNUAL' AND e.employee_code = 'EMP-003' THEN 2.0 ELSE 0.0 END
FROM employees e
CROSS JOIN leave_types lt;

INSERT OR IGNORE INTO payslips (
    id, employee_id, period_month, basic_salary, allowances, overtime_pay,
    pph21_tax, bpjs_kesehatan, bpjs_ketenagakerjaan, loan_deduction, net_salary
)
SELECT
    lower(hex(randomblob(16))), e.id, '2026-11',
    CASE WHEN e.role = 'hr_admin' THEN 18000000 WHEN e.role = 'manager' THEN 22000000 ELSE 12500000 END,
    2500000, 750000,
    CASE WHEN e.role = 'manager' THEN 1450000 ELSE 620000 END,
    120000, 375000, 0,
    (CASE WHEN e.role = 'hr_admin' THEN 18000000 WHEN e.role = 'manager' THEN 22000000 ELSE 12500000 END
     + 2500000 + 750000
     - CASE WHEN e.role = 'manager' THEN 1450000 ELSE 620000 END
     - 120000 - 375000)
FROM employees e;

INSERT OR IGNORE INTO kpi_targets (id, employee_id, period, title, metric_unit, target_value, actual_value, weight_percent, status)
SELECT lower(hex(randomblob(16))), e.id, 'Q4 2026', 'Ketepatan Waktu Kehadiran & Disiplin', '%', 95.0, 96.5, 30.0, 'achieved'
FROM employees e;

INSERT OR IGNORE INTO kpi_targets (id, employee_id, period, title, metric_unit, target_value, actual_value, weight_percent, status)
SELECT lower(hex(randomblob(16))), e.id, 'Q4 2026', 'Penyelesaian Deliverable Sprint / Proyek', '%', 100.0, 88.0, 45.0, 'on_track'
FROM employees e;

INSERT OR IGNORE INTO announcements (id, title, category, content, is_pinned, published_by) VALUES
    ('77777777-7777-7777-7777-777777777701',
     'Kebijakan Absensi Biometrik & Keamanan Perangkat', 'policy',
     'Mulai bulan ini, seluruh absensi Clock In & Clock Out menggunakan verifikasi liveness aktif (kedipan mata, gerakan kepala, dan senyum) serta penguncian 1 perangkat per akun. Hubungi HRD jika mengganti HP baru.',
     1, '55555555-5555-5555-5555-555555555501'),
    ('77777777-7777-7777-7777-777777777702',
     'Jadwal Libur Nasional & Cuti Bersama Akhir Tahun 2026', 'holiday',
     'Pengajuan cuti tahunan untuk periode libur akhir tahun diharapkan sudah dikirim maksimal 7 hari sebelum tanggal cuti melalui menu Cuti di aplikasi mobile HRIS.',
     0, '55555555-5555-5555-5555-555555555501');
