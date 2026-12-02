import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';

import '../../../core/theme/app_theme.dart';
import '../../../core/utils/geo_utils.dart';
import '../models/attendance_models.dart';
import '../providers/attendance_provider.dart';

class AttendanceHistoryScreen extends ConsumerWidget {
  const AttendanceHistoryScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final selectedMonth = ref.watch(selectedHistoryMonthProvider);
    final historyAsync = ref.watch(attendanceHistoryProvider);

    return Scaffold(
      appBar: AppBar(
        title: const Text('Riwayat Absensi'),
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
      ),
      body: RefreshIndicator(
        onRefresh: () => ref.refresh(attendanceHistoryProvider.future),
        child: historyAsync.when(
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (err, _) => Center(
            child: Padding(
              padding: const EdgeInsets.all(24),
              child: Text('Gagal memuat riwayat: $err'),
            ),
          ),
          data: (history) => ListView(
            padding: const EdgeInsets.all(16),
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

class _AttendanceLogTile extends StatelessWidget {
  final AttendanceRecord record;
  const _AttendanceLogTile({required this.record});

  @override
  Widget build(BuildContext context) {
    final timeFmt = DateFormat('HH:mm');
    final isLate = record.status == 'late';

    return Card(
      margin: const EdgeInsets.only(bottom: 10),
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
            if (record.officeName != null) ...[
              const SizedBox(height: 6),
              Text(
                record.officeName!,
                style: const TextStyle(fontSize: 12, color: AppColors.textSecondary),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
