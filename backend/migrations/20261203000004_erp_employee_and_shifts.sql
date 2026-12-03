-- Phase 5: Enterprise ERP Employee Master Data & Advanced Shift/Roster Management
-- Portable ANSI SQL (SQLite -> MySQL 8 ready)

-- 1. Enrich work_shifts with full ERP shift attributes
ALTER TABLE work_shifts ADD COLUMN code TEXT NOT NULL DEFAULT 'REG';
ALTER TABLE work_shifts ADD COLUMN break_minutes INTEGER NOT NULL DEFAULT 60;
ALTER TABLE work_shifts ADD COLUMN early_leave_tolerance_minutes INTEGER NOT NULL DEFAULT 0;
ALTER TABLE work_shifts ADD COLUMN is_overnight INTEGER NOT NULL DEFAULT 0;
ALTER TABLE work_shifts ADD COLUMN work_days TEXT NOT NULL DEFAULT '1,2,3,4,5'; -- ISO weekday 1=Mon..7=Sun
ALTER TABLE work_shifts ADD COLUMN color_hex TEXT NOT NULL DEFAULT '#0070F2';
ALTER TABLE work_shifts ADD COLUMN description TEXT;
ALTER TABLE work_shifts ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1;

UPDATE work_shifts SET code = 'SHF-REG', color_hex = '#0070F2', break_minutes = 60, work_days = '1,2,3,4,5'
WHERE id = '33333333-3333-3333-3333-333333333301';

UPDATE work_shifts SET code = 'SHF-EAR', color_hex = '#107E3E', break_minutes = 60, work_days = '1,2,3,4,5'
WHERE id = '33333333-3333-3333-3333-333333333302';

INSERT OR IGNORE INTO work_shifts (
    id, code, name, start_time, end_time, break_minutes,
    late_tolerance_minutes, early_leave_tolerance_minutes, is_overnight,
    work_days, color_hex, description, is_active
) VALUES
    ('33333333-3333-3333-3333-333333333303', 'SHF-AFT', 'Middle / Afternoon (14:00 - 22:00)', '14:00:00', '22:00:00', 60, 10, 0, 0, '1,2,3,4,5,6', '#E9730C', 'Shift sore operasional & layanan pelanggan', 1),
    ('33333333-3333-3333-3333-333333333304', 'SHF-NGT', 'Night Ops Overnight (22:00 - 06:00)', '22:00:00', '06:00:00', 60, 10, 0, 1, '1,2,3,4,5,6,7', '#5D36FF', 'Shift malam lintas hari (infra & keamanan)', 1);

-- 2. Enrich employees with complete SAP HRIS Master Data fields
ALTER TABLE employees ADD COLUMN national_id TEXT;              -- NIK KTP (16 digit)
ALTER TABLE employees ADD COLUMN npwp TEXT;                     -- Nomor NPWP
ALTER TABLE employees ADD COLUMN place_of_birth TEXT;
ALTER TABLE employees ADD COLUMN marital_status TEXT DEFAULT 'Single';
ALTER TABLE employees ADD COLUMN religion TEXT;
ALTER TABLE employees ADD COLUMN blood_type TEXT;
ALTER TABLE employees ADD COLUMN job_level TEXT NOT NULL DEFAULT 'Staff';
ALTER TABLE employees ADD COLUMN contract_end_date TEXT;
ALTER TABLE employees ADD COLUMN emergency_contact_relation TEXT;
ALTER TABLE employees ADD COLUMN basic_salary REAL NOT NULL DEFAULT 12500000.0;
ALTER TABLE employees ADD COLUMN fixed_allowance REAL NOT NULL DEFAULT 2500000.0;
ALTER TABLE employees ADD COLUMN ptkp_status TEXT NOT NULL DEFAULT 'TK/0';
ALTER TABLE employees ADD COLUMN bank_name TEXT DEFAULT 'BCA';
ALTER TABLE employees ADD COLUMN bank_account_number TEXT;
ALTER TABLE employees ADD COLUMN bank_account_holder TEXT;
ALTER TABLE employees ADD COLUMN bpjs_kesehatan_no TEXT;
ALTER TABLE employees ADD COLUMN bpjs_tk_no TEXT;

