import { useEffect, useState } from 'react';
import { Check, X } from 'lucide-react';
import { apiFetch } from '../lib/api';

interface ApprovalItem {
  id: string;
  kind: string;
  employee_name: string;
  employee_code: string;
  title: string;
  subtitle: string;
  reason: string;
  status: string;
}

const CATEGORIES = [
  { key: 'all', label: 'Semua' },
  { key: 'leave', label: 'Cuti' },
  { key: 'attendance_correction', label: 'Koreksi Absen' },
  { key: 'overtime', label: 'Lembur' },
  { key: 'reimbursement', label: 'Klaim' },
  { key: 'loan', label: 'Pinjaman' },
  { key: 'shift_swap', label: 'Tukar Shift' },
];

export function ApprovalsPage({ onChanged }: { onChanged?: () => void }) {
  const [items, setItems] = useState<ApprovalItem[]>([]);
  const [filter, setFilter] = useState('all');
  const [loading, setLoading] = useState(true);
  const [rejectTarget, setRejectTarget] = useState<ApprovalItem | null>(null);
  const [rejectReason, setRejectReason] = useState('');

  async function load() {
    setLoading(true);
    try {
      const data = await apiFetch<ApprovalItem[]>('/api/v1/manager/approvals');
      setItems(data);
      onChanged?.();
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function decide(item: ApprovalItem, action: 'approve' | 'reject', rejection_reason?: string) {
    await apiFetch(`/api/v1/manager/approvals/${item.kind}/${item.id}/decision`, {
      method: 'POST',
      body: JSON.stringify({ action, rejection_reason }),
    });
    setRejectTarget(null);
    setRejectReason('');
    await load();
  }

  const visible = filter === 'all' ? items : items.filter((i) => i.kind === filter);

  return (
    <div className="space-y-5">
      <div>
        <h2 className="text-2xl font-extrabold">Unified Approval Center</h2>
        <p className="text-sm text-slate-500">
          Persetujuan satu pintu untuk Cuti, Koreksi Absensi, Lembur, Klaim, Pinjaman, dan Tukar Shift
        </p>
      </div>

      <div className="flex flex-wrap gap-2">
        {CATEGORIES.map((c) => {
          const count = c.key === 'all' ? items.length : items.filter((i) => i.kind === c.key).length;
          return (
            <button
              key={c.key}
              onClick={() => setFilter(c.key)}
              className={`px-3.5 py-1.5 rounded-full text-xs font-bold transition ${
                filter === c.key
                  ? 'bg-indigo-600 text-white'
                  : 'bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 text-slate-600 dark:text-slate-300'
              }`}
            >
              {c.label} ({count})
            </button>
          );
        })}
      </div>

      {loading ? (
        <div className="text-sm text-slate-400">Memuat antrean persetujuan...</div>
      ) : visible.length === 0 ? (
        <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-10 text-center text-slate-500">
          Tidak ada pengajuan yang menunggu persetujuan pada kategori ini.
        </div>
      ) : (
        <div className="grid md:grid-cols-2 gap-4">
          {visible.map((item) => (
            <div
              key={`${item.kind}-${item.id}`}
              className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-5 space-y-3"
            >
              <div className="flex justify-between items-start">
                <div>
                  <div className="font-bold">{item.employee_name}</div>
                  <div className="text-xs text-slate-500">{item.employee_code}</div>
                </div>
                <span className="px-2.5 py-1 rounded-full text-xs font-bold uppercase bg-indigo-50 dark:bg-indigo-950 text-indigo-700 dark:text-indigo-300">
                  {item.kind.replace('_', ' ')}
                </span>
              </div>
              <div>
                <div className="text-sm font-semibold text-indigo-600 dark:text-indigo-400">
                  {item.title} • {item.subtitle}
                </div>
                <p className="text-sm text-slate-600 dark:text-slate-400 mt-1">{item.reason}</p>
              </div>
              <div className="flex gap-2 pt-2">
                <button
                  onClick={() => setRejectTarget(item)}
                  className="flex-1 inline-flex items-center justify-center gap-1.5 py-2 rounded-xl border border-red-200 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40 text-xs font-semibold"
                >
                  <X className="w-4 h-4" />
                  Tolak
                </button>
                <button
                  onClick={() => decide(item, 'approve')}
                  className="flex-1 inline-flex items-center justify-center gap-1.5 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white text-xs font-semibold"
                >
                  <Check className="w-4 h-4" />
                  Setujui
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

      {rejectTarget && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center p-4 z-50">
          <div className="bg-white dark:bg-slate-900 rounded-2xl max-w-md w-full p-6 space-y-4">
            <h3 className="font-bold text-lg">Alasan Penolakan ({rejectTarget.employee_name})</h3>
            <textarea
              rows={3}
              placeholder="Tuliskan alasan penolakan..."
              value={rejectReason}
              onChange={(e) => setRejectReason(e.target.value)}
              className="w-full px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent text-sm"
            />
            <div className="flex gap-2">
              <button
                onClick={() => setRejectTarget(null)}
                className="flex-1 py-2 rounded-xl border border-slate-200 dark:border-slate-700 text-xs font-semibold"
              >
                Batal
              </button>
              <button
                onClick={() => decide(rejectTarget, 'reject', rejectReason || 'Ditolak oleh atasan')}
                className="flex-1 py-2 rounded-xl bg-red-600 hover:bg-red-700 text-white text-xs font-semibold"
              >
                Konfirmasi Tolak
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
