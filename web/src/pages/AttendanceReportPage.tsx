import { useEffect, useState } from 'react';
import { Download, Eye, X } from 'lucide-react';
import { apiFetch, downloadCsvReport } from '../lib/api';

interface ReportRow {
  id: string;
  work_date: string;
  employee_code: string;
  full_name: string;
  department_name: string;
  office_name: string | null;
  clock_in_at: string | null;
  clock_out_at: string | null;
  clock_in_distance_meters: number | null;
  clock_in_smile_score: number | null;
  work_duration_minutes: number | null;
  status: string;
  is_offline_sync: boolean;
}

export function AttendanceReportPage() {
  const [month, setMonth] = useState(new Date().toISOString().slice(0, 7));
  const [statusFilter, setStatusFilter] = useState('all');
  const [rows, setRows] = useState<ReportRow[]>([]);
  const [loading, setLoading] = useState(false);
  const [selected, setSelected] = useState<ReportRow | null>(null);

  async function load(m = month) {
    setLoading(true);
    try {
      const data = await apiFetch<ReportRow[]>(
        `/api/v1/admin/attendance-report?month=${encodeURIComponent(m)}`,
      );
      setRows(data);
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    load();
  }, []);

  const visible = statusFilter === 'all' ? rows : rows.filter((r) => r.status === statusFilter);
  const onTimeCount = rows.filter((r) => r.status === 'on_time').length;
  const lateCount = rows.filter((r) => r.status === 'late').length;

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-extrabold">Laporan Absensi Bulanan</h2>
          <p className="text-sm text-slate-500">
            Rekapitulasi kehadiran, jarak GPS, skor liveness senyum, durasi kerja, dan ekspor CSV
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value)}
            className="px-3 py-2 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 text-sm"
          >
            <option value="all">Semua Status</option>
            <option value="on_time">Tepat Waktu</option>
            <option value="late">Terlambat</option>
          </select>
          <input
            type="month"
            value={month}
            onChange={(e) => {
              setMonth(e.target.value);
              load(e.target.value);
            }}
            className="px-3 py-2 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 text-sm"
          />
          <button
            onClick={() => downloadCsvReport(month)}
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-sm font-semibold"
          >
            <Download className="w-4 h-4" />
            Export CSV
          </button>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-4">
        <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-4">
          <div className="text-xs text-slate-500">Total Log Kehadiran</div>
          <div className="text-2xl font-extrabold tabular-nums mt-1">{rows.length}</div>
        </div>
        <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-4">
          <div className="text-xs text-slate-500">Tepat Waktu</div>
          <div className="text-2xl font-extrabold text-emerald-600 tabular-nums mt-1">{onTimeCount}</div>
        </div>
        <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-4">
          <div className="text-xs text-slate-500">Terlambat</div>
          <div className="text-2xl font-extrabold text-amber-600 tabular-nums mt-1">{lateCount}</div>
        </div>
      </div>

      <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 overflow-hidden">
        <div className="overflow-x-auto">
          <table className="w-full text-sm text-left">
            <thead className="bg-slate-50 dark:bg-slate-800/60 text-xs uppercase text-slate-500">
              <tr>
                <th className="px-4 py-3">Tanggal</th>
                <th className="px-4 py-3">Karyawan</th>
                <th className="px-4 py-3">Kantor</th>
                <th className="px-4 py-3">In / Out / Durasi</th>
                <th className="px-4 py-3">Jarak / Senyum</th>
                <th className="px-4 py-3">Status</th>
                <th className="px-4 py-3 text-right">Detail</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
              {loading ? (
                <tr>
                  <td colSpan={7} className="px-4 py-10 text-center text-slate-400">
                    Memuat laporan...
                  </td>
                </tr>
              ) : visible.length === 0 ? (
                <tr>
                  <td colSpan={7} className="px-4 py-10 text-center text-slate-400">
                    Belum ada log absensi pada filter ini.
                  </td>
                </tr>
              ) : (
                visible.map((r) => (
                  <tr key={r.id}>
                    <td className="px-4 py-3 tabular-nums font-medium">{r.work_date}</td>
                    <td className="px-4 py-3">
                      <div className="font-semibold">{r.full_name}</div>
                      <div className="text-xs text-slate-500">
                        {r.employee_code} • {r.department_name}
                      </div>
                    </td>
                    <td className="px-4 py-3 text-xs">{r.office_name ?? '-'}</td>
                    <td className="px-4 py-3 tabular-nums text-xs">
                      {r.clock_in_at
                        ? new Date(r.clock_in_at).toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' })
                        : '--:--'}{' '}
                      /{' '}
                      {r.clock_out_at
                        ? new Date(r.clock_out_at).toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' })
                        : '--:--'}
                      {r.work_duration_minutes != null && (
                        <span className="text-slate-400 ml-1">
                          ({Math.floor(r.work_duration_minutes / 60)}j {r.work_duration_minutes % 60}m)
                        </span>
                      )}
                    </td>
                    <td className="px-4 py-3 tabular-nums text-xs">
                      {r.clock_in_distance_meters != null ? `${r.clock_in_distance_meters.toFixed(1)} m` : '-'} •{' '}
                      {r.clock_in_smile_score != null ? `${Math.round(r.clock_in_smile_score * 100)}%` : '-'}
                    </td>
                    <td className="px-4 py-3">
                      <span
                        className={`px-2.5 py-1 rounded-full text-xs font-semibold ${
                          r.status === 'late'
                            ? 'bg-amber-100 text-amber-700'
                            : 'bg-emerald-100 text-emerald-700'
                        }`}
                      >
                        {r.status}
                      </span>
                    </td>
                    <td className="px-4 py-3 text-right">
                      <button
                        onClick={() => setSelected(r)}
                        className="p-1.5 rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800"
                      >
                        <Eye className="w-4 h-4" />
                      </button>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </div>

      {selected && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center p-4 z-50">
          <div className="bg-white dark:bg-slate-900 rounded-2xl max-w-md w-full p-6 space-y-3 text-sm">
            <div className="flex justify-between items-center">
              <h3 className="font-bold text-lg">Detail Audit Absensi</h3>
              <button onClick={() => setSelected(null)}>
                <X className="w-5 h-5" />
              </button>
            </div>
            <div className="space-y-2 text-xs">
              <div><span className="text-slate-400">Karyawan:</span> <b>{selected.full_name} ({selected.employee_code})</b></div>
              <div><span className="text-slate-400">Tanggal:</span> <b>{selected.work_date}</b></div>
              <div><span className="text-slate-400">Lokasi Kantor:</span> <b>{selected.office_name ?? '-'}</b></div>
              <div><span className="text-slate-400">Jarak Geofence:</span> <b>{selected.clock_in_distance_meters != null ? `${selected.clock_in_distance_meters.toFixed(1)} meter` : '-'}</b></div>
              <div><span className="text-slate-400">Skor Liveness Senyum:</span> <b>{selected.clock_in_smile_score != null ? `${Math.round(selected.clock_in_smile_score * 100)}%` : '-'}</b></div>
              <div><span className="text-slate-400">Metode Sinkronisasi:</span> <b>{selected.is_offline_sync ? 'Offline Encrypted Sync' : 'Real-Time Online'}</b></div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
