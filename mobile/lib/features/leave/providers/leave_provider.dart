import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/api_client.dart';
import '../models/leave_models.dart';

class LeaveRepository {
  final Dio _dio;
  LeaveRepository(this._dio);

  Future<List<LeaveBalance>> fetchBalances() async {
    try {
      final resp = await _dio.get('/api/v1/leaves/balances');
      return (resp.data as List<dynamic>)
          .map((e) => LeaveBalance.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<LeaveRequestItem>> fetchMyLeaves({String? status}) async {
    try {
      final resp = await _dio.get(
        '/api/v1/leaves/my',
        queryParameters: {
          if (status != null && status.isNotEmpty) 'status': status,
        },
      );
      return (resp.data as List<dynamic>)
          .map((e) => LeaveRequestItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<LeaveRequestItem>> fetchTeamApprovals({String? status}) async {
    try {
      final resp = await _dio.get(
        '/api/v1/leaves/approvals',
        queryParameters: {
          if (status != null && status.isNotEmpty) 'status': status,
        },
      );
      return (resp.data as List<dynamic>)
          .map((e) => LeaveRequestItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<LeaveRequestItem> submitLeave({
    required String leaveTypeId,
    required String startDate,
    required String endDate,
    required bool isHalfDay,
    required String reason,
    File? attachment,
  }) async {
    try {
      final formData = FormData.fromMap({
        'leave_type_id': leaveTypeId,
        'start_date': startDate,
        'end_date': endDate,
        'is_half_day': isHalfDay.toString(),
        'reason': reason,
        if (attachment != null)
          'attachment': await MultipartFile.fromFile(attachment.path),
      });
      final resp = await _dio.post('/api/v1/leaves', data: formData);
      return LeaveRequestItem.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> cancelLeave(String id) async {
    try {
      await _dio.post('/api/v1/leaves/$id/cancel');
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> decideLeave({
    required String id,
    required String action, // 'approve' | 'reject'
    String? rejectionReason,
  }) async {
    try {
      await _dio.post(
        '/api/v1/leaves/$id/decision',
        data: {
          'action': action,
          if (rejectionReason != null && rejectionReason.isNotEmpty)
            'rejection_reason': rejectionReason,
        },
      );
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }
}

final leaveRepositoryProvider = Provider<LeaveRepository>((ref) {
  return LeaveRepository(ref.watch(dioProvider));
});

final leaveBalancesProvider = FutureProvider<List<LeaveBalance>>((ref) async {
  return ref.watch(leaveRepositoryProvider).fetchBalances();
});

final myLeavesProvider = FutureProvider<List<LeaveRequestItem>>((ref) async {
  return ref.watch(leaveRepositoryProvider).fetchMyLeaves();
});

final teamApprovalsProvider =
    FutureProvider<List<LeaveRequestItem>>((ref) async {
  return ref.watch(leaveRepositoryProvider).fetchTeamApprovals(status: 'pending');
});
