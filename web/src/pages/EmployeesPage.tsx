import React, { useEffect, useState } from 'react';
import {
  Edit2,
  KeyRound,
  Plus,
  Power,
  Search,
  Smartphone,
  Users,
  X,
} from 'lucide-react';
import { apiFetch } from '../lib/api';

interface AdminEmployeeRow {
  id: string;
  employee_code: string;
  email: string;
  role: string;
  full_name: string;
  national_id: string | null;
  npwp: string | null;
  gender: string | null;
  place_of_birth: string | null;
  date_of_birth: string | null;
  marital_status: string | null;
  religion: string | null;
  blood_type: string | null;
  phone: string | null;
  address: string | null;
  emergency_contact_name: string | null;
  emergency_contact_relation: string | null;
  emergency_contact_phone: string | null;
  job_title: string;
  job_level: string;
  department_id: string;
  department_name: string;
  office_location_id: string;
  office_name: string;
  shift_id: string;
  shift_code: string;
  shift_name: string;
  manager_id: string | null;
  manager_name: string | null;
  employment_status: string;
  join_date: string;
  contract_end_date: string | null;
  basic_salary: number;
  fixed_allowance: number;
  ptkp_status: string;
  bank_name: string | null;
  bank_account_number: string | null;
  bank_account_holder: string | null;
  bpjs_kesehatan_no: string | null;
  bpjs_tk_no: string | null;
  bound_device_name: string | null;
  is_active: boolean;
}

interface OptionItem {
  id: string;
  code?: string;
  name: string;
}

const fmtIdr = (v: number) =>
  new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    maximumFractionDigits: 0,
  }).format(v);

