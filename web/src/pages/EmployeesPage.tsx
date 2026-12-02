import React, { useEffect, useState } from 'react';
import { Plus, Search, Smartphone, X } from 'lucide-react';
import { apiFetch } from '../lib/api';

interface EmployeeRow {
  id: string;
  employee_code: string;
  full_name: string;
  email: string;
  phone: string | null;
  job_title: string;
  department_name: string;
  office_name: string;
  employment_status: string;
  is_present_today: boolean;
}

interface OptionItem {
  id: string;
  name: string;
}

export function EmployeesPage({ isHrAdmin }: { isHrAdmin: boolean }) {
  const [employees, setEmployees] = useState<EmployeeRow[]>([]);
  const [search, setSearch] = useState('');
  const [showModal, setShowModal] = useState(false);
  const [departments, setDepartments] = useState<OptionItem[]>([]);
  const [offices, setOffices] = useState<OptionItem[]>([]);
  const [shifts, setShifts] = useState<OptionItem[]>([]);
  const [message, setMessage] = useState<string | null>(null);

  const [form, setForm] = useState({
    employee_code: '',
    email: '',
    password: 'password123',
    role: 'employee',
    full_name: '',
    phone: '',
    job_title: '',
    department_id: '',
    office_location_id: '',
    shift_id: '',
    employment_status: 'permanent',
    join_date: new Date().toISOString().slice(0, 10),
  });

  async function load(q = search) {
    const res = await apiFetch<{ items: EmployeeRow[] }>(
      `/api/v1/employees?per_page=100&search=${encodeURIComponent(q)}`,
    );
    setEmployees(res.items);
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
    setForm((prev) => ({
      ...prev,
      department_id: prev.department_id || d[0]?.id || '',
      office_location_id: prev.office_location_id || o[0]?.id || '',
      shift_id: prev.shift_id || s[0]?.id || '',
    }));
  }

  useEffect(() => {
    load();
    loadMasterData();
  }, []);

  async function handleCreate(e: React.FormEvent) {
    e.preventDefault();
    try {
      await apiFetch('/api/v1/admin/employees', {
        method: 'POST',
        body: JSON.stringify(form),
      });
      setShowModal(false);
      setMessage('Karyawan baru berhasil ditambahkan!');
      await load();
    } catch (err) {
      alert(err instanceof Error ? err.message : 'Gagal menambah karyawan');
    }
  }

  async function handleResetDevice(emp: EmployeeRow) {
    if (!confirm(`Reset Device Binding untuk ${emp.full_name}?`)) return;
    try {
      await apiFetch(`/api/v1/employees/${emp.id}/reset-device`, { method: 'POST' });
      setMessage(`Device Binding ${emp.full_name} berhasil direset.`);
    } catch (err) {
      alert(err instanceof Error ? err.message : 'Gagal reset device');
    }
  }

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-extrabold">Manajemen Karyawan</h2>
          <p className="text-sm text-slate-500">Kelola direktori karyawan, akun, dan Device Binding</p>
        </div>
        {isHrAdmin && (
          <button
            onClick={() => setShowModal(true)}
            className="inline-flex items-center gap-2 px-4 py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white text-sm font-semibold"
          >
            <Plus className="w-4 h-4" />
            Tambah Karyawan
          </button>
        )}
      </div>

      {message && (
        <div className="p-3 rounded-xl bg-emerald-50 dark:bg-emerald-950/60 border border-emerald-200 dark:border-emerald-900 text-emerald-700 dark:text-emerald-300 text-sm flex justify-between">
          <span>{message}</span>
          <button onClick={() => setMessage(null)}>
            <X className="w-4 h-4" />
          </button>
        </div>
      )}

      <div className="relative max-w-md">
        <Search className="w-4 h-4 text-slate-400 absolute left-3.5 top-3.5" />
        <input
          type="text"
          placeholder="Cari nama, NIK, jabatan, departemen..."
          value={search}
          onChange={(e) => {
            setSearch(e.target.value);
            load(e.target.value);
          }}
          className="w-full pl-10 pr-4 py-2.5 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 text-sm"
        />
      </div>

      <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 overflow-hidden">
        <div className="overflow-x-auto">
          <table className="w-full text-sm text-left">
            <thead className="bg-slate-50 dark:bg-slate-800/60 text-xs uppercase text-slate-500">
              <tr>
                <th className="px-5 py-3">Karyawan</th>
                <th className="px-5 py-3">Kontak</th>
                <th className="px-5 py-3">Departemen & Kantor</th>
                <th className="px-5 py-3">Status</th>
                {isHrAdmin && <th className="px-5 py-3 text-right">Aksi Keamanan</th>}
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
              {employees.map((e) => (
                <tr key={e.id}>
                  <td className="px-5 py-3.5">
                    <div className="font-semibold">{e.full_name}</div>
                    <div className="text-xs text-slate-500">
                      {e.employee_code} • {e.job_title}
                    </div>
                  </td>
                  <td className="px-5 py-3.5">
                    <div>{e.email}</div>
                    <div className="text-xs text-slate-500">{e.phone ?? '-'}</div>
                  </td>
                  <td className="px-5 py-3.5">
                    <div className="font-medium">{e.department_name}</div>
                    <div className="text-xs text-slate-500">{e.office_name}</div>
                  </td>
                  <td className="px-5 py-3.5">
                    <span className="px-2.5 py-1 rounded-full text-xs font-semibold bg-slate-100 dark:bg-slate-800 uppercase">
                      {e.employment_status}
                    </span>
                  </td>
                  {isHrAdmin && (
                    <td className="px-5 py-3.5 text-right">
                      <button
                        onClick={() => handleResetDevice(e)}
                        className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-semibold bg-amber-50 dark:bg-amber-950/60 text-amber-700 dark:text-amber-300 hover:bg-amber-100"
                      >
                        <Smartphone className="w-3.5 h-3.5" />
                        Reset Device
                      </button>
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {showModal && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center p-4 z-50">
          <div className="bg-white dark:bg-slate-900 rounded-2xl max-w-lg w-full p-6 max-h-[90vh] overflow-y-auto">
            <div className="flex justify-between items-center mb-4">
              <h3 className="text-lg font-bold">Tambah Karyawan Baru</h3>
              <button onClick={() => setShowModal(false)}>
                <X className="w-5 h-5" />
              </button>
            </div>
            <form onSubmit={handleCreate} className="grid grid-cols-2 gap-3 text-sm">
              <input
                placeholder="NIK (mis: EMP-008)"
                required
                value={form.employee_code}
                onChange={(e) => setForm({ ...form, employee_code: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <input
                placeholder="Nama Lengkap"
                required
                value={form.full_name}
                onChange={(e) => setForm({ ...form, full_name: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <input
                type="email"
                placeholder="Email Kerja"
                required
                value={form.email}
                onChange={(e) => setForm({ ...form, email: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <input
                placeholder="Jabatan"
                required
                value={form.job_title}
                onChange={(e) => setForm({ ...form, job_title: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <select
                value={form.department_id}
                onChange={(e) => setForm({ ...form, department_id: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800"
              >
                {departments.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name}
                  </option>
                ))}
              </select>
              <select
                value={form.office_location_id}
                onChange={(e) => setForm({ ...form, office_location_id: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800"
              >
                {offices.map((o) => (
                  <option key={o.id} value={o.id}>
                    {o.name}
                  </option>
                ))}
              </select>
              <select
                value={form.shift_id}
                onChange={(e) => setForm({ ...form, shift_id: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800"
              >
                {shifts.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name}
                  </option>
                ))}
              </select>
              <select
                value={form.role}
                onChange={(e) => setForm({ ...form, role: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800"
              >
                <option value="employee">Employee</option>
                <option value="manager">Manager</option>
                <option value="hr_admin">HR Admin</option>
              </select>
              <input
                type="password"
                placeholder="Password Awal (min 8)"
                required
                value={form.password}
                onChange={(e) => setForm({ ...form, password: e.target.value })}
                className="col-span-2 px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <button
                type="submit"
                className="col-span-2 mt-2 py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white font-semibold"
              >
                Simpan Karyawan
              </button>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}
