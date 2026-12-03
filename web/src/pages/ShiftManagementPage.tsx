import React, { useEffect, useState } from 'react';
import {
  CalendarClock,
  CalendarRange,
  Check,
  Edit2,
  Layers,
  Plus,
  RefreshCw,
  Repeat,
  Trash2,
  X,
} from 'lucide-react';
import { apiFetch } from '../lib/api';

export interface ShiftItem {
  id: string;
  code: string;
  name: string;
  start_time: string;
  end_time: string;
  break_minutes: number;
  late_tolerance_minutes: number;
  early_leave_tolerance_minutes: number;
  is_overnight: boolean;
  work_days: string;
  color_hex: string;
  description: string | null;
  is_active: boolean;
  assigned_employees_count: number;
}

interface RosterCell {
  date: string;
  shift_id: string | null;
  shift_code: string;
  color_hex: string;
  is_day_off: boolean;
  is_override: boolean;
}

interface RosterRow {
  employee_id: string;
  employee_code: string;
  full_name: string;
  job_title: string;
  department_name: string;
  default_shift_id: string;
  default_shift_code: string;
  cells: RosterCell[];
}

interface RosterMatrix {
  month: string;
  dates: string[];
  shifts: ShiftItem[];
  rows: RosterRow[];
}

interface ShiftSwapRow {
  id: string;
  requester_name: string;
  target_employee_name: string;
  schedule_date: string;
  reason: string;
  status: string;
  created_at: string;
}

interface DeptOption {
  id: string;
  name: string;
}

const WEEKDAYS = [
  { n: 1, label: 'Sen' },
  { n: 2, label: 'Sel' },
  { n: 3, label: 'Rab' },
  { n: 4, label: 'Kam' },
  { n: 5, label: 'Jum' },
  { n: 6, label: 'Sab' },
  { n: 7, label: 'Min' },
];

const COLOR_SWATCHES = [
  '#0070F2',
  '#107E3E',
  '#E9730C',
  '#5D36FF',
  '#C30052',
  '#0D9488',
  '#475569',
];

