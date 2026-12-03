import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/theme/app_theme.dart';
import '../providers/enterprise_provider.dart';

class ManagerHubScreen extends ConsumerWidget {
  const ManagerHubScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return DefaultTabController(
      length: 2,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Manager Self-Service'),
          bottom: const TabBar(
            tabs: [
              Tab(text: 'Live Tim Hari Ini'),
              Tab(text: 'Approval Center'),
            ],
          ),
        ),
        body: const TabBarView(
          children: [
            _LiveTeamMonitoringTab(),
            _UnifiedApprovalTab(),
          ],
        ),
      ),
    );
  }
}

class _LiveTeamMonitoringTab extends ConsumerWidget {
  const _LiveTeamMonitoringTab();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final monitoringAsync = ref.watch(teamMonitoringProvider);
    return RefreshIndicator(
      onRefresh: () => ref.refresh(teamMonitoringProvider.future),
      child: monitoringAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat monitoring tim: $err')),
        data: (data) => ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Row(
              children: [
                _metric('Hadir', '${data.presentOnTime}', AppColors.success),
                const SizedBox(width: 8),
                _metric('Terlambat', '${data.late}', AppColors.warning),
                const SizedBox(width: 8),
                _metric('Cuti', '${data.onLeave}', AppColors.primary),
                const SizedBox(width: 8),
                _metric('Belum', '${data.notClockedIn}', AppColors.textMuted),
              ],
            ),
            const SizedBox(height: 16),
            ...data.members.map((m) {
              final (color, label) = switch (m.liveStatus) {
                'present' => (AppColors.success, 'Hadir'),
                'late' => (AppColors.warning, 'Terlambat'),
                'on_leave' => (AppColors.primary, 'Cuti'),
                _ => (AppColors.textMuted, 'Belum Absen'),
              };
              return Card(
                margin: const EdgeInsets.only(bottom: 10),
                child: ListTile(
                  leading: CircleAvatar(
                    backgroundColor: color.withValues(alpha: 0.15),
                    child: Text(
                      m.fullName.substring(0, 1),
                      style: TextStyle(color: color, fontWeight: FontWeight.w800),
                    ),
                  ),
                  title: Text(m.fullName,
                      style: const TextStyle(fontWeight: FontWeight.w700)),
                  subtitle: Text('${m.jobTitle} • ${m.officeName ?? "-"}'),
                  trailing: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                    decoration: BoxDecoration(
                      color: color.withValues(alpha: 0.15),
                      borderRadius: BorderRadius.circular(20),
                    ),
                    child: Text(
                      label,
                      style: TextStyle(
                        color: color,
                        fontSize: 11,
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                  ),
                ),
              );
            }),
          ],
        ),
      ),
    );
  }

  Widget _metric(String label, String val, Color color) {
    return Expanded(
      child: Card(
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 12),
          child: Column(
            children: [
              Text(val,
                  style: TextStyle(
                      fontSize: 20, fontWeight: FontWeight.w800, color: color)),
              Text(label, style: const TextStyle(fontSize: 11)),
            ],
          ),
        ),
      ),
    );
  }
}

class _UnifiedApprovalTab extends ConsumerStatefulWidget {
  const _UnifiedApprovalTab();

  @override
  ConsumerState<_UnifiedApprovalTab> createState() =>
      _UnifiedApprovalTabState();
}

class _UnifiedApprovalTabState extends ConsumerState<_UnifiedApprovalTab> {
  String _filter = 'all';

  static const _categories = [
    ('all', 'Semua'),
    ('leave', 'Cuti'),
    ('attendance_correction', 'Koreksi Absen'),
    ('overtime', 'Lembur'),
    ('reimbursement', 'Klaim'),
    ('loan', 'Pinjaman'),
    ('shift_swap', 'Tukar Shift'),
  ];