-- Populate realistic ERP master data for seeded employees
UPDATE employees
SET national_id = '3174011005910001', npwp = '09.254.294.3-012.000',
    place_of_birth = 'Jakarta', marital_status = 'Married', religion = 'Islam', blood_type = 'O',
    job_level = 'Head / VP', ptkp_status = 'K/1', basic_salary = 18000000, fixed_allowance = 3500000,
    bank_name = 'BCA', bank_account_number = '5240981101', bank_account_holder = 'Siti Rahmawati',
    bpjs_kesehatan_no = '000145892011', bpjs_tk_no = '22019485001', emergency_contact_relation = 'Suami'
WHERE id = '55555555-5555-5555-5555-555555555501';

UPDATE employees
SET national_id = '3174042208900002', npwp = '08.112.883.1-015.000',
    place_of_birth = 'Surabaya', marital_status = 'Married', religion = 'Islam', blood_type = 'A',
    job_level = 'Manager', ptkp_status = 'K/2', basic_salary = 22000000, fixed_allowance = 4000000,
    bank_name = 'Mandiri', bank_account_number = '1240009871123', bank_account_holder = 'Andi Pratama',
    bpjs_kesehatan_no = '000145892012', bpjs_tk_no = '22019485002', emergency_contact_relation = 'Istri'
WHERE id = '55555555-5555-5555-5555-555555555502';

UPDATE employees
SET national_id = '3174050311950003', npwp = '09.771.342.8-018.000',
    place_of_birth = 'Bandung', marital_status = 'Single', religion = 'Islam', blood_type = 'B',
    job_level = 'Senior Staff', ptkp_status = 'TK/0', basic_salary = 14500000, fixed_allowance = 2500000,
    bank_name = 'BCA', bank_account_number = '5240981103', bank_account_holder = 'Rizky Ramadhan',
    bpjs_kesehatan_no = '000145892013', bpjs_tk_no = '22019485003', emergency_contact_relation = 'Ayah'
WHERE id = '55555555-5555-5555-5555-555555555503';

UPDATE employees
SET national_id = '3674031902960004', npwp = '09.882.119.4-411.000',
    place_of_birth = 'Yogyakarta', marital_status = 'Single', religion = 'Islam', blood_type = 'AB',
    job_level = 'Senior Staff', ptkp_status = 'TK/0', basic_salary = 15000000, fixed_allowance = 2500000,
    bank_name = 'BNI', bank_account_number = '0448912004', bank_account_holder = 'Nadia Kusuma',
    bpjs_kesehatan_no = '000145892014', bpjs_tk_no = '22019485004', emergency_contact_relation = 'Ibu'
WHERE id = '55555555-5555-5555-5555-555555555504';

UPDATE employees
SET national_id = '3273072804940005', place_of_birth = 'Bandung', marital_status = 'Married',
    religion = 'Kristen', blood_type = 'O', job_level = 'Staff', ptkp_status = 'K/0',
    basic_salary = 12000000, fixed_allowance = 2000000, bank_name = 'BCA',
    bank_account_number = '7770192835', bank_account_holder = 'Dimas Saputra',
    bpjs_kesehatan_no = '000145892015', bpjs_tk_no = '22019485005', emergency_contact_relation = 'Ayah'
WHERE id = '55555555-5555-5555-5555-555555555505';

UPDATE employees
SET national_id = '3172011109970006', place_of_birth = 'Medan', marital_status = 'Single',
    religion = 'Katolik', blood_type = 'A', job_level = 'Staff', ptkp_status = 'TK/0',
    contract_end_date = '2027-02-05', basic_salary = 10500000, fixed_allowance = 1800000,
    bank_name = 'BCA', bank_account_number = '6019283746', bank_account_holder = 'Clara Wijaya',
    bpjs_kesehatan_no = '000145892016', bpjs_tk_no = '22019485006', emergency_contact_relation = 'Ayah'
WHERE id = '55555555-5555-5555-5555-555555555506';

UPDATE employees
SET national_id = '3273122501980007', place_of_birth = 'Semarang', marital_status = 'Single',
    religion = 'Islam', blood_type = 'B', job_level = 'Junior Staff', ptkp_status = 'TK/0',
    contract_end_date = '2026-12-31', basic_salary = 9000000, fixed_allowance = 1500000,
    bank_name = 'BRI', bank_account_number = '002101092837507', bank_account_holder = 'Fajar Nugroho',
    bpjs_kesehatan_no = '000145892017', bpjs_tk_no = '22019485007', emergency_contact_relation = 'Ayah'
WHERE id = '55555555-5555-5555-5555-555555555507';
