import { useEffect, useState } from 'react';
import {
  LayoutDashboard,
  Users,
  MapPin,
  FileSpreadsheet,
  CheckSquare,
  Wallet,
  LogOut,
  Moon,
  Sun,
  Fingerprint,
  Menu,
  X,
} from 'lucide-react';
import { AdminUser, apiFetch, clearSession, getSavedUser } from './lib/api';
import { LoginPage } from './pages/LoginPage';
import { DashboardPage } from './pages/DashboardPage';
import { EmployeesPage } from './pages/EmployeesPage';
import { OfficesPage } from './pages/OfficesPage';
import { AttendanceReportPage } from './pages/AttendanceReportPage';
import { ApprovalsPage } from './pages/ApprovalsPage';
import { PayrollAnnouncementsPage } from './pages/PayrollAnnouncementsPage';

type NavKey = 'dashboard' | 'employees' | 'offices' | 'reports' | 'approvals' | 'payroll';

export function App() {
  const [user, setUser] = useState<AdminUser | null>(() => getSavedUser());
  const [active, setActive] = useState<NavKey>('dashboard');
  const [dark, setDark] = useState(false);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [pendingCount, setPendingCount] = useState(0);

  useEffect(() => {
    document.documentElement.classList.toggle('dark', dark);
  }, [dark]);

  async function refreshBadge() {
    if (!user) return;
    try {
      const ov = await apiFetch<{ pending_approvals: number }>('/api/v1/admin/overview');
      setPendingCount(ov.pending_approvals);
    } catch {
      // ignore
    }
  }

  useEffect(() => {
    refreshBadge();
  }, [user, active]);

  if (!user) {
    return <LoginPage onSuccess={setUser} />;
  }

  const isHrAdmin = user.role === 'hr_admin';

  const navItems: { key: NavKey; label: string; icon: typeof LayoutDashboard; badge?: number }[] = [
    { key: 'dashboard', label: 'Dashboard Live', icon: LayoutDashboard },
    { key: 'employees', label: 'Karyawan', icon: Users },
    { key: 'offices', label: 'Lokasi & Radius', icon: MapPin },
    { key: 'reports', label: 'Laporan Absensi', icon: FileSpreadsheet },
    { key: 'approvals', label: 'Approval Center', icon: CheckSquare, badge: pendingCount },
    { key: 'payroll', label: 'Payroll & Info HRD', icon: Wallet },
  ];

  const sidebarContent = (
    <>
      <div className="p-5 flex items-center justify-between border-b border-slate-100 dark:border-slate-800">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 rounded-xl bg-indigo-600 text-white flex items-center justify-center shadow">
            <Fingerprint className="w-6 h-6" />
          </div>
          <div>
            <div className="font-extrabold text-sm">HRIS Admin</div>
            <div className="text-[11px] text-slate-500">Enterprise Portal</div>
          </div>
        </div>
        <button className="lg:hidden" onClick={() => setDrawerOpen(false)}>
          <X className="w-5 h-5" />
        </button>
      </div>

      <nav className="flex-1 p-3 space-y-1">
        {navItems.map(({ key, label, icon: Icon, badge }) => (
          <button
            key={key}
            onClick={() => {
              setActive(key);
              setDrawerOpen(false);
            }}
            className={`w-full flex items-center justify-between px-3.5 py-2.5 rounded-xl text-sm font-semibold transition ${
              active === key
                ? 'bg-indigo-50 dark:bg-indigo-950/70 text-indigo-700 dark:text-indigo-300'
                : 'text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800/60'
            }`}
          >
            <span className="flex items-center gap-3">
              <Icon className="w-4 h-4" />
              {label}
            </span>
            {badge !== undefined && badge > 0 && (
              <span className="px-2 py-0.5 rounded-full text-[11px] font-bold bg-rose-600 text-white">
                {badge}
              </span>
            )}
          </button>
        ))}
      </nav>

      <div className="p-4 border-t border-slate-100 dark:border-slate-800 space-y-3">
        <div>
          <div className="text-xs font-bold truncate">{user.full_name}</div>
          <div className="text-[11px] text-slate-500 uppercase">{user.role} • {user.employee_code}</div>
        </div>
        <div className="flex gap-2">
          <button
            onClick={() => setDark(!dark)}
            className="flex-1 inline-flex items-center justify-center gap-1.5 py-2 rounded-xl border border-slate-200 dark:border-slate-700 text-xs font-semibold"
          >
            {dark ? <Sun className="w-3.5 h-3.5" /> : <Moon className="w-3.5 h-3.5" />}
            {dark ? 'Terang' : 'Gelap'}
          </button>
          <button
            onClick={() => {
              clearSession();
              setUser(null);
            }}
            className="flex-1 inline-flex items-center justify-center gap-1.5 py-2 rounded-xl bg-red-50 dark:bg-red-950/50 text-red-600 text-xs font-semibold"
          >
            <LogOut className="w-3.5 h-3.5" />
            Keluar
          </button>
        </div>
      </div>
    </>
  );

  return (
    <div className="min-h-screen flex bg-slate-50 dark:bg-slate-950">
      <aside className="hidden lg:flex w-64 shrink-0 bg-white dark:bg-slate-900 border-r border-slate-200 dark:border-slate-800 flex-col">
        {sidebarContent}
      </aside>

      {drawerOpen && (
        <div className="fixed inset-0 z-50 lg:hidden flex">
          <div className="w-64 bg-white dark:bg-slate-900 h-full flex flex-col shadow-2xl">
            {sidebarContent}
          </div>
          <div className="flex-1 bg-black/40" onClick={() => setDrawerOpen(false)} />
        </div>
      )}

      <div className="flex-1 flex flex-col min-w-0">
        <header className="lg:hidden px-4 py-3 bg-white dark:bg-slate-900 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between">
          <button onClick={() => setDrawerOpen(true)} className="p-2 rounded-lg border border-slate-200 dark:border-slate-700">
            <Menu className="w-5 h-5" />
          </button>
          <span className="font-extrabold text-sm">HRIS Admin Portal</span>
          <div className="w-8" />
        </header>

        <main className="flex-1 p-5 lg:p-8 overflow-y-auto">
          {active === 'dashboard' && <DashboardPage />}
          {active === 'employees' && <EmployeesPage isHrAdmin={isHrAdmin} />}
          {active === 'offices' && <OfficesPage isHrAdmin={isHrAdmin} />}
          {active === 'reports' && <AttendanceReportPage />}
          {active === 'approvals' && <ApprovalsPage onChanged={refreshBadge} />}
          {active === 'payroll' && <PayrollAnnouncementsPage isHrAdmin={isHrAdmin} />}
        </main>
      </div>
    </div>
  );
}
