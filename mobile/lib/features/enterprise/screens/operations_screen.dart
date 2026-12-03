import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:geolocator/geolocator.dart';
import 'package:image_picker/image_picker.dart';

import '../../../core/theme/app_theme.dart';
import '../providers/enterprise_provider.dart';

class OperationsScreen extends ConsumerWidget {
  final int initialTab;
  const OperationsScreen({super.key, this.initialTab = 0});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return DefaultTabController(
      length: 3,
      initialIndex: initialTab,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Kinerja & Operasional'),
          bottom: const TabBar(
            tabs: [
              Tab(text: 'Kunjungan'),
              Tab(text: 'KPI Saya'),
              Tab(text: 'Pengumuman'),
            ],
          ),
        ),
        body: const TabBarView(
          children: [
            _ClientVisitsTab(),
            _KpiTab(),
            _AnnouncementsTab(),
          ],
        ),
      ),
    );
  }
}

class _ClientVisitsTab extends ConsumerWidget {
  const _ClientVisitsTab();

  Future<void> _showVisitForm(BuildContext context, WidgetRef ref) async {
    final nameCtrl = TextEditingController();
    final addrCtrl = TextEditingController();
    final notesCtrl = TextEditingController();
    File? photo;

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
                const Text('Catat Kunjungan Klien (Client Visit)',
                    style: TextStyle(fontSize: 17, fontWeight: FontWeight.w700)),
                const SizedBox(height: 12),
                TextField(
                  controller: nameCtrl,
                  decoration: const InputDecoration(labelText: 'Nama Klien / Perusahaan'),
                ),
                const SizedBox(height: 10),
                TextField(
                  controller: addrCtrl,
                  decoration: const InputDecoration(labelText: 'Alamat Lokasi (Opsional)'),
                ),
                const SizedBox(height: 10),
                TextField(
                  controller: notesCtrl,
                  maxLines: 3,
                  decoration: const InputDecoration(labelText: 'Catatan Hasil Kunjungan'),
                ),
                const SizedBox(height: 10),
                OutlinedButton.icon(
                  onPressed: () async {
                    final picked = await ImagePicker().pickImage(
                      source: ImageSource.camera,
                      imageQuality: 75,
                    );
                    if (picked != null) setState(() => photo = File(picked.path));
                  },
                  icon: const Icon(Icons.camera_alt_rounded),
                  label: Text(
                    photo == null ? 'Ambil Foto Bukti Lokasi' : 'Foto Bukti Siap',
                  ),
                ),
                const SizedBox(height: 16),
                ElevatedButton(
                  onPressed: () async {
                    try {
                      final pos = await Geolocator.getCurrentPosition();
                      await ref.read(enterpriseRepoProvider).createClientVisit(
                            clientName: nameCtrl.text.trim(),
                            clientAddress: addrCtrl.text.trim(),
                            latitude: pos.latitude,
                            longitude: pos.longitude,
                            notes: notesCtrl.text.trim(),
                            photo: photo,
                          );
                      ref.invalidate(clientVisitsProvider);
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
                  child: const Text('Simpan Kunjungan + GPS'),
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
    final visitsAsync = ref.watch(clientVisitsProvider);
    return Scaffold(
      floatingActionButton: FloatingActionButton.extended(
        onPressed: () => _showVisitForm(context, ref),
        icon: const Icon(Icons.add_location_alt_rounded),
        label: const Text('Catat Kunjungan'),
      ),
      body: visitsAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat kunjungan: $err')),
        data: (items) => items.isEmpty
            ? const Center(child: Text('Belum ada catatan kunjungan klien.'))
            : ListView.separated(
                padding: const EdgeInsets.all(16),
                itemCount: items.length,
                separatorBuilder: (_, __) => const SizedBox(height: 10),
                itemBuilder: (_, i) {
                  final v = items[i];
                  return Card(
                    child: ListTile(
                      leading: const Icon(Icons.business_center_rounded,
                          color: AppColors.primary),
                      title: Text(v.clientName,
                          style: const TextStyle(fontWeight: FontWeight.w700)),
                      subtitle: Text(
                        '${v.notes}\nGPS: ${v.latitude.toStringAsFixed(4)}, ${v.longitude.toStringAsFixed(4)}',
                      ),
                      isThreeLine: true,
                    ),
                  );
                },
              ),
      ),
    );
  }
}

class _KpiTab extends ConsumerWidget {
  const _KpiTab();

  Future<void> _showUpdateDialog(
    BuildContext context,
    WidgetRef ref,
    String id,
    String title,
    double currentVal,
    String unit,
  ) async {
    final ctrl = TextEditingController(text: currentVal.toString());
    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text('Update Capaian KPI\n$title', style: const TextStyle(fontSize: 15)),
        content: TextField(
          controller: ctrl,
          keyboardType: const TextInputType.numberWithOptions(decimal: true),
          decoration: InputDecoration(labelText: 'Nilai Aktual ($unit)'),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Batal'),
          ),
          ElevatedButton(
            onPressed: () async {
              final val = double.tryParse(ctrl.text.trim());
              if (val == null) return;
              await ref.read(enterpriseRepoProvider).updateKpiProgress(id, val);
              ref.invalidate(kpisProvider);
              HapticFeedback.mediumImpact();
              if (ctx.mounted) Navigator.of(ctx).pop();
            },
            child: const Text('Simpan'),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final kpisAsync = ref.watch(kpisProvider);
    return RefreshIndicator(
      onRefresh: () => ref.refresh(kpisProvider.future),
      child: kpisAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat KPI: $err')),
        data: (items) => ListView.separated(
          padding: const EdgeInsets.all(16),
          itemCount: items.length,
          separatorBuilder: (_, __) => const SizedBox(height: 12),
          itemBuilder: (_, i) {
            final k = items[i];
            final pct = (k.progressRatio * 100).round();
            return Card(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Expanded(
                          child: Text(k.title,
                              style: const TextStyle(fontWeight: FontWeight.w700)),
                        ),
                        Chip(label: Text('Bobot ${k.weightPercent.toStringAsFixed(0)}%')),
                      ],
                    ),
                    const SizedBox(height: 8),
                    LinearProgressIndicator(
                      value: k.progressRatio,
                      minHeight: 8,
                      borderRadius: BorderRadius.circular(8),
                    ),
                    const SizedBox(height: 8),
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text(
                          'Capaian: ${k.actualValue} / ${k.targetValue} ${k.metricUnit} ($pct%)',
                          style: const TextStyle(fontSize: 12),
                        ),
                        TextButton.icon(
                          onPressed: () => _showUpdateDialog(
                            context,
                            ref,
                            k.id,
                            k.title,
                            k.actualValue,
                            k.metricUnit,
                          ),
                          icon: const Icon(Icons.edit_rounded, size: 15),
                          label: const Text('Update'),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            );
          },
        ),
      ),
    );
  }
}

class _AnnouncementsTab extends ConsumerWidget {
  const _AnnouncementsTab();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final annAsync = ref.watch(announcementsProvider);
    return annAsync.when(
      loading: () => const Center(child: CircularProgressIndicator()),
      error: (err, _) => Center(child: Text('Gagal memuat pengumuman: $err')),
      data: (items) => ListView.separated(
        padding: const EdgeInsets.all(16),
        itemCount: items.length,
        separatorBuilder: (_, __) => const SizedBox(height: 12),
        itemBuilder: (_, i) {
          final a = items[i];
          return Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      if (a.isPinned)
                        const Padding(
                          padding: EdgeInsets.only(right: 6),
                          child: Icon(Icons.push_pin_rounded,
                              size: 16, color: AppColors.primary),
                        ),
                      Expanded(
                        child: Text(a.title,
                            style: const TextStyle(
                                fontSize: 15, fontWeight: FontWeight.w800)),
                      ),
                    ],
                  ),
                  const SizedBox(height: 6),
                  Text(a.content,
                      style: const TextStyle(fontSize: 13, height: 1.45)),
                  const SizedBox(height: 8),
                  Text(
                    'HRD • ${a.authorName ?? "Admin"}',
                    style: const TextStyle(
                        fontSize: 11, color: AppColors.textMuted),
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
  }
}
