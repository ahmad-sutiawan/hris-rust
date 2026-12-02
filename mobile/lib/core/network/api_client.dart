import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../config/app_config.dart';
import '../storage/token_storage.dart';

class ApiException implements Exception {
  final String code;
  final String message;
  final int? statusCode;

  ApiException({
    required this.code,
    required this.message,
    this.statusCode,
  });

  factory ApiException.fromDioError(DioException error) {
    final response = error.response;
    if (response?.data is Map<String, dynamic>) {
      final data = response!.data as Map<String, dynamic>;
      return ApiException(
        code: (data['code'] as String?) ?? 'API_ERROR',
        message: (data['message'] as String?) ?? 'Terjadi kesalahan pada server',
        statusCode: response.statusCode,
      );
    }
    if (error.type == DioExceptionType.connectionTimeout ||
        error.type == DioExceptionType.connectionError) {
      return ApiException(
        code: 'NETWORK_ERROR',
        message: 'Tidak dapat terhubung ke server (${AppConfig.apiBaseUrl})',
      );
    }
    return ApiException(
      code: 'UNKNOWN_ERROR',
      message: error.message ?? 'Terjadi kesalahan tidak terduga',
      statusCode: response?.statusCode,
    );
  }

  @override
  String toString() => message;
}

final tokenStorageProvider = Provider<TokenStorage>((ref) => TokenStorage());

final dioProvider = Provider<Dio>((ref) {
  final storage = ref.watch(tokenStorageProvider);

  final dio = Dio(
    BaseOptions(
      baseUrl: AppConfig.apiBaseUrl,
      connectTimeout: const Duration(seconds: 15),
      receiveTimeout: const Duration(seconds: 20),
      headers: {'Accept': 'application/json'},
    ),
  );

  dio.interceptors.add(
    InterceptorsWrapper(
      onRequest: (options, handler) async {
        final token = await storage.getAccessToken();
        if (token != null && token.isNotEmpty) {
          options.headers['Authorization'] = 'Bearer $token';
        }
        handler.next(options);
      },
      onError: (error, handler) async {
        // Attempt automatic token refresh once on 401
        if (error.response?.statusCode == 401 &&
            error.requestOptions.extra['retried'] != true &&
            !error.requestOptions.path.contains('/auth/')) {
          final refreshToken = await storage.getRefreshToken();
          if (refreshToken != null && refreshToken.isNotEmpty) {
            try {
              final refreshDio = Dio(BaseOptions(baseUrl: AppConfig.apiBaseUrl));
              final resp = await refreshDio.post(
                '/api/v1/auth/refresh',
                data: {'refresh_token': refreshToken},
              );
              final newAccess = resp.data['access_token'] as String;
              final newRefresh = resp.data['refresh_token'] as String;
              await storage.saveTokens(
                accessToken: newAccess,
                refreshToken: newRefresh,
              );

              final retryOpts = error.requestOptions;
              retryOpts.headers['Authorization'] = 'Bearer $newAccess';
              retryOpts.extra['retried'] = true;
              final retryResp = await dio.fetch(retryOpts);
              return handler.resolve(retryResp);
            } catch (_) {
              await storage.clear();
            }
          }
        }
        handler.next(error);
      },
    ),
  );

  return dio;
});
