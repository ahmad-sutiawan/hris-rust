import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';

import '../../../core/theme/app_theme.dart';
import '../../../core/utils/geo_utils.dart';
import '../../enterprise/providers/enterprise_provider.dart';
import '../models/attendance_models.dart';
import '../providers/attendance_provider.dart';

class AttendanceHistoryScreen extends ConsumerWidget {
  const AttendanceHistoryScreen({super.key});

  Future<void> _showCorrectionForm(BuildContext context, WidgetRef ref) async {
    DateTime date = DateTime.now();
    TimeOfDay? clockIn = const TimeOfDay(hour: 9, minute: 0);
    TimeOfDay? clockOut = const TimeOfDay(hour: 18, minute: 0);
    final reasonCtrl = TextEditingController();

    await showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setState) => Padding(
          padding: EdgeInsets.fromLTRB(
            20,
            20,
            20,
            MediaQuery.of(ctx).viewInsets.bottom + 24,
          ),
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                const Text(
                  'Ajukan Koreksi Absensi',
                  style: TextStyle(fontSize: 17, fontWeight: FontWeight.w700),
                ),
                const SizedBox(height: 12),
                OutlinedButton.icon(
                  onPressed: () async {
                    final picked = await showDatePicker(
                      context: ctx,
                      initialDate: date,
                      firstDate: DateTime.now().subtract(const Duration(days: 60)),
                      lastDate: DateTime.now(),
                    );
                    if (picked != null) setState(() => date = picked);
                  },
                  icon: const Icon(Icons.calendar_today_rounded, size: 16),
                  label: Text('Tanggal: ${DateFormat('yyyy-MM-dd').format(date)}'),
                ),
                const SizedBox(height: 10),
                Row(
                  children: [
                    Expanded(
                      child: OutlinedButton(
                        onPressed: () async {
                          final t = await showTimePicker(
                            context: ctx,
                            initialTime: clockIn ?? const TimeOfDay(hour: 9, minute: 0),
                          );
                          if (t != null) setState(() => clockIn = t);
                        },
                        child: Text(
                          clockIn != null ? 'In: ${clockIn!.format(ctx)}' : 'Jam Masuk',
                        ),
                      ),
                    ),
                    const SizedBox(width: 10),
                    Expanded(
                      child: OutlinedButton(
                        onPressed: () async {
                          final t = await showTimePicker(
                            context: ctx,
                            initialTime: clockOut ?? const TimeOfDay(hour: 18, minute: 0),
                          );
                          if (t != null) setState(() => clockOut = t);
                        },
                        child: Text(
                          clockOut != null ? 'Out: ${clockOut!.format(ctx)}' : 'Jam Pulang',
                        ),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: reasonCtrl,
                  maxLines: 2,
                  decoration: const InputDecoration(
                    labelText: 'Alasan Koreksi (mis: Lupa Clock Out / HP mati)',
                  ),
                ),
                const SizedBox(height: 16),
                ElevatedButton(
                  onPressed: () async {
                    String fmtHm(TimeOfDay t) =>
                        '${t.hour.toString().padLeft(2, '0')}:${t.minute.toString().padLeft(2, '0')}';
                    try {
                      await ref
                          .read(enterpriseRepoProvider)
                          .createAttendanceCorrection(
                            workDate: DateFormat('yyyy-MM-dd').format(date),
                            requestedClockIn: clockIn != null ? fmtHm(clockIn!) : null,
                            requestedClockOut: clockOut != null ? fmtHm(clockOut!) : null,
                            reason: reasonCtrl.text.trim(),
                          );
                      ref.invalidate(myCorrectionsProvider);
                      HapticFeedback.mediumImpact();
                      if (ctx.mounted) Navigator.of(ctx).pop();
                      if (context.mounted) {
                        ScaffoldMessenger.of(context).showSnackBar(
                          const SnackBar(
                            backgroundColor: AppColors.success,
                            content: Text('Pengajuan koreksi absensi berhasil dikirim!'),
                          ),
                        );
                      }
                    } catch (e) {
                      if (context.mounted) {
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(
                            backgroundColor: AppColors.danger,
                            content: Text('$e'),
                          ),
                        );
                      }
                    }
                  },
                  child: const Text('Kirim Pengajuan Koreksi'),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final selectedMonth = ref.watch(selectedHistoryMonthProvider);

    return DefaultTabController(
      length: 2,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Riwayat & Koreksi Absen'),
          actions: [
            TextButton.icon(
              icon: const Icon(Icons.calendar_month_rounded, size: 18),
              label: Text(selectedMonth),
              onPressed: () async {
                final now = DateTime.now();
                final picked = await showDatePicker(
                  context: context,
                  initialDate: DateTime.tryParse('$selectedMonth-01') ?? now,
                  firstDate: DateTime(2024, 1),
                  lastDate: DateTime(now.year + 1, 12),
                );
                if (picked != null) {
                  ref.read(selectedHistoryMonthProvider.notifier).state =
                      DateFormat('yyyy-MM').format(picked);
                }
              },
            ),
          ],
          bottom: const TabBar(
            tabs: [
              Tab(text: 'Log Harian'),
              Tab(text: 'Koreksi Absen'),
            ],
          ),
        ),
        floatingActionButton: FloatingActionButton.extended(
          onPressed: () => _showCorrectionForm(context, ref),
          icon: const Icon(Icons.edit_calendar_rounded),
          label: const Text('Koreksi Absen'),
        ),
        body: const TabBarView(
          children: [
            _DailyLogsTab(),
            _MyCorrectionsTab(),
          ],
        ),
      ),
    );
  }
}

class _DailyLogsTab extends ConsumerWidget {
  const _DailyLogsTab();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final historyAsync = ref.watch(attendanceHistoryProvider);
    return RefreshIndicator(
      onRefresh: () => ref.refresh(attendanceHistoryProvider.future),
      child: historyAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat riwayat: $err')),
        data: (history) => ListView(
          padding: const EdgeInsets.fromLTRB(16, 16, 16, 80),
          children: [
            Row(
              children: [
                _statCard('Hadir', '${history.summary.totalPresent}', AppColors.primary),
                const SizedBox(width: 10),
                _statCard('Tepat Waktu', '${history.summary.totalOnTime}', AppColors.success),
                const SizedBox(width: 10),
                _statCard('Terlambat', '${history.summary.totalLate}', AppColors.warning),
              ],
            ),
            const SizedBox(height: 16),
            if (history.records.isEmpty)
              const Padding(
                padding: EdgeInsets.only(top: 48),
                child: Center(
                  child: Text(
                    'Belum ada catatan absensi di bulan ini.',
                    style: TextStyle(color: AppColors.textMuted),
                  ),
                ),
              )
            else
              ...history.records.map((r) => _AttendanceLogTile(record: r)),
          ],
        ),
      ),
    );
  }

  Widget _statCard(String label, String value, Color color) {
    return Expanded(
      child: Card(
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 14, horizontal: 10),
          child: Column(
            children: [
              Text(
                value,
                style: TextStyle(
                  fontSize: 22,
                  fontWeight: FontWeight.w800,
                  color: color,
                ),
              ),
              const SizedBox(height: 4),
              Text(
                label,
                style: const TextStyle(fontSize: 12, color: AppColors.textSecondary),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _MyCorrectionsTab extends ConsumerWidget {
  const _MyCorrectionsTab();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final corrAsync = ref.watch(myCorrectionsProvider);
    return RefreshIndicator(
      onRefresh: () => ref.refresh(myCorrectionsProvider.future),
      child: corrAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat koreksi: $err')),
        data: (items) => items.isEmpty
            ? const Center(
                child: Text(
                  'Belum ada pengajuan koreksi absensi.',
                  style: TextStyle(color: AppColors.textMuted),
                ),
              )
            : ListView.separated(
                padding: const EdgeInsets.fromLTRB(16, 16, 16, 80),
                itemCount: items.length,
                separatorBuilder: (_, __) => const SizedBox(height: 10),
                itemBuilder: (_, i) {
                  final c = items[i];
                  return Card(
                    child: ListTile(
                      title: Text(
                        '${c.workDate} • In: ${c.requestedClockIn ?? "-"} / Out: ${c.requestedClockOut ?? "-"}',
                        style: const TextStyle(fontWeight: FontWeight.w700),
                      ),
                      subtitle: Text(c.reason),
                      trailing: Chip(label: Text(c.status.toUpperCase())),
                    ),
                  );
                },
              ),
      ),
    );
  }
}

class _AttendanceLogTile extends StatelessWidget {
  final AttendanceRecord record;
  const _AttendanceLogTile({required this.record});

  void _showDetail(BuildContext context) {
    final timeFmt = DateFormat('HH:mm:ss');
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      builder: (ctx) => Padding(
        padding: const EdgeInsets.all(20),
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'Detail Absensi (${record.workDate})',
                style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w800),
              ),
              const SizedBox(height: 8),
              Text('Kantor: ${record.officeName ?? "-"}'),
              Text('Durasi Kerja: ${record.formattedWorkDuration}'),
              if (record.clockInSmileScore != null)
                Text(
                  'Skor Liveness Senyum: ${(record.clockInSmileScore! * 100).round()}%',
                ),
              if (record.notes != null) Text('Catatan: ${record.notes}'),
              const SizedBox(height: 14),
              Row(
                children: [
                  if (record.clockInSelfieUrl != null)
                    Expanded(
                      child: Column(
                        children: [
                          ClipRRect(
                            borderRadius: BorderRadius.circular(12),
                            child: Image.network(
                              record.clockInSelfieUrl!,
                              height: 150,
                              fit: BoxFit.cover,
                              errorBuilder: (_, __, ___) =>
                                  const Icon(Icons.broken_image_outlined, size: 48),
                            ),
                          ),
                          const SizedBox(height: 4),
                          Text(
                            'In: ${record.clockInAt != null ? timeFmt.format(record.clockInAt!) : "-"}',
                            style: const TextStyle(fontSize: 12),
                          ),
                        ],
                      ),
                    ),
                  if (record.clockOutSelfieUrl != null) ...[
                    const SizedBox(width: 12),
                    Expanded(
                      child: Column(
                        children: [
                          ClipRRect(
                            borderRadius: BorderRadius.circular(12),
                            child: Image.network(
                              record.clockOutSelfieUrl!,
                              height: 150,
                              fit: BoxFit.cover,
                              errorBuilder: (_, __, ___) =>
                                  const Icon(Icons.broken_image_outlined, size: 48),
                            ),
                          ),
                          const SizedBox(height: 4),
                          Text(
                            'Out: ${record.clockOutAt != null ? timeFmt.format(record.clockOutAt!) : "-"}',
                            style: const TextStyle(fontSize: 12),
                          ),
                        ],
                      ),
                    ),
                  ],
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final timeFmt = DateFormat('HH:mm');
    final isLate = record.status == 'late';

    return Card(
      margin: const EdgeInsets.only(bottom: 10),
      child: InkWell(
        borderRadius: BorderRadius.circular(16),
        onTap: () => _showDetail(context),
        child: Padding(
          padding: const EdgeInsets.all(14),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text(
                    record.workDate,
                    style: const TextStyle(fontWeight: FontWeight.w700, fontSize: 15),
                  ),
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                    decoration: BoxDecoration(
                      color: isLate ? AppColors.warningLight : AppColors.successLight,
                      borderRadius: BorderRadius.circular(20),
                    ),
                    child: Text(
                      isLate ? 'Terlambat' : 'Tepat Waktu',
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w700,
                        color: isLate ? AppColors.warning : AppColors.success,
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text('Clock In',
                            style: TextStyle(fontSize: 11, color: AppColors.textMuted)),
                        Text(
                          record.clockInAt != null
                              ? timeFmt.format(record.clockInAt!)
                              : '--:--',
                          style: const TextStyle(
                              fontSize: 16, fontWeight: FontWeight.w700),
                        ),
                      ],
                    ),
                  ),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text('Clock Out',
                            style: TextStyle(fontSize: 11, color: AppColors.textMuted)),
                        Text(
                          record.clockOutAt != null
                              ? timeFmt.format(record.clockOutAt!)
                              : '--:--',
                          style: const TextStyle(
                              fontSize: 16, fontWeight: FontWeight.w700),
                        ),
                      ],
                    ),
                  ),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text('Durasi',
                            style: TextStyle(fontSize: 11, color: AppColors.textMuted)),
                        Text(
                          record.formattedWorkDuration,
                          style: const TextStyle(
                              fontSize: 15, fontWeight: FontWeight.w700),
                        ),
                      ],
                    ),
                  ),
                  if (record.clockInDistanceMeters != null)
                    Chip(
                      avatar: const Icon(Icons.location_on, size: 14),
                      label: Text(
                        GeoUtils.formatDistance(record.clockInDistanceMeters!),
                        style: const TextStyle(fontSize: 11),
                      ),
                    ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}
