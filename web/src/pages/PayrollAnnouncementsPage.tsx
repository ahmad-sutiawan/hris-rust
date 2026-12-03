import React, { useEffect, useState } from 'react';
import { Megaphone, Trash2, Wallet } from 'lucide-react';
import { apiFetch } from '../lib/api';

interface PayslipRow {
  id: string;
  employee_name: string;
  employee_code: string;
  department_name: string;
  period_month: string;
  basic_salary: number;
  allowances: number;
  overtime_pay: number;
  pph21_tax: number;
  bpjs_kesehatan: number;
  bpjs_ketenagakerjaan: number;
  loan_deduction: number;
  net_salary: number;
}

interface AnnouncementRow {
  id: string;
  title: string;
  category: string;
  content: string;
  is_pinned: boolean;
  author_name: string | null;
  published_at: string;
}

const fmtIdr = (v: number) =>
  new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(v);

export function PayrollAnnouncementsPage({ isHrAdmin }: { isHrAdmin: boolean }) {
  const [periodMonth, setPeriodMonth] = useState('2026-11');
  const [payslips, setPayslips] = useState<PayslipRow[]>([]);
  const [announcements, setAnnouncements] = useState<AnnouncementRow[]>([]);
  const [payrollMsg, setPayrollMsg] = useState<string | null>(null);

  const [annTitle, setAnnTitle] = useState('');
  const [annCategory, setAnnCategory] = useState('policy');
  const [annContent, setAnnContent] = useState('');
  const [annPinned, setAnnPinned] = useState(true);
  const [annMsg, setAnnMsg] = useState<string | null>(null);

  async function loadAll(month = periodMonth) {
    const anns = await apiFetch<AnnouncementRow[]>('/api/v1/announcements');
    setAnnouncements(anns);
    if (isHrAdmin) {
      const slips = await apiFetch<PayslipRow[]>(
        `/api/v1/admin/payslips?month=${encodeURIComponent(month)}`,
      );
      setPayslips(slips);
    }
  }

  useEffect(() => {
    loadAll();
  }, []);

  async function handleGeneratePayroll(e: React.FormEvent) {
    e.preventDefault();
    setPayrollMsg(null);
    try {
      const res = await apiFetch<{ message: string }>('/api/v1/admin/payslips/generate', {
        method: 'POST',
        body: JSON.stringify({ period_month: periodMonth }),
      });
      setPayrollMsg(res.message);
      await loadAll(periodMonth);
    } catch (err) {
      setPayrollMsg(err instanceof Error ? err.message : 'Gagal generate payroll');
    }
  }

  async function handlePublishAnnouncement(e: React.FormEvent) {
    e.preventDefault();
    setAnnMsg(null);
    try {
      const res = await apiFetch<{ message: string }>('/api/v1/admin/announcements', {
        method: 'POST',
        body: JSON.stringify({
          title: annTitle,
          category: annCategory,
          content: annContent,
          is_pinned: annPinned,
        }),
      });
      setAnnTitle('');
      setAnnContent('');
      setAnnMsg(res.message);
      await loadAll();
    } catch (err) {
      setAnnMsg(err instanceof Error ? err.message : 'Gagal publikasi pengumuman');
    }
  }

  async function handleDeleteAnnouncement(id: string) {
    if (!confirm('Hapus pengumuman ini?')) return;
    await apiFetch(`/api/v1/admin/announcements/${id}`, { method: 'DELETE' });
    await loadAll();
  }

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-extrabold">Payroll & Pengumuman HRD</h2>
        <p className="text-sm text-slate-500">
          Generate & pantau slip gaji bulanan serta kelola papan pengumuman aplikasi mobile
        </p>
      </div>

      <div className="grid lg:grid-cols-2 gap-6">
        <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-6 space-y-4">
          <div className="flex items-center gap-2">
            <Wallet className="w-5 h-5 text-emerald-600" />
            <h3 className="font-bold">Generate e-Payslip Bulanan</h3>
          </div>
          <p className="text-xs text-slate-500">
            Menghitung otomatis gaji pokok, tunjangan, lembur disetujui, PPh 21, BPJS, serta cicilan pinjaman aktif.
          </p>
          <form onSubmit={handleGeneratePayroll} className="flex gap-2">
            <input
              type="month"
              value={periodMonth}
              onChange={(e) => {
                setPeriodMonth(e.target.value);
                loadAll(e.target.value);
              }}
              className="flex-1 px-3 py-2.5 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent text-sm"
            />
            <button
              type="submit"
              disabled={!isHrAdmin}
              className="px-5 py-2.5 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white font-semibold text-sm disabled:opacity-40"
            >
              Generate
            </button>
          </form>
          {payrollMsg && (
            <div className="p-3 rounded-xl bg-emerald-50 dark:bg-emerald-950/60 text-emerald-700 dark:text-emerald-300 text-xs font-semibold">
              {payrollMsg}
            </div>
          )}

          {isHrAdmin && (
            <div className="pt-2 overflow-x-auto">
              <div className="text-xs font-bold text-slate-500 mb-2">
                Daftar Slip Gaji Periode {periodMonth} ({payslips.length} karyawan)
              </div>
              <table className="w-full text-xs text-left">
                <thead className="bg-slate-50 dark:bg-slate-800 text-slate-500">
                  <tr>
                    <th className="px-3 py-2">Karyawan</th>
                    <th className="px-3 py-2">Lembur</th>
                    <th className="px-3 py-2 text-right">Take Home Pay</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                  {payslips.map((p) => (
                    <tr key={p.id}>
                      <td className="px-3 py-2">
                        <div className="font-semibold">{p.employee_name}</div>
                        <div className="text-slate-400">{p.employee_code}</div>
                      </td>
                      <td className="px-3 py-2 tabular-nums">{fmtIdr(p.overtime_pay)}</td>
                      <td className="px-3 py-2 text-right font-bold text-emerald-600 tabular-nums">
                        {fmtIdr(p.net_salary)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>

        <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-6 space-y-4">
          <div className="flex items-center gap-2">
            <Megaphone className="w-5 h-5 text-indigo-600" />
            <h3 className="font-bold">Publikasi Pengumuman HRD</h3>
          </div>
          <form onSubmit={handlePublishAnnouncement} className="space-y-3 text-sm">
            <input
              placeholder="Judul Pengumuman"
              required
              value={annTitle}
              onChange={(e) => setAnnTitle(e.target.value)}
              className="w-full px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
            />
            <select
              value={annCategory}
              onChange={(e) => setAnnCategory(e.target.value)}
              className="w-full px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800"
            >
              <option value="policy">Kebijakan (Policy)</option>
              <option value="holiday">Hari Libur</option>
              <option value="general">Umum</option>
            </select>
            <textarea
              rows={3}
              placeholder="Isi pengumuman resmi..."
              required
              value={annContent}
              onChange={(e) => setAnnContent(e.target.value)}
              className="w-full px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
            />
            <label className="flex items-center gap-2 text-xs">
              <input
                type="checkbox"
                checked={annPinned}
                onChange={(e) => setAnnPinned(e.target.checked)}
              />
              Sematkan (Pin) di Beranda Mobile App
            </label>
            <button
              type="submit"
              disabled={!isHrAdmin}
              className="w-full py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white font-semibold disabled:opacity-40"
            >
              Publikasikan Sekarang
            </button>
          </form>
          {annMsg && (
            <div className="p-3 rounded-xl bg-indigo-50 dark:bg-indigo-950/60 text-indigo-700 dark:text-indigo-300 text-xs font-semibold">
              {annMsg}
            </div>
          )}

          <div className="pt-2 space-y-2">
            <div className="text-xs font-bold text-slate-500">
              Pengumuman Aktif ({announcements.length})
            </div>
            {announcements.map((a) => (
              <div
                key={a.id}
                className="p-3 rounded-xl border border-slate-100 dark:border-slate-800 flex justify-between gap-2"
              >
                <div>
                  <div className="text-xs font-bold">{a.title}</div>
                  <p className="text-xs text-slate-500 line-clamp-2 mt-0.5">{a.content}</p>
                </div>
                {isHrAdmin && (
                  <button
                    onClick={() => handleDeleteAnnouncement(a.id)}
                    className="text-red-500 hover:text-red-700 p-1 shrink-0"
                    title="Hapus Pengumuman"
                  >
                    <Trash2 className="w-4 h-4" />
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
