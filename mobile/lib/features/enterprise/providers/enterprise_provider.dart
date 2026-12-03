import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/api_client.dart';
import '../models/enterprise_models.dart';

class EnterpriseRepository {
  final Dio _dio;
  EnterpriseRepository(this._dio);

  // Time Management
  Future<List<ShiftScheduleDay>> fetchSchedules(String month) async {
    try {
      final resp = await _dio.get(
        '/api/v1/time/schedules',
        queryParameters: {'month': month},
      );
      return (resp.data as List<dynamic>)
          .map((e) => ShiftScheduleDay.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> createShiftSwap({
    required String targetEmployeeId,
    required String scheduleDate,
    required String reason,
  }) async {
    try {
      await _dio.post('/api/v1/time/shift-swaps', data: {
        'target_employee_id': targetEmployeeId,
        'schedule_date': scheduleDate,
        'reason': reason,
      });
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<ShiftSwapItem>> fetchMyShiftSwaps() async {
    try {
      final resp = await _dio.get('/api/v1/time/shift-swaps');
      return (resp.data as List<dynamic>)
          .map((e) => ShiftSwapItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<AttendanceCorrectionItem>> fetchMyCorrections() async {
    try {
      final resp = await _dio.get('/api/v1/attendance/corrections/my');
      return (resp.data as List<dynamic>)
          .map(
            (e) => AttendanceCorrectionItem.fromJson(e as Map<String, dynamic>),
          )
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> createAttendanceCorrection({
    required String workDate,
    String? requestedClockIn,
    String? requestedClockOut,
    required String reason,
  }) async {
    try {
      await _dio.post('/api/v1/attendance/corrections', data: {
        'work_date': workDate,
        if (requestedClockIn != null && requestedClockIn.isNotEmpty)
          'requested_clock_in': requestedClockIn,
        if (requestedClockOut != null && requestedClockOut.isNotEmpty)
          'requested_clock_out': requestedClockOut,
        'reason': reason,
      });
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> changePayslipPin({
    required String currentPin,
    required String newPin,
  }) async {
    try {
      await _dio.post('/api/v1/payroll/pin/change', data: {
        'current_pin': currentPin,
        'new_pin': newPin,
      });
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<OvertimeItem>> fetchMyOvertime() async {
    try {
      final resp = await _dio.get('/api/v1/time/overtime/my');
      return (resp.data as List<dynamic>)
          .map((e) => OvertimeItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> createOvertime({
    required String workDate,
    required String startTime,
    required String endTime,
    required String reason,
  }) async {
    try {
      await _dio.post('/api/v1/time/overtime', data: {
        'work_date': workDate,
        'start_time': startTime,
        'end_time': endTime,
        'reason': reason,
      });
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  // Payroll & Finance
  Future<void> verifyPayslipPin(String pin) async {
    try {
      await _dio.post('/api/v1/payroll/pin/verify', data: {'pin': pin});
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<PayslipItem>> fetchPayslips() async {
    try {
      final resp = await _dio.get('/api/v1/payroll/payslips');
      return (resp.data as List<dynamic>)
          .map((e) => PayslipItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<ReimbursementItem>> fetchReimbursements() async {
    try {
      final resp = await _dio.get('/api/v1/finance/reimbursements/my');
      return (resp.data as List<dynamic>)
          .map((e) => ReimbursementItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> submitReimbursement({
    required String category,
    required String title,
    required double amount,
    required String expenseDate,
    String? description,
    File? receiptFile,
  }) async {
    try {
      final form = FormData.fromMap({
        'category': category,
        'title': title,
        'amount': amount.toStringAsFixed(0),
        'expense_date': expenseDate,
        if (description != null && description.isNotEmpty)
          'description': description,
        if (receiptFile != null)
          'receipt': await MultipartFile.fromFile(receiptFile.path),
      });
      await _dio.post('/api/v1/finance/reimbursements', data: form);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<EmployeeLoanItem>> fetchLoans() async {
    try {
      final resp = await _dio.get('/api/v1/finance/loans/my');
      return (resp.data as List<dynamic>)
          .map((e) => EmployeeLoanItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> submitLoan({
    required double amount,
    required int tenorMonths,
    required String reason,
  }) async {
    try {
      await _dio.post('/api/v1/finance/loans', data: {
        'amount': amount,
        'tenor_months': tenorMonths,
        'reason': reason,
      });
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  // Operations & Performance
  Future<List<ClientVisitItem>> fetchClientVisits() async {
    try {
      final resp = await _dio.get('/api/v1/operations/client-visits/my');
      return (resp.data as List<dynamic>)
          .map((e) => ClientVisitItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> createClientVisit({
    required String clientName,
    String? clientAddress,
    required double latitude,
    required double longitude,
    required String notes,
    File? photo,
  }) async {
    try {
      final form = FormData.fromMap({
        'client_name': clientName,
        if (clientAddress != null && clientAddress.isNotEmpty)
          'client_address': clientAddress,
        'latitude': latitude.toString(),
        'longitude': longitude.toString(),
        'notes': notes,
        if (photo != null) 'photo': await MultipartFile.fromFile(photo.path),
      });
      await _dio.post('/api/v1/operations/client-visits', data: form);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<KpiTargetItem>> fetchKpis() async {
    try {
      final resp = await _dio.get('/api/v1/operations/kpis');
      return (resp.data as List<dynamic>)
          .map((e) => KpiTargetItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> updateKpiProgress(String id, double actualValue) async {
    try {
      await _dio.put('/api/v1/operations/kpis/$id', data: {
        'actual_value': actualValue,
      });
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<AnnouncementItem>> fetchAnnouncements() async {
    try {
      final resp = await _dio.get('/api/v1/announcements');
      return (resp.data as List<dynamic>)
          .map((e) => AnnouncementItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  // Manager Self-Service
  Future<TeamMonitoringData> fetchTeamMonitoring() async {
    try {
      final resp = await _dio.get('/api/v1/manager/team-monitoring');
      return TeamMonitoringData.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<UnifiedApprovalItem>> fetchUnifiedApprovals() async {
    try {
      final resp = await _dio.get('/api/v1/manager/approvals');
      return (resp.data as List<dynamic>)
          .map((e) => UnifiedApprovalItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> decideUnifiedApproval({
    required String kind,
    required String id,
    required String action,
    String? rejectionReason,
  }) async {
    try {
      await _dio.post('/api/v1/manager/approvals/$kind/$id/decision', data: {
        'action': action,
        if (rejectionReason != null && rejectionReason.isNotEmpty)
          'rejection_reason': rejectionReason,
      });
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }
}

final enterpriseRepoProvider = Provider<EnterpriseRepository>(
  (ref) => EnterpriseRepository(ref.watch(dioProvider)),
);

final announcementsProvider = FutureProvider<List<AnnouncementItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchAnnouncements(),
);
final myOvertimeProvider = FutureProvider<List<OvertimeItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchMyOvertime(),
);
final myShiftSwapsProvider = FutureProvider<List<ShiftSwapItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchMyShiftSwaps(),
);
final myCorrectionsProvider = FutureProvider<List<AttendanceCorrectionItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchMyCorrections(),
);
final payslipsProvider = FutureProvider<List<PayslipItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchPayslips(),
);
final reimbursementsProvider = FutureProvider<List<ReimbursementItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchReimbursements(),
);
final loansProvider = FutureProvider<List<EmployeeLoanItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchLoans(),
);
final clientVisitsProvider = FutureProvider<List<ClientVisitItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchClientVisits(),
);
final kpisProvider = FutureProvider<List<KpiTargetItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchKpis(),
);
final teamMonitoringProvider = FutureProvider<TeamMonitoringData>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchTeamMonitoring(),
);
final unifiedApprovalsProvider = FutureProvider<List<UnifiedApprovalItem>>(
  (ref) => ref.watch(enterpriseRepoProvider).fetchUnifiedApprovals(),
);
