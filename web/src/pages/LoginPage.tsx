import React, { useState } from 'react';
import { Lock, ShieldCheck, Terminal, UserCheck } from 'lucide-react';
import { AdminUser, apiFetch, saveSession } from '../lib/api';

interface LoginResponse {
  access_token: string;
  user: AdminUser;
}

export function LoginPage({ onSuccess }: { onSuccess: (user: AdminUser) => void }) {
  const [identifier, setIdentifier] = useState('hr@hris.local');
  const [password, setPassword] = useState('password123');
  const [companyDb] = useState('PROD_HRIS_ID01 (SQLite WAL)');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setLoading(true);
    setError(null);
    try {
      const data = await apiFetch<LoginResponse>('/api/v1/auth/login', {
        method: 'POST',
        body: JSON.stringify({ identifier, password }),
      });
      if (data.user.role !== 'hr_admin' && data.user.role !== 'manager') {
        throw new Error('Otorisasi ditolak: hanya role HR_ADMIN atau MANAGER yang diizinkan masuk ke konsol ERP.');
      }
      saveSession(data.access_token, data.user);
      onSuccess(data.user);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Autentikasi gagal');
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="min-h-screen erp-login-vector flex flex-col justify-between text-slate-100">
      {/* Top Enterprise System Strip */}
      <div className="h-9 px-5 bg-[#0A101A]/90 border-b border-slate-800 flex items-center justify-between text-[11px]">
        <div className="flex items-center gap-2.5">
          <span className="px-1.5 py-0.5 bg-[#E79F00] text-slate-950 font-extrabold text-[10px] tracking-wider rounded-[2px]">
            ERP SUITE
          </span>
          <span className="font-semibold tracking-wide text-slate-200">
            HRIS ENTERPRISE ONE • WORKFORCE & TIME MANAGEMENT
          </span>
        </div>
        <span className="font-mono text-[10px] text-slate-400">
          CORE ENGINE: RUST AXUM v0.2 • TLS/ARGON2ID
        </span>
      </div>

      {/* Main Centered SAP B1 Logon Dialog */}
      <div className="flex-1 flex items-center justify-center p-4">
        <div className="w-full max-w-[440px] bg-white text-slate-800 rounded-[3px] border border-slate-400 shadow-2xl overflow-hidden">
          {/* SAP B1 Gold/Blue Top Accent Bar */}
          <div className="h-1.5 bg-gradient-to-r from-[#0070F2] via-[#005AC2] to-[#E79F00]" />

          <div className="px-5 py-3.5 bg-slate-100 border-b border-slate-300 flex items-center justify-between">
            <div>
              <div className="text-[10px] font-bold uppercase tracking-[0.08em] text-[#0070F2]">
                System Logon • Client 100
              </div>
              <h1 className="text-[15px] font-bold text-slate-900">
                HRIS Business One Administration
              </h1>
            </div>
            <ShieldCheck className="w-6 h-6 text-[#0070F2]" />
          </div>

          <div className="p-5 space-y-3.5">
            {error && (
              <div className="px-3 py-2 bg-rose-50 border-l-4 border-rose-600 text-rose-800 text-[11px] font-medium">
                {error}
              </div>
            )}

            <form onSubmit={handleSubmit} className="space-y-3">
              <div>
                <label className="erp-label text-slate-600">Company Database / Schema</label>
                <input
                  type="text"
                  value={companyDb}
                  readOnly
                  className="erp-input bg-slate-100 text-slate-600 font-mono text-[11px]"
                />
              </div>

              <div>
                <label className="erp-label text-slate-600">User ID / Corporate Email</label>
                <input
                  type="text"
                  value={identifier}
                  onChange={(e) => setIdentifier(e.target.value)}
                  required
                  className="erp-input bg-white text-slate-900 border-slate-300"
                />
              </div>

              <div>
                <label className="erp-label text-slate-600">Password</label>
                <input
                  type="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  required
                  className="erp-input bg-white text-slate-900 border-slate-300"
                />
              </div>

              <div className="pt-2 flex items-center justify-end gap-2 border-t border-slate-200">
                <button
                  type="submit"
                  disabled={loading}
                  className="erp-btn-primary h-8 px-5"
                >
                  <Lock className="w-3.5 h-3.5" />
                  {loading ? 'Authenticating...' : 'Log On'}
                </button>
              </div>
            </form>

            <div className="pt-3 border-t border-slate-200 flex items-center justify-between gap-2">
              <span className="text-[10px] font-semibold uppercase tracking-wider text-slate-500 flex items-center gap-1">
                <Terminal className="w-3 h-3" /> Quick Credentials:
              </span>
              <div className="flex gap-1.5">
                <button
                  type="button"
                  onClick={() => {
                    setIdentifier('hr@hris.local');
                    setPassword('password123');
                  }}
                  className="erp-btn-secondary h-6 px-2 text-[10px]"
                >
                  <UserCheck className="w-3 h-3 text-[#0070F2]" /> HR_ADMIN
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setIdentifier('manager@hris.local');
                    setPassword('password123');
                  }}
                  className="erp-btn-secondary h-6 px-2 text-[10px]"
                >
                  MANAGER
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div className="h-7 px-5 bg-[#0A101A]/90 border-t border-slate-800 flex items-center justify-between text-[10px] text-slate-500 font-mono">
        <span>STATUS: READY • PORTABLE ANSI SQL</span>
        <span>GEOFENCE HAVERSINE + BIOMETRIC LIVENESS ACTIVE</span>
      </div>
    </div>
  );
}
