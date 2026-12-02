import 'dart:io';

class AppConfig {
  static const String _envBaseUrl = String.fromEnvironment('API_BASE_URL');

  static String get apiBaseUrl {
    if (_envBaseUrl.isNotEmpty) return _envBaseUrl;
    if (Platform.isAndroid) {
      // Android emulator maps host localhost to 10.0.2.2
      return 'http://10.0.2.2:8080';
    }
    return 'http://localhost:8080';
  }

  /// Minimum smile probability (0.0 - 1.0) required for liveness capture
  static const double minSmileProbability = 0.72;

  /// Minimum eye open probability for liveness check
  static const double minEyeOpenProbability = 0.45;
}
