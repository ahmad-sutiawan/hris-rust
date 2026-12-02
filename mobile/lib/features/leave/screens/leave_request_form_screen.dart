import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:image_picker/image_picker.dart';
import 'package:intl/intl.dart';

import '../../../core/theme/app_theme.dart';
import '../models/leave_models.dart';
import '../providers/leave_provider.dart';

class LeaveRequestFormScreen extends ConsumerStatefulWidget {
  final List<LeaveBalance> balances;
  const LeaveRequestFormScreen({super.key, required this.balances});

  @override
  ConsumerState<LeaveRequestFormScreen> createState() =>
      _LeaveRequestFormScreenState();
}

class _LeaveRequestFormScreenState
    extends ConsumerState<LeaveRequestFormScreen> {
  final _formKey = GlobalKey<FormState>();
  final _reasonCtrl = TextEditingController();

  late LeaveBalance _selectedBalance;
  DateTime _startDate = DateTime.now().add(const Duration(days: 1));
  DateTime _endDate = DateTime.now().add(const Duration(days: 1));
  bool _isHalfDay = false;
  File? _attachment;
  bool _submitting = false;

  @override
  void initState() {
    super.initState();
    _selectedBalance = widget.balances.first;
  }

  @override
  void dispose() {
    _reasonCtrl.dispose();
    super.dispose();
  }

  Future<void> _pickDateRange() async {
    final range = await showDateRangePicker(
      context: context,
      firstDate: DateTime.now().subtract(const Duration(days: 7)),
      lastDate: DateTime.now().add(const Duration(days: 365)),
      initialDateRange: DateTimeRange(start: _startDate, end: _endDate),
    );
    if (range != null) {
      setState(() {
        _startDate = range.start;
        _endDate = range.end;
        if (_startDate != _endDate) _isHalfDay = false;
      });
    }
  }

  Future<void> _pickAttachment() async {
    final picker = ImagePicker();
    final picked = await picker.pickImage(
      source: ImageSource.gallery,
      imageQuality: 80,
    );
    if (picked != null) {
      setState(() => _attachment = File(picked.path));
    }
  }

  Future<void> _submit() async {
    if (!_formKey.currentState!.validate()) return;
    setState(() => _submitting = true);

    try {
      final fmt = DateFormat('yyyy-MM-dd');
      await ref.read(leaveRepositoryProvider).submitLeave(
            leaveTypeId: _selectedBalance.leaveTypeId,
            startDate: fmt.format(_startDate),
            endDate: fmt.format(_endDate),
            isHalfDay: _isHalfDay,
            reason: _reasonCtrl.text.trim(),
            attachment: _attachment,
          );

      ref.invalidate(myLeavesProvider);
      ref.invalidate(leaveBalancesProvider);

      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            backgroundColor: AppColors.success,
            content: Text('Pengajuan cuti berhasil dikirim!'),
          ),
        );
        Navigator.of(context).pop(true);
      }
    } catch (e) {
      if (mounted) {
        setState(() => _submitting = false);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            backgroundColor: AppColors.danger,
            content: Text(e.toString()),
          ),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final displayFmt = DateFormat('d MMM yyyy');
    final sameDay = DateUtils.isSameDay(_startDate, _endDate);

    return Scaffold(
      appBar: AppBar(title: const Text('Ajukan Cuti / Izin')),
      body: Form(
        key: _formKey,
        child: ListView(
          padding: const EdgeInsets.all(20),
          children: [
            DropdownButtonFormField<LeaveBalance>(
              initialValue: _selectedBalance,
              decoration: const InputDecoration(
                labelText: 'Jenis Cuti',
                prefixIcon: Icon(Icons.event_note_rounded),
              ),
              items: widget.balances.map((b) {
                return DropdownMenuItem(
                  value: b,
                  child: Text(
                    '${b.leaveTypeName} (Sisa ${b.remainingDays.toStringAsFixed(1)} hr)',
                  ),
                );
              }).toList(),
              onChanged: (v) {
                if (v != null) setState(() => _selectedBalance = v);
              },
            ),
            const SizedBox(height: 16),
            InkWell(
              onTap: _pickDateRange,
              borderRadius: BorderRadius.circular(12),
              child: InputDecorator(
                decoration: const InputDecoration(
                  labelText: 'Tanggal Cuti',
                  prefixIcon: Icon(Icons.date_range_rounded),
                ),
                child: Text(
                  sameDay
                      ? displayFmt.format(_startDate)
                      : '${displayFmt.format(_startDate)} — ${displayFmt.format(_endDate)}',
                  style: const TextStyle(fontWeight: FontWeight.w600),
                ),
              ),
            ),
            if (sameDay) ...[
              const SizedBox(height: 8),
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Setengah Hari (Half-Day)'),
                subtitle: const Text('Hanya dihitung 0.5 hari kerja'),
                value: _isHalfDay,
                onChanged: (v) => setState(() => _isHalfDay = v),
              ),
            ],
            const SizedBox(height: 16),
            TextFormField(
              controller: _reasonCtrl,
              maxLines: 4,
              decoration: const InputDecoration(
                labelText: 'Alasan Pengajuan',
                hintText: 'Tuliskan alasan cuti/izin Anda secara jelas...',
                alignLabelWithHint: true,
              ),
              validator: (v) {
                if (v == null || v.trim().length < 5) {
                  return 'Alasan minimal 5 karakter';
                }
                return null;
              },
            ),
            const SizedBox(height: 16),
            OutlinedButton.icon(
              onPressed: _pickAttachment,
              style: OutlinedButton.styleFrom(
                minimumSize: const Size.fromHeight(48),
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(12),
                ),
              ),
              icon: const Icon(Icons.attach_file_rounded),
              label: Text(
                _attachment == null
                    ? (_selectedBalance.requiresAttachment
                        ? 'Unggah Surat Dokter / Lampiran'
                        : 'Tambah Lampiran (Opsional)')
                    : 'Lampiran terpilih: ${_attachment!.path.split('/').last}',
              ),
            ),
            const SizedBox(height: 28),
            ElevatedButton(
              onPressed: _submitting ? null : _submit,
              child: _submitting
                  ? const SizedBox(
                      height: 20,
                      width: 20,
                      child: CircularProgressIndicator(
                        strokeWidth: 2,
                        color: Colors.white,
                      ),
                    )
                  : const Text('Kirim Pengajuan Cuti'),
            ),
          ],
        ),
      ),
    );
  }
}
