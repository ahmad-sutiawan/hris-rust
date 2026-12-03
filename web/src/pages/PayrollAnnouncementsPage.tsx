import React, { useEffect, useState } from 'react';
import { Megaphone, Play, Trash2, Wallet } from 'lucide-react';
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
  new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    maximumFractionDigits: 0,
  }).format(v);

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

  const totalNet = payslips.reduce((acc, p) => acc + p.net_salary, 0);

  return (
    <div className="space-y-3.5">
      {/* Payroll Batch Run Panel */}
      <div className="erp-panel overflow-hidden">
        <div className="erp-panel-header flex-wrap">
          <span className="erp-panel-title">
            <Wallet className="w-3.5 h-3.5 text-emerald-600" />
            BATCH PAYROLL REGISTER & E-PAYSLIP GENERATOR
          </span>
          <form onSubmit={handleGeneratePayroll} className="flex items-center gap-2">
            <input
              type="month"
              value={periodMonth}
              onChange={(e) => {
                setPeriodMonth(e.target.value);
                loadAll(e.target.value);
              }}
              className="erp-input w-36 font-mono"
            />
            <button
              type="submit"
              disabled={!isHrAdmin}
              className="erp-btn-primary bg-emerald-600 border-emerald-700 hover:bg-emerald-700"
            >
              <Play className="w-3 h-3" /> Execute Payroll Run
            </button>
          </form>
        </div>

        {payrollMsg && (
          <div className="px-3.5 py-1.5 bg-emerald-50 dark:bg-emerald-950/60 border-b border-emerald-200 text-emerald-800 dark:text-emerald-300 text-[11px] font-semibold">
            {payrollMsg}
          </div>
        )}

        <div className="overflow-x-auto">
          <table className="w-full border-collapse">
            <thead>
              <tr>
                <th className="erp-th text-left">NIK</th>
                <th className="erp-th text-left">Nama Karyawan</th>
                <th className="erp-th text-left">Departemen</th>
                <th className="erp-th text-right">Gaji Pokok</th>
                <th className="erp-th text-right">Tunjangan</th>
                <th className="erp-th text-right">Lembur</th>
                <th className="erp-th text-right">PPh 21</th>
                <th className="erp-th text-right">BPJS + Pinjaman</th>
                <th className="erp-th text-right">Take Home Pay</th>
              </tr>
            </thead>
            <tbody>
              {payslips.map((p) => (
                <tr key={p.id} className="hover:bg-blue-50/40 dark:hover:bg-slate-800/40">
                  <td className="erp-td font-mono font-bold text-[#0070F2]">{p.employee_code}</td>
                  <td className="erp-td font-semibold">{p.employee_name}</td>
                  <td className="erp-td">{p.department_name}</td>
                  <td className="erp-td text-right font-mono tabular-nums">{fmtIdr(p.basic_salary)}</td>
                  <td className="erp-td text-right font-mono tabular-nums">{fmtIdr(p.allowances)}</td>
                  <td className="erp-td text-right font-mono tabular-nums text-emerald-600">
                    +{fmtIdr(p.overtime_pay)}
                  </td>
                  <td className="erp-td text-right font-mono tabular-nums text-rose-600">
                    -{fmtIdr(p.pph21_tax)}
                  </td>
                  <td className="erp-td text-right font-mono tabular-nums text-rose-600">
                    -{fmtIdr(p.bpjs_kesehatan + p.bpjs_ketenagakerjaan + p.loan_deduction)}
                  </td>
                  <td className="erp-td text-right font-mono tabular-nums font-bold text-slate-900 dark:text-white">
                    {fmtIdr(p.net_salary)}
                  </td>
                </tr>
              ))}
              {payslips.length > 0 && (
                <tr className="bg-slate-100 dark:bg-slate-800/90 font-bold">
                  <td colSpan={8} className="erp-td text-right uppercase text-[10.5px]">
                    Total Disbursement ({payslips.length} Employees):
                  </td>
                  <td className="erp-td text-right font-mono text-emerald-700 dark:text-emerald-400">
                    {fmtIdr(totalNet)}
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>

      {/* Corporate HR Bulletins Split */}
      <div className="grid lg:grid-cols-12 gap-3.5">
        <div className="lg:col-span-5 erp-panel overflow-hidden">
          <div className="erp-panel-header">
            <span className="erp-panel-title">
              <Megaphone className="w-3.5 h-3.5 text-[#0070F2]" />
              PUBLISH CORPORATE BULLETIN
            </span>
          </div>
          <form onSubmit={handlePublishAnnouncement} className="p-3.5 space-y-2.5">
            <div>
              <label className="erp-label">Judul Pengumuman *</label>
              <input
                required
                value={annTitle}
                onChange={(e) => setAnnTitle(e.target.value)}
                className="erp-input"
              />
            </div>
            <div>
              <label className="erp-label">Kategori</label>
              <select
                value={annCategory}
                onChange={(e) => setAnnCategory(e.target.value)}
                className="erp-input"
              >
                <option value="policy">POLICY — Kebijakan Perusahaan</option>
                <option value="holiday">HOLIDAY — Hari Libur & Cuti Bersama</option>
                <option value="general">GENERAL — Informasi Umum</option>
              </select>
            </div>
            <div>
              <label className="erp-label">Isi Pengumuman *</label>
              <textarea
                rows={3}
                required
                value={annContent}
                onChange={(e) => setAnnContent(e.target.value)}
                className="erp-textarea"
              />
            </div>
            <label className="flex items-center gap-2 text-[11px] font-semibold">
              <input
                type="checkbox"
                checked={annPinned}
                onChange={(e) => setAnnPinned(e.target.checked)}
              />
              Sematkan di Beranda Mobile App (Pinned)
            </label>
            {annMsg && (
              <div className="text-[11px] text-emerald-600 font-semibold">{annMsg}</div>
            )}
            <button type="submit" disabled={!isHrAdmin} className="erp-btn-primary w-full">
              Publish to Mobile App
            </button>
          </form>
        </div>

        <div className="lg:col-span-7 erp-panel overflow-hidden">
          <div className="erp-panel-header">
            <span className="erp-panel-title">ACTIVE BULLETINS ({announcements.length})</span>
          </div>
          <div className="divide-y divide-slate-200 dark:divide-slate-800">
            {announcements.map((a) => (
              <div key={a.id} className="p-3 flex items-start justify-between gap-3">
                <div>
                  <div className="flex items-center gap-1.5">
                    <span className="erp-badge bg-slate-100 dark:bg-slate-800 border-slate-300 font-mono">
                      {a.category}
                    </span>
                    {a.is_pinned && (
                      <span className="erp-badge bg-amber-50 border-amber-300 text-amber-700">
                        PINNED
                      </span>
                    )}
                    <span className="font-bold text-[12px]">{a.title}</span>
                  </div>
                  <p className="text-[11px] text-slate-600 dark:text-slate-400 mt-1">{a.content}</p>
                </div>
                {isHrAdmin && (
                  <button
                    onClick={() => handleDeleteAnnouncement(a.id)}
                    className="erp-btn-danger h-6 px-2 shrink-0"
                  >
                    <Trash2 className="w-3 h-3" />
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
