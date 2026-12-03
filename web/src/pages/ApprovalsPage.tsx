import { useEffect, useState } from 'react';
import { Check, CheckSquare, X } from 'lucide-react';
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
  created_at: string;
}

const CATEGORIES = [
  { key: 'all', label: 'ALL QUEUES' },
  { key: 'leave', label: 'LEAVE' },
  { key: 'attendance_correction', label: 'CORRECTION' },
  { key: 'overtime', label: 'OVERTIME' },
  { key: 'reimbursement', label: 'CLAIM' },
  { key: 'loan', label: 'LOAN' },
  { key: 'shift_swap', label: 'SHIFT SWAP' },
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

  async function decide(
    item: ApprovalItem,
    action: 'approve' | 'reject',
    rejection_reason?: string,
  ) {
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
    <div className="space-y-3">
      <div className="erp-panel px-3.5 py-2 flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <CheckSquare className="w-4 h-4 text-[#0070F2]" />
          <div>
            <h2 className="text-[13px] font-bold uppercase tracking-wide text-slate-900 dark:text-white">
              UNIFIED WORKFLOW APPROVAL WORKBENCH
            </h2>
            <p className="text-[10.5px] text-slate-500">
              Otorisasi satu pintu untuk Cuti, Koreksi Absen, Lembur, Klaim, Pinjaman, dan Tukar Shift
            </p>
          </div>
        </div>
        <div className="flex flex-wrap gap-1">
          {CATEGORIES.map((c) => {
            const count =
              c.key === 'all' ? items.length : items.filter((i) => i.kind === c.key).length;
            return (
              <button
                key={c.key}
                onClick={() => setFilter(c.key)}
                className={`px-2.5 py-1 text-[10px] font-bold rounded-[2px] border transition ${
                  filter === c.key
                    ? 'bg-[#0070F2] text-white border-[#005AC2]'
                    : 'bg-white dark:bg-slate-800 border-slate-300 dark:border-slate-700 text-slate-600 dark:text-slate-300'
                }`}
              >
                {c.label} ({count})
              </button>
            );
          })}
        </div>
      </div>

      <div className="erp-panel overflow-hidden">
        <div className="overflow-x-auto">
          <table className="w-full border-collapse">
            <thead>
              <tr>
                <th className="erp-th text-left w-28">Tipe Dokumen</th>
                <th className="erp-th text-left w-24">NIK</th>
                <th className="erp-th text-left">Pemohon</th>
                <th className="erp-th text-left">Rincian Pengajuan</th>
                <th className="erp-th text-left">Keterangan / Alasan</th>
                <th className="erp-th text-right w-40">Otorisasi</th>
              </tr>
            </thead>
            <tbody>
              {loading ? (
                <tr>
                  <td colSpan={6} className="erp-td py-8 text-center text-slate-400">
                    Memuat dokumen persetujuan...
                  </td>
                </tr>
              ) : visible.length === 0 ? (
                <tr>
                  <td colSpan={6} className="erp-td py-8 text-center text-slate-400">
                    Antrean persetujuan bersih (0 dokumen menunggu).
                  </td>
                </tr>
              ) : (
                visible.map((item) => (
                  <tr key={`${item.kind}-${item.id}`} className="hover:bg-blue-50/40 dark:hover:bg-slate-800/40">
                    <td className="erp-td">
                      <span className="erp-badge bg-blue-50 dark:bg-blue-950 border-blue-300 text-[#0070F2] font-mono">
                        {item.kind.replace('_', ' ')}
                      </span>
                    </td>
                    <td className="erp-td font-mono font-bold">{item.employee_code}</td>
                    <td className="erp-td font-semibold">{item.employee_name}</td>
                    <td className="erp-td">
                      <div className="font-semibold text-[#0070F2]">{item.title}</div>
                      <div className="text-[10.5px] font-mono text-slate-500">{item.subtitle}</div>
                    </td>
                    <td className="erp-td text-slate-600 dark:text-slate-300">{item.reason}</td>
                    <td className="erp-td text-right whitespace-nowrap">
                      <div className="inline-flex gap-1">
                        <button
                          onClick={() => decide(item, 'approve')}
                          className="erp-btn-primary h-6 px-2.5 bg-emerald-600 border-emerald-700 hover:bg-emerald-700"
                        >
                          <Check className="w-3 h-3" /> Approve
                        </button>
                        <button
                          onClick={() => setRejectTarget(item)}
                          className="erp-btn-danger h-6 px-2.5"
                        >
                          <X className="w-3 h-3" /> Reject
                        </button>
                      </div>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </div>

      {rejectTarget && (
        <div className="fixed inset-0 bg-black/55 flex items-center justify-center p-4 z-50">
          <div className="erp-panel w-full max-w-md overflow-hidden">
            <div className="erp-panel-header">
              <span className="erp-panel-title">REJECT DOCUMENT — {rejectTarget.employee_name}</span>
              <button onClick={() => setRejectTarget(null)}>
                <X className="w-4 h-4" />
              </button>
            </div>
            <div className="p-4 space-y-3">
              <label className="erp-label">Catatan Penolakan *</label>
              <textarea
                rows={3}
                value={rejectReason}
                onChange={(e) => setRejectReason(e.target.value)}
                placeholder="Tuliskan alasan penolakan..."
                className="erp-textarea"
              />
              <div className="flex justify-end gap-2">
                <button onClick={() => setRejectTarget(null)} className="erp-btn-secondary">
                  Cancel
                </button>
                <button
                  onClick={() =>
                    decide(rejectTarget, 'reject', rejectReason || 'Ditolak oleh atasan')
                  }
                  className="erp-btn-danger bg-rose-600 text-white border-rose-700 hover:bg-rose-700"
                >
                  Confirm Reject
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
