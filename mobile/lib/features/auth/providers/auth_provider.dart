import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/api_client.dart';
import '../../../core/security/device_security_service.dart';
import '../../../core/storage/token_storage.dart';
import '../models/auth_models.dart';

class AuthState {
  final bool isInitializing;
  final bool isLoading;
  final AuthUserSummary? user;
  final String? error;

  const AuthState({
    this.isInitializing = true,
    this.isLoading = false,
    this.user,
    this.error,
  });

  bool get isAuthenticated => user != null;

  AuthState copyWith({
    bool? isInitializing,
    bool? isLoading,
    AuthUserSummary? user,
    bool clearUser = false,
    String? error,
    bool clearError = false,
  }) {
    return AuthState(
      isInitializing: isInitializing ?? this.isInitializing,
      isLoading: isLoading ?? this.isLoading,
      user: clearUser ? null : (user ?? this.user),
      error: clearError ? null : (error ?? this.error),
    );
  }
}

class AuthNotifier extends StateNotifier<AuthState> {
  final Dio _dio;
  final TokenStorage _storage;
  final DeviceSecurityService _security;

  AuthNotifier(this._dio, this._storage, this._security)
      : super(const AuthState()) {
    _restoreSession();
  }

  Future<void> _restoreSession() async {
    final token = await _storage.getAccessToken();
    if (token == null || token.isEmpty) {
      state = state.copyWith(isInitializing: false);
      return;
    }

    try {
      final resp = await _dio.get('/api/v1/profile/me');
      final data = resp.data as Map<String, dynamic>;
      state = state.copyWith(
        isInitializing: false,
        user: AuthUserSummary(
          id: data['id'] as String,
          employeeCode: data['employee_code'] as String,
          email: data['email'] as String,
          fullName: data['full_name'] as String,
          role: data['role'] as String,
          jobTitle: data['job_title'] as String,
          departmentName: data['department_name'] as String,
          officeName: data['office_name'] as String,
          avatarUrl: data['avatar_url'] as String?,
        ),
      );
    } catch (_) {
      await _storage.clear();
      state = state.copyWith(isInitializing: false, clearUser: true);
    }
  }

  Future<bool> login(String identifier, String password) async {
    state = state.copyWith(isLoading: true, clearError: true);
    try {
      final deviceId = await _security.getOrCreateDeviceId();
      final resp = await _dio.post(
        '/api/v1/auth/login',
        data: {
          'identifier': identifier.trim(),
          'password': password,
          'device_id': deviceId,
          'device_name': _security.deviceName,
        },
      );
      final data = resp.data as Map<String, dynamic>;
      await _storage.saveTokens(
        accessToken: data['access_token'] as String,
        refreshToken: data['refresh_token'] as String,
      );
      final user = AuthUserSummary.fromJson(data['user'] as Map<String, dynamic>);
      state = state.copyWith(isLoading: false, user: user);
      return true;
    } on DioException catch (e) {
      final apiErr = ApiException.fromDioError(e);
      state = state.copyWith(isLoading: false, error: apiErr.message);
      return false;
    } catch (e) {
      state = state.copyWith(isLoading: false, error: e.toString());
      return false;
    }
  }

  Future<void> logout() async {
    final refreshToken = await _storage.getRefreshToken();
    if (refreshToken != null) {
      try {
        await _dio.post('/api/v1/auth/logout', data: {'refresh_token': refreshToken});
      } catch (_) {}
    }
    await _storage.clear();
    state = const AuthState(isInitializing: false);
  }
}

final authProvider = StateNotifierProvider<AuthNotifier, AuthState>((ref) {
  return AuthNotifier(
    ref.watch(dioProvider),
    ref.watch(tokenStorageProvider),
    ref.watch(deviceSecurityProvider),
  );
});
