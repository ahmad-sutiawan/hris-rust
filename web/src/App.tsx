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
} from 'lucide-react';
import { AdminUser, clearSession, getSavedUser } from './lib/api';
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

  useEffect(() => {
    document.documentElement.classList.toggle('dark', dark);
  }, [dark]);

  if (!user) {
    return <LoginPage onSuccess={setUser} />;
  }

  const isHrAdmin = user.role === 'hr_admin';

  const navItems: { key: NavKey; label: string; icon: typeof LayoutDashboard }[] = [
    { key: 'dashboard', label: 'Dashboard Live', icon: LayoutDashboard },
    { key: 'employees', label: 'Karyawan', icon: Users },
    { key: 'offices', label: 'Lokasi & Radius', icon: MapPin },
    { key: 'reports', label: 'Laporan Absensi', icon: FileSpreadsheet },
    { key: 'approvals', label: 'Approval Center', icon: CheckSquare },
    { key: 'payroll', label: 'Payroll & Info HRD', icon: Wallet },
  ];

  return (
    <div className="min-h-screen flex bg-slate-50 dark:bg-slate-950">
      <aside className="w-64 shrink-0 bg-white dark:bg-slate-900 border-r border-slate-200 dark:border-slate-800 flex flex-col">
        <div className="p-5 flex items-center gap-3 border-b border-slate-100 dark:border-slate-800">
          <div className="w-10 h-10 rounded-xl bg-indigo-600 text-white flex items-center justify-center">
            <Fingerprint className="w-6 h-6" />
          </div>
          <div>
            <div className="font-extrabold text-sm">HRIS Admin</div>
            <div className="text-[11px] text-slate-500">Rust + Flutter Portal</div>
          </div>
        </div>

        <nav className="flex-1 p-3 space-y-1">
          {navItems.map(({ key, label, icon: Icon }) => (
            <button
              key={key}
              onClick={() => setActive(key)}
              className={`w-full flex items-center gap-3 px-3.5 py-2.5 rounded-xl text-sm font-semibold transition ${
                active === key
                  ? 'bg-indigo-50 dark:bg-indigo-950/70 text-indigo-700 dark:text-indigo-300'
                  : 'text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800/60'
              }`}
            >
              <Icon className="w-4 h-4" />
              {label}
            </button>
          ))}
        </nav>

        <div className="p-4 border-t border-slate-100 dark:border-slate-800 space-y-3">
          <div>
            <div className="text-xs font-bold truncate">{user.full_name}</div>
            <div className="text-[11px] text-slate-500 uppercase">{user.role}</div>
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
      </aside>

      <main className="flex-1 p-6 lg:p-8 overflow-y-auto">
        {active === 'dashboard' && <DashboardPage />}
        {active === 'employees' && <EmployeesPage isHrAdmin={isHrAdmin} />}
        {active === 'offices' && <OfficesPage isHrAdmin={isHrAdmin} />}
        {active === 'reports' && <AttendanceReportPage />}
        {active === 'approvals' && <ApprovalsPage />}
        {active === 'payroll' && <PayrollAnnouncementsPage isHrAdmin={isHrAdmin} />}
      </main>
    </div>
  );
}
