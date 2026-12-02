import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:image_picker/image_picker.dart';
import 'package:intl/intl.dart';
import 'package:pdf/widgets.dart' as pw;
import 'package:printing/printing.dart';

import '../../../core/theme/app_theme.dart';
import '../models/enterprise_models.dart';
import '../providers/enterprise_provider.dart';

final _idr = NumberFormat.currency(locale: 'id_ID', symbol: 'Rp ', decimalDigits: 0);

class FinanceScreen extends ConsumerWidget {
  final int initialTab;
  const FinanceScreen({super.key, this.initialTab = 0});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return DefaultTabController(
      length: 3,
      initialIndex: initialTab,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Keuangan & Benefit'),
          bottom: const TabBar(
            tabs: [
              Tab(text: 'Slip Gaji'),
              Tab(text: 'Reimbursement'),
              Tab(text: 'Pinjaman'),
            ],
          ),
        ),
        body: const TabBarView(
          children: [
            _PayslipTab(),
            _ReimbursementTab(),
            _LoanTab(),
          ],
        ),
      ),
    );
  }
}

class _PayslipTab extends ConsumerStatefulWidget {
  const _PayslipTab();

  @override
  ConsumerState<_PayslipTab> createState() => _PayslipTabState();
}

class _PayslipTabState extends ConsumerState<_PayslipTab> {
  bool _unlocked = false;
  final _pinCtrl = TextEditingController();
  String? _pinError;
  bool _verifying = false;

  @override
  void dispose() {
    _pinCtrl.dispose();
    super.dispose();
  }

  Future<void> _verifyPin() async {
    setState(() {
      _verifying = true;
      _pinError = null;
    });
    try {
      await ref.read(enterpriseRepoProvider).verifyPayslipPin(_pinCtrl.text.trim());
      HapticFeedback.mediumImpact();
      if (mounted) {
        setState(() {
          _unlocked = true;
          _verifying = false;
        });
      }
    } catch (e) {
      if (mounted) {
        setState(() {
          _verifying = false;
          _pinError = e.toString();
        });
      }
    }
  }

  Future<void> _downloadPdf(PayslipItem p) async {
    final doc = pw.Document();
    doc.addPage(
      pw.Page(
        build: (ctx) => pw.Column(
          crossAxisAlignment: pw.CrossAxisAlignment.start,
          children: [
            pw.Text('SLIP GAJI DIGITAL (E-PAYSLIP)',
                style: pw.TextStyle(fontSize: 18, fontWeight: pw.FontWeight.bold)),
            pw.Text('Periode: ${p.periodMonth}'),
            pw.SizedBox(height: 12),
            pw.Text('Nama: ${p.employeeName} (${p.employeeCode})'),
            pw.Text('Jabatan: ${p.jobTitle} • ${p.departmentName}'),
            pw.Divider(),
            pw.Text('PENDAPATAN',
                style: pw.TextStyle(fontWeight: pw.FontWeight.bold)),
            pw.Text('Gaji Pokok: ${_idr.format(p.basicSalary)}'),
            pw.Text('Tunjangan: ${_idr.format(p.allowances)}'),
            pw.Text('Lembur: ${_idr.format(p.overtimePay)}'),
            pw.SizedBox(height: 10),
            pw.Text('POTONGAN',
                style: pw.TextStyle(fontWeight: pw.FontWeight.bold)),
            pw.Text('Pajak PPh 21: -${_idr.format(p.pph21Tax)}'),
            pw.Text('BPJS Kesehatan: -${_idr.format(p.bpjsKesehatan)}'),
            pw.Text('BPJS Ketenagakerjaan: -${_idr.format(p.bpjsKetenagakerjaan)}'),
            pw.Text('Cicilan Pinjaman: -${_idr.format(p.loanDeduction)}'),
            pw.Divider(),
            pw.Text(
              'TAKE HOME PAY: ${_idr.format(p.netSalary)}',
              style: pw.TextStyle(fontSize: 16, fontWeight: pw.FontWeight.bold),
            ),
          ],
        ),
      ),
    );
    await Printing.sharePdf(
      bytes: await doc.save(),
      filename: 'payslip_${p.employeeCode}_${p.periodMonth}.pdf',
    );
  }

