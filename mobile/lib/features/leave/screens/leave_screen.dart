import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/theme/app_theme.dart';
import '../../auth/providers/auth_provider.dart';
import '../models/leave_models.dart';
import '../providers/leave_provider.dart';
import 'leave_request_form_screen.dart';

class LeaveScreen extends ConsumerWidget {
  const LeaveScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final user = ref.watch(authProvider).user;
    final isApprover = user?.isManagerOrHr ?? false;
    final balancesAsync = ref.watch(leaveBalancesProvider);

    return DefaultTabController(
      length: isApprover ? 2 : 1,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Cuti & Izin'),
          bottom: isApprover
              ? const TabBar(
                  tabs: [
                    Tab(text: 'Pengajuan Saya'),
                    Tab(text: 'Persetujuan Tim'),
                  ],
                )
              : null,
        ),
        floatingActionButton: balancesAsync.maybeWhen(
          data: (balances) => balances.isEmpty
              ? null
              : FloatingActionButton.extended(
                  onPressed: () {
                    Navigator.of(context).push(
                      MaterialPageRoute(
                        builder: (_) =>
                            LeaveRequestFormScreen(balances: balances),
                      ),
                    );
                  },
                  icon: const Icon(Icons.add_rounded),
                  label: const Text('Ajukan Cuti'),
                ),
          orElse: () => null,
        ),
        body: isApprover
            ? TabBarView(
                children: [
                  _MyLeavesTab(balancesAsync: balancesAsync),
                  const _TeamApprovalsTab(),
                ],
              )
            : _MyLeavesTab(balancesAsync: balancesAsync),
      ),
    );
  }
}

class _MyLeavesTab extends ConsumerWidget {
  final AsyncValue<List<LeaveBalance>> balancesAsync;
  const _MyLeavesTab({required this.balancesAsync});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final leavesAsync = ref.watch(myLeavesProvider);

    return RefreshIndicator(
      onRefresh: () async {
        ref.invalidate(leaveBalancesProvider);
        ref.invalidate(myLeavesProvider);
      },
      child: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text(
            'Saldo Cuti Tahun Ini',
            style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
          ),
          const SizedBox(height: 10),
          SizedBox(
            height: 112,
            child: balancesAsync.when(
              loading: () => const Center(child: CircularProgressIndicator()),
              error: (err, _) => Text('Gagal memuat saldo: $err'),
              data: (balances) => ListView.separated(
                scrollDirection: Axis.horizontal,
                itemCount: balances.length,
                separatorBuilder: (_, __) => const SizedBox(width: 10),
                itemBuilder: (_, i) {
                  final b = balances[i];
                  return Container(
                    width: 156,
                    padding: const EdgeInsets.all(14),
                    decoration: BoxDecoration(
                      color: AppColors.surface,
                      borderRadius: BorderRadius.circular(16),
                      border: Border.all(color: AppColors.border),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text(
                          b.leaveTypeName,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: const TextStyle(
                            fontSize: 12,
                            fontWeight: FontWeight.w700,
                            color: AppColors.textSecondary,
                          ),
                        ),
                        Row(
                          crossAxisAlignment: CrossAxisAlignment.baseline,
                          textBaseline: TextBaseline.alphabetic,
                          children: [
                            Text(
                              b.remainingDays.toStringAsFixed(1),
                              style: const TextStyle(
                                fontSize: 26,
                                fontWeight: FontWeight.w800,
                                color: AppColors.primary,
                              ),
                            ),
                            const SizedBox(width: 4),
                            Text(
                              '/ ${b.allocatedDays.toStringAsFixed(0)} hr',
                              style: const TextStyle(
                                fontSize: 12,
                                color: AppColors.textMuted,
                              ),
                            ),
                          ],
                        ),
                      ],
                    ),
                  );
                },
              ),
            ),
          ),
          const SizedBox(height: 22),
          const Text(
            'Riwayat Pengajuan',
            style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
          ),
          const SizedBox(height: 10),
          leavesAsync.when(
            loading: () => const Center(child: CircularProgressIndicator()),
            error: (err, _) => Text('Gagal memuat pengajuan: $err'),
            data: (items) {
              if (items.isEmpty) {
                return const Padding(
                  padding: EdgeInsets.only(top: 40),
                  child: Center(
                    child: Text(
                      'Belum ada pengajuan cuti.',
                      style: TextStyle(color: AppColors.textMuted),
                    ),
                  ),
                );
              }
              return Column(
                children: items
                    .map((item) => _LeaveCard(
                          item: item,
                          onCancel: item.status == 'pending'
                              ? () async {
                                  await ref
                                      .read(leaveRepositoryProvider)
                                      .cancelLeave(item.id);
                                  ref.invalidate(myLeavesProvider);
                                }
                              : null,
                        ))
                    .toList(),
              );
            },
          ),
          const SizedBox(height: 72),
        ],
      ),
    );
  }
}

