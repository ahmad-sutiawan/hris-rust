import 'dart:convert';
import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';

import '../../../core/network/api_client.dart';
import '../models/attendance_models.dart';

class AttendanceRepository {
  final Dio _dio;
  AttendanceRepository(this._dio);

  Future<TodayAttendance> fetchToday() async {
    try {
      final resp = await _dio.get('/api/v1/attendance/today');
      return TodayAttendance.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<OfficeLocation>> fetchOffices() async {
    try {
      final resp = await _dio.get('/api/v1/attendance/offices');
      return (resp.data as List<dynamic>)
          .map((e) => OfficeLocation.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<LocationValidationResult> validateLocation({
    required double latitude,
    required double longitude,
    required double accuracyMeters,
    required bool isMockLocation,
  }) async {
    try {
      final resp = await _dio.post(
        '/api/v1/attendance/validate-location',
        data: {
          'latitude': latitude,
          'longitude': longitude,
          'accuracy_meters': accuracyMeters,
          'is_mock_location': isMockLocation,
        },
      );
      return LocationValidationResult.fromJson(
        resp.data as Map<String, dynamic>,
      );
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<AttendanceRecord> submitAttendance({
    required bool isClockIn,
    required File selfieFile,
    required double latitude,
    required double longitude,
    required double accuracy,
    required double smileScore,
    required bool isMockLocation,
    String? notes,
  }) async {
    try {
      final endpoint =
          isClockIn ? '/api/v1/attendance/clock-in' : '/api/v1/attendance/clock-out';

      final formData = FormData.fromMap({
        'latitude': latitude.toString(),
        'longitude': longitude.toString(),
        'accuracy': accuracy.toString(),
        'smile_score': smileScore.toStringAsFixed(4),
        'face_detected': 'true',
        'face_count': '1',
        'is_mock_location': isMockLocation.toString(),
        if (notes != null && notes.trim().isNotEmpty) 'notes': notes.trim(),
        'face_metadata': jsonEncode({
          'platform': Platform.operatingSystem,
          'liveness_method': 'mlkit_smile_eyes',
          'captured_at': DateTime.now().toIso8601String(),
        }),
        'selfie': await MultipartFile.fromFile(
          selfieFile.path,
          filename: isClockIn ? 'clock_in.jpg' : 'clock_out.jpg',
        ),
      });

      final resp = await _dio.post(endpoint, data: formData);
      return AttendanceRecord.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<AttendanceHistory> fetchHistory({String? month}) async {
    try {
      final targetMonth = month ?? DateFormat('yyyy-MM').format(DateTime.now());
      final resp = await _dio.get(
        '/api/v1/attendance/history',
        queryParameters: {'month': targetMonth},
      );
      return AttendanceHistory.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }
}

final attendanceRepositoryProvider = Provider<AttendanceRepository>((ref) {
  return AttendanceRepository(ref.watch(dioProvider));
});

final todayAttendanceProvider = FutureProvider<TodayAttendance>((ref) async {
  return ref.watch(attendanceRepositoryProvider).fetchToday();
});

final selectedHistoryMonthProvider = StateProvider<String>(
  (ref) => DateFormat('yyyy-MM').format(DateTime.now()),
);

final attendanceHistoryProvider = FutureProvider<AttendanceHistory>((ref) async {
  final month = ref.watch(selectedHistoryMonthProvider);
  return ref.watch(attendanceRepositoryProvider).fetchHistory(month: month);
});