  @override
  Widget build(BuildContext context) {
    if (!_unlocked) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Card(
            child: Padding(
              padding: const EdgeInsets.all(20),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  const Icon(Icons.lock_rounded, size: 44, color: AppColors.primary),
                  const SizedBox(height: 12),
                  const Text(
                    'Slip Gaji Dilindungi PIN',
                    textAlign: TextAlign.center,
                    style: TextStyle(fontSize: 17, fontWeight: FontWeight.w700),
                  ),
                  const SizedBox(height: 4),
                  const Text(
                    'Masukkan 6 digit PIN Slip Gaji Anda (PIN demo: 123456)',
                    textAlign: TextAlign.center,
                    style: TextStyle(fontSize: 12, color: AppColors.textSecondary),
                  ),
                  const SizedBox(height: 16),
                  TextField(
                    controller: _pinCtrl,
                    obscureText: true,
                    keyboardType: TextInputType.number,
                    maxLength: 6,
                    textAlign: TextAlign.center,
                    decoration: InputDecoration(
                      hintText: '••••••',
                      errorText: _pinError,
                    ),
                  ),
                  const SizedBox(height: 12),
                  ElevatedButton(
                    onPressed: _verifying ? null : _verifyPin,
                    child: _verifying
                        ? const SizedBox(
                            height: 20,
                            width: 20,
                            child: CircularProgressIndicator(
                              strokeWidth: 2,
                              color: Colors.white,
                            ),
                          )
                        : const Text('Buka Slip Gaji'),
                  ),
                ],
              ),
            ),
          ),
        ),
      );
    }

    final payslipsAsync = ref.watch(payslipsProvider);
    return payslipsAsync.when(
      loading: () => const Center(child: CircularProgressIndicator()),
      error: (err, _) => Center(child: Text('Gagal memuat slip gaji: $err')),
      data: (items) => ListView.separated(
        padding: const EdgeInsets.all(16),
        itemCount: items.length,
        separatorBuilder: (_, __) => const SizedBox(height: 12),
        itemBuilder: (_, i) {
          final p = items[i];
          return Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Text(
                        'Periode ${p.periodMonth}',
                        style: const TextStyle(
                            fontSize: 16, fontWeight: FontWeight.w800),
                      ),
                      TextButton.icon(
                        onPressed: () => _downloadPdf(p),
                        icon: const Icon(Icons.picture_as_pdf_rounded, size: 18),
                        label: const Text('Unduh PDF'),
                      ),
                    ],
                  ),
                  const Divider(),
                  _moneyRow('Gaji Pokok', _idr.format(p.basicSalary)),
                  _moneyRow('Tunjangan', _idr.format(p.allowances)),
                  _moneyRow('Lembur', _idr.format(p.overtimePay)),
                  _moneyRow('PPh 21', '-${_idr.format(p.pph21Tax)}', isNeg: true),
                  _moneyRow('BPJS Kesehatan', '-${_idr.format(p.bpjsKesehatan)}',
                      isNeg: true),
                  _moneyRow('BPJS Ketenagakerjaan',
                      '-${_idr.format(p.bpjsKetenagakerjaan)}',
                      isNeg: true),
                  const Divider(),
                  _moneyRow(
                    'Take Home Pay',
                    _idr.format(p.netSalary),
                    isBold: true,
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
  }

  Widget _moneyRow(String label, String val, {bool isNeg = false, bool isBold = false}) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 3),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(label,
              style: TextStyle(
                fontWeight: isBold ? FontWeight.w800 : FontWeight.w500,
              )),
          Text(
            val,
            style: TextStyle(
              fontWeight: isBold ? FontWeight.w800 : FontWeight.w600,
              color: isBold
                  ? AppColors.primary
                  : (isNeg ? AppColors.danger : null),
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
        ],
      ),
    );
  }
}

