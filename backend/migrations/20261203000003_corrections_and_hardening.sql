-- Phase 4: Attendance Corrections & Security Hardening (SQLite / MySQL portable)

CREATE TABLE IF NOT EXISTS attendance_corrections (
    id TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    work_date TEXT NOT NULL,
    requested_clock_in TEXT,
    requested_clock_out TEXT,
    reason TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    approver_id TEXT REFERENCES employees(id),
    approved_at TEXT,
    rejection_reason TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_att_corr_emp ON attendance_corrections(employee_id, created_at);
CREATE INDEX IF NOT EXISTS idx_att_corr_status ON attendance_corrections(status);