export function EmployeesPage({ isHrAdmin }: { isHrAdmin: boolean }) {
  const [employees, setEmployees] = useState<AdminEmployeeRow[]>([]);
  const [search, setSearch] = useState('');
  const [deptFilter, setDeptFilter] = useState('');
  const [shiftFilter, setShiftFilter] = useState('');
  const [statusFilter, setStatusFilter] = useState<'all' | 'active' | 'inactive'>('all');

  const [departments, setDepartments] = useState<OptionItem[]>([]);
  const [offices, setOffices] = useState<OptionItem[]>([]);
  const [shifts, setShifts] = useState<OptionItem[]>([]);
  const [message, setMessage] = useState<string | null>(null);

  const [showModal, setShowModal] = useState(false);
  const [modalTab, setModalTab] = useState<'personal' | 'employment' | 'payroll' | 'security'>('personal');
  const [editingEmp, setEditingEmp] = useState<AdminEmployeeRow | null>(null);
  const [resetPw, setResetPw] = useState('');

  const emptyForm = {
    employee_code: '',
    email: '',
    password: 'password123',
    role: 'employee',
    full_name: '',
    national_id: '',
    npwp: '',
    gender: 'Male',
    place_of_birth: '',
    date_of_birth: '1995-01-01',
    marital_status: 'Single',
    religion: 'Islam',
    blood_type: 'O',
    phone: '',
    address: '',
    emergency_contact_name: '',
    emergency_contact_relation: 'Keluarga',
    emergency_contact_phone: '',
    job_title: '',
    job_level: 'Staff',
    department_id: '',
    office_location_id: '',
    shift_id: '',
    manager_id: '',
    employment_status: 'permanent',
    join_date: new Date().toISOString().slice(0, 10),
    contract_end_date: '',
    basic_salary: 12000000,
    fixed_allowance: 2000000,
    ptkp_status: 'TK/0',
    bank_name: 'BCA',
    bank_account_number: '',
    bank_account_holder: '',
    bpjs_kesehatan_no: '',
    bpjs_tk_no: '',
  };

  const [form, setForm] = useState(emptyForm);

  async function load() {
    const res = await apiFetch<AdminEmployeeRow[]>('/api/v1/admin/employees');
    setEmployees(res);
  }

  async function loadMasterData() {
    const [d, o, s] = await Promise.all([
      apiFetch<OptionItem[]>('/api/v1/employees/departments'),
      apiFetch<OptionItem[]>('/api/v1/attendance/offices'),
      apiFetch<OptionItem[]>('/api/v1/admin/shifts'),
    ]);
    setDepartments(d);
    setOffices(o);
    setShifts(s);
  }

  useEffect(() => {
    load();
    loadMasterData();
  }, []);

  function openCreate() {
    setEditingEmp(null);
    setModalTab('personal');
    setForm({
      ...emptyForm,
      employee_code: `EMP-00${employees.length + 1}`,
      department_id: departments[0]?.id ?? '',
      office_location_id: offices[0]?.id ?? '',
      shift_id: shifts[0]?.id ?? '',
    });
    setShowModal(true);
  }

  function openEdit(emp: AdminEmployeeRow) {
    setEditingEmp(emp);
    setModalTab('personal');
    setResetPw('');
    setForm({
      employee_code: emp.employee_code,
      email: emp.email,
      password: 'password123',
      role: emp.role,
      full_name: emp.full_name,
      national_id: emp.national_id ?? '',
      npwp: emp.npwp ?? '',
      gender: emp.gender ?? 'Male',
      place_of_birth: emp.place_of_birth ?? '',
      date_of_birth: emp.date_of_birth ?? '',
      marital_status: emp.marital_status ?? 'Single',
      religion: emp.religion ?? 'Islam',
      blood_type: emp.blood_type ?? 'O',
      phone: emp.phone ?? '',
      address: emp.address ?? '',
      emergency_contact_name: emp.emergency_contact_name ?? '',
      emergency_contact_relation: emp.emergency_contact_relation ?? '',
      emergency_contact_phone: emp.emergency_contact_phone ?? '',
      job_title: emp.job_title,
      job_level: emp.job_level,
      department_id: emp.department_id,
      office_location_id: emp.office_location_id,
      shift_id: emp.shift_id,
      manager_id: emp.manager_id ?? '',
      employment_status: emp.employment_status,
      join_date: emp.join_date,
      contract_end_date: emp.contract_end_date ?? '',
      basic_salary: emp.basic_salary,
      fixed_allowance: emp.fixed_allowance,
      ptkp_status: emp.ptkp_status,
      bank_name: emp.bank_name ?? 'BCA',
      bank_account_number: emp.bank_account_number ?? '',
      bank_account_holder: emp.bank_account_holder ?? emp.full_name,
      bpjs_kesehatan_no: emp.bpjs_kesehatan_no ?? '',
      bpjs_tk_no: emp.bpjs_tk_no ?? '',
    });
    setShowModal(true);
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    try {
      if (editingEmp) {
        await apiFetch(`/api/v1/admin/employees/${editingEmp.id}`, {
          method: 'PUT',
          body: JSON.stringify(form),
        });
        setMessage(`Master Data [${editingEmp.employee_code}] ${form.full_name} berhasil disimpan.`);
      } else {
        await apiFetch('/api/v1/admin/employees', {
          method: 'POST',
          body: JSON.stringify(form),
        });
        setMessage(`Karyawan baru [${form.employee_code}] ${form.full_name} berhasil dibuat.`);
      }
      setShowModal(false);
      await load();
    } catch (err) {
      alert(err instanceof Error ? err.message : 'Gagal menyimpan master data karyawan');
    }
  }

  async function handleToggleActive(emp: AdminEmployeeRow) {
    const target = !emp.is_active;
    if (!confirm(`${target ? 'Aktifkan' : 'Nonaktifkan'} akun ${emp.full_name}?`)) return;
    await apiFetch(`/api/v1/admin/employees/${emp.id}/status`, {
      method: 'PUT',
      body: JSON.stringify({ is_active: target }),
    });
    setMessage(`Status ${emp.full_name} diubah ke ${target ? 'ACTIVE' : 'INACTIVE'}.`);
    await load();
  }

  async function handleResetDevice(emp: AdminEmployeeRow) {
    if (!confirm(`Reset penguncian perangkat (Device Binding) untuk ${emp.full_name}?`)) return;
    await apiFetch(`/api/v1/employees/${emp.id}/reset-device`, { method: 'POST' });
    setMessage(`Device Binding ${emp.full_name} berhasil direset.`);
    await load();
  }

  async function handleResetPassword() {
    if (!editingEmp) return;
    if (resetPw.trim().length < 8) {
      alert('Password baru minimal 8 karakter.');
      return;
    }
    await apiFetch(`/api/v1/admin/employees/${editingEmp.id}/reset-password`, {
      method: 'POST',
      body: JSON.stringify({ new_password: resetPw.trim() }),
    });
    setResetPw('');
    setMessage(`Password untuk ${editingEmp.full_name} berhasil direset.`);
  }

  const filtered = employees.filter((e) => {
    if (deptFilter && e.department_id !== deptFilter) return false;
    if (shiftFilter && e.shift_id !== shiftFilter) return false;
    if (statusFilter === 'active' && !e.is_active) return false;
    if (statusFilter === 'inactive' && e.is_active) return false;
    if (search.trim()) {
      const q = search.toLowerCase();
      return (
        e.full_name.toLowerCase().includes(q) ||
        e.employee_code.toLowerCase().includes(q) ||
        e.job_title.toLowerCase().includes(q) ||
        e.email.toLowerCase().includes(q) ||
        (e.national_id ?? '').includes(q)
      );
    }
    return true;
  });

  return (
    <div className="space-y-3">
      {/* Top ERP Toolbar */}
      <div className="erp-panel px-3.5 py-2 flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <Users className="w-4 h-4 text-[#0070F2]" />
          <div>
            <h2 className="text-[13px] font-bold uppercase tracking-wide text-slate-900 dark:text-white">
              EMPLOYEE MASTER DATA REGISTRY
            </h2>
            <p className="text-[10.5px] text-slate-500">
              Data induk kepegawaian, identitas pajak/BPJS, penempatan shift, kompensasi, dan keamanan perangkat ({filtered.length}/{employees.length})
            </p>
          </div>
        </div>
        {isHrAdmin && (
          <button onClick={openCreate} className="erp-btn-primary">
            <Plus className="w-3.5 h-3.5" />
            New Employee Master
          </button>
        )}
      </div>

      {message && (
        <div className="erp-panel px-3 py-1.5 border-l-4 border-l-emerald-600 flex items-center justify-between text-[11px] text-emerald-800 dark:text-emerald-300">
          <span>{message}</span>
          <button onClick={() => setMessage(null)}>
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      )}

      {/* Filter Bar */}
      <div className="erp-panel p-2.5 flex flex-wrap items-center gap-2">
        <div className="relative flex-1 min-w-[220px]">
          <Search className="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-2" />
          <input
            type="text"
            placeholder="Filter NIK, Nama, KTP, Email, Jabatan..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            className="erp-input pl-8"
          />
        </div>
        <select
          value={deptFilter}
          onChange={(e) => setDeptFilter(e.target.value)}
          className="erp-input w-44"
        >
          <option value="">Semua Departemen</option>
          {departments.map((d) => (
            <option key={d.id} value={d.id}>
              {d.name}
            </option>
          ))}
        </select>
        <select
          value={shiftFilter}
          onChange={(e) => setShiftFilter(e.target.value)}
          className="erp-input w-44"
        >
          <option value="">Semua Default Shift</option>
          {shifts.map((s) => (
            <option key={s.id} value={s.id}>
              {s.code ? `[${s.code}] ` : ''}{s.name}
            </option>
          ))}
        </select>
        <select
          value={statusFilter}
          onChange={(e) => setStatusFilter(e.target.value as 'all' | 'active' | 'inactive')}
          className="erp-input w-36"
        >
          <option value="all">Semua Status</option>
          <option value="active">Active Only</option>
          <option value="inactive">Inactive Only</option>
        </select>
      </div>

      {/* Dense SAP B1 Master Data Grid */}
      <div className="erp-panel overflow-hidden">
        <div className="overflow-x-auto">
          <table className="w-full border-collapse">
            <thead>
              <tr>
                <th className="erp-th text-left">NIK</th>
                <th className="erp-th text-left">Nama Lengkap & KTP</th>
                <th className="erp-th text-left">Jabatan & Level</th>
                <th className="erp-th text-left">Dept & Kantor</th>
                <th className="erp-th text-center">Shift</th>
                <th className="erp-th text-center">PTKP</th>
                <th className="erp-th text-right">Gaji Pokok</th>
                <th className="erp-th text-left">Bank / BPJS</th>
                <th className="erp-th text-center">Device</th>
                <th className="erp-th text-center">Status</th>
                {isHrAdmin && <th className="erp-th text-right">Kontrol</th>}
              </tr>
            </thead>
            <tbody>
              {filtered.map((e) => (
                <tr
                  key={e.id}
                  onDoubleClick={() => isHrAdmin && openEdit(e)}
                  className={`hover:bg-blue-50/40 dark:hover:bg-slate-800/50 ${
                    !e.is_active ? 'opacity-55' : ''
                  }`}
                >
                  <td className="erp-td font-mono font-bold text-[#0070F2] dark:text-sky-400 whitespace-nowrap">
                    {e.employee_code}
                  </td>
                  <td className="erp-td">
                    <div className="font-semibold flex items-center gap-1.5">
                      {e.full_name}
                      <span className="font-mono text-[9.5px] px-1 bg-slate-200 dark:bg-slate-800 rounded-[2px] uppercase">
                        {e.role}
                      </span>
                    </div>
                    <div className="text-[10px] text-slate-500 font-mono">
                      KTP: {e.national_id ?? '-'} • {e.email}
                    </div>
                  </td>
                  <td className="erp-td">
                    <div className="font-medium">{e.job_title}</div>
                    <div className="text-[10px] text-slate-500">
                      {e.job_level} {e.manager_name ? `• Mgr: ${e.manager_name}` : ''}
                    </div>
                  </td>
                  <td className="erp-td">
                    <div className="font-medium">{e.department_name}</div>
                    <div className="text-[10px] text-slate-500">{e.office_name}</div>
                  </td>
                  <td className="erp-td text-center">
                    <span className="erp-badge bg-blue-50 dark:bg-blue-950/70 border-blue-300 dark:border-blue-800 text-[#0070F2] dark:text-sky-300 font-mono">
                      {e.shift_code}
                    </span>
                  </td>
                  <td className="erp-td text-center font-mono font-semibold">{e.ptkp_status}</td>
                  <td className="erp-td text-right font-mono tabular-nums font-semibold">
                    {fmtIdr(e.basic_salary)}
                  </td>
                  <td className="erp-td text-[10.5px] font-mono">
                    <div>{e.bank_name ?? '-'}: {e.bank_account_number ?? '-'}</div>
                    <div className="text-slate-400">BPJS: {e.bpjs_kesehatan_no ?? '-'}</div>
                  </td>
                  <td className="erp-td text-center">
                    {e.bound_device_name ? (
                      <span
                        title={e.bound_device_name}
                        className="erp-badge bg-emerald-50 dark:bg-emerald-950 border-emerald-300 text-emerald-700 dark:text-emerald-300"
                      >
                        LOCKED
                      </span>
                    ) : (
                      <span className="text-[10px] text-slate-400">FREE</span>
                    )}
                  </td>
                  <td className="erp-td text-center">
                    <span
                      className={`erp-badge ${
                        e.is_active
                          ? 'bg-emerald-50 border-emerald-300 text-emerald-700'
                          : 'bg-rose-50 border-rose-300 text-rose-700'
                      }`}
                    >
                      {e.is_active ? e.employment_status : 'INACTIVE'}
                    </span>
                  </td>
                  {isHrAdmin && (
                    <td className="erp-td text-right whitespace-nowrap">
                      <div className="inline-flex gap-1">
                        <button
                          onClick={() => openEdit(e)}
                          title="Buka Master Data Lengkap"
                          className="erp-btn-secondary h-6 px-2"
                        >
                          <Edit2 className="w-3 h-3" />
                        </button>
                        <button
                          onClick={() => handleResetDevice(e)}
                          title="Reset Device Binding"
                          className="erp-btn-secondary h-6 px-2 text-amber-600"
                        >
                          <Smartphone className="w-3 h-3" />
                        </button>
                        <button
                          onClick={() => handleToggleActive(e)}
                          title={e.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                          className="erp-btn-danger h-6 px-2"
                        >
                          <Power className="w-3 h-3" />
                        </button>
                      </div>
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {/* SAP B1 4-TAB EMPLOYEE MASTER DATA WINDOW */}
      {showModal && (
        <div className="fixed inset-0 bg-black/55 flex items-center justify-center p-4 z-50">
          <div className="erp-panel w-full max-w-4xl max-h-[92vh] flex flex-col overflow-hidden shadow-2xl">
            <div className="h-1 bg-gradient-to-r from-[#0070F2] to-[#E79F00]" />
            <div className="erp-panel-header">
              <span className="erp-panel-title">
                {editingEmp
                  ? `EMPLOYEE MASTER DATA — [${editingEmp.employee_code}] ${editingEmp.full_name}`
                  : 'CREATE NEW EMPLOYEE MASTER DATA'}
              </span>
              <button onClick={() => setShowModal(false)}>
                <X className="w-4 h-4" />
              </button>
            </div>

            {/* 4 SAP Folder Tabs */}
            <div className="px-4 pt-2.5 bg-slate-100 dark:bg-slate-900 border-b border-slate-300 dark:border-slate-700 flex gap-1">
              {[
                { k: 'personal', l: '1. Identitas & Pribadi' },
                { k: 'employment', l: '2. Penempatan, Shift & Kontrak' },
                { k: 'payroll', l: '3. Gaji, PTKP, Bank & BPJS' },
                ...(editingEmp ? [{ k: 'security', l: '4. Keamanan & Reset Kredensial' }] : []),
              ].map((t) => (
                <button
                  type="button"
                  key={t.k}
                  onClick={() =>
                    setModalTab(t.k as 'personal' | 'employment' | 'payroll' | 'security')
                  }
                  className={`px-3 py-1.5 text-[11px] font-bold uppercase tracking-wider border-t border-x rounded-t-[2px] -mb-px ${
                    modalTab === t.k
                      ? 'bg-white dark:bg-[#121A26] border-slate-300 dark:border-slate-700 text-[#0070F2] border-t-2 border-t-[#0070F2]'
                      : 'bg-slate-200/70 dark:bg-slate-800 border-transparent text-slate-600 dark:text-slate-400'
                  }`}
                >
                  {t.l}
                </button>
              ))}
            </div>

            <form onSubmit={handleSubmit} className="flex-1 overflow-y-auto p-4 space-y-4">
              {modalTab === 'personal' && (
                <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                  <div>
                    <label className="erp-label">NIK Karyawan *</label>
                    <input
                      required
                      disabled={!!editingEmp}
                      value={form.employee_code}
                      onChange={(e) => setForm({ ...form, employee_code: e.target.value })}
                      className="erp-input font-mono disabled:bg-slate-100"
                    />
                  </div>
                  <div className="md:col-span-2">
                    <label className="erp-label">Nama Lengkap Sesuai KTP *</label>
                    <input
                      required
                      value={form.full_name}
                      onChange={(e) => setForm({ ...form, full_name: e.target.value })}
                      className="erp-input"
                    />
                  </div>
                  <div>
                    <label className="erp-label">NIK KTP (16 Digit)</label>
                    <input
                      maxLength={16}
                      value={form.national_id}
                      onChange={(e) => setForm({ ...form, national_id: e.target.value })}
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Nomor NPWP</label>
                    <input
                      value={form.npwp}
                      onChange={(e) => setForm({ ...form, npwp: e.target.value })}
                      placeholder="00.000.000.0-000.000"
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Email Korporat *</label>
                    <input
                      type="email"
                      required
                      value={form.email}
                      onChange={(e) => setForm({ ...form, email: e.target.value })}
                      className="erp-input"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Tempat Lahir</label>
                    <input
                      value={form.place_of_birth}
                      onChange={(e) => setForm({ ...form, place_of_birth: e.target.value })}
                      className="erp-input"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Tanggal Lahir</label>
                    <input
                      type="date"
                      value={form.date_of_birth}
                      onChange={(e) => setForm({ ...form, date_of_birth: e.target.value })}
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Jenis Kelamin</label>
                    <select
                      value={form.gender}
                      onChange={(e) => setForm({ ...form, gender: e.target.value })}
                      className="erp-input"
                    >
                      <option value="Male">Laki-laki (Male)</option>
                      <option value="Female">Perempuan (Female)</option>
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Status Pernikahan</label>
                    <select
                      value={form.marital_status}
                      onChange={(e) => setForm({ ...form, marital_status: e.target.value })}
                      className="erp-input"
                    >
                      <option value="Single">Belum Menikah (Single)</option>
                      <option value="Married">Menikah (Married)</option>
                      <option value="Divorced">Cerai</option>
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Agama</label>
                    <select
                      value={form.religion}
                      onChange={(e) => setForm({ ...form, religion: e.target.value })}
                      className="erp-input"
                    >
                      <option value="Islam">Islam</option>
                      <option value="Kristen">Kristen Protestan</option>
                      <option value="Katolik">Katolik</option>
                      <option value="Hindu">Hindu</option>
                      <option value="Buddha">Buddha</option>
                      <option value="Konghucu">Konghucu</option>
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Golongan Darah</label>
                    <select
                      value={form.blood_type}
                      onChange={(e) => setForm({ ...form, blood_type: e.target.value })}
                      className="erp-input"
                    >
                      <option value="O">O</option>
                      <option value="A">A</option>
                      <option value="B">B</option>
                      <option value="AB">AB</option>
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">No. Telepon / WhatsApp</label>
                    <input
                      value={form.phone}
                      onChange={(e) => setForm({ ...form, phone: e.target.value })}
                      className="erp-input font-mono"
                    />
                  </div>
                  <div className="md:col-span-2">
                    <label className="erp-label">Alamat Domisili / KTP</label>
                    <input
                      value={form.address}
                      onChange={(e) => setForm({ ...form, address: e.target.value })}
                      className="erp-input"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Nama Kontak Darurat</label>
                    <input
                      value={form.emergency_contact_name}
                      onChange={(e) =>
                        setForm({ ...form, emergency_contact_name: e.target.value })
                      }
                      className="erp-input"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Hubungan Kontak Darurat</label>
                    <input
                      value={form.emergency_contact_relation}
                      onChange={(e) =>
                        setForm({ ...form, emergency_contact_relation: e.target.value })
                      }
                      placeholder="Suami / Istri / Orang Tua"
                      className="erp-input"
                    />
                  </div>
                  <div>
                    <label className="erp-label">No. Telp Kontak Darurat</label>
                    <input
                      value={form.emergency_contact_phone}
                      onChange={(e) =>
                        setForm({ ...form, emergency_contact_phone: e.target.value })
                      }
                      className="erp-input font-mono"
                    />
                  </div>
                </div>
              )}

              {modalTab === 'employment' && (
                <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                  <div>
                    <label className="erp-label">Departemen *</label>
                    <select
                      value={form.department_id}
                      onChange={(e) => setForm({ ...form, department_id: e.target.value })}
                      className="erp-input"
                    >
                      {departments.map((d) => (
                        <option key={d.id} value={d.id}>
                          {d.name}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Lokasi Kantor Utama (Geofence) *</label>
                    <select
                      value={form.office_location_id}
                      onChange={(e) => setForm({ ...form, office_location_id: e.target.value })}
                      className="erp-input"
                    >
                      {offices.map((o) => (
                        <option key={o.id} value={o.id}>
                          {o.name}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="erp-label text-[#0070F2]">Shift Kerja Default *</label>
                    <select
                      value={form.shift_id}
                      onChange={(e) => setForm({ ...form, shift_id: e.target.value })}
                      className="erp-input border-[#0070F2]"
                    >
                      {shifts.map((s) => (
                        <option key={s.id} value={s.id}>
                          {s.code ? `[${s.code}] ` : ''}{s.name}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Jabatan (Job Title) *</label>
                    <input
                      required
                      value={form.job_title}
                      onChange={(e) => setForm({ ...form, job_title: e.target.value })}
                      className="erp-input"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Job Level / Grade</label>
                    <select
                      value={form.job_level}
                      onChange={(e) => setForm({ ...form, job_level: e.target.value })}
                      className="erp-input"
                    >
                      <option value="Intern">Intern</option>
                      <option value="Junior Staff">Junior Staff</option>
                      <option value="Staff">Staff</option>
                      <option value="Senior Staff">Senior Staff</option>
                      <option value="Supervisor">Supervisor / Lead</option>
                      <option value="Manager">Manager</option>
                      <option value="Head / VP">Head / VP</option>
                      <option value="Director">Director / C-Level</option>
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Atasan Langsung (Line Manager)</label>
                    <select
                      value={form.manager_id}
                      onChange={(e) => setForm({ ...form, manager_id: e.target.value })}
                      className="erp-input"
                    >
                      <option value="">-- Tanpa Atasan Langsung --</option>
                      {employees
                        .filter((m) => m.id !== editingEmp?.id)
                        .map((m) => (
                          <option key={m.id} value={m.id}>
                            [{m.employee_code}] {m.full_name} ({m.job_title})
                          </option>
                        ))}
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Status Kepegawaian</label>
                    <select
                      value={form.employment_status}
                      onChange={(e) => setForm({ ...form, employment_status: e.target.value })}
                      className="erp-input"
                    >
                      <option value="permanent">PKWTT / Permanent</option>
                      <option value="contract">PKWT / Contract</option>
                      <option value="probation">Probation</option>
                      <option value="intern">Internship</option>
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Tanggal Bergabung (Join Date) *</label>
                    <input
                      type="date"
                      required
                      value={form.join_date}
                      onChange={(e) => setForm({ ...form, join_date: e.target.value })}
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Tanggal Berakhir Kontrak (PKWT)</label>
                    <input
                      type="date"
                      value={form.contract_end_date}
                      onChange={(e) => setForm({ ...form, contract_end_date: e.target.value })}
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Role Otorisasi Sistem</label>
                    <select
                      value={form.role}
                      onChange={(e) => setForm({ ...form, role: e.target.value })}
                      className="erp-input"
                    >
                      <option value="employee">EMPLOYEE (Mobile Self-Service)</option>
                      <option value="manager">MANAGER (Approval & Team Monitor)</option>
                      <option value="hr_admin">HR_ADMIN (Full ERP Control)</option>
                    </select>
                  </div>
                  {!editingEmp && (
                    <div className="md:col-span-2">
                      <label className="erp-label">Password Awal Login (Min. 8 Karakter) *</label>
                      <input
                        type="password"
                        required
                        value={form.password}
                        onChange={(e) => setForm({ ...form, password: e.target.value })}
                        className="erp-input"
                      />
                    </div>
                  )}
                </div>
              )}

              {modalTab === 'payroll' && (
                <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                  <div>
                    <label className="erp-label">Gaji Pokok Bulanan (IDR)</label>
                    <input
                      type="number"
                      min={0}
                      value={form.basic_salary}
                      onChange={(e) =>
                        setForm({ ...form, basic_salary: Number(e.target.value) })
                      }
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Tunjangan Tetap (IDR)</label>
                    <input
                      type="number"
                      min={0}
                      value={form.fixed_allowance}
                      onChange={(e) =>
                        setForm({ ...form, fixed_allowance: Number(e.target.value) })
                      }
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Status Pajak PTKP (PPh 21)</label>
                    <select
                      value={form.ptkp_status}
                      onChange={(e) => setForm({ ...form, ptkp_status: e.target.value })}
                      className="erp-input font-mono"
                    >
                      <option value="TK/0">TK/0 — Tidak Kawin, 0 Tanggungan</option>
                      <option value="TK/1">TK/1 — Tidak Kawin, 1 Tanggungan</option>
                      <option value="TK/2">TK/2 — Tidak Kawin, 2 Tanggungan</option>
                      <option value="K/0">K/0 — Kawin, 0 Tanggungan</option>
                      <option value="K/1">K/1 — Kawin, 1 Tanggungan</option>
                      <option value="K/2">K/2 — Kawin, 2 Tanggungan</option>
                      <option value="K/3">K/3 — Kawin, 3 Tanggungan</option>
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Nama Bank Payroll</label>
                    <select
                      value={form.bank_name}
                      onChange={(e) => setForm({ ...form, bank_name: e.target.value })}
                      className="erp-input"
                    >
                      <option value="BCA">BCA</option>
                      <option value="Mandiri">Bank Mandiri</option>
                      <option value="BNI">BNI</option>
                      <option value="BRI">BRI</option>
                      <option value="CIMB Niaga">CIMB Niaga</option>
                      <option value="BSI">BSI</option>
                    </select>
                  </div>
                  <div>
                    <label className="erp-label">Nomor Rekening Bank</label>
                    <input
                      value={form.bank_account_number}
                      onChange={(e) =>
                        setForm({ ...form, bank_account_number: e.target.value })
                      }
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">Nama Pemilik Rekening</label>
                    <input
                      value={form.bank_account_holder}
                      onChange={(e) =>
                        setForm({ ...form, bank_account_holder: e.target.value })
                      }
                      className="erp-input"
                    />
                  </div>
                  <div>
                    <label className="erp-label">No. Kepesertaan BPJS Kesehatan</label>
                    <input
                      value={form.bpjs_kesehatan_no}
                      onChange={(e) =>
                        setForm({ ...form, bpjs_kesehatan_no: e.target.value })
                      }
                      className="erp-input font-mono"
                    />
                  </div>
                  <div>
                    <label className="erp-label">No. KPJ BPJS Ketenagakerjaan</label>
                    <input
                      value={form.bpjs_tk_no}
                      onChange={(e) => setForm({ ...form, bpjs_tk_no: e.target.value })}
                      className="erp-input font-mono"
                    />
                  </div>
                </div>
              )}

              {modalTab === 'security' && editingEmp && (
                <div className="space-y-4">
                  <div className="p-3 bg-slate-50 dark:bg-slate-800/70 border border-slate-300 dark:border-slate-700 rounded-[2px] flex items-center justify-between">
                    <div>
                      <div className="text-[11.5px] font-bold">Penguncian Perangkat Fisik (Device Binding)</div>
                      <div className="text-[11px] text-slate-500 font-mono mt-0.5">
                        Status: {editingEmp.bound_device_name ?? 'Belum terikat ke perangkat mana pun'}
                      </div>
                    </div>
                    <button
                      type="button"
                      onClick={() => handleResetDevice(editingEmp)}
                      className="erp-btn-secondary"
                    >
                      <Smartphone className="w-3.5 h-3.5" /> Reset Device ID
                    </button>
                  </div>

                  <div className="p-3 bg-slate-50 dark:bg-slate-800/70 border border-slate-300 dark:border-slate-700 rounded-[2px] space-y-2">
                    <div className="text-[11.5px] font-bold">Reset Password Akun oleh HRD</div>
                    <div className="flex gap-2">
                      <input
                        type="password"
                        value={resetPw}
                        onChange={(e) => setResetPw(e.target.value)}
                        placeholder="Masukkan password baru (minimal 8 karakter)..."
                        className="erp-input flex-1"
                      />
                      <button
                        type="button"
                        onClick={handleResetPassword}
                        className="erp-btn-primary"
                      >
                        <KeyRound className="w-3.5 h-3.5" /> Terapkan Password Baru
                      </button>
                    </div>
                  </div>
                </div>
              )}

              <div className="pt-3 border-t border-slate-300 dark:border-slate-700 flex items-center justify-between">
                <span className="text-[10px] font-mono text-slate-400">
                  TIP: Klik ganda baris tabel untuk membuka jendela Master Data dengan cepat.
                </span>
                <div className="flex gap-2">
                  <button
                    type="button"
                    onClick={() => setShowModal(false)}
                    className="erp-btn-secondary"
                  >
                    Cancel
                  </button>
                  <button type="submit" className="erp-btn-primary px-5">
                    {editingEmp ? 'Update Master Data' : 'Create Master Data'}
                  </button>
                </div>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}
