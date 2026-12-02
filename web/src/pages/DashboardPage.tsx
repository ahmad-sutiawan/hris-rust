import { useEffect, useState } from 'react';
import {
  Users,
  UserCheck,
  Clock,
  CalendarOff,
  CheckSquare,
  MapPin,
  RefreshCw,
} from 'lucide-react';
import { apiFetch } from '../lib/api';

interface Overview {
  work_date: string;
  total_employees: number;
  present_today: number;
  late_today: number;
  on_leave_today: number;
  pending_approvals: number;
  total_offices: number;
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

interface TeamMonitoring {
  members: TeamMember[];
}

export function DashboardPage() {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [members, setMembers] = useState<TeamMember[]>([]);
  const [loading, setLoading] = useState(true);

  async function load() {
    setLoading(true);
    try {
      const [ov, tm] = await Promise.all([
        apiFetch<Overview>('/api/v1/admin/overview'),
        apiFetch<TeamMonitoring>('/api/v1/manager/team-monitoring'),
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

  const statusBadge = (status: string) => {
    switch (status) {
      case 'present':
        return 'bg-emerald-100 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300';
      case 'late':
        return 'bg-amber-100 text-amber-700 dark:bg-amber-950 dark:text-amber-300';
      case 'on_leave':
        return 'bg-indigo-100 text-indigo-700 dark:bg-indigo-950 dark:text-indigo-300';
      default:
        return 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-400';
    }
  };

  const statusLabel = (status: string) => {
    switch (status) {
      case 'present':
        return 'Hadir Tepat Waktu';
      case 'late':
        return 'Terlambat';
      case 'on_leave':
        return 'Sedang Cuti';
      default:
        return 'Belum Absen';
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-extrabold">Dashboard Kehadiran Live</h2>
          <p className="text-sm text-slate-500">
            Ringkasan real-time karyawan & status absensi hari ini ({overview?.work_date ?? '...'})
          </p>
        </div>
        <button
          onClick={load}
          className="inline-flex items-center gap-2 px-4 py-2 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 text-sm font-semibold hover:bg-slate-50"
        >
          <RefreshCw className={`w-4 h-4 ${loading ? 'animate-spin' : ''}`} />
          Refresh
        </button>
      </div>

      <div className="grid grid-cols-2 lg:grid-cols-6 gap-4">
        <StatCard icon={Users} label="Total Karyawan" value={overview?.total_employees ?? 0} color="text-indigo-600" />
        <StatCard icon={UserCheck} label="Hadir Hari Ini" value={overview?.present_today ?? 0} color="text-emerald-600" />
        <StatCard icon={Clock} label="Terlambat" value={overview?.late_today ?? 0} color="text-amber-600" />
        <StatCard icon={CalendarOff} label="Sedang Cuti" value={overview?.on_leave_today ?? 0} color="text-sky-600" />
        <StatCard icon={CheckSquare} label="Pending Approval" value={overview?.pending_approvals ?? 0} color="text-rose-600" />
        <StatCard icon={MapPin} label="Lokasi Kantor" value={overview?.total_offices ?? 0} color="text-teal-600" />
      </div>

      <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 overflow-hidden">
        <div className="px-6 py-4 border-b border-slate-200 dark:border-slate-800">
          <h3 className="font-bold">Monitoring Tim Hari Ini</h3>
        </div>
        <div className="overflow-x-auto">
          <table className="w-full text-sm text-left">
            <thead className="bg-slate-50 dark:bg-slate-800/60 text-xs uppercase text-slate-500">
              <tr>
                <th className="px-6 py-3">Karyawan</th>
                <th className="px-6 py-3">Departemen</th>
                <th className="px-6 py-3">Kantor</th>
                <th className="px-6 py-3">Clock In</th>
                <th className="px-6 py-3">Clock Out</th>
                <th className="px-6 py-3">Status</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
              {members.map((m) => (
                <tr key={m.employee_id} className="hover:bg-slate-50/70 dark:hover:bg-slate-800/30">
                  <td className="px-6 py-3.5">
                    <div className="font-semibold">{m.full_name}</div>
                    <div className="text-xs text-slate-500">
                      {m.employee_code} • {m.job_title}
                    </div>
                  </td>
                  <td className="px-6 py-3.5">{m.department_name}</td>
                  <td className="px-6 py-3.5 text-slate-500">{m.office_name ?? '-'}</td>
                  <td className="px-6 py-3.5 tabular-nums font-medium">
                    {m.clock_in_at ? new Date(m.clock_in_at).toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' }) : '--:--'}
                  </td>
                  <td className="px-6 py-3.5 tabular-nums font-medium">
                    {m.clock_out_at ? new Date(m.clock_out_at).toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' }) : '--:--'}
                  </td>
                  <td className="px-6 py-3.5">
                    <span className={`px-2.5 py-1 rounded-full text-xs font-semibold ${statusBadge(m.live_status)}`}>
                      {statusLabel(m.live_status)}
                    </span>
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

function StatCard({
  icon: Icon,
  label,
  value,
  color,
}: {
  icon: React.ComponentType<{ className?: string }>;
  label: string;
  value: number;
  color: string;
}) {
  return (
    <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-4">
      <Icon className={`w-5 h-5 ${color} mb-2`} />
      <div className="text-2xl font-extrabold tabular-nums">{value}</div>
      <div className="text-xs text-slate-500 font-medium mt-0.5">{label}</div>
    </div>
  );
}