class _ReimbursementTab extends ConsumerWidget {
  const _ReimbursementTab();

  Future<void> _showForm(BuildContext context, WidgetRef ref) async {
    final titleCtrl = TextEditingController();
    final amountCtrl = TextEditingController();
    String category = 'operational';
    File? receipt;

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
                const Text('Ajukan Reimbursement / Klaim',
                    style: TextStyle(fontSize: 17, fontWeight: FontWeight.w700)),
                const SizedBox(height: 12),
                DropdownButtonFormField<String>(
                  initialValue: category,
                  decoration: const InputDecoration(labelText: 'Kategori'),
                  items: const [
                    DropdownMenuItem(value: 'operational', child: Text('Operasional')),
                    DropdownMenuItem(value: 'transport', child: Text('Transportasi')),
                    DropdownMenuItem(value: 'medical', child: Text('Kesehatan')),
                    DropdownMenuItem(value: 'meal', child: Text('Makan / Klien')),
                  ],
                  onChanged: (v) {
                    if (v != null) setState(() => category = v);
                  },
                ),
                const SizedBox(height: 10),
                TextField(
                  controller: titleCtrl,
                  decoration: const InputDecoration(labelText: 'Judul Pengeluaran'),
                ),
                const SizedBox(height: 10),
                TextField(
                  controller: amountCtrl,
                  keyboardType: TextInputType.number,
                  decoration: const InputDecoration(labelText: 'Nominal (Rp)'),
                ),
                const SizedBox(height: 10),
                OutlinedButton.icon(
                  onPressed: () async {
                    final picked = await ImagePicker().pickImage(
                      source: ImageSource.camera,
                      imageQuality: 75,
                    );
                    if (picked != null) setState(() => receipt = File(picked.path));
                  },
                  icon: const Icon(Icons.camera_alt_rounded),
                  label: Text(
                    receipt == null ? 'Foto Struk dari Kamera' : 'Struk Siap Diunggah',
                  ),
                ),
                const SizedBox(height: 16),
                ElevatedButton(
                  onPressed: () async {
                    try {
                      await ref.read(enterpriseRepoProvider).submitReimbursement(
                            category: category,
                            title: titleCtrl.text.trim(),
                            amount: double.tryParse(amountCtrl.text.trim()) ?? 0,
                            expenseDate: DateFormat('yyyy-MM-dd').format(DateTime.now()),
                            receiptFile: receipt,
                          );
                      ref.invalidate(reimbursementsProvider);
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
                  child: const Text('Kirim Klaim'),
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
    final claimsAsync = ref.watch(reimbursementsProvider);
    return Scaffold(
      floatingActionButton: FloatingActionButton.extended(
        onPressed: () => _showForm(context, ref),
        icon: const Icon(Icons.receipt_long_rounded),
        label: const Text('Ajukan Klaim'),
      ),
      body: claimsAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (err, _) => Center(child: Text('Gagal memuat klaim: $err')),
        data: (items) => items.isEmpty
            ? const Center(child: Text('Belum ada pengajuan klaim.'))
            : ListView.separated(
                padding: const EdgeInsets.all(16),
                itemCount: items.length,
                separatorBuilder: (_, __) => const SizedBox(height: 10),
                itemBuilder: (_, i) {
                  final c = items[i];
                  return Card(
                    child: ListTile(
                      title: Text(c.title,
                          style: const TextStyle(fontWeight: FontWeight.w700)),
                      subtitle: Text('${c.category.toUpperCase()} • ${c.expenseDate}'),
                      trailing: Column(
                        mainAxisAlignment: MainAxisAlignment.center,
                        crossAxisAlignment: CrossAxisAlignment.end,
                        children: [
                          Text(_idr.format(c.amount),
                              style: const TextStyle(fontWeight: FontWeight.w800)),
                          Text(c.status.toUpperCase(),
                              style: const TextStyle(fontSize: 11)),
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

class _LoanTab extends ConsumerStatefulWidget {
  const _LoanTab();

  @override
  ConsumerState<_LoanTab> createState() => _LoanTabState();
}

class _LoanTabState extends ConsumerState<_LoanTab> {
  double _amount = 3000000;
  int _tenor = 6;
  final _reasonCtrl = TextEditingController();
  bool _submitting = false;

  @override
  void dispose() {
    _reasonCtrl.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    setState(() => _submitting = true);
    try {
      await ref.read(enterpriseRepoProvider).submitLoan(
            amount: _amount,
            tenorMonths: _tenor,
            reason: _reasonCtrl.text.trim(),
          );
      _reasonCtrl.clear();
      ref.invalidate(loansProvider);
      HapticFeedback.mediumImpact();
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            backgroundColor: AppColors.success,
            content: Text('Pengajuan pinjaman berhasil dikirim!'),
          ),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(backgroundColor: AppColors.danger, content: Text('$e')),
        );
      }
    } finally {
      if (mounted) setState(() => _submitting = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final loansAsync = ref.watch(loansProvider);
    final installment = (_amount / _tenor).ceilToDouble();

    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                const Text('Simulasi & Pengajuan Pinjaman (0% Bunga)',
                    style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700)),
                const SizedBox(height: 12),
                Text('Nominal: ${_idr.format(_amount)}',
                    style: const TextStyle(fontWeight: FontWeight.w700)),
                Slider(
                  min: 500000,
                  max: 20000000,
                  divisions: 39,
                  value: _amount,
                  onChanged: (v) => setState(() => _amount = v),
                ),
                Text('Tenor: $_tenor bulan',
                    style: const TextStyle(fontWeight: FontWeight.w700)),
                Slider(
                  min: 1,
                  max: 24,
                  divisions: 23,
                  value: _tenor.toDouble(),
                  onChanged: (v) => setState(() => _tenor = v.round()),
                ),
                Container(
                  padding: const EdgeInsets.all(12),
                  decoration: BoxDecoration(
                    color: AppColors.primaryLight,
                    borderRadius: BorderRadius.circular(12),
                  ),
                  child: Text(
                    'Estimasi Cicilan: ${_idr.format(installment)} / bulan',
                    textAlign: TextAlign.center,
                    style: const TextStyle(
                      fontWeight: FontWeight.w800,
                      color: AppColors.primaryDark,
                    ),
                  ),
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _reasonCtrl,
                  decoration: const InputDecoration(labelText: 'Keperluan Pinjaman'),
                ),
                const SizedBox(height: 14),
                ElevatedButton(
                  onPressed: _submitting ? null : _submit,
                  child: const Text('Ajukan Pinjaman'),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 16),
        const Text('Riwayat Pinjaman',
            style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700)),
        const SizedBox(height: 8),
        loansAsync.when(
          loading: () => const Center(child: CircularProgressIndicator()),
          error: (err, _) => Text('Gagal memuat pinjaman: $err'),
          data: (items) => Column(
            children: items
                .map((l) => Card(
                      margin: const EdgeInsets.only(bottom: 8),
                      child: ListTile(
                        title: Text(_idr.format(l.amount),
                            style: const TextStyle(fontWeight: FontWeight.w700)),
                        subtitle: Text(
                            '${l.tenorMonths} bln • ${_idr.format(l.monthlyInstallment)}/bln\n${l.reason}'),
                        isThreeLine: true,
                        trailing: Chip(label: Text(l.status.toUpperCase())),
                      ),
                    ))
                .toList(),
          ),
        ),
      ],
    );
  }
}
