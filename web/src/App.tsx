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
  CalendarClock,
  Menu,
  X,
  Search,
  Database,
  ChevronRight,
} from 'lucide-react';
import { AdminUser, apiFetch, clearSession, getSavedUser } from './lib/api';
import { LoginPage } from './pages/LoginPage';
import { DashboardPage } from './pages/DashboardPage';
import { ShiftManagementPage } from './pages/ShiftManagementPage';
import { EmployeesPage } from './pages/EmployeesPage';
import { OfficesPage } from './pages/OfficesPage';
import { AttendanceReportPage } from './pages/AttendanceReportPage';
import { ApprovalsPage } from './pages/ApprovalsPage';
import { PayrollAnnouncementsPage } from './pages/PayrollAnnouncementsPage';

export type NavKey =
  | 'dashboard'
  | 'shifts'
  | 'employees'
  | 'offices'
  | 'reports'
  | 'approvals'
  | 'payroll';

interface ModuleItem {
  key: NavKey;
  tcode: string;
  group: string;
  label: string;
  icon: typeof LayoutDashboard;
  badge?: number;
}

export function App() {
  const [user, setUser] = useState<AdminUser | null>(() => getSavedUser());
  const [active, setActive] = useState<NavKey>('dashboard');
  const [dark, setDark] = useState(false);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [pendingCount, setPendingCount] = useState(0);
  const [tcodeInput, setTcodeInput] = useState('');
  const [clock, setClock] = useState(() => new Date());

  useEffect(() => {
    document.documentElement.classList.toggle('dark', dark);
  }, [dark]);

  useEffect(() => {
    const t = setInterval(() => setClock(new Date()), 1000);
    return () => clearInterval(t);
  }, []);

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

  const modules: ModuleItem[] = [
    { key: 'dashboard', tcode: 'HR01', group: 'COCKPIT & ANALYTICS', label: 'Executive Cockpit', icon: LayoutDashboard },
    { key: 'shifts', tcode: 'HR02', group: 'TIME & SHIFT PLANNING', label: 'Manajemen Shift & Roster', icon: CalendarClock },
    { key: 'reports', tcode: 'HR03', group: 'TIME & SHIFT PLANNING', label: 'Audit & Rekap Absensi', icon: FileSpreadsheet },
    { key: 'approvals', tcode: 'HR04', group: 'TIME & SHIFT PLANNING', label: 'Unified Approval Center', icon: CheckSquare, badge: pendingCount },
    { key: 'employees', tcode: 'HR05', group: 'MASTER DATA', label: 'Master Data Karyawan', icon: Users },
    { key: 'offices', tcode: 'HR06', group: 'MASTER DATA', label: 'Lokasi & Geofencing', icon: MapPin },
    { key: 'payroll', tcode: 'HR07', group: 'FINANCE & GOVERNANCE', label: 'Payroll Run & Bulletin', icon: Wallet },
  ];

  const activeModule = modules.find((m) => m.key === active) ?? modules[0];

  function handleTcodeSubmit(e: React.FormEvent) {
    e.preventDefault();
    const q = tcodeInput.trim().toUpperCase();
    const found = modules.find(
      (m) => m.tcode === q || m.label.toUpperCase().includes(q),
    );
    if (found) {
      setActive(found.key);
      setTcodeInput('');
    }
  }

  const groups = Array.from(new Set(modules.map((m) => m.group)));

  const sidebarTree = (
    <div className="h-full flex flex-col bg-[#F8FAFC] dark:bg-[#0F1724] border-r border-slate-300 dark:border-slate-800 select-none">
      <div className="px-3 py-2 bg-slate-200/70 dark:bg-slate-800/80 border-b border-slate-300 dark:border-slate-700 flex items-center justify-between">
        <span className="text-[10px] font-bold uppercase tracking-[0.08em] text-slate-600 dark:text-slate-300">
          Modules • SAP Tree
        </span>
        <button className="lg:hidden" onClick={() => setDrawerOpen(false)}>
          <X className="w-4 h-4" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto py-2">
        {groups.map((grp) => (
          <div key={grp} className="mb-3">
            <div className="px-3 py-1 text-[9.5px] font-bold uppercase tracking-[0.09em] text-slate-400 dark:text-slate-500">
              {grp}
            </div>
            {modules
              .filter((m) => m.group === grp)
              .map(({ key, tcode, label, icon: Icon, badge }) => {
                const isActive = active === key;
                return (
                  <button
                    key={key}
                    onClick={() => {
                      setActive(key);
                      setDrawerOpen(false);
                    }}
                    className={`w-full flex items-center justify-between px-3 py-1.5 text-[11.5px] border-l-[3px] transition ${
                      isActive
                        ? 'border-[#0070F2] bg-[#EBF3FE] dark:bg-[#0070F2]/20 text-[#005AC2] dark:text-sky-300 font-semibold'
                        : 'border-transparent text-slate-700 dark:text-slate-300 hover:bg-slate-200/60 dark:hover:bg-slate-800/60'
                    }`}
                  >
                    <span className="flex items-center gap-2 truncate">
                      <Icon className="w-3.5 h-3.5 shrink-0 opacity-80" />
                      <span className="truncate">{label}</span>
                    </span>
                    <span className="flex items-center gap-1.5 shrink-0">
                      {badge !== undefined && badge > 0 && (
                        <span className="px-1.5 py-0.2 bg-rose-600 text-white text-[9.5px] font-bold rounded-[2px]">
                          {badge}
                        </span>
                      )}
                      <span className="font-mono text-[9.5px] text-slate-400">{tcode}</span>
                    </span>
                  </button>
                );
              })}
          </div>
        ))}
      </div>

      <div className="p-2.5 bg-slate-100 dark:bg-slate-900 border-t border-slate-300 dark:border-slate-800 text-[10.5px] space-y-1.5">
        <div className="flex items-center justify-between">
          <span className="font-semibold truncate">{user.full_name}</span>
          <span className="font-mono text-[9.5px] px-1.5 py-0.5 bg-slate-200 dark:bg-slate-800 rounded-[2px] uppercase font-bold">
            {user.role}
          </span>
        </div>
        <div className="text-[10px] text-slate-500 truncate">
          {user.employee_code} • {user.office_name}
        </div>
      </div>
    </div>
  );

  return (
    <div className="min-h-screen flex flex-col">
      {/* SAP Business One / Fiori Horizon Top Shell Bar */}
      <header className="h-10 bg-[#121A26] text-slate-100 border-b border-[#223046] px-3 flex items-center justify-between gap-3 shrink-0 z-30">
        <div className="flex items-center gap-2.5">
          <button
            onClick={() => setDrawerOpen(true)}
            className="lg:hidden p-1 hover:bg-slate-800 rounded-[2px]"
          >
            <Menu className="w-4 h-4" />
          </button>
          <div className="px-1.5 py-0.5 bg-[#E79F00] text-slate-950 font-extrabold text-[10px] tracking-wider rounded-[2px]">
            B1 ERP
          </div>
          <span className="font-bold text-[12px] tracking-wide hidden sm:inline">
            HRIS ENTERPRISE SUITE
          </span>
          <span className="text-slate-600 hidden md:inline">|</span>
          <form onSubmit={handleTcodeSubmit} className="relative hidden md:block">
            <Search className="w-3 h-3 text-slate-400 absolute left-2 top-1.5" />
            <input
              type="text"
              value={tcodeInput}
              onChange={(e) => setTcodeInput(e.target.value)}
              placeholder="Jump T-Code (HR01..HR07) / Modul..."
              className="w-56 h-6 pl-6 pr-2 text-[11px] bg-[#0B1018] border border-slate-700 rounded-[2px] text-slate-100 placeholder:text-slate-500 focus:outline-none focus:border-[#0070F2]"
            />
          </form>
        </div>

        <div className="flex items-center gap-3 text-[11px]">
          <span className="hidden xl:inline-flex items-center gap-1.5 px-2 py-0.5 bg-slate-800/90 border border-slate-700 rounded-[2px] text-[10px] font-mono text-emerald-400">
            <Database className="w-3 h-3" /> PROD_SQLITE_WAL
          </span>
          <span className="font-mono text-[11px] text-slate-300 tabular-nums hidden sm:inline">
            {clock.toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit', second: '2-digit' })} WIB
          </span>
          <button
            onClick={() => setDark(!dark)}
            title="Switch Light / Dark ERP Theme"
            className="p-1.5 hover:bg-slate-800 rounded-[2px] border border-slate-700"
          >
            {dark ? <Sun className="w-3.5 h-3.5 text-amber-400" /> : <Moon className="w-3.5 h-3.5 text-slate-300" />}
          </button>
          <button
            onClick={() => {
              clearSession();
              setUser(null);
            }}
            className="inline-flex items-center gap-1 px-2 py-1 bg-rose-950/80 hover:bg-rose-900 border border-rose-800 text-rose-200 rounded-[2px] text-[10.5px] font-semibold"
          >
            <LogOut className="w-3 h-3" /> Log Off
          </button>
        </div>
      </header>

      {/* Main ERP Workspace Split */}
      <div className="flex-1 flex min-h-0">
        <aside className="hidden lg:block w-56 shrink-0">{sidebarTree}</aside>

        {drawerOpen && (
          <div className="fixed inset-0 z-50 lg:hidden flex">
            <div className="w-60 h-full shadow-2xl">{sidebarTree}</div>
            <div className="flex-1 bg-black/50" onClick={() => setDrawerOpen(false)} />
          </div>
        )}

        <div className="flex-1 flex flex-col min-w-0 erp-vector-canvas">
          {/* SAP Context Breadcrumb & T-Code Bar */}
          <div className="h-8 px-4 bg-white/90 dark:bg-[#121A26]/90 border-b border-slate-300 dark:border-slate-800 flex items-center justify-between text-[11px]">
            <div className="flex items-center gap-1.5 text-slate-500 dark:text-slate-400">
              <span className="font-mono text-[10px] px-1.5 py-0.2 bg-slate-200 dark:bg-slate-800 text-slate-700 dark:text-slate-300 font-bold rounded-[2px]">
                {activeModule.tcode}
              </span>
              <span>{activeModule.group}</span>
              <ChevronRight className="w-3 h-3" />
              <span className="font-bold text-slate-800 dark:text-slate-100">
                {activeModule.label}
              </span>
            </div>
            <div className="text-[10px] font-mono text-slate-400 hidden sm:block">
              AUTH: {isHrAdmin ? 'FULL_CONTROL (HR_ADMIN)' : 'SUPERVISOR_READ_APPROVE'}
            </div>
          </div>

          <main className="flex-1 p-4 overflow-y-auto">
            {active === 'dashboard' && <DashboardPage onNavigate={setActive} />}
            {active === 'shifts' && <ShiftManagementPage isHrAdmin={isHrAdmin} />}
            {active === 'employees' && <EmployeesPage isHrAdmin={isHrAdmin} />}
            {active === 'offices' && <OfficesPage isHrAdmin={isHrAdmin} />}
            {active === 'reports' && <AttendanceReportPage />}
            {active === 'approvals' && <ApprovalsPage onChanged={refreshBadge} />}
            {active === 'payroll' && <PayrollAnnouncementsPage isHrAdmin={isHrAdmin} />}
          </main>
        </div>
      </div>
    </div>
  );
}
