import React, { useEffect, useState } from 'react';
import { Edit2, Plus, Power, Search, Smartphone, X } from 'lucide-react';
import { apiFetch } from '../lib/api';

interface AdminEmployeeRow {
  id: string;
  employee_code: string;
  email: string;
  role: string;
  full_name: string;
  phone: string | null;
  job_title: string;
  department_id: string;
  department_name: string;
  office_location_id: string;
  office_name: string;
  shift_id: string;
  shift_name: string;
  employment_status: string;
  join_date: string;
  bound_device_name: string | null;
  is_active: boolean;
}

interface OptionItem {
  id: string;
  name: string;
}

export function EmployeesPage({ isHrAdmin }: { isHrAdmin: boolean }) {
  const [employees, setEmployees] = useState<AdminEmployeeRow[]>([]);
  const [search, setSearch] = useState('');
  const [deptFilter, setDeptFilter] = useState('');
  const [statusFilter, setStatusFilter] = useState<'all' | 'active' | 'inactive'>('all');
  const [showModal, setShowModal] = useState(false);
  const [editingEmp, setEditingEmp] = useState<AdminEmployeeRow | null>(null);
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

  function openCreate() {
    setEditingEmp(null);
    setForm((prev) => ({
      ...prev,
      employee_code: '',
      email: '',
      full_name: '',
      phone: '',
      job_title: '',
      role: 'employee',
      employment_status: 'permanent',
    }));
    setShowModal(true);
  }

  function openEdit(emp: AdminEmployeeRow) {
    setEditingEmp(emp);
    setForm({
      employee_code: emp.employee_code,
      email: emp.email,
      password: 'password123',
      role: emp.role,
      full_name: emp.full_name,
      phone: emp.phone ?? '',
      job_title: emp.job_title,
      department_id: emp.department_id,
      office_location_id: emp.office_location_id,
      shift_id: emp.shift_id,
      employment_status: emp.employment_status,
      join_date: emp.join_date,
    });
    setShowModal(true);
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    try {
      if (editingEmp) {
        await apiFetch(`/api/v1/admin/employees/${editingEmp.id}`, {
          method: 'PUT',
          body: JSON.stringify({
            full_name: form.full_name,
            job_title: form.job_title,
            role: form.role,
            department_id: form.department_id,
            office_location_id: form.office_location_id,
            shift_id: form.shift_id,
            employment_status: form.employment_status,
            phone: form.phone || null,
          }),
        });
        setMessage(`Data ${form.full_name} berhasil diperbarui.`);
      } else {
        await apiFetch('/api/v1/admin/employees', {
          method: 'POST',
          body: JSON.stringify(form),
        });
        setMessage('Karyawan baru berhasil ditambahkan!');
      }
      setShowModal(false);
      await load();
    } catch (err) {
      alert(err instanceof Error ? err.message : 'Gagal menyimpan data karyawan');
    }
  }

  async function handleToggleActive(emp: AdminEmployeeRow) {
    const target = !emp.is_active;
    if (!confirm(`${target ? 'Aktifkan' : 'Nonaktifkan'} akun ${emp.full_name}?`)) return;
    await apiFetch(`/api/v1/admin/employees/${emp.id}/status`, {
      method: 'PUT',
      body: JSON.stringify({ is_active: target }),
    });
    setMessage(`Status ${emp.full_name} diubah menjadi ${target ? 'Aktif' : 'Nonaktif'}.`);
    await load();
  }

  async function handleResetDevice(emp: AdminEmployeeRow) {
    if (!confirm(`Reset Device Binding untuk ${emp.full_name}?`)) return;
    await apiFetch(`/api/v1/employees/${emp.id}/reset-device`, { method: 'POST' });
    setMessage(`Device Binding ${emp.full_name} berhasil direset.`);
    await load();
  }

  const filtered = employees.filter((e) => {
    if (deptFilter && e.department_id !== deptFilter) return false;
    if (statusFilter === 'active' && !e.is_active) return false;
    if (statusFilter === 'inactive' && e.is_active) return false;
    if (search.trim()) {
      const q = search.toLowerCase();
      return (
        e.full_name.toLowerCase().includes(q) ||
        e.employee_code.toLowerCase().includes(q) ||
        e.job_title.toLowerCase().includes(q) ||
        e.email.toLowerCase().includes(q)
      );
    }
    return true;
  });

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-extrabold">Manajemen Karyawan</h2>
          <p className="text-sm text-slate-500">
            Kelola akun, penempatan kantor/shift, status kepegawaian, dan Device Binding ({filtered.length} dari {employees.length})
          </p>
        </div>
        {isHrAdmin && (
          <button
            onClick={openCreate}
            className="inline-flex items-center gap-2 px-4 py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white text-sm font-semibold shadow-sm"
          >
            <Plus className="w-4 h-4" />
            Tambah Karyawan
          </button>
        )}
      </div>

      {message && (
        <div className="p-3 rounded-xl bg-emerald-50 dark:bg-emerald-950/60 border border-emerald-200 dark:border-emerald-900 text-emerald-700 dark:text-emerald-300 text-sm flex justify-between items-center">
          <span>{message}</span>
          <button onClick={() => setMessage(null)}>
            <X className="w-4 h-4" />
          </button>
        </div>
      )}

      <div className="flex flex-wrap gap-3">
        <div className="relative flex-1 min-w-[240px]">
          <Search className="w-4 h-4 text-slate-400 absolute left-3.5 top-3" />
          <input
            type="text"
            placeholder="Cari nama, NIK, email, atau jabatan..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            className="w-full pl-10 pr-4 py-2 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 text-sm"
          />
        </div>
        <select
          value={deptFilter}
          onChange={(e) => setDeptFilter(e.target.value)}
          className="px-3.5 py-2 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 text-sm"
        >
          <option value="">Semua Departemen</option>
          {departments.map((d) => (
            <option key={d.id} value={d.id}>
              {d.name}
            </option>
          ))}
        </select>
        <select
          value={statusFilter}
          onChange={(e) => setStatusFilter(e.target.value as 'all' | 'active' | 'inactive')}
          className="px-3.5 py-2 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 text-sm"
        >
          <option value="all">Semua Status</option>
          <option value="active">Aktif</option>
          <option value="inactive">Nonaktif</option>
        </select>
      </div>

      <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 overflow-hidden">
        <div className="overflow-x-auto">
          <table className="w-full text-sm text-left">
            <thead className="bg-slate-50 dark:bg-slate-800/60 text-xs uppercase text-slate-500">
              <tr>
                <th className="px-5 py-3">Karyawan</th>
                <th className="px-5 py-3">Penempatan & Shift</th>
                <th className="px-5 py-3">Perangkat Terkunci</th>
                <th className="px-5 py-3">Status</th>
                {isHrAdmin && <th className="px-5 py-3 text-right">Aksi</th>}
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
              {filtered.map((e) => (
                <tr key={e.id} className={!e.is_active ? 'opacity-60' : ''}>
                  <td className="px-5 py-3.5">
                    <div className="font-semibold flex items-center gap-2">
                      {e.full_name}
                      <span className="text-[10px] px-2 py-0.5 rounded-full bg-indigo-50 dark:bg-indigo-950 text-indigo-600 dark:text-indigo-300 uppercase font-bold">
                        {e.role}
                      </span>
                    </div>
                    <div className="text-xs text-slate-500">
                      {e.employee_code} • {e.job_title} • {e.email}
                    </div>
                  </td>
                  <td className="px-5 py-3.5">
                    <div className="font-medium">{e.department_name} • {e.office_name}</div>
                    <div className="text-xs text-slate-500">{e.shift_name}</div>
                  </td>
                  <td className="px-5 py-3.5 text-xs">
                    {e.bound_device_name ? (
                      <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg bg-emerald-50 dark:bg-emerald-950/50 text-emerald-700 dark:text-emerald-300 font-medium">
                        <Smartphone className="w-3.5 h-3.5" />
                        {e.bound_device_name}
                      </span>
                    ) : (
                      <span className="text-slate-400">Belum terikat</span>
                    )}
                  </td>
                  <td className="px-5 py-3.5">
                    <span
                      className={`px-2.5 py-1 rounded-full text-xs font-semibold ${
                        e.is_active
                          ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300'
                          : 'bg-red-100 text-red-700 dark:bg-red-950 dark:text-red-300'
                      }`}
                    >
                      {e.is_active ? e.employment_status.toUpperCase() : 'NONAKTIF'}
                    </span>
                  </td>
                  {isHrAdmin && (
                    <td className="px-5 py-3.5 text-right">
                      <div className="inline-flex items-center gap-1.5">
                        <button
                          onClick={() => openEdit(e)}
                          title="Edit Data & Penempatan"
                          className="p-2 rounded-lg border border-slate-200 dark:border-slate-700 hover:bg-slate-50 dark:hover:bg-slate-800"
                        >
                          <Edit2 className="w-3.5 h-3.5" />
                        </button>
                        <button
                          onClick={() => handleResetDevice(e)}
                          title="Reset Device Binding"
                          className="p-2 rounded-lg bg-amber-50 dark:bg-amber-950/60 text-amber-700 dark:text-amber-300 hover:bg-amber-100"
                        >
                          <Smartphone className="w-3.5 h-3.5" />
                        </button>
                        <button
                          onClick={() => handleToggleActive(e)}
                          title={e.is_active ? 'Nonaktifkan Akun' : 'Aktifkan Akun'}
                          className={`p-2 rounded-lg ${
                            e.is_active
                              ? 'bg-red-50 text-red-600 hover:bg-red-100 dark:bg-red-950/50'
                              : 'bg-emerald-50 text-emerald-600 hover:bg-emerald-100 dark:bg-emerald-950/50'
                          }`}
                        >
                          <Power className="w-3.5 h-3.5" />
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

      {showModal && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center p-4 z-50">
          <div className="bg-white dark:bg-slate-900 rounded-2xl max-w-lg w-full p-6 max-h-[90vh] overflow-y-auto">
            <div className="flex justify-between items-center mb-4">
              <h3 className="text-lg font-bold">
                {editingEmp ? `Edit Karyawan (${editingEmp.employee_code})` : 'Tambah Karyawan Baru'}
              </h3>
              <button onClick={() => setShowModal(false)}>
                <X className="w-5 h-5" />
              </button>
            </div>
            <form onSubmit={handleSubmit} className="grid grid-cols-2 gap-3 text-sm">
              {!editingEmp && (
                <>
                  <input
                    placeholder="NIK (mis: EMP-008)"
                    required
                    value={form.employee_code}
                    onChange={(e) => setForm({ ...form, employee_code: e.target.value })}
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
                </>
              )}
              <input
                placeholder="Nama Lengkap"
                required
                value={form.full_name}
                onChange={(e) => setForm({ ...form, full_name: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <input
                placeholder="Jabatan"
                required
                value={form.job_title}
                onChange={(e) => setForm({ ...form, job_title: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <input
                placeholder="No. Telepon"
                value={form.phone}
                onChange={(e) => setForm({ ...form, phone: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <select
                value={form.employment_status}
                onChange={(e) => setForm({ ...form, employment_status: e.target.value })}
                className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800"
              >
                <option value="permanent">Permanent</option>
                <option value="contract">Contract</option>
                <option value="probation">Probation</option>
                <option value="intern">Intern</option>
              </select>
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
              {!editingEmp && (
                <input
                  type="password"
                  placeholder="Password Awal (min 8)"
                  required
                  value={form.password}
                  onChange={(e) => setForm({ ...form, password: e.target.value })}
                  className="col-span-2 px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
                />
              )}
              <button
                type="submit"
                className="col-span-2 mt-2 py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white font-semibold"
              >
                {editingEmp ? 'Simpan Perubahan' : 'Simpan Karyawan Baru'}
              </button>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}