  Future<void> _promptReject(String kind, String id) async {
    final ctrl = TextEditingController();
    final reason = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Alasan Penolakan'),
        content: TextField(
          controller: ctrl,
          decoration: const InputDecoration(hintText: 'Tuliskan alasan...'),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Batal'),
          ),
          ElevatedButton(
            onPressed: () => Navigator.of(ctx).pop(
              ctrl.text.trim().isEmpty
                  ? 'Ditolak oleh atasan'
                  : ctrl.text.trim(),
            ),
            child: const Text('Tolak'),
          ),
        ],
      ),
    );
    if (reason == null) return;
    HapticFeedback.lightImpact();
    await ref.read(enterpriseRepoProvider).decideUnifiedApproval(
          kind: kind,
          id: id,
          action: 'reject',
          rejectionReason: reason,
        );
    ref.invalidate(unifiedApprovalsProvider);
  }

  @override
  Widget build(BuildContext context) {
    final approvalsAsync = ref.watch(unifiedApprovalsProvider);
    return Column(
      children: [
        SizedBox(
          height: 48,
          child: ListView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
            children: _categories
                .map(
                  (c) => Padding(
                    padding: const EdgeInsets.only(right: 8),
                    child: ChoiceChip(
                      label: Text(c.$2),
                      selected: _filter == c.$1,
                      onSelected: (_) => setState(() => _filter = c.$1),
                    ),
                  ),
                )
                .toList(),
          ),
        ),
        Expanded(
          child: RefreshIndicator(
            onRefresh: () => ref.refresh(unifiedApprovalsProvider.future),
            child: approvalsAsync.when(
              loading: () => const Center(child: CircularProgressIndicator()),
              error: (err, _) =>
                  Center(child: Text('Gagal memuat approval: $err')),
              data: (allItems) {
                final items = _filter == 'all'
                    ? allItems
                    : allItems.where((i) => i.kind == _filter).toList();
                if (items.isEmpty) {
                  return const Center(
                    child: Text('Tidak ada pengajuan menunggu pada filter ini.'),
                  );
                }
                return ListView.separated(
                  padding: const EdgeInsets.all(16),
                  itemCount: items.length,
                  separatorBuilder: (_, __) => const SizedBox(height: 12),
                  itemBuilder: (_, i) {
                    final item = items[i];
                    return Card(
                      child: Padding(
                        padding: const EdgeInsets.all(14),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Row(
                              mainAxisAlignment: MainAxisAlignment.spaceBetween,
                              children: [
                                Text(item.employeeName,
                                    style: const TextStyle(
                                        fontWeight: FontWeight.w800,
                                        fontSize: 15)),
                                Chip(
                                  label: Text(
                                    item.kind.replaceAll('_', ' ').toUpperCase(),
                                    style: const TextStyle(fontSize: 10),
                                  ),
                                ),
                              ],
                            ),
                            Text('${item.title} • ${item.subtitle}',
                                style: const TextStyle(
                                    color: AppColors.primary,
                                    fontWeight: FontWeight.w600)),
                            const SizedBox(height: 4),
                            Text(item.reason,
                                style: const TextStyle(fontSize: 13)),
                            const SizedBox(height: 12),
                            Row(
                              children: [
                                Expanded(
                                  child: OutlinedButton(
                                    onPressed: () =>
                                        _promptReject(item.kind, item.id),
                                    style: OutlinedButton.styleFrom(
                                        foregroundColor: AppColors.danger),
                                    child: const Text('Tolak'),
                                  ),
                                ),
                                const SizedBox(width: 10),
                                Expanded(
                                  child: ElevatedButton(
                                    onPressed: () async {
                                      HapticFeedback.mediumImpact();
                                      await ref
                                          .read(enterpriseRepoProvider)
                                          .decideUnifiedApproval(
                                            kind: item.kind,
                                            id: item.id,
                                            action: 'approve',
                                          );
                                      ref.invalidate(unifiedApprovalsProvider);
                                    },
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
                        ),
                      ),
                    );
                  },
                );
              },
            ),
          ),
        ),
      ],
    );
  }
}
