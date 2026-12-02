import 'dart:io';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:uuid/uuid.dart';

class DeviceSecurityService {
  static const _deviceIdKey = 'hris_bound_device_id';
  final FlutterSecureStorage _storage;

  DeviceSecurityService([FlutterSecureStorage? storage])
      : _storage = storage ?? const FlutterSecureStorage();

  /// Returns a stable, hardware-keystore-backed device identifier for Device Binding.
  Future<String> getOrCreateDeviceId() async {
    final existing = await _storage.read(key: _deviceIdKey);
    if (existing != null && existing.isNotEmpty) return existing;
    final generated = 'DEV-${Platform.operatingSystem.toUpperCase()}-${const Uuid().v4()}';
    await _storage.write(key: _deviceIdKey, value: generated);
    return generated;
  }

  String get deviceName =>
      '${Platform.operatingSystem.toUpperCase()} (${Platform.operatingSystemVersion})';

  /// Detects rooted Android or jailbroken iOS devices using standard filesystem heuristics.
  Future<bool> isRootedOrJailbroken() async {
    if (Platform.isAndroid) {
      const rootPaths = [
        '/system/app/Superuser.apk',
        '/sbin/su',
        '/system/bin/su',
        '/system/xbin/su',
        '/data/local/xbin/su',
        '/data/local/bin/su',
        '/system/sd/xbin/su',
        '/su/bin/su',
        '/sbin/.magisk',
      ];
      for (final path in rootPaths) {
        try {
          if (await File(path).exists()) return true;
        } catch (_) {}
      }
      return false;
    }

    if (Platform.isIOS) {
      const jailbreakPaths = [
        '/Applications/Cydia.app',
        '/Library/MobileSubstrate/MobileSubstrate.dylib',
        '/bin/bash',
        '/usr/sbin/sshd',
        '/etc/apt',
        '/private/var/lib/apt/',
      ];
      for (final path in jailbreakPaths) {
        try {
          if (await File(path).exists()) return true;
        } catch (_) {}
      }
      return false;
    }

    return false;
  }
}

final deviceSecurityProvider = Provider<DeviceSecurityService>(
  (ref) => DeviceSecurityService(),
);
