import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';

import '../../../core/theme/app_theme.dart';
import '../../employees/providers/employee_provider.dart';
import '../models/enterprise_models.dart';
import '../providers/enterprise_provider.dart';

final _scheduleMonthProvider = StateProvider<String>(
  (ref) => DateFormat('yyyy-MM').format(DateTime.now()),
);

final _monthlySchedulesProvider =
    FutureProvider<List<ShiftScheduleDay>>((ref) async {
  final month = ref.watch(_scheduleMonthProvider);
  return ref.watch(enterpriseRepoProvider).fetchSchedules(month);
});

class TimeManagementScreen extends ConsumerWidget {
  const TimeManagementScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return DefaultTabController(
      length: 3,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Jadwal Shift & Lembur'),
          bottom: const TabBar(
            tabs: [
              Tab(text: 'Jadwal Shift'),
              Tab(text: 'Tukar Shift'),
              Tab(text: 'Lembur'),
            ],
          ),
        ),
        body: const TabBarView(
          children: [
            _ShiftCalendarTab(),
            _ShiftSwapHistoryTab(),
            _OvertimeTab(),
          ],
        ),
      ),
    );
  }
}

class _ShiftSwapHistoryTab extends ConsumerWidget {
  const _ShiftSwapHistoryTab();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final swapsAsync = ref.watch(myShiftSwapsProvider);
    return RefreshIndicator(
      onRefresh: () => ref.refresh(myShiftSwapsProvider.future),
      child: swapsAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat tukar shift: $err')),
        data: (items) => items.isEmpty
            ? const Center(
                child: Text(
                  'Belum ada pengajuan tukar shift.',
                  style: TextStyle(color: AppColors.textMuted),
                ),
              )
            : ListView.separated(
                padding: const EdgeInsets.all(16),
                itemCount: items.length,
                separatorBuilder: (_, __) => const SizedBox(height: 10),
                itemBuilder: (_, i) {
                  final s = items[i];
                  return Card(
                    child: ListTile(
                      title: Text(
                        '${s.scheduleDate} • ${s.requesterName} ⇄ ${s.targetEmployeeName}',
                        style: const TextStyle(fontWeight: FontWeight.w700),
                      ),
                      subtitle: Text(s.reason),
                      trailing: Chip(label: Text(s.status.toUpperCase())),
                    ),
                  );
                },
              ),
      ),
    );
  }
}

class _ShiftCalendarTab extends ConsumerWidget {
  const _ShiftCalendarTab();

  Future<void> _showSwapDialog(
    BuildContext context,
    WidgetRef ref,
    String date,
  ) async {
    final employees = await ref.read(employeeDirectoryProvider.future);
    if (!context.mounted || employees.isEmpty) return;

    String selectedEmpId = employees.first.id;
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
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                'Ajukan Tukar Shift ($date)',
                style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w700),
              ),
              const SizedBox(height: 14),
              DropdownButtonFormField<String>(
                initialValue: selectedEmpId,
                decoration: const InputDecoration(labelText: 'Tukar Dengan Rekan'),
                items: employees
                    .map((e) => DropdownMenuItem(
                          value: e.id,
                          child: Text('${e.fullName} (${e.departmentName})'),
                        ))
                    .toList(),
                onChanged: (v) {
                  if (v != null) setState(() => selectedEmpId = v);
                },
              ),
              const SizedBox(height: 12),
              TextField(
                controller: reasonCtrl,
                decoration: const InputDecoration(labelText: 'Alasan Tukar Shift'),
              ),
              const SizedBox(height: 18),
              ElevatedButton(
                onPressed: () async {
                  try {
                    await ref.read(enterpriseRepoProvider).createShiftSwap(
                          targetEmployeeId: selectedEmpId,
                          scheduleDate: date,
                          reason: reasonCtrl.text.trim(),
                        );
                    ref.invalidate(myShiftSwapsProvider);
                    HapticFeedback.mediumImpact();
                    if (ctx.mounted) Navigator.of(ctx).pop();
                    if (context.mounted) {
                      ScaffoldMessenger.of(context).showSnackBar(
                        const SnackBar(
                          backgroundColor: AppColors.success,
                          content: Text('Permintaan tukar shift berhasil dikirim!'),
                        ),
                      );
                    }
                  } catch (e) {
                    if (context.mounted) {
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(backgroundColor: AppColors.danger, content: Text('$e')),
                      );
                    }
                  }
                },
                child: const Text('Kirim Permintaan'),
              ),
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final schedulesAsync = ref.watch(_monthlySchedulesProvider);
    return schedulesAsync.when(
      loading: () => const Center(child: CircularProgressIndicator()),
      error: (err, _) => Center(child: Text('Gagal memuat jadwal: $err')),
      data: (days) => ListView.separated(
        padding: const EdgeInsets.all(16),
        itemCount: days.length,
        separatorBuilder: (_, __) => const SizedBox(height: 8),
        itemBuilder: (_, i) {
          final d = days[i];
          return Card(
            child: ListTile(
              leading: CircleAvatar(
                backgroundColor:
                    d.isDayOff ? AppColors.border : AppColors.primaryLight,
                child: Text(
                  d.date.substring(8),
                  style: TextStyle(
                    fontWeight: FontWeight.w800,
                    color: d.isDayOff ? AppColors.textMuted : AppColors.primary,
                  ),
                ),
              ),
              title: Text(d.shiftName,
                  style: const TextStyle(fontWeight: FontWeight.w700)),
              subtitle: Text(
                d.isDayOff
                    ? d.date
                    : '${d.date} • ${d.startTime.substring(0, 5)} - ${d.endTime.substring(0, 5)}',
              ),
              trailing: d.isDayOff
                  ? null
                  : TextButton(
                      onPressed: () => _showSwapDialog(context, ref, d.date),
                      child: const Text('Tukar'),
                    ),
            ),
          );
        },
      ),
    );
  }
}

