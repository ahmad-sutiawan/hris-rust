import { useEffect, useState } from 'react';
import {
  Activity,
  ArrowUpRight,
  Building2,
  CalendarClock,
  CheckSquare,
  Clock,
  MapPin,
  RefreshCw,
  Users,
  Wallet,
} from 'lucide-react';
import { apiFetch } from '../lib/api';
import type { NavKey } from '../App';

interface DeptMetric {
  id: string;
  code: string;
  name: string;
  total_employees: number;
  present_today: number;
}

interface ShiftMetric {
  id: string;
  code: string;
  name: string;
  start_time: string;
  end_time: string;
  late_tolerance_minutes: number;
  is_overnight: boolean;
  color_hex: string;
  is_active: boolean;
  assigned_employees_count: number;
}

interface Overview {
  work_date: string;
  total_employees: number;
  inactive_employees: number;
  present_today: number;
  late_today: number;
  on_leave_today: number;
  pending_approvals: number;
  total_offices: number;
  total_shifts: number;
  monthly_payroll_estimate: number;
  departments: DeptMetric[];
  shifts: ShiftMetric[];
}

interface TeamMember {
  employee_id: string;
  employee_code: string;
  full_name: string;
  job_title: string;
  department_name: string;
  live_status: string;
  clock_in_at: string | null;
  clock_out_at: string | null;
  office_name: string | null;
}

const fmtIdrCompact = (v: number) =>
  new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    maximumFractionDigits: 0,
  }).format(v);

