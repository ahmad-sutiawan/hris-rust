import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/api_client.dart';
import '../models/profile_models.dart';

class ProfileRepository {
  final Dio _dio;
  ProfileRepository(this._dio);

  Future<PersonalProfile> fetchMyProfile() async {
    try {
      final resp = await _dio.get('/api/v1/profile/me');
      return PersonalProfile.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<PersonalProfile> updateProfile({
    String? phone,
    String? address,
    String? emergencyContactName,
    String? emergencyContactPhone,
  }) async {
    try {
      final resp = await _dio.put(
        '/api/v1/profile/me',
        data: {
          if (phone != null) 'phone': phone,
          if (address != null) 'address': address,
          if (emergencyContactName != null)
            'emergency_contact_name': emergencyContactName,
          if (emergencyContactPhone != null)
            'emergency_contact_phone': emergencyContactPhone,
        },
      );
      return PersonalProfile.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<PersonalProfile> uploadAvatar(File file) async {
    try {
      final formData = FormData.fromMap({
        'avatar': await MultipartFile.fromFile(file.path),
      });
      final resp = await _dio.post('/api/v1/profile/me/avatar', data: formData);
      return PersonalProfile.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<void> changePassword({
    required String currentPassword,
    required String newPassword,
  }) async {
    try {
      await _dio.post(
        '/api/v1/profile/me/change-password',
        data: {
          'current_password': currentPassword,
          'new_password': newPassword,
        },
      );
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }
}

final profileRepositoryProvider = Provider<ProfileRepository>((ref) {
  return ProfileRepository(ref.watch(dioProvider));
});

final personalProfileProvider = FutureProvider<PersonalProfile>((ref) async {
  return ref.watch(profileRepositoryProvider).fetchMyProfile();
});