class _OvertimeTab extends ConsumerWidget {
  const _OvertimeTab();

  Future<void> _showOvertimeForm(BuildContext context, WidgetRef ref) async {
    final reasonCtrl = TextEditingController();
    DateTime date = DateTime.now();
    TimeOfDay start = const TimeOfDay(hour: 18, minute: 0);
    TimeOfDay end = const TimeOfDay(hour: 21, minute: 0);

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
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const Text(
                'Ajukan Lembur (Overtime)',
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.w700),
              ),
              const SizedBox(height: 14),
              Row(
                children: [
                  Expanded(
                    child: OutlinedButton(
                      onPressed: () async {
                        final p = await showTimePicker(
                          context: ctx,
                          initialTime: start,
                        );
                        if (p != null) setState(() => start = p);
                      },
                      child: Text('Mulai: ${start.format(ctx)}'),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: OutlinedButton(
                      onPressed: () async {
                        final p = await showTimePicker(
                          context: ctx,
                          initialTime: end,
                        );
                        if (p != null) setState(() => end = p);
                      },
                      child: Text('Selesai: ${end.format(ctx)}'),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 12),
              TextField(
                controller: reasonCtrl,
                maxLines: 2,
                decoration: const InputDecoration(
                  labelText: 'Alasan / Pekerjaan Lembur',
                ),
              ),
              const SizedBox(height: 18),
              ElevatedButton(
                onPressed: () async {
                  String fmtTime(TimeOfDay t) =>
                      '${t.hour.toString().padLeft(2, '0')}:${t.minute.toString().padLeft(2, '0')}:00';
                  try {
                    await ref.read(enterpriseRepoProvider).createOvertime(
                          workDate: DateFormat('yyyy-MM-dd').format(date),
                          startTime: fmtTime(start),
                          endTime: fmtTime(end),
                          reason: reasonCtrl.text.trim(),
                        );
                    ref.invalidate(myOvertimeProvider);
                    HapticFeedback.mediumImpact();
                    if (ctx.mounted) Navigator.of(ctx).pop();
                  } catch (e) {
                    if (context.mounted) {
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(backgroundColor: AppColors.danger, content: Text('$e')),
                      );
                    }
                  }
                },
                child: const Text('Kirim Pengajuan Lembur'),
              ),
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final otAsync = ref.watch(myOvertimeProvider);

    return Scaffold(
      floatingActionButton: FloatingActionButton.extended(
        onPressed: () => _showOvertimeForm(context, ref),
        icon: const Icon(Icons.more_time_rounded),
        label: const Text('Ajukan Lembur'),
      ),
      body: otAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat lembur: $err')),
        data: (items) {
          if (items.isEmpty) {
            return const Center(
              child: Text('Belum ada pengajuan lembur.',
                  style: TextStyle(color: AppColors.textMuted)),
            );
          }
          return ListView.separated(
            padding: const EdgeInsets.all(16),
            itemCount: items.length,
            separatorBuilder: (_, __) => const SizedBox(height: 10),
            itemBuilder: (_, i) {
              final o = items[i];
              return Card(
                child: ListTile(
                  title: Text(
                    '${o.workDate} • ${(o.durationMinutes / 60).toStringAsFixed(1)} jam',
                    style: const TextStyle(fontWeight: FontWeight.w700),
                  ),
                  subtitle: Text(
                    '${o.startTime.substring(0, 5)} - ${o.endTime.substring(0, 5)}\n${o.reason}',
                  ),
                  isThreeLine: true,
                  trailing: Chip(label: Text(o.status.toUpperCase())),
                ),
              );
            },
          );
        },
      ),
    );
  }
}
