import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../../core/theme/app_theme.dart';
import '../providers/employee_provider.dart';

class EmployeeDetailScreen extends ConsumerWidget {
  final String employeeId;
  const EmployeeDetailScreen({super.key, required this.employeeId});

  Future<void> _launch(Uri uri) async {
    if (await canLaunchUrl(uri)) {
      await launchUrl(uri, mode: LaunchMode.externalApplication);
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final detailAsync = ref.watch(employeeDetailProvider(employeeId));

    return Scaffold(
      appBar: AppBar(title: const Text('Detail Karyawan')),
      body: detailAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat detail: $err')),
        data: (emp) {
          final cleanPhone = emp.phone?.replaceAll(RegExp(r'[^0-9+]'), '') ?? '';
          final waNumber = cleanPhone.replaceFirst('+', '');

          return ListView(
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
                            radius: 40,
                            backgroundColor: AppColors.primaryLight,
                            backgroundImage: emp.avatarUrl != null
                                ? NetworkImage(emp.avatarUrl!)
                                : null,
                            child: emp.avatarUrl == null
                                ? Text(
                                    emp.fullName.substring(0, 1).toUpperCase(),
                                    style: const TextStyle(
                                      fontSize: 28,
                                      fontWeight: FontWeight.w800,
                                      color: AppColors.primary,
                                    ),
                                  )
                                : null,
                          ),
                          Positioned(
                            right: 2,
                            bottom: 2,
                            child: Container(
                              width: 16,
                              height: 16,
                              decoration: BoxDecoration(
                                color: emp.isPresentToday
                                    ? AppColors.success
                                    : AppColors.textMuted,
                                shape: BoxShape.circle,
                                border: Border.all(color: Colors.white, width: 2.5),
                              ),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 14),
                      Text(
                        emp.fullName,
                        style: const TextStyle(
                          fontSize: 20,
                          fontWeight: FontWeight.w800,
                        ),
                      ),
                      const SizedBox(height: 4),
                      Text(
                        emp.jobTitle,
                        style: const TextStyle(
                          fontSize: 14,
                          color: AppColors.textSecondary,
                        ),
                      ),
                      const SizedBox(height: 6),
                      Chip(
                        label: Text(
                          '${emp.employeeCode} • ${emp.isPresentToday ? "Hadir Hari Ini" : "Belum Clock In"}',
                          style: const TextStyle(fontSize: 12),
                        ),
                      ),
                      const SizedBox(height: 16),
                      Row(
                        mainAxisAlignment: MainAxisAlignment.center,
                        children: [
                          if (cleanPhone.isNotEmpty) ...[
                            _contactAction(
                              Icons.call_rounded,
                              'Telepon',
                              AppColors.primary,
                              () => _launch(Uri.parse('tel:$cleanPhone')),
                            ),
                            const SizedBox(width: 16),
                            _contactAction(
                              Icons.chat_rounded,
                              'WhatsApp',
                              AppColors.success,
                              () => _launch(Uri.parse('https://wa.me/$waNumber')),
                            ),
                            const SizedBox(width: 16),
                          ],
                          _contactAction(
                            Icons.email_rounded,
                            'Email',
                            AppColors.secondary,
                            () => _launch(Uri.parse('mailto:${emp.email}')),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 14),
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      const Text(
                        'Informasi Kepegawaian',
                        style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
                      ),
                      const SizedBox(height: 12),
                      _infoTile('Departemen', emp.departmentName),
                      _infoTile('Lokasi Kantor', emp.officeName),
                      _infoTile('Alamat Kantor', emp.officeAddress),
                      _infoTile('Email Kerja', emp.email),
                      if (emp.phone != null) _infoTile('Nomor Telepon', emp.phone!),
                      if (emp.managerName != null)
                        _infoTile(
                          'Atasan Langsung',
                          '${emp.managerName} (${emp.managerJobTitle ?? ""})',
                        ),
                      _infoTile('Status Karyawan', emp.employmentStatus.toUpperCase()),
                      _infoTile('Tanggal Bergabung', emp.joinDate),
                    ],
                  ),
                ),
              ),
            ],
          );
        },
      ),
    );
  }

  Widget _contactAction(
    IconData icon,
    String label,
    Color color,
    VoidCallback onTap,
  ) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(12),
      child: Column(
        children: [
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: color.withValues(alpha: 0.12),
              shape: BoxShape.circle,
            ),
            child: Icon(icon, color: color, size: 22),
          ),
          const SizedBox(height: 6),
          Text(
            label,
            style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w600),
          ),
        ],
      ),
    );
  }

  Widget _infoTile(String label, String value) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(label,
              style: const TextStyle(fontSize: 12, color: AppColors.textMuted)),
          const SizedBox(height: 2),
          Text(value,
              style: const TextStyle(fontSize: 14, fontWeight: FontWeight.w600)),
        ],
      ),
    );
  }
}
