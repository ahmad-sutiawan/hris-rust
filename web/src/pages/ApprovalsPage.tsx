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

export function ApprovalsPage() {
  const [items, setItems] = useState<ApprovalItem[]>([]);
  const [loading, setLoading] = useState(true);

  async function load() {
    setLoading(true);
    try {
      const data = await apiFetch<ApprovalItem[]>('/api/v1/manager/approvals');
      setItems(data);
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function decide(item: ApprovalItem, action: 'approve' | 'reject') {
    await apiFetch(`/api/v1/manager/approvals/${item.kind}/${item.id}/decision`, {
      method: 'POST',
      body: JSON.stringify({ action }),
    });
    await load();
  }

  return (
    <div className="space-y-5">
      <div>
        <h2 className="text-2xl font-extrabold">Unified Approval Center</h2>
        <p className="text-sm text-slate-500">
          Persetujuan satu pintu untuk Cuti, Lembur, Reimbursement, Pinjaman, dan Tukar Shift
        </p>
      </div>

      {loading ? (
        <div className="text-sm text-slate-400">Memuat antrean persetujuan...</div>
      ) : items.length === 0 ? (
        <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-10 text-center text-slate-500">
          Semua pengajuan karyawan sudah diproses!
        </div>
      ) : (
        <div className="grid md:grid-cols-2 gap-4">
          {items.map((item) => (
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
                  {item.kind}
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
                  onClick={() => decide(item, 'reject')}
                  className="flex-1 inline-flex items-center justify-center gap-1.5 py-2 rounded-xl border border-red-200 text-red-600 hover:bg-red-50 text-xs font-semibold"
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
    </div>
  );
}