export function ShiftManagementPage({ isHrAdmin }: { isHrAdmin: boolean }) {
  const [tab, setTab] = useState<'master' | 'roster' | 'swaps'>('roster');
  const [shifts, setShifts] = useState<ShiftItem[]>([]);
  const [depts, setDepts] = useState<DeptOption[]>([]);
  const [month, setMonth] = useState(() => new Date().toISOString().slice(0, 7));
  const [deptId, setDeptId] = useState('');
  const [roster, setRoster] = useState<RosterMatrix | null>(null);
  const [swaps, setSwaps] = useState<ShiftSwapRow[]>([]);
  const [loading, setLoading] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  // Master Shift Modal
  const [showShiftModal, setShowShiftModal] = useState(false);
  const [editingShift, setEditingShift] = useState<ShiftItem | null>(null);
  const [shiftForm, setShiftForm] = useState({
    code: 'SHF-NEW',
    name: '',
    start_time: '09:00',
    end_time: '18:00',
    break_minutes: 60,
    late_tolerance_minutes: 15,
    early_leave_tolerance_minutes: 0,
    is_overnight: false,
    work_days: [1, 2, 3, 4, 5] as number[],
    color_hex: '#0070F2',
    description: '',
    is_active: true,
  });

  // Single Cell Override Popover Modal
  const [selectedCell, setSelectedCell] = useState<{
    emp: RosterRow;
    cell: RosterCell;
  } | null>(null);

  // Bulk Roster Generator Modal
  const [showBulkModal, setShowBulkModal] = useState(false);
  const [bulkEmpIds, setBulkEmpIds] = useState<string[]>([]);
  const [bulkStart, setBulkStart] = useState(() => `${new Date().toISOString().slice(0, 7)}-01`);
  const [bulkEnd, setBulkEnd] = useState(() => `${new Date().toISOString().slice(0, 7)}-15`);
  const [bulkMode, setBulkMode] = useState<'shift' | 'off' | 'reset'>('shift');
  const [bulkShiftId, setBulkShiftId] = useState('');
  const [bulkWeekdays, setBulkWeekdays] = useState<number[]>([1, 2, 3, 4, 5]);

  async function loadAll(targetMonth = month, targetDept = deptId) {
    setLoading(true);
    try {
      const [sh, dp, rs, sw] = await Promise.all([
        apiFetch<ShiftItem[]>('/api/v1/admin/shifts'),
        apiFetch<DeptOption[]>('/api/v1/employees/departments'),
        apiFetch<RosterMatrix>(
          `/api/v1/admin/shift-roster?month=${encodeURIComponent(targetMonth)}&department_id=${encodeURIComponent(targetDept)}`,
        ),
        apiFetch<ShiftSwapRow[]>('/api/v1/admin/shift-swaps'),
      ]);
      setShifts(sh);
      setDepts(dp);
      setRoster(rs);
      setSwaps(sw);
      if (!bulkShiftId && sh.length > 0) {
        setBulkShiftId(sh[0].id);
      }
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    loadAll();
  }, []);

  function openNewShift() {
    setEditingShift(null);
    setShiftForm({
      code: `SHF-0${shifts.length + 1}`,
      name: '',
      start_time: '08:00',
      end_time: '17:00',
      break_minutes: 60,
      late_tolerance_minutes: 15,
      early_leave_tolerance_minutes: 0,
      is_overnight: false,
      work_days: [1, 2, 3, 4, 5],
      color_hex: '#0070F2',
      description: '',
      is_active: true,
    });
    setShowShiftModal(true);
  }

  function openEditShift(s: ShiftItem) {
    setEditingShift(s);
    setShiftForm({
      code: s.code,
      name: s.name,
      start_time: s.start_time.slice(0, 5),
      end_time: s.end_time.slice(0, 5),
      break_minutes: s.break_minutes,
      late_tolerance_minutes: s.late_tolerance_minutes,
      early_leave_tolerance_minutes: s.early_leave_tolerance_minutes,
      is_overnight: s.is_overnight,
      work_days: s.work_days
        .split(',')
        .map((n) => Number(n.trim()))
        .filter((n) => n >= 1 && n <= 7),
      color_hex: s.color_hex,
      description: s.description ?? '',
      is_active: s.is_active,
    });
    setShowShiftModal(true);
  }

  async function handleSaveShift(e: React.FormEvent) {
    e.preventDefault();
    const payload = {
      ...shiftForm,
      work_days: shiftForm.work_days.sort((a, b) => a - b).join(','),
    };
    try {
      if (editingShift) {
        await apiFetch(`/api/v1/admin/shifts/${editingShift.id}`, {
          method: 'PUT',
          body: JSON.stringify(payload),
        });
        setNotice(`Master Shift ${payload.code} berhasil diperbarui.`);
      } else {
        await apiFetch('/api/v1/admin/shifts', {
          method: 'POST',
          body: JSON.stringify(payload),
        });
        setNotice(`Master Shift baru ${payload.code} berhasil dibuat.`);
      }
      setShowShiftModal(false);
      await loadAll();
    } catch (err) {
      alert(err instanceof Error ? err.message : 'Gagal menyimpan shift');
    }
  }

  async function handleDeleteShift(s: ShiftItem) {
    if (!confirm(`Hapus Master Shift ${s.code} (${s.name})?`)) return;
    try {
      await apiFetch(`/api/v1/admin/shifts/${s.id}`, { method: 'DELETE' });
      setNotice(`Shift ${s.code} dihapus.`);
      await loadAll();
    } catch (err) {
      alert(err instanceof Error ? err.message : 'Gagal menghapus shift');
    }
  }

  async function applyCellOverride(
    empId: string,
    date: string,
    mode: 'shift' | 'off' | 'reset',
    shiftId?: string,
  ) {
    await apiFetch('/api/v1/admin/shift-roster/assign', {
      method: 'POST',
      body: JSON.stringify({
        employee_ids: [empId],
        start_date: date,
        end_date: date,
        shift_id: mode === 'shift' ? shiftId : null,
        is_day_off: mode === 'off',
        reset_to_default: mode === 'reset',
      }),
    });
    setSelectedCell(null);
    await loadAll();
  }

  async function handleBulkAssign(e: React.FormEvent) {
    e.preventDefault();
    if (bulkEmpIds.length === 0) {
      alert('Pilih minimal 1 karyawan terlebih dahulu.');
      return;
    }
    try {
      const res = await apiFetch<{ message: string }>('/api/v1/admin/shift-roster/assign', {
        method: 'POST',
        body: JSON.stringify({
          employee_ids: bulkEmpIds,
          start_date: bulkStart,
          end_date: bulkEnd,
          shift_id: bulkMode === 'shift' ? bulkShiftId : null,
          is_day_off: bulkMode === 'off',
          weekdays: bulkWeekdays,
          reset_to_default: bulkMode === 'reset',
        }),
      });
      setNotice(res.message);
      setShowBulkModal(false);
      await loadAll();
    } catch (err) {
      alert(err instanceof Error ? err.message : 'Gagal bulk assign roster');
    }
  }

  async function decideSwap(id: string, action: 'approve' | 'reject') {
    await apiFetch(`/api/v1/manager/approvals/shift_swap/${id}/decision`, {
      method: 'POST',
      body: JSON.stringify({ action }),
    });
    await loadAll();
  }

  return (
    <div className="space-y-3">
      {/* Top ERP Module Toolbar */}
      <div className="erp-panel px-3.5 py-2 flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <CalendarClock className="w-4 h-4 text-[#0070F2]" />
          <div>
            <h2 className="text-[13px] font-bold text-slate-900 dark:text-white uppercase tracking-wide">
              SHIFT CONFIGURATION & WORKFORCE ROSTER PLANNER
            </h2>
            <p className="text-[10.5px] text-slate-500">
              Kelola parameter jam kerja, shift lintas malam, matriks jadwal bulanan per karyawan, dan tukar shift
            </p>
          </div>
        </div>

        <div className="flex items-center gap-1.5">
          <button
            onClick={() => {
              setBulkEmpIds(roster?.rows.map((r) => r.employee_id) ?? []);
              setBulkStart(`${month}-01`);
              setBulkEnd(`${month}-${String(roster?.dates.length ?? 28).padStart(2, '0')}`);
              setShowBulkModal(true);
            }}
            className="erp-btn-secondary"
          >
            <Layers className="w-3.5 h-3.5 text-[#0070F2]" />
            Bulk Assign Roster
          </button>
          {isHrAdmin && (
            <button onClick={openNewShift} className="erp-btn-primary">
              <Plus className="w-3.5 h-3.5" />
              Tambah Master Shift
            </button>
          )}
          <button onClick={() => loadAll()} className="erp-btn-secondary">
            <RefreshCw className={`w-3.5 h-3.5 ${loading ? 'animate-spin' : ''}`} />
          </button>
        </div>
      </div>

      {notice && (
        <div className="erp-panel px-3 py-1.5 border-l-4 border-l-emerald-600 flex items-center justify-between text-[11px] text-emerald-800 dark:text-emerald-300">
          <span>{notice}</span>
          <button onClick={() => setNotice(null)}>
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      )}

      {/* Sub-module SAP Tab Strip */}
      <div className="flex items-center justify-between flex-wrap gap-2 border-b border-slate-300 dark:border-slate-700">
        <div className="flex gap-1">
          {[
            { k: 'roster', label: '1. Matriks Roster Bulanan (Interactive Grid)', icon: CalendarRange },
            { k: 'master', label: `2. Master Parameter Shift (${shifts.length})`, icon: CalendarClock },
            { k: 'swaps', label: `3. Permintaan Tukar Shift (${swaps.filter((s) => s.status === 'pending').length})`, icon: Repeat },
          ].map(({ k, label, icon: Icon }) => (
            <button
              key={k}
              onClick={() => setTab(k as 'master' | 'roster' | 'swaps')}
              className={`inline-flex items-center gap-1.5 px-3 py-1.5 text-[11px] font-bold uppercase tracking-wider border-t border-x rounded-t-[2px] -mb-px transition ${
                tab === k
                  ? 'bg-white dark:bg-[#121A26] border-slate-300 dark:border-slate-700 text-[#0070F2] border-t-2 border-t-[#0070F2]'
                  : 'bg-slate-200/70 dark:bg-slate-800/60 border-transparent text-slate-600 dark:text-slate-400 hover:text-slate-900'
              }`}
            >
              <Icon className="w-3.5 h-3.5" />
              {label}
            </button>
          ))}
        </div>

        {tab === 'roster' && (
          <div className="flex items-center gap-2 pb-1">
            <select
              value={deptId}
              onChange={(e) => {
                setDeptId(e.target.value);
                loadAll(month, e.target.value);
              }}
              className="erp-input w-44"
            >
              <option value="">Semua Departemen</option>
              {depts.map((d) => (
                <option key={d.id} value={d.id}>
                  {d.name}
                </option>
              ))}
            </select>
            <input
              type="month"
              value={month}
              onChange={(e) => {
                setMonth(e.target.value);
                loadAll(e.target.value, deptId);
              }}
              className="erp-input w-36 font-mono"
            />
          </div>
        )}
      </div>

      {/* TAB 1: INTERACTIVE MONTHLY ROSTER MATRIX */}
      {tab === 'roster' && (
        <div className="erp-panel overflow-hidden">
          {/* Shift Legend Bar */}
          <div className="px-3 py-1.5 bg-slate-50 dark:bg-slate-900/70 border-b border-slate-300 dark:border-slate-800 flex flex-wrap items-center justify-between gap-2 text-[10.5px]">
            <div className="flex flex-wrap items-center gap-3">
              <span className="font-bold uppercase text-slate-500">Legenda Shift (Klik sel untuk ubah):</span>
              {shifts.map((s) => (
                <span key={s.id} className="inline-flex items-center gap-1 font-mono">
                  <span
                    className="w-2.5 h-2.5 rounded-[1px]"
                    style={{ backgroundColor: s.color_hex }}
                  />
                  <b>{s.code}</b> ({s.start_time.slice(0, 5)}–{s.end_time.slice(0, 5)})
                </span>
              ))}
              <span className="inline-flex items-center gap-1 font-mono">
                <span className="w-2.5 h-2.5 rounded-[1px] bg-slate-400" />
                <b>OFF</b> (Libur)
              </span>
            </div>
            <span className="font-mono text-[10px] text-slate-500">
              ● Titik kuning = Jadwal khusus (Override)
            </span>
          </div>

          <div className="overflow-x-auto">
            <table className="w-full border-collapse">
              <thead>
                <tr>
                  <th className="erp-th text-left sticky left-0 z-10 bg-slate-100 dark:bg-slate-800 min-w-[190px]">
                    Karyawan / Default Shift
                  </th>
                  {(roster?.dates ?? []).map((d) => {
                    const dt = new Date(`${d}T00:00:00`);
                    const dayNum = d.slice(8, 10);
                    const wdShort = dt.toLocaleDateString('id-ID', { weekday: 'short' });
                    const isWeekend = dt.getDay() === 0 || dt.getDay() === 6;
                    return (
                      <th
                        key={d}
                        className={`px-1 py-1 border-b border-r border-slate-300 dark:border-slate-700 text-center min-w-[40px] ${
                          isWeekend
                            ? 'bg-rose-50/80 dark:bg-rose-950/30 text-rose-700 dark:text-rose-300'
                            : 'bg-slate-100 dark:bg-slate-800 text-slate-600 dark:text-slate-300'
                        }`}
                      >
                        <div className="text-[9px] uppercase font-semibold">{wdShort}</div>
                        <div className="font-mono text-[10.5px] font-bold">{dayNum}</div>
                      </th>
                    );
                  })}
                </tr>
              </thead>
              <tbody>
                {(roster?.rows ?? []).map((row) => (
                  <tr key={row.employee_id} className="hover:bg-blue-50/30 dark:hover:bg-slate-800/40">
                    <td className="erp-td sticky left-0 z-10 bg-white dark:bg-[#121A26] border-r-2 border-r-slate-300 dark:border-r-slate-700">
                      <div className="font-semibold text-[11.5px] truncate max-w-[180px]">
                        {row.full_name}
                      </div>
                      <div className="text-[10px] text-slate-500 font-mono flex items-center gap-1.5">
                        <span>{row.employee_code}</span>
                        <span>•</span>
                        <span className="text-[#0070F2] font-bold">{row.default_shift_code}</span>
                      </div>
                    </td>
                    {row.cells.map((cell) => (
                      <td
                        key={cell.date}
                        onClick={() => setSelectedCell({ emp: row, cell })}
                        title={`${row.full_name} • ${cell.date} (${cell.shift_code}) — Klik untuk ubah`}
                        className="p-0.5 border-b border-r border-slate-200 dark:border-slate-800 text-center cursor-pointer hover:ring-1 hover:ring-[#0070F2]"
                      >
                        <div
                          className="relative h-6 flex items-center justify-center rounded-[2px] font-mono text-[9.5px] font-bold text-white select-none"
                          style={{
                            backgroundColor: cell.is_day_off ? undefined : cell.color_hex,
                          }}
                        >
                          {cell.is_day_off ? (
                            <span className="w-full h-full flex items-center justify-center bg-slate-100 dark:bg-slate-800/90 text-slate-400 rounded-[2px]">
                              OFF
                            </span>
                          ) : (
                            cell.shift_code.replace('SHF-', '')
                          )}
                          {cell.is_override && (
                            <span className="absolute top-0.5 right-0.5 w-1.5 h-1.5 rounded-full bg-amber-300 ring-1 ring-slate-900" />
                          )}
                        </div>
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* TAB 2: MASTER PARAMETER SHIFT */}
      {tab === 'master' && (
        <div className="erp-panel overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full border-collapse">
              <thead>
                <tr>
                  <th className="erp-th text-left">Kode Shift</th>
                  <th className="erp-th text-left">Deskripsi Shift</th>
                  <th className="erp-th text-center">Jam Masuk</th>
                  <th className="erp-th text-center">Jam Pulang</th>
                  <th className="erp-th text-center">Istirahat</th>
                  <th className="erp-th text-center">Toleransi Telat</th>
                  <th className="erp-th text-center">Lintas Hari</th>
                  <th className="erp-th text-left">Hari Kerja Default</th>
                  <th className="erp-th text-right">Karyawan</th>
                  <th className="erp-th text-center">Status</th>
                  {isHrAdmin && <th className="erp-th text-right">Aksi</th>}
                </tr>
              </thead>
              <tbody>
                {shifts.map((s) => (
                  <tr key={s.id} className="hover:bg-slate-50 dark:hover:bg-slate-800/40">
                    <td className="erp-td font-mono font-bold">
                      <span
                        className="inline-block w-2.5 h-2.5 rounded-[1px] mr-1.5 align-middle"
                        style={{ backgroundColor: s.color_hex }}
                      />
                      {s.code}
                    </td>
                    <td className="erp-td">
                      <div className="font-semibold">{s.name}</div>
                      {s.description && (
                        <div className="text-[10px] text-slate-500">{s.description}</div>
                      )}
                    </td>
                    <td className="erp-td text-center font-mono font-semibold">
                      {s.start_time.slice(0, 5)}
                    </td>
                    <td className="erp-td text-center font-mono font-semibold">
                      {s.end_time.slice(0, 5)}
                    </td>
                    <td className="erp-td text-center font-mono">{s.break_minutes} mnt</td>
                    <td className="erp-td text-center font-mono">{s.late_tolerance_minutes} mnt</td>
                    <td className="erp-td text-center">
                      {s.is_overnight ? (
                        <span className="erp-badge bg-purple-50 dark:bg-purple-950 border-purple-300 text-purple-700 dark:text-purple-300">
                          YA (+1 HARI)
                        </span>
                      ) : (
                        <span className="text-[10.5px] text-slate-400">Tidak</span>
                      )}
                    </td>
                    <td className="erp-td">
                      <div className="flex gap-1">
                        {WEEKDAYS.map((w) => {
                          const on = s.work_days.split(',').includes(String(w.n));
                          return (
                            <span
                              key={w.n}
                              className={`px-1 py-0.2 text-[9.5px] font-mono rounded-[2px] border ${
                                on
                                  ? 'bg-blue-50 dark:bg-blue-950 border-blue-300 text-blue-700 dark:text-blue-300 font-bold'
                                  : 'bg-slate-100 dark:bg-slate-800 border-slate-200 text-slate-400'
                              }`}
                            >
                              {w.label}
                            </span>
                          );
                        })}
                      </div>
                    </td>
                    <td className="erp-td text-right font-mono font-bold">
                      {s.assigned_employees_count}
                    </td>
                    <td className="erp-td text-center">
                      <span
                        className={`erp-badge ${
                          s.is_active
                            ? 'bg-emerald-50 border-emerald-300 text-emerald-700'
                            : 'bg-slate-100 border-slate-300 text-slate-500'
                        }`}
                      >
                        {s.is_active ? 'ACTIVE' : 'INACTIVE'}
                      </span>
                    </td>
                    {isHrAdmin && (
                      <td className="erp-td text-right">
                        <div className="inline-flex gap-1">
                          <button
                            onClick={() => openEditShift(s)}
                            className="erp-btn-secondary h-6 px-2"
                            title="Edit Parameter Shift"
                          >
                            <Edit2 className="w-3 h-3" />
                          </button>
                          <button
                            onClick={() => handleDeleteShift(s)}
                            className="erp-btn-danger h-6 px-2"
                            title="Hapus Shift"
                          >
                            <Trash2 className="w-3 h-3" />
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
      )}

      {/* TAB 3: SHIFT SWAP REQUESTS */}
      {tab === 'swaps' && (
        <div className="erp-panel overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full border-collapse">
              <thead>
                <tr>
                  <th className="erp-th text-left">Tanggal Jadwal</th>
                  <th className="erp-th text-left">Pemohon</th>
                  <th className="erp-th text-left">Rekan Pengganti</th>
                  <th className="erp-th text-left">Alasan Tukar Shift</th>
                  <th className="erp-th text-center">Status</th>
                  <th className="erp-th text-right">Keputusan</th>
                </tr>
              </thead>
              <tbody>
                {swaps.length === 0 ? (
                  <tr>
                    <td colSpan={6} className="erp-td py-8 text-center text-slate-400">
                      Belum ada pengajuan tukar shift antar-karyawan.
                    </td>
                  </tr>
                ) : (
                  swaps.map((sw) => (
                    <tr key={sw.id}>
                      <td className="erp-td font-mono font-bold">{sw.schedule_date}</td>
                      <td className="erp-td font-semibold">{sw.requester_name}</td>
                      <td className="erp-td font-semibold">{sw.target_employee_name}</td>
                      <td className="erp-td text-slate-600 dark:text-slate-400">{sw.reason}</td>
                      <td className="erp-td text-center">
                        <span className="erp-badge bg-slate-100 dark:bg-slate-800 border-slate-300 uppercase">
                          {sw.status}
                        </span>
                      </td>
                      <td className="erp-td text-right">
                        {sw.status === 'pending' ? (
                          <div className="inline-flex gap-1">
                            <button
                              onClick={() => decideSwap(sw.id, 'approve')}
                              className="erp-btn-primary h-6 px-2 bg-emerald-600 border-emerald-700"
                            >
                              <Check className="w-3 h-3" /> Approve
                            </button>
                            <button
                              onClick={() => decideSwap(sw.id, 'reject')}
                              className="erp-btn-danger h-6 px-2"
                            >
                              <X className="w-3 h-3" /> Reject
                            </button>
                          </div>
                        ) : (
                          <span className="text-[10px] text-slate-400 font-mono">CLOSED</span>
                        )}
                      </td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* MODAL 1: SINGLE CELL QUICK OVERRIDE */}
      {selectedCell && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center p-4 z-50">
          <div className="erp-panel w-full max-w-sm overflow-hidden">
            <div className="erp-panel-header">
              <span className="erp-panel-title">Ubah Jadwal Harian (Cell Override)</span>
              <button onClick={() => setSelectedCell(null)}>
                <X className="w-4 h-4" />
              </button>
            </div>
            <div className="p-4 space-y-3">
              <div className="text-[11.5px] bg-slate-100 dark:bg-slate-800 p-2.5 rounded-[2px] border border-slate-200 dark:border-slate-700">
                <div className="font-bold">{selectedCell.emp.full_name}</div>
                <div className="font-mono text-[10.5px] text-slate-500">
                  Tanggal: <b>{selectedCell.cell.date}</b> • Saat ini: <b>{selectedCell.cell.shift_code}</b>
                </div>
              </div>

              <div className="space-y-1.5">
                <div className="erp-label">Pilih Shift Pengganti:</div>
                {shifts
                  .filter((s) => s.is_active)
                  .map((s) => (
                    <button
                      key={s.id}
                      onClick={() =>
                        applyCellOverride(
                          selectedCell.emp.employee_id,
                          selectedCell.cell.date,
                          'shift',
                          s.id,
                        )
                      }
                      className="w-full flex items-center justify-between px-3 py-1.5 text-[11.5px] border border-slate-300 dark:border-slate-700 rounded-[2px] hover:bg-blue-50 dark:hover:bg-slate-800"
                    >
                      <span className="font-semibold flex items-center gap-2">
                        <span
                          className="w-2.5 h-2.5 rounded-[1px]"
                          style={{ backgroundColor: s.color_hex }}
                        />
                        <span className="font-mono font-bold">{s.code}</span> — {s.name}
                      </span>
                      <span className="font-mono text-[10.5px] text-slate-500">
                        {s.start_time.slice(0, 5)}–{s.end_time.slice(0, 5)}
                      </span>
                    </button>
                  ))}

                <button
                  onClick={() =>
                    applyCellOverride(
                      selectedCell.emp.employee_id,
                      selectedCell.cell.date,
                      'off',
                    )
                  }
                  className="w-full flex items-center justify-between px-3 py-1.5 text-[11.5px] border border-slate-300 dark:border-slate-700 rounded-[2px] hover:bg-slate-100 dark:hover:bg-slate-800 font-semibold text-rose-600"
                >
                  <span>Set Libur / Day Off (OFF)</span>
                  <span className="font-mono text-[10px]">OFF</span>
                </button>

                {selectedCell.cell.is_override && (
                  <button
                    onClick={() =>
                      applyCellOverride(
                        selectedCell.emp.employee_id,
                        selectedCell.cell.date,
                        'reset',
                      )
                    }
                    className="w-full py-1.5 text-[11px] text-slate-500 hover:underline"
                  >
                    Kembalikan ke Shift Default ({selectedCell.emp.default_shift_code})
                  </button>
                )}
              </div>
            </div>
          </div>
        </div>
      )}

      {/* MODAL 2: MASTER SHIFT DEFINITION WINDOW */}
      {showShiftModal && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center p-4 z-50">
          <div className="erp-panel w-full max-w-lg overflow-hidden">
            <div className="erp-panel-header">
              <span className="erp-panel-title">
                {editingShift ? `Edit Master Shift [${editingShift.code}]` : 'Definisi Master Shift Baru'}
              </span>
              <button onClick={() => setShowShiftModal(false)}>
                <X className="w-4 h-4" />
              </button>
            </div>
            <form onSubmit={handleSaveShift} className="p-4 space-y-3">
              <div className="grid grid-cols-3 gap-3">
                <div>
                  <label className="erp-label">Kode Shift *</label>
                  <input
                    required
                    value={shiftForm.code}
                    onChange={(e) => setShiftForm({ ...shiftForm, code: e.target.value })}
                    className="erp-input font-mono uppercase"
                  />
                </div>
                <div className="col-span-2">
                  <label className="erp-label">Nama Shift *</label>
                  <input
                    required
                    placeholder="Contoh: Morning Ops (07:00 - 16:00)"
                    value={shiftForm.name}
                    onChange={(e) => setShiftForm({ ...shiftForm, name: e.target.value })}
                    className="erp-input"
                  />
                </div>
              </div>

              <div className="grid grid-cols-4 gap-2.5">
                <div>
                  <label className="erp-label">Jam Masuk</label>
                  <input
                    type="time"
                    required
                    value={shiftForm.start_time}
                    onChange={(e) => setShiftForm({ ...shiftForm, start_time: e.target.value })}
                    className="erp-input font-mono"
                  />
                </div>
                <div>
                  <label className="erp-label">Jam Pulang</label>
                  <input
                    type="time"
                    required
                    value={shiftForm.end_time}
                    onChange={(e) => setShiftForm({ ...shiftForm, end_time: e.target.value })}
                    className="erp-input font-mono"
                  />
                </div>
                <div>
                  <label className="erp-label">Istirahat (Mnt)</label>
                  <input
                    type="number"
                    min={0}
                    value={shiftForm.break_minutes}
                    onChange={(e) =>
                      setShiftForm({ ...shiftForm, break_minutes: Number(e.target.value) })
                    }
                    className="erp-input font-mono"
                  />
                </div>
                <div>
                  <label className="erp-label">Tol. Telat (Mnt)</label>
                  <input
                    type="number"
                    min={0}
                    value={shiftForm.late_tolerance_minutes}
                    onChange={(e) =>
                      setShiftForm({
                        ...shiftForm,
                        late_tolerance_minutes: Number(e.target.value),
                      })
                    }
                    className="erp-input font-mono"
                  />
                </div>
              </div>

              <div>
                <label className="erp-label">Hari Kerja Aktif Default</label>
                <div className="flex gap-1.5">
                  {WEEKDAYS.map((w) => {
                    const active = shiftForm.work_days.includes(w.n);
                    return (
                      <button
                        type="button"
                        key={w.n}
                        onClick={() =>
                          setShiftForm((prev) => ({
                            ...prev,
                            work_days: active
                              ? prev.work_days.filter((x) => x !== w.n)
                              : [...prev.work_days, w.n],
                          }))
                        }
                        className={`flex-1 h-7 text-[11px] font-bold rounded-[2px] border ${
                          active
                            ? 'bg-[#0070F2] text-white border-[#005AC2]'
                            : 'bg-slate-100 dark:bg-slate-800 border-slate-300 dark:border-slate-700 text-slate-500'
                        }`}
                      >
                        {w.label}
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3 items-center">
                <div>
                  <label className="erp-label">Warna Label Roster</label>
                  <div className="flex gap-1.5">
                    {COLOR_SWATCHES.map((hex) => (
                      <button
                        type="button"
                        key={hex}
                        onClick={() => setShiftForm({ ...shiftForm, color_hex: hex })}
                        className={`w-6 h-6 rounded-[2px] border-2 ${
                          shiftForm.color_hex === hex
                            ? 'border-slate-950 dark:border-white scale-110'
                            : 'border-transparent'
                        }`}
                        style={{ backgroundColor: hex }}
                      />
                    ))}
                  </div>
                </div>
                <div className="space-y-1.5 pt-3">
                  <label className="flex items-center gap-2 text-[11px] font-semibold">
                    <input
                      type="checkbox"
                      checked={shiftForm.is_overnight}
                      onChange={(e) =>
                        setShiftForm({ ...shiftForm, is_overnight: e.target.checked })
                      }
                    />
                    Shift Malam Lintas Hari (Overnight)
                  </label>
                  <label className="flex items-center gap-2 text-[11px] font-semibold">
                    <input
                      type="checkbox"
                      checked={shiftForm.is_active}
                      onChange={(e) =>
                        setShiftForm({ ...shiftForm, is_active: e.target.checked })
                      }
                    />
                    Status Shift Aktif
                  </label>
                </div>
              </div>

              <div>
                <label className="erp-label">Catatan / Keterangan Operasional</label>
                <input
                  value={shiftForm.description}
                  onChange={(e) => setShiftForm({ ...shiftForm, description: e.target.value })}
                  placeholder="Keterangan aturan shift..."
                  className="erp-input"
                />
              </div>

              <div className="pt-2 border-t border-slate-200 dark:border-slate-700 flex justify-end gap-2">
                <button
                  type="button"
                  onClick={() => setShowShiftModal(false)}
                  className="erp-btn-secondary"
                >
                  Batal
                </button>
                <button type="submit" className="erp-btn-primary">
                  Simpan Master Shift
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* MODAL 3: BULK ROSTER GENERATOR */}
      {showBulkModal && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center p-4 z-50">
          <div className="erp-panel w-full max-w-xl overflow-hidden">
            <div className="erp-panel-header">
              <span className="erp-panel-title">Bulk Roster Generator (Mass Schedule Assignment)</span>
              <button onClick={() => setShowBulkModal(false)}>
                <X className="w-4 h-4" />
              </button>
            </div>
            <form onSubmit={handleBulkAssign} className="p-4 space-y-3">
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="erp-label">Dari Tanggal</label>
                  <input
                    type="date"
                    required
                    value={bulkStart}
                    onChange={(e) => setBulkStart(e.target.value)}
                    className="erp-input font-mono"
                  />
                </div>
                <div>
                  <label className="erp-label">Sampai Tanggal</label>
                  <input
                    type="date"
                    required
                    value={bulkEnd}
                    onChange={(e) => setBulkEnd(e.target.value)}
                    className="erp-input font-mono"
                  />
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="erp-label">Aksi Penjadwalan</label>
                  <select
                    value={bulkMode}
                    onChange={(e) => setBulkMode(e.target.value as 'shift' | 'off' | 'reset')}
                    className="erp-input"
                  >
                    <option value="shift">Assign Shift Tertentu</option>
                    <option value="off">Set Hari Libur (OFF)</option>
                    <option value="reset">Reset ke Shift Default Karyawan</option>
                  </select>
                </div>
                {bulkMode === 'shift' && (
                  <div>
                    <label className="erp-label">Target Shift</label>
                    <select
                      value={bulkShiftId}
                      onChange={(e) => setBulkShiftId(e.target.value)}
                      className="erp-input"
                    >
                      {shifts
                        .filter((s) => s.is_active)
                        .map((s) => (
                          <option key={s.id} value={s.id}>
                            [{s.code}] {s.name}
                          </option>
                        ))}
                    </select>
                  </div>
                )}
              </div>

              <div>
                <label className="erp-label">Terapkan Hanya Pada Hari:</label>
                <div className="flex gap-1.5">
                  {WEEKDAYS.map((w) => {
                    const active = bulkWeekdays.includes(w.n);
                    return (
                      <button
                        type="button"
                        key={w.n}
                        onClick={() =>
                          setBulkWeekdays((prev) =>
                            active ? prev.filter((x) => x !== w.n) : [...prev, w.n],
                          )
                        }
                        className={`flex-1 h-7 text-[11px] font-bold rounded-[2px] border ${
                          active
                            ? 'bg-[#0070F2] text-white border-[#005AC2]'
                            : 'bg-slate-100 dark:bg-slate-800 border-slate-300 text-slate-500'
                        }`}
                      >
                        {w.label}
                      </button>
                    );
                  })}
                </div>
              </div>

              <div>
                <div className="flex items-center justify-between mb-1">
                  <label className="erp-label mb-0">
                    Pilih Karyawan ({bulkEmpIds.length} terpilih)
                  </label>
                  <div className="flex gap-2 text-[10.5px]">
                    <button
                      type="button"
                      onClick={() =>
                        setBulkEmpIds(roster?.rows.map((r) => r.employee_id) ?? [])
                      }
                      className="text-[#0070F2] font-semibold hover:underline"
                    >
                      Pilih Semua
                    </button>
                    <button
                      type="button"
                      onClick={() => setBulkEmpIds([])}
                      className="text-slate-500 hover:underline"
                    >
                      Kosongkan
                    </button>
                  </div>
                </div>
                <div className="max-h-40 overflow-y-auto border border-slate-300 dark:border-slate-700 rounded-[2px] divide-y divide-slate-200 dark:divide-slate-800">
                  {(roster?.rows ?? []).map((r) => {
                    const checked = bulkEmpIds.includes(r.employee_id);
                    return (
                      <label
                        key={r.employee_id}
                        className="flex items-center justify-between px-2.5 py-1.5 text-[11px] hover:bg-slate-50 dark:hover:bg-slate-800 cursor-pointer"
                      >
                        <span className="flex items-center gap-2">
                          <input
                            type="checkbox"
                            checked={checked}
                            onChange={() =>
                              setBulkEmpIds((prev) =>
                                checked
                                  ? prev.filter((id) => id !== r.employee_id)
                                  : [...prev, r.employee_id],
                              )
                            }
                          />
                          <span className="font-mono text-slate-500">{r.employee_code}</span>
                          <span className="font-semibold">{r.full_name}</span>
                        </span>
                        <span className="text-[10px] text-slate-400">{r.department_name}</span>
                      </label>
                    );
                  })}
                </div>
              </div>

              <div className="pt-2 border-t border-slate-200 dark:border-slate-700 flex justify-end gap-2">
                <button
                  type="button"
                  onClick={() => setShowBulkModal(false)}
                  className="erp-btn-secondary"
                >
                  Batal
                </button>
                <button type="submit" className="erp-btn-primary">
                  Terapkan Jadwal Massal
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}