export function DashboardPage({ onNavigate }: { onNavigate: (k: NavKey) => void }) {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [members, setMembers] = useState<TeamMember[]>([]);
  const [statusFilter, setStatusFilter] = useState('all');
  const [loading, setLoading] = useState(true);

  async function load() {
    setLoading(true);
    try {
      const [ov, tm] = await Promise.all([
        apiFetch<Overview>('/api/v1/admin/overview'),
        apiFetch<{ members: TeamMember[] }>('/api/v1/manager/team-monitoring'),
      ]);
      setOverview(ov);
      setMembers(tm.members);
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    load();
  }, []);

  const attRate =
    overview && overview.total_employees > 0
      ? Math.round((overview.present_today / overview.total_employees) * 100)
      : 0;

  const filteredMembers =
    statusFilter === 'all'
      ? members
      : members.filter((m) => m.live_status === statusFilter);

  return (
    <div className="space-y-3.5">
      {/* Top ERP Command Strip */}
      <div className="erp-panel px-3.5 py-2 flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2.5">
          <Activity className="w-4 h-4 text-[#0070F2]" />
          <div>
            <div className="text-[12.5px] font-bold text-slate-900 dark:text-white">
              WORKFORCE EXECUTIVE COCKPIT
            </div>
            <div className="text-[10.5px] text-slate-500 font-mono">
              POSTING DATE: {overview?.work_date ?? '----'} • SITES: {overview?.total_offices ?? 0} • ACTIVE SHIFTS: {overview?.total_shifts ?? 0}
            </div>
          </div>
        </div>
        <div className="flex items-center gap-1.5">
          <button onClick={() => onNavigate('shifts')} className="erp-btn-secondary">
            <CalendarClock className="w-3.5 h-3.5 text-[#0070F2]" />
            Atur Shift & Roster
          </button>
          <button onClick={() => onNavigate('employees')} className="erp-btn-secondary">
            <Users className="w-3.5 h-3.5 text-emerald-600" />
            Master Karyawan
          </button>
          <button onClick={load} className="erp-btn-primary">
            <RefreshCw className={`w-3 h-3 ${loading ? 'animate-spin' : ''}`} />
            Refresh Data
          </button>
        </div>
      </div>

      {/* 6 Dense KPI Telemetry Tiles */}
      <div className="grid grid-cols-2 md:grid-cols-3 xl:grid-cols-6 gap-2.5">
        <KpiTile
          code="KPI-01"
          label="Active Headcount"
          value={String(overview?.total_employees ?? 0)}
          sub={`Nonaktif: ${overview?.inactive_employees ?? 0}`}
          accent="border-l-[#0070F2]"
        />
        <KpiTile
          code="KPI-02"
          label="Present Today"
          value={`${overview?.present_today ?? 0} (${attRate}%)`}
          sub="Real-time Biometric In"
          accent="border-l-emerald-600"
        />
        <KpiTile
          code="KPI-03"
          label="Late Arrivals"
          value={String(overview?.late_today ?? 0)}
          sub="Melebihi toleransi shift"
          accent="border-l-amber-500"
        />
        <KpiTile
          code="KPI-04"
          label="Approved Leave"
          value={String(overview?.on_leave_today ?? 0)}
          sub="Cuti / Izin hari ini"
          accent="border-l-sky-500"
        />
        <KpiTile
          code="KPI-05"
          label="Pending Approvals"
          value={String(overview?.pending_approvals ?? 0)}
          sub="Klik untuk proses"
          accent="border-l-rose-600"
          onClick={() => onNavigate('approvals')}
        />
        <KpiTile
          code="KPI-06"
          label="Est. Base Payroll"
          value={fmtIdrCompact(overview?.monthly_payroll_estimate ?? 0)}
          sub="Gaji Pokok + Tunj. Tetap"
          accent="border-l-indigo-600"
          monoSmall
          onClick={() => onNavigate('payroll')}
        />
      </div>

      {/* Middle Split: Shift Coverage Matrix + Department Utilization */}
      <div className="grid lg:grid-cols-12 gap-3.5">
        {/* Shift Allocation Monitor (7 cols) */}
        <div className="lg:col-span-7 erp-panel overflow-hidden">
          <div className="erp-panel-header">
            <span className="erp-panel-title">
              <CalendarClock className="w-3.5 h-3.5 text-[#0070F2]" />
              Distribusi Shift Kerja Aktif (Master Shift)
            </span>
            <button
              onClick={() => onNavigate('shifts')}
              className="text-[10.5px] font-semibold text-[#0070F2] hover:underline inline-flex items-center gap-0.5"
            >
              Buka Shift & Roster Planner <ArrowUpRight className="w-3 h-3" />
            </button>
          </div>
          <div className="overflow-x-auto">
            <table className="w-full border-collapse">
              <thead>
                <tr>
                  <th className="erp-th text-left">Kode</th>
                  <th className="erp-th text-left">Nama Shift</th>
                  <th className="erp-th text-center">Jam Kerja</th>
                  <th className="erp-th text-center">Toleransi</th>
                  <th className="erp-th text-center">Tipe</th>
                  <th className="erp-th text-right">Personel</th>
                </tr>
              </thead>
              <tbody>
                {(overview?.shifts ?? []).map((s) => (
                  <tr key={s.id} className="hover:bg-slate-50 dark:hover:bg-slate-800/40">
                    <td className="erp-td font-mono font-bold">
                      <span
                        className="inline-block w-2 h-2 rounded-[1px] mr-1.5 align-middle"
                        style={{ backgroundColor: s.color_hex }}
                      />
                      {s.code}
                    </td>
                    <td className="erp-td font-medium">{s.name}</td>
                    <td className="erp-td text-center font-mono text-[11px]">
                      {s.start_time.slice(0, 5)} – {s.end_time.slice(0, 5)}
                    </td>
                    <td className="erp-td text-center font-mono text-[11px]">
                      {s.late_tolerance_minutes} mnt
                    </td>
                    <td className="erp-td text-center">
                      {s.is_overnight ? (
                        <span className="erp-badge bg-purple-50 dark:bg-purple-950/60 border-purple-300 dark:border-purple-800 text-purple-700 dark:text-purple-300">
                          Overnight
                        </span>
                      ) : (
                        <span className="erp-badge bg-slate-100 dark:bg-slate-800 border-slate-300 dark:border-slate-700 text-slate-600 dark:text-slate-300">
                          Reguler
                        </span>
                      )}
                    </td>
                    <td className="erp-td text-right font-mono font-bold tabular-nums">
                      {s.assigned_employees_count} org
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>

        {/* Departmental Utilization (5 cols) */}
        <div className="lg:col-span-5 erp-panel overflow-hidden flex flex-col justify-between">
          <div>
            <div className="erp-panel-header">
              <span className="erp-panel-title">
                <Building2 className="w-3.5 h-3.5 text-teal-600" />
                Kehadiran per Departemen
              </span>
              <span className="text-[10px] font-mono text-slate-400">LIVE RATIO</span>
            </div>
            <div className="p-3 space-y-2.5">
              {(overview?.departments ?? []).map((d) => {
                const pct =
                  d.total_employees > 0
                    ? Math.round((d.present_today / d.total_employees) * 100)
                    : 0;
                return (
                  <div key={d.id} className="space-y-1">
                    <div className="flex items-center justify-between text-[11px]">
                      <span className="font-semibold">
                        <span className="font-mono text-[10px] text-slate-400 mr-1.5">
                          [{d.code}]
                        </span>
                        {d.name}
                      </span>
                      <span className="font-mono text-[11px] tabular-nums">
                        <b>{d.present_today}</b>/{d.total_employees} ({pct}%)
                      </span>
                    </div>
                    <div className="h-1.5 w-full bg-slate-200 dark:bg-slate-800 rounded-[1px] overflow-hidden">
                      <div
                        className="h-full bg-[#0070F2] transition-all"
                        style={{ width: `${pct}%` }}
                      />
                    </div>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="px-3 py-2 bg-slate-50 dark:bg-slate-900/60 border-t border-slate-200 dark:border-slate-800 grid grid-cols-3 gap-2">
            <button onClick={() => onNavigate('offices')} className="erp-btn-secondary text-[10px] h-6">
              <MapPin className="w-3 h-3" /> Geofence
            </button>
            <button onClick={() => onNavigate('approvals')} className="erp-btn-secondary text-[10px] h-6">
              <CheckSquare className="w-3 h-3" /> Approvals
            </button>
            <button onClick={() => onNavigate('payroll')} className="erp-btn-secondary text-[10px] h-6">
              <Wallet className="w-3 h-3" /> Payroll
            </button>
          </div>
        </div>
      </div>

      {/* Bottom Live Workforce Telemetry Data Grid */}
      <div className="erp-panel overflow-hidden">
        <div className="erp-panel-header flex-wrap">
          <span className="erp-panel-title">
            <Clock className="w-3.5 h-3.5 text-emerald-600" />
            Live Attendance Telemetry ({filteredMembers.length} Records)
          </span>
          <div className="flex items-center gap-1">
            {[
              { k: 'all', l: 'Semua' },
              { k: 'present', l: 'Hadir' },
              { k: 'late', l: 'Terlambat' },
              { k: 'on_leave', l: 'Cuti' },
              { k: 'not_clocked_in', l: 'Belum Absen' },
            ].map((f) => (
              <button
                key={f.k}
                onClick={() => setStatusFilter(f.k)}
                className={`px-2 py-0.5 text-[10px] font-bold uppercase rounded-[2px] border ${
                  statusFilter === f.k
                    ? 'bg-[#0070F2] text-white border-[#005AC2]'
                    : 'bg-white dark:bg-slate-800 text-slate-600 dark:text-slate-300 border-slate-300 dark:border-slate-700'
                }`}
              >
                {f.l}
              </button>
            ))}
          </div>
        </div>
        <div className="overflow-x-auto">
          <table className="w-full border-collapse">
            <thead>
              <tr>
                <th className="erp-th text-left w-24">NIK</th>
                <th className="erp-th text-left">Nama Karyawan</th>
                <th className="erp-th text-left">Jabatan</th>
                <th className="erp-th text-left">Departemen</th>
                <th className="erp-th text-left">Titik Kantor</th>
                <th className="erp-th text-center w-24">Clock In</th>
                <th className="erp-th text-center w-24">Clock Out</th>
                <th className="erp-th text-center w-32">Status Live</th>
              </tr>
            </thead>
            <tbody>
              {filteredMembers.map((m) => (
                <tr key={m.employee_id} className="hover:bg-blue-50/40 dark:hover:bg-slate-800/50">
                  <td className="erp-td font-mono font-semibold text-[#0070F2] dark:text-sky-400">
                    {m.employee_code}
                  </td>
                  <td className="erp-td font-semibold">{m.full_name}</td>
                  <td className="erp-td text-slate-600 dark:text-slate-400">{m.job_title}</td>
                  <td className="erp-td">{m.department_name}</td>
                  <td className="erp-td text-slate-500">{m.office_name ?? '-'}</td>
                  <td className="erp-td text-center font-mono tabular-nums">
                    {m.clock_in_at
                      ? new Date(m.clock_in_at).toLocaleTimeString('id-ID', {
                          hour: '2-digit',
                          minute: '2-digit',
                        })
                      : '--:--'}
                  </td>
                  <td className="erp-td text-center font-mono tabular-nums">
                    {m.clock_out_at
                      ? new Date(m.clock_out_at).toLocaleTimeString('id-ID', {
                          hour: '2-digit',
                          minute: '2-digit',
                        })
                      : '--:--'}
                  </td>
                  <td className="erp-td text-center">
                    <StatusPill status={m.live_status} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}

function KpiTile({
  code,
  label,
  value,
  sub,
  accent,
  monoSmall,
  onClick,
}: {
  code: string;
  label: string;
  value: string;
  sub: string;
  accent: string;
  monoSmall?: boolean;
  onClick?: () => void;
}) {
  return (
    <div
      onClick={onClick}
      className={`erp-panel p-2.5 border-l-[3px] ${accent} ${
        onClick ? 'cursor-pointer hover:border-[#0070F2] transition' : ''
      }`}
    >
      <div className="flex items-center justify-between text-[9.5px] font-mono text-slate-400">
        <span>{code}</span>
        {onClick && <ArrowUpRight className="w-3 h-3 text-[#0070F2]" />}
      </div>
      <div className="text-[10.5px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400 mt-0.5 truncate">
        {label}
      </div>
      <div
        className={`font-mono font-bold tabular-nums text-slate-900 dark:text-white mt-1 truncate ${
          monoSmall ? 'text-[13px]' : 'text-[17px]'
        }`}
      >
        {value}
      </div>
      <div className="text-[10px] text-slate-400 truncate mt-0.5">{sub}</div>
    </div>
  );
}

function StatusPill({ status }: { status: string }) {
  switch (status) {
    case 'present':
      return (
        <span className="erp-badge bg-emerald-50 dark:bg-emerald-950/60 border-emerald-300 dark:border-emerald-800 text-emerald-700 dark:text-emerald-300">
          ● ON TIME
        </span>
      );
    case 'late':
      return (
        <span className="erp-badge bg-amber-50 dark:bg-amber-950/60 border-amber-300 dark:border-amber-800 text-amber-700 dark:text-amber-300">
          ▲ LATE
        </span>
      );
    case 'on_leave':
      return (
        <span className="erp-badge bg-sky-50 dark:bg-sky-950/60 border-sky-300 dark:border-sky-800 text-sky-700 dark:text-sky-300">
          ■ LEAVE
        </span>
      );
    default:
      return (
        <span className="erp-badge bg-slate-100 dark:bg-slate-800 border-slate-300 dark:border-slate-700 text-slate-500">
          ○ NO LOG
        </span>
      );
  }
}
