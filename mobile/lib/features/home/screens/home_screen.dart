import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';

import '../../../core/theme/app_theme.dart';
import '../../attendance/providers/attendance_provider.dart';
import '../../attendance/screens/attendance_capture_screen.dart';
import '../../attendance/screens/attendance_history_screen.dart';
import '../../attendance/services/offline_attendance_queue.dart';
import '../../auth/providers/auth_provider.dart';
import '../../enterprise/providers/enterprise_provider.dart';
import '../../enterprise/screens/finance_screen.dart';
import '../../enterprise/screens/manager_hub_screen.dart';
import '../../enterprise/screens/operations_screen.dart';
import '../../enterprise/screens/time_management_screen.dart';

class HomeScreen extends ConsumerStatefulWidget {
  const HomeScreen({super.key});

  @override
  ConsumerState<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends ConsumerState<HomeScreen> {
  late Timer _clockTimer;
  DateTime _now = DateTime.now();

  @override
  void initState() {
    super.initState();
    _clockTimer = Timer.periodic(const Duration(seconds: 1), (_) {
      if (mounted) setState(() => _now = DateTime.now());
    });
  }

  @override
  void dispose() {
    _clockTimer.cancel();
    super.dispose();
  }

  Future<void> _openCapture(bool isClockIn) async {
    HapticFeedback.mediumImpact();
    await Navigator.of(context).push(
      MaterialPageRoute(
        builder: (_) => AttendanceCaptureScreen(isClockIn: isClockIn),
      ),
    );
  }

  Future<void> _syncOffline() async {
    try {
      final queue = ref.read(offlineAttendanceQueueProvider);
      final count =
          await ref.read(attendanceRepositoryProvider).syncOfflineLogs(queue);
      ref.invalidate(pendingOfflineCountProvider);
      ref.invalidate(todayAttendanceProvider);
      ref.invalidate(attendanceHistoryProvider);
      if (mounted) {
        HapticFeedback.mediumImpact();
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            backgroundColor: AppColors.success,
            content: Text('$count log absen offline berhasil disinkronkan!'),
          ),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(backgroundColor: AppColors.danger, content: Text('$e')),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final user = ref.watch(authProvider).user;
    final todayAsync = ref.watch(todayAttendanceProvider);
    final historyAsync = ref.watch(attendanceHistoryProvider);
    final pendingOffline = ref.watch(pendingOfflineCountProvider).valueOrNull ?? 0;
    final announcementsAsync = ref.watch(announcementsProvider);
    final themeMode = ref.watch(themeModeProvider);
    final isDark = Theme.of(context).brightness == Brightness.dark;

    return Scaffold(
      body: RefreshIndicator(
        onRefresh: () async {
          ref.invalidate(todayAttendanceProvider);
          ref.invalidate(attendanceHistoryProvider);
          ref.invalidate(announcementsProvider);
          ref.invalidate(pendingOfflineCountProvider);
        },
        child: CustomScrollView(
          slivers: [
            SliverToBoxAdapter(
              child: Container(
                padding: const EdgeInsets.fromLTRB(20, 54, 20, 26),
                decoration: const BoxDecoration(
                  gradient: LinearGradient(
                    colors: [AppColors.primary, AppColors.primaryDark],
                    begin: Alignment.topLeft,
                    end: Alignment.bottomRight,
                  ),
                  borderRadius: BorderRadius.vertical(bottom: Radius.circular(28)),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        CircleAvatar(
                          radius: 23,
                          backgroundColor: Colors.white24,
                          child: Text(
                            user?.initials ?? 'U',
                            style: const TextStyle(
                              color: Colors.white,
                              fontWeight: FontWeight.w700,
                            ),
                          ),
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                'Halo, ${user?.fullName ?? 'Karyawan'}',
                                style: const TextStyle(
                                  color: Colors.white,
                                  fontSize: 17,
                                  fontWeight: FontWeight.w700,
                                ),
                              ),
                              Text(
                                '${user?.jobTitle ?? ''} • ${user?.departmentName ?? ''}',
                                style: const TextStyle(
                                  color: Colors.white70,
                                  fontSize: 12,
                                ),
                              ),
                            ],
                          ),
                        ),
                        IconButton(
                          tooltip: 'Ganti Tema Gelap / Terang',
                          icon: Icon(
                            isDark
                                ? Icons.light_mode_rounded
                                : Icons.dark_mode_rounded,
                            color: Colors.white,
                          ),
                          onPressed: () {
                            HapticFeedback.selectionClick();
                            ref.read(themeModeProvider.notifier).state =
                                themeMode == ThemeMode.dark
                                    ? ThemeMode.light
                                    : ThemeMode.dark;
                          },
                        ),
                      ],
                    ),
                    const SizedBox(height: 20),
                    Center(
                      child: Column(
                        children: [
                          Text(
                            DateFormat('HH:mm:ss').format(_now),
                            style: const TextStyle(
                              color: Colors.white,
                              fontSize: 38,
                              fontWeight: FontWeight.w800,
                              letterSpacing: 1.2,
                              fontFeatures: [FontFeature.tabularFigures()],
                            ),
                          ),
                          Text(
                            DateFormat('EEEE, d MMMM yyyy').format(_now),
                            style: const TextStyle(
                              color: Colors.white70,
                              fontSize: 13,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            SliverPadding(
              padding: const EdgeInsets.all(16),
              sliver: SliverList(
                delegate: SliverChildListDelegate([
                  if (pendingOffline > 0) ...[
                    Container(
                      margin: const EdgeInsets.only(bottom: 14),
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: AppColors.warningLight,
                        borderRadius: BorderRadius.circular(14),
                      ),
                      child: Row(
                        children: [
                          const Icon(Icons.cloud_off_rounded,
                              color: AppColors.warning),
                          const SizedBox(width: 10),
                          Expanded(
                            child: Text(
                              '$pendingOffline log absen offline menunggu sinkronisasi.',
                              style: const TextStyle(
                                color: AppColors.textPrimary,
                                fontSize: 12,
                                fontWeight: FontWeight.w600,
                              ),
                            ),
                          ),
                          TextButton(
                            onPressed: _syncOffline,
                            child: const Text('Sinkronkan'),
                          ),
                        ],
                      ),
                    ),
                  ],
                  // One-Tap Attendance Card
                  todayAsync.when(
                    loading: () => const Card(
                      child: Padding(
                        padding: EdgeInsets.all(24),
                        child: Center(child: CircularProgressIndicator()),
                      ),
                    ),
                    error: (err, _) => Card(
                      child: Padding(
                        padding: const EdgeInsets.all(16),
                        child: Text('Gagal memuat status absensi: $err'),
                      ),
                    ),
                    data: (today) {
                      final timeFmt = DateFormat('HH:mm');
                      return Card(
                        child: Padding(
                          padding: const EdgeInsets.all(18),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Row(
                                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                                children: [
                                  Text(
                                    today.shift.name,
                                    style: const TextStyle(
                                      fontWeight: FontWeight.w700,
                                      fontSize: 14,
                                    ),
                                  ),
                                  Text(
                                    today.shift.formattedWindow,
                                    style: const TextStyle(
                                      color: AppColors.primary,
                                      fontWeight: FontWeight.w700,
                                      fontSize: 13,
                                    ),
                                  ),
                                ],
                              ),
                              const SizedBox(height: 4),
                              Row(
                                children: [
                                  const Icon(Icons.location_on_outlined,
                                      size: 14, color: AppColors.textMuted),
                                  const SizedBox(width: 4),
                                  Expanded(
                                    child: Text(
                                      '${today.assignedOffice.name} (Radius ${today.assignedOffice.radiusMeters.toStringAsFixed(0)} m)',
                                      style: const TextStyle(
                                        fontSize: 12,
                                        color: AppColors.textSecondary,
                                      ),
                                    ),
                                  ),
                                ],
                              ),
                              const Divider(height: 24),
                              Row(
                                children: [
                                  Expanded(
                                    child: _clockBox(
                                      context,
                                      'Clock In',
                                      today.record?.clockInAt != null
                                          ? timeFmt.format(today.record!.clockInAt!)
                                          : '--:--',
                                      AppColors.success,
                                    ),
                                  ),
                                  const SizedBox(width: 10),
                                  Expanded(
                                    child: _clockBox(
                                      context,
                                      'Clock Out',
                                      today.record?.clockOutAt != null
                                          ? timeFmt.format(today.record!.clockOutAt!)
                                          : '--:--',
                                      AppColors.primary,
                                    ),
                                  ),
                                  const SizedBox(width: 10),
                                  Expanded(
                                    child: _clockBox(
                                      context,
                                      'Durasi',
                                      today.record?.formattedWorkDuration ?? '-',
                                      AppColors.secondary,
                                    ),
                                  ),
                                ],
                              ),
                              const SizedBox(height: 16),
                              Row(
                                children: [
                                  Expanded(
                                    child: ElevatedButton.icon(
                                      onPressed: today.canClockIn
                                          ? () => _openCapture(true)
                                          : null,
                                      icon: const Icon(Icons.face_retouching_natural),
                                      label: const Text('Clock In'),
                                    ),
                                  ),
                                  const SizedBox(width: 12),
                                  Expanded(
                                    child: ElevatedButton.icon(
                                      onPressed: today.canClockOut
                                          ? () => _openCapture(false)
                                          : null,
                                      style: ElevatedButton.styleFrom(
                                        backgroundColor: AppColors.secondary,
                                      ),
                                      icon: const Icon(Icons.logout_rounded),
                                      label: const Text('Clock Out'),
                                    ),
                                  ),
                                ],
                              ),
                            ],
                          ),
                        ),
                      );
                    },
                  ),
                  const SizedBox(height: 18),
                  const Text(
                    'Layanan HRIS',
                    style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700),
                  ),
                  const SizedBox(height: 10),
                  GridView.count(
                    crossAxisCount: 4,
                    shrinkWrap: true,
                    physics: const NeverScrollableScrollPhysics(),
                    mainAxisSpacing: 10,
                    crossAxisSpacing: 8,
                    childAspectRatio: 0.9,
                    children: [
                      _menuItem(
                        context,
                        Icons.calendar_month_rounded,
                        'Shift & OT',
                        AppColors.primary,
                        () => Navigator.of(context).push(MaterialPageRoute(
                          builder: (_) => const TimeManagementScreen(),
                        )),
                      ),
                      _menuItem(
                        context,
                        Icons.payments_rounded,
                        'Slip Gaji',
                        AppColors.success,
                        () => Navigator.of(context).push(MaterialPageRoute(
                          builder: (_) => const FinanceScreen(initialTab: 0),
                        )),
                      ),
                      _menuItem(
                        context,
                        Icons.receipt_long_rounded,
                        'Klaim',
                        AppColors.warning,
                        () => Navigator.of(context).push(MaterialPageRoute(
                          builder: (_) => const FinanceScreen(initialTab: 1),
                        )),
                      ),
                      _menuItem(
                        context,
                        Icons.account_balance_wallet_rounded,
                        'Pinjaman',
                        AppColors.secondary,
                        () => Navigator.of(context).push(MaterialPageRoute(
                          builder: (_) => const FinanceScreen(initialTab: 2),
                        )),
                      ),
                      _menuItem(
                        context,
                        Icons.pin_drop_rounded,
                        'Kunjungan',
                        Colors.deepPurple,
                        () => Navigator.of(context).push(MaterialPageRoute(
                          builder: (_) => const OperationsScreen(initialTab: 0),
                        )),
                      ),
                      _menuItem(
                        context,
                        Icons.insights_rounded,
                        'KPI Saya',
                        Colors.blue,
                        () => Navigator.of(context).push(MaterialPageRoute(
                          builder: (_) => const OperationsScreen(initialTab: 1),
                        )),
                      ),
                      _menuItem(
                        context,
                        Icons.campaign_rounded,
                        'Info HRD',
                        Colors.orange,
                        () => Navigator.of(context).push(MaterialPageRoute(
                          builder: (_) => const OperationsScreen(initialTab: 2),
                        )),
                      ),
                      if (user?.isManagerOrHr ?? false)
                        _menuItem(
                          context,
                          Icons.admin_panel_settings_rounded,
                          'Manager',
                          AppColors.danger,
                          () => Navigator.of(context).push(MaterialPageRoute(
                            builder: (_) => const ManagerHubScreen(),
                          )),
                        )
                      else
                        _menuItem(
                          context,
                          Icons.history_rounded,
                          'Riwayat',
                          Colors.blueGrey,
                          () => Navigator.of(context).push(MaterialPageRoute(
                            builder: (_) => const AttendanceHistoryScreen(),
                          )),
                        ),
                    ],
                  ),
                  const SizedBox(height: 16),
                  // Pinned HRD Announcement Preview
                  announcementsAsync.when(
                    loading: () => const SizedBox.shrink(),
                    error: (_, __) => const SizedBox.shrink(),
                    data: (list) {
                      if (list.isEmpty) return const SizedBox.shrink();
                      final top = list.first;
                      return Card(
                        child: ListTile(
                          leading: const CircleAvatar(
                            backgroundColor: AppColors.primaryLight,
                            child: Icon(Icons.campaign_rounded,
                                color: AppColors.primary),
                          ),
                          title: Text(top.title,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: const TextStyle(fontWeight: FontWeight.w700)),
                          subtitle: Text(top.content,
                              maxLines: 2, overflow: TextOverflow.ellipsis),
                          onTap: () => Navigator.of(context).push(
                            MaterialPageRoute(
                              builder: (_) =>
                                  const OperationsScreen(initialTab: 2),
                            ),
                          ),
                        ),
                      );
                    },
                  ),
                  const SizedBox(height: 16),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      const Text(
                        'Ringkasan Bulan Ini',
                        style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700),
                      ),
                      TextButton(
                        onPressed: () {
                          Navigator.of(context).push(
                            MaterialPageRoute(
                              builder: (_) => const AttendanceHistoryScreen(),
                            ),
                          );
                        },
                        child: const Text('Lihat Semua'),
                      ),
                    ],
                  ),
                  historyAsync.when(
                    loading: () => const SizedBox.shrink(),
                    error: (_, __) => const SizedBox.shrink(),
                    data: (h) => Row(
                      children: [
                        _miniMetric('Hadir', '${h.summary.totalPresent}', AppColors.primary),
                        const SizedBox(width: 10),
                        _miniMetric('Tepat Waktu', '${h.summary.totalOnTime}', AppColors.success),
                        const SizedBox(width: 10),
                        _miniMetric('Terlambat', '${h.summary.totalLate}', AppColors.warning),
                      ],
                    ),
                  ),
                  const SizedBox(height: 40),
                ]),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _menuItem(
    BuildContext context,
    IconData icon,
    String label,
    Color color,
    VoidCallback onTap,
  ) {
    return InkWell(
      onTap: () {
        HapticFeedback.selectionClick();
        onTap();
      },
      borderRadius: BorderRadius.circular(14),
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: color.withValues(alpha: 0.14),
              borderRadius: BorderRadius.circular(14),
            ),
            child: Icon(icon, color: color, size: 24),
          ),
          const SizedBox(height: 6),
          Text(
            label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: const TextStyle(fontSize: 11, fontWeight: FontWeight.w600),
          ),
        ],
      ),
    );
  }

  Widget _clockBox(BuildContext context, String label, String time, Color color) {
    return Container(
      padding: const EdgeInsets.symmetric(vertical: 10, horizontal: 8),
      decoration: BoxDecoration(
        color: Theme.of(context).scaffoldBackgroundColor,
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        children: [
          Text(label,
              style: const TextStyle(fontSize: 11, color: AppColors.textSecondary)),
          const SizedBox(height: 4),
          Text(
            time,
            style: TextStyle(
              fontSize: 17,
              fontWeight: FontWeight.w800,
              color: color,
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
        ],
      ),
    );
  }

  Widget _miniMetric(String label, String value, Color color) {
    return Expanded(
      child: Card(
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 14),
          child: Column(
            children: [
              Text(
                value,
                style: TextStyle(
                  fontSize: 20,
                  fontWeight: FontWeight.w800,
                  color: color,
                ),
              ),
              const SizedBox(height: 4),
              Text(label,
                  style: const TextStyle(fontSize: 12, color: AppColors.textSecondary)),
            ],
          ),
        ),
      ),
    );
  }
}
