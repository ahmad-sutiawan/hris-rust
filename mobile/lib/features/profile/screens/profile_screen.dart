import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:image_picker/image_picker.dart';

import '../../../core/theme/app_theme.dart';
import '../../auth/providers/auth_provider.dart';
import '../../enterprise/providers/enterprise_provider.dart';
import '../models/profile_models.dart';
import '../providers/profile_provider.dart';

class ProfileScreen extends ConsumerWidget {
  const ProfileScreen({super.key});

  Future<void> _changeAvatar(BuildContext context, WidgetRef ref) async {
    final picker = ImagePicker();
    final picked =
        await picker.pickImage(source: ImageSource.gallery, imageQuality: 80);
    if (picked == null) return;

    try {
      await ref.read(profileRepositoryProvider).uploadAvatar(File(picked.path));
      ref.invalidate(personalProfileProvider);
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            backgroundColor: AppColors.success,
            content: Text('Foto profil berhasil diperbarui'),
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
  }

  Future<void> _showEditPersonalDialog(
    BuildContext context,
    WidgetRef ref,
    PersonalProfile profile,
  ) async {
    final phoneCtrl = TextEditingController(text: profile.phone ?? '');
    final addressCtrl = TextEditingController(text: profile.address ?? '');
    final ecNameCtrl =
        TextEditingController(text: profile.emergencyContactName ?? '');
    final ecPhoneCtrl =
        TextEditingController(text: profile.emergencyContactPhone ?? '');

    final saved = await showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      builder: (ctx) => Padding(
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
                'Edit Data Pribadi',
                style: TextStyle(fontSize: 18, fontWeight: FontWeight.w700),
              ),
              const SizedBox(height: 16),
              TextField(
                controller: phoneCtrl,
                decoration: const InputDecoration(labelText: 'Nomor HP'),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: addressCtrl,
                maxLines: 2,
                decoration: const InputDecoration(labelText: 'Alamat Domisili'),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: ecNameCtrl,
                decoration:
                    const InputDecoration(labelText: 'Nama Kontak Darurat'),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: ecPhoneCtrl,
                decoration:
                    const InputDecoration(labelText: 'No. HP Kontak Darurat'),
              ),
              const SizedBox(height: 20),
              ElevatedButton(
                onPressed: () async {
                  await ref.read(profileRepositoryProvider).updateProfile(
                        phone: phoneCtrl.text.trim(),
                        address: addressCtrl.text.trim(),
                        emergencyContactName: ecNameCtrl.text.trim(),
                        emergencyContactPhone: ecPhoneCtrl.text.trim(),
                      );
                  if (ctx.mounted) Navigator.of(ctx).pop(true);
                },
                child: const Text('Simpan Perubahan'),
              ),
            ],
          ),
        ),
      ),
    );

    if (saved == true) {
      ref.invalidate(personalProfileProvider);
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            backgroundColor: AppColors.success,
            content: Text('Data pribadi berhasil diperbarui'),
          ),
        );
      }
    }
  }

  Future<void> _showChangePasswordDialog(
    BuildContext context,
    WidgetRef ref,
  ) async {
    final currCtrl = TextEditingController();
    final newCtrl = TextEditingController();

    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Ganti Password'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: currCtrl,
              obscureText: true,
              decoration: const InputDecoration(labelText: 'Password Saat Ini'),
            ),
            const SizedBox(height: 12),
            TextField(
              controller: newCtrl,
              obscureText: true,
              decoration: const InputDecoration(
                labelText: 'Password Baru (min 8 karakter)',
              ),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Batal'),
          ),
          ElevatedButton(
            onPressed: () async {
              try {
                await ref.read(profileRepositoryProvider).changePassword(
                      currentPassword: currCtrl.text,
                      newPassword: newCtrl.text,
                    );
                if (ctx.mounted) Navigator.of(ctx).pop();
                if (context.mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(
                      backgroundColor: AppColors.success,
                      content: Text('Password berhasil diubah'),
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
            child: const Text('Simpan'),
          ),
        ],
      ),
    );
  }

  Future<void> _showChangePinDialog(BuildContext context, WidgetRef ref) async {
    final currCtrl = TextEditingController();
    final newCtrl = TextEditingController();

    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Ganti PIN Slip Gaji'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: currCtrl,
              obscureText: true,
              keyboardType: TextInputType.number,
              maxLength: 6,
              decoration: const InputDecoration(labelText: 'PIN Saat Ini (6 digit)'),
            ),
            const SizedBox(height: 8),
            TextField(
              controller: newCtrl,
              obscureText: true,
              keyboardType: TextInputType.number,
              maxLength: 6,
              decoration: const InputDecoration(labelText: 'PIN Baru (6 digit)'),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Batal'),
          ),
          ElevatedButton(
            onPressed: () async {
              try {
                await ref.read(enterpriseRepoProvider).changePayslipPin(
                      currentPin: currCtrl.text,
                      newPin: newCtrl.text,
                    );
                if (ctx.mounted) Navigator.of(ctx).pop();
                if (context.mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(
                      backgroundColor: AppColors.success,
                      content: Text('PIN Slip Gaji berhasil diubah'),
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
            child: const Text('Simpan'),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final profileAsync = ref.watch(personalProfileProvider);

    return Scaffold(
      appBar: AppBar(
        title: const Text('Profil Saya'),
        actions: [
          profileAsync.maybeWhen(
            data: (p) => IconButton(
              tooltip: 'Edit Data Pribadi',
              icon: const Icon(Icons.edit_outlined),
              onPressed: () => _showEditPersonalDialog(context, ref, p),
            ),
            orElse: () => const SizedBox.shrink(),
          ),
        ],
      ),
      body: RefreshIndicator(
        onRefresh: () => ref.refresh(personalProfileProvider.future),
        child: profileAsync.when(
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (err, _) => Center(child: Text('Gagal memuat profil: $err')),
          data: (p) => ListView(
            padding: const EdgeInsets.all(16),
            children: [
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(20),
                  child: Column(
                    children: [
                      Stack(
                        children: [
                          CircleAvatar(
                            radius: 42,
                            backgroundColor: AppColors.primaryLight,
                            backgroundImage: p.avatarUrl != null
                                ? NetworkImage(p.avatarUrl!)
                                : null,
                            child: p.avatarUrl == null
                                ? Text(
                                    p.fullName.substring(0, 1).toUpperCase(),
                                    style: const TextStyle(
                                      fontSize: 30,
                                      fontWeight: FontWeight.w800,
                                      color: AppColors.primary,
                                    ),
                                  )
                                : null,
                          ),
                          Positioned(
                            right: 0,
                            bottom: 0,
                            child: InkWell(
                              onTap: () => _changeAvatar(context, ref),
                              child: Container(
                                padding: const EdgeInsets.all(6),
                                decoration: const BoxDecoration(
                                  color: AppColors.primary,
                                  shape: BoxShape.circle,
                                ),
                                child: const Icon(
                                  Icons.camera_alt_rounded,
                                  color: Colors.white,
                                  size: 16,
                                ),
                              ),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 12),
                      Text(
                        p.fullName,
                        style: const TextStyle(
                          fontSize: 20,
                          fontWeight: FontWeight.w800,
                        ),
                      ),
                      const SizedBox(height: 4),
                      Text(
                        '${p.jobTitle} • ${p.departmentName}',
                        style: const TextStyle(
                          fontSize: 13,
                          color: AppColors.textSecondary,
                        ),
                      ),
                      const SizedBox(height: 6),
                      Chip(label: Text('${p.employeeCode} • ${p.role.toUpperCase()}')),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 14),
              _sectionCard('Data Pribadi', [
                _row('Email', p.email),
                _row('Nomor HP', p.phone ?? '-'),
                _row('Tanggal Lahir', p.dateOfBirth ?? '-'),
                _row('Jenis Kelamin', p.gender ?? '-'),
                _row('Alamat', p.address ?? '-'),
                _row(
                  'Kontak Darurat',
                  p.emergencyContactName != null
                      ? '${p.emergencyContactName} (${p.emergencyContactPhone ?? "-"})'
                      : '-',
                ),
              ]),
              const SizedBox(height: 14),
              _sectionCard('Data Kepegawaian & Keamanan', [
                _row('NIK Karyawan', p.employeeCode),
                _row('Departemen', p.departmentName),
                _row('Lokasi Kantor', p.officeName),
                _row('Shift Kerja', p.shiftName),
                _row('Atasan Langsung', p.managerName ?? '-'),
                _row('Status Kerja', p.employmentStatus.toUpperCase()),
                _row('Tanggal Bergabung', p.joinDate),
                _row('Perangkat Terikat', p.boundDeviceName ?? 'Aktif di perangkat ini'),
              ]),
              const SizedBox(height: 14),
              Card(
                child: Column(
                  children: [
                    ListTile(
                      leading: const Icon(Icons.pin_rounded, color: AppColors.secondary),
                      title: const Text('Ganti PIN Slip Gaji'),
                      trailing: const Icon(Icons.chevron_right_rounded),
                      onTap: () => _showChangePinDialog(context, ref),
                    ),
                    const Divider(height: 1),
                    ListTile(
                      leading: const Icon(Icons.lock_reset_rounded,
                          color: AppColors.primary),
                      title: const Text('Ganti Password'),
                      trailing: const Icon(Icons.chevron_right_rounded),
                      onTap: () => _showChangePasswordDialog(context, ref),
                    ),
                    const Divider(height: 1),
                    ListTile(
                      leading: const Icon(Icons.logout_rounded,
                          color: AppColors.danger),
                      title: const Text(
                        'Keluar (Logout)',
                        style: TextStyle(
                          color: AppColors.danger,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                      onTap: () => ref.read(authProvider.notifier).logout(),
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 24),
            ],
          ),
        ),
      ),
    );
  }

  Widget _sectionCard(String title, List<Widget> rows) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              title,
              style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
            ),
            const SizedBox(height: 12),
            ...rows,
          ],
        ),
      ),
    );
  }

  Widget _row(String label, String value) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 10),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 130,
            child: Text(
              label,
              style: const TextStyle(fontSize: 12, color: AppColors.textMuted),
            ),
          ),
          Expanded(
            child: Text(
              value,
              style: const TextStyle(fontSize: 13, fontWeight: FontWeight.w600),
            ),
          ),
        ],
      ),
    );
  }
}
