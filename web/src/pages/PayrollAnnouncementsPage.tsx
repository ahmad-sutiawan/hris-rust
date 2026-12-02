import React, { useState } from 'react';
import { Megaphone, Wallet } from 'lucide-react';
import { apiFetch } from '../lib/api';

export function PayrollAnnouncementsPage({ isHrAdmin }: { isHrAdmin: boolean }) {
  const [periodMonth, setPeriodMonth] = useState(new Date().toISOString().slice(0, 7));
  const [payrollMsg, setPayrollMsg] = useState<string | null>(null);

  const [annTitle, setAnnTitle] = useState('');
  const [annCategory, setAnnCategory] = useState('policy');
  const [annContent, setAnnContent] = useState('');
  const [annPinned, setAnnPinned] = useState(true);
  const [annMsg, setAnnMsg] = useState<string | null>(null);

  async function handleGeneratePayroll(e: React.FormEvent) {
    e.preventDefault();
    setPayrollMsg(null);
    try {
      const res = await apiFetch<{ message: string }>('/api/v1/admin/payslips/generate', {
        method: 'POST',
        body: JSON.stringify({ period_month: periodMonth }),
      });
      setPayrollMsg(res.message);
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
    } catch (err) {
      setAnnMsg(err instanceof Error ? err.message : 'Gagal publikasi pengumuman');
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-extrabold">Payroll & Pengumuman HRD</h2>
        <p className="text-sm text-slate-500">
          Generate slip gaji digital bulanan otomatis dan kirim pengumuman resmi ke aplikasi mobile
        </p>
      </div>

      {!isHrAdmin && (
        <div className="p-4 rounded-xl bg-amber-50 text-amber-800 text-sm">
          Anda login sebagai Manager. Aksi generate payroll dan publikasi pengumuman khusus untuk HR Admin.
        </div>
      )}

      <div className="grid lg:grid-cols-2 gap-6">
        <div className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-6 space-y-4">
          <div className="flex items-center gap-2">
            <Wallet className="w-5 h-5 text-emerald-600" />
            <h3 className="font-bold">Generate e-Payslip Bulanan</h3>
          </div>
          <p className="text-xs text-slate-500">
            Menghitung otomatis gaji pokok, tunjangan, lembur disetujui, PPh 21, BPJS, serta cicilan pinjaman aktif untuk seluruh karyawan.
          </p>
          <form onSubmit={handleGeneratePayroll} className="space-y-3">
            <input
              type="month"
              value={periodMonth}
              onChange={(e) => setPeriodMonth(e.target.value)}
              className="w-full px-3 py-2.5 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent text-sm"
            />
            <button
              type="submit"
              disabled={!isHrAdmin}
              className="w-full py-2.5 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white font-semibold text-sm disabled:opacity-40"
            >
              Generate Slip Gaji Periode {periodMonth}
            </button>
          </form>
          {payrollMsg && (
            <div className="p-3 rounded-xl bg-emerald-50 dark:bg-emerald-950/60 text-emerald-700 dark:text-emerald-300 text-xs font-semibold">
              {payrollMsg}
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
              rows={4}
              placeholder="Isi pengumuman resmi untuk seluruh karyawan..."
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
        </div>
      </div>
    </div>
  );
}