class _TeamApprovalsTab extends ConsumerWidget {
  const _TeamApprovalsTab();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final approvalsAsync = ref.watch(teamApprovalsProvider);

    return RefreshIndicator(
      onRefresh: () => ref.refresh(teamApprovalsProvider.future),
      child: approvalsAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat persetujuan: $err')),
        data: (items) {
          if (items.isEmpty) {
            return const Center(
              child: Text(
                'Tidak ada pengajuan tim yang menunggu persetujuan.',
                style: TextStyle(color: AppColors.textMuted),
              ),
            );
          }
          return ListView.builder(
            padding: const EdgeInsets.all(16),
            itemCount: items.length,
            itemBuilder: (_, i) {
              final item = items[i];
              return _LeaveCard(
                item: item,
                showEmployeeName: true,
                onApprove: () async {
                  await ref.read(leaveRepositoryProvider).decideLeave(
                        id: item.id,
                        action: 'approve',
                      );
                  ref.invalidate(teamApprovalsProvider);
                },
                onReject: () async {
                  await ref.read(leaveRepositoryProvider).decideLeave(
                        id: item.id,
                        action: 'reject',
                        rejectionReason: 'Ditolak oleh atasan',
                      );
                  ref.invalidate(teamApprovalsProvider);
                },
              );
            },
          );
        },
      ),
    );
  }
}

class _LeaveCard extends StatelessWidget {
  final LeaveRequestItem item;
  final bool showEmployeeName;
  final VoidCallback? onCancel;
  final VoidCallback? onApprove;
  final VoidCallback? onReject;

  const _LeaveCard({
    required this.item,
    this.showEmployeeName = false,
    this.onCancel,
    this.onApprove,
    this.onReject,
  });

  @override
  Widget build(BuildContext context) {
    final (bg, fg, label) = switch (item.status) {
      'approved' => (AppColors.successLight, AppColors.success, 'Disetujui'),
      'rejected' => (AppColors.dangerLight, AppColors.danger, 'Ditolak'),
      'cancelled' => (AppColors.border, AppColors.textSecondary, 'Dibatalkan'),
      _ => (AppColors.warningLight, AppColors.warning, 'Menunggu'),
    };

    return Card(
      margin: const EdgeInsets.only(bottom: 12),
      child: Padding(
        padding: const EdgeInsets.all(14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Expanded(
                  child: Text(
                    showEmployeeName
                        ? '${item.employeeName} • ${item.leaveTypeName}'
                        : item.leaveTypeName,
                    style: const TextStyle(
                      fontWeight: FontWeight.w700,
                      fontSize: 15,
                    ),
                  ),
                ),
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                  decoration: BoxDecoration(
                    color: bg,
                    borderRadius: BorderRadius.circular(20),
                  ),
                  child: Text(
                    label,
                    style: TextStyle(
                      color: fg,
                      fontSize: 11,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              '${item.startDate} s/d ${item.endDate} (${item.totalDays.toStringAsFixed(1)} hari)',
              style: const TextStyle(
                fontSize: 13,
                color: AppColors.primary,
                fontWeight: FontWeight.w600,
              ),
            ),
            const SizedBox(height: 6),
            Text(
              item.reason,
              style: const TextStyle(fontSize: 13, color: AppColors.textSecondary),
            ),
            if (onCancel != null) ...[
              const SizedBox(height: 10),
              Align(
                alignment: Alignment.centerRight,
                child: TextButton(
                  onPressed: onCancel,
                  style: TextButton.styleFrom(foregroundColor: AppColors.danger),
                  child: const Text('Batalkan Pengajuan'),
                ),
              ),
            ],
            if (onApprove != null && onReject != null) ...[
              const SizedBox(height: 12),
              Row(
                children: [
                  Expanded(
                    child: OutlinedButton(
                      onPressed: onReject,
                      style: OutlinedButton.styleFrom(
                        foregroundColor: AppColors.danger,
                      ),
                      child: const Text('Tolak'),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: ElevatedButton(
                      onPressed: onApprove,
                      style: ElevatedButton.styleFrom(
                        backgroundColor: AppColors.success,
                        minimumSize: const Size.fromHeight(42),
                      ),
                      child: const Text('Setujui'),
                    ),
                  ),
                ],
              ),
            ],
          ],
        ),
      ),
    );
  }
}
