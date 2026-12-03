import { useEffect, useState } from 'react';
import { Download, Eye, FileSpreadsheet, X } from 'lucide-react';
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
    <div className="space-y-3">
      <div className="erp-panel px-3.5 py-2 flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <FileSpreadsheet className="w-4 h-4 text-[#0070F2]" />
          <div>
            <h2 className="text-[13px] font-bold uppercase tracking-wide text-slate-900 dark:text-white">
              TIME & ATTENDANCE AUDIT LEDGER
            </h2>
            <p className="text-[10.5px] text-slate-500">
              Jurnal kehadiran bulanan, verifikasi jarak geofence, skor biometrik, durasi kerja, dan ekspor CSV
            </p>
          </div>
        </div>
        <div className="flex items-center gap-2">
          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value)}
            className="erp-input w-36"
          >
            <option value="all">Semua Status</option>
            <option value="on_time">ON TIME</option>
            <option value="late">LATE</option>
          </select>
          <input
            type="month"
            value={month}
            onChange={(e) => {
              setMonth(e.target.value);
              load(e.target.value);
            }}
            className="erp-input w-36 font-mono"
          />
          <button onClick={() => downloadCsvReport(month)} className="erp-btn-primary bg-emerald-600 border-emerald-700 hover:bg-emerald-700">
            <Download className="w-3.5 h-3.5" />
            Export CSV
          </button>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-2.5">
        <div className="erp-panel p-2.5 border-l-[3px] border-l-[#0070F2]">
          <div className="text-[10px] font-bold uppercase text-slate-500">Total Entries</div>
          <div className="text-[16px] font-mono font-bold mt-0.5">{rows.length}</div>
        </div>
        <div className="erp-panel p-2.5 border-l-[3px] border-l-emerald-600">
          <div className="text-[10px] font-bold uppercase text-slate-500">On-Time Records</div>
          <div className="text-[16px] font-mono font-bold text-emerald-600 mt-0.5">{onTimeCount}</div>
        </div>
        <div className="erp-panel p-2.5 border-l-[3px] border-l-amber-500">
          <div className="text-[10px] font-bold uppercase text-slate-500">Late Exceptions</div>
          <div className="text-[16px] font-mono font-bold text-amber-600 mt-0.5">{lateCount}</div>
        </div>
      </div>

      <div className="erp-panel overflow-hidden">
        <div className="overflow-x-auto">
          <table className="w-full border-collapse">
            <thead>
              <tr>
                <th className="erp-th text-left">Tanggal</th>
                <th className="erp-th text-left">NIK</th>
                <th className="erp-th text-left">Nama Karyawan</th>
                <th className="erp-th text-left">Departemen & Site</th>
                <th className="erp-th text-center">Clock In</th>
                <th className="erp-th text-center">Clock Out</th>
                <th className="erp-th text-center">Durasi</th>
                <th className="erp-th text-right">Jarak / Liveness</th>
                <th className="erp-th text-center">Status</th>
                <th className="erp-th text-center">Audit</th>
              </tr>
            </thead>
            <tbody>
              {loading ? (
                <tr>
                  <td colSpan={10} className="erp-td py-8 text-center text-slate-400">
                    Memuat data ledger absensi...
                  </td>
                </tr>
              ) : visible.length === 0 ? (
                <tr>
                  <td colSpan={10} className="erp-td py-8 text-center text-slate-400">
                    Tidak ada catatan absensi untuk periode {month}.
                  </td>
                </tr>
              ) : (
                visible.map((r) => (
                  <tr key={r.id} className="hover:bg-blue-50/40 dark:hover:bg-slate-800/40">
                    <td className="erp-td font-mono font-semibold">{r.work_date}</td>
                    <td className="erp-td font-mono text-[#0070F2] font-bold">{r.employee_code}</td>
                    <td className="erp-td font-semibold">{r.full_name}</td>
                    <td className="erp-td">
                      <div>{r.department_name}</div>
                      <div className="text-[10px] text-slate-500">{r.office_name ?? '-'}</div>
                    </td>
                    <td className="erp-td text-center font-mono">
                      {r.clock_in_at
                        ? new Date(r.clock_in_at).toLocaleTimeString('id-ID', {
                            hour: '2-digit',
                            minute: '2-digit',
                          })
                        : '--:--'}
                    </td>
                    <td className="erp-td text-center font-mono">
                      {r.clock_out_at
                        ? new Date(r.clock_out_at).toLocaleTimeString('id-ID', {
                            hour: '2-digit',
                            minute: '2-digit',
                          })
                        : '--:--'}
                    </td>
                    <td className="erp-td text-center font-mono">
                      {r.work_duration_minutes != null
                        ? `${Math.floor(r.work_duration_minutes / 60)}j ${r.work_duration_minutes % 60}m`
                        : '-'}
                    </td>
                    <td className="erp-td text-right font-mono">
                      {r.clock_in_distance_meters != null ? `${r.clock_in_distance_meters.toFixed(1)}m` : '-'} /{' '}
                      {r.clock_in_smile_score != null ? `${Math.round(r.clock_in_smile_score * 100)}%` : '-'}
                    </td>
                    <td className="erp-td text-center">
                      <span
                        className={`erp-badge ${
                          r.status === 'late'
                            ? 'bg-amber-50 border-amber-300 text-amber-700'
                            : 'bg-emerald-50 border-emerald-300 text-emerald-700'
                        }`}
                      >
                        {r.status}
                      </span>
                    </td>
                    <td className="erp-td text-center">
                      <button
                        onClick={() => setSelected(r)}
                        className="erp-btn-secondary h-6 px-2"
                      >
                        <Eye className="w-3 h-3" />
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
        <div className="fixed inset-0 bg-black/55 flex items-center justify-center p-4 z-50">
          <div className="erp-panel w-full max-w-md overflow-hidden">
            <div className="erp-panel-header">
              <span className="erp-panel-title">ATTENDANCE RECORD AUDIT</span>
              <button onClick={() => setSelected(null)}>
                <X className="w-4 h-4" />
              </button>
            </div>
            <div className="p-4 space-y-2 text-[11.5px] font-mono">
              <div>EMPLOYEE: <b>[{selected.employee_code}] {selected.full_name}</b></div>
              <div>WORK_DATE: <b>{selected.work_date}</b></div>
              <div>SITE_NAME: <b>{selected.office_name ?? '-'}</b></div>
              <div>DISTANCE: <b>{selected.clock_in_distance_meters != null ? `${selected.clock_in_distance_meters.toFixed(2)} meters` : '-'}</b></div>
              <div>LIVENESS_SMILE: <b>{selected.clock_in_smile_score != null ? `${Math.round(selected.clock_in_smile_score * 100)}%` : '-'}</b></div>
              <div>SYNC_CHANNEL: <b>{selected.is_offline_sync ? 'OFFLINE_ENCRYPTED_QUEUE' : 'REALTIME_TLS'}</b></div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
