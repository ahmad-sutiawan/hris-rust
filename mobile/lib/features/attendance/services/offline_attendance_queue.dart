import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

class QueuedOfflineAttendance {
  final String offlineId;
  final String action; // 'clock_in' | 'clock_out'
  final double latitude;
  final double longitude;
  final double accuracy;
  final double smileScore;
  final bool blinkVerified;
  final bool headTurnVerified;
  final bool isMockLocation;
  final bool isRootedDevice;
  final String? deviceId;
  final String clientCapturedAt;
  final String? notes;

  const QueuedOfflineAttendance({
    required this.offlineId,
    required this.action,
    required this.latitude,
    required this.longitude,
    required this.accuracy,
    required this.smileScore,
    required this.blinkVerified,
    required this.headTurnVerified,
    required this.isMockLocation,
    required this.isRootedDevice,
    this.deviceId,
    required this.clientCapturedAt,
    this.notes,
  });

  Map<String, dynamic> toJson() => {
        'offline_id': offlineId,
        'action': action,
        'latitude': latitude,
        'longitude': longitude,
        'accuracy': accuracy,
        'smile_score': smileScore,
        'blink_verified': blinkVerified,
        'head_turn_verified': headTurnVerified,
        'is_mock_location': isMockLocation,
        'is_rooted_device': isRootedDevice,
        if (deviceId != null) 'device_id': deviceId,
        'client_captured_at': clientCapturedAt,
        if (notes != null && notes!.isNotEmpty) 'notes': notes,
      };

  factory QueuedOfflineAttendance.fromJson(Map<String, dynamic> json) {
    return QueuedOfflineAttendance(
      offlineId: json['offline_id'] as String,
      action: json['action'] as String,
      latitude: (json['latitude'] as num).toDouble(),
      longitude: (json['longitude'] as num).toDouble(),
      accuracy: (json['accuracy'] as num).toDouble(),
      smileScore: (json['smile_score'] as num).toDouble(),
      blinkVerified: json['blink_verified'] as bool? ?? false,
      headTurnVerified: json['head_turn_verified'] as bool? ?? false,
      isMockLocation: json['is_mock_location'] as bool? ?? false,
      isRootedDevice: json['is_rooted_device'] as bool? ?? false,
      deviceId: json['device_id'] as String?,
      clientCapturedAt: json['client_captured_at'] as String,
      notes: json['notes'] as String?,
    );
  }
}

/// Encrypted local queue backed by FlutterSecureStorage (AES/Keychain/Keystore).
class OfflineAttendanceQueue {
  static const _queueKey = 'hris_encrypted_offline_attendance_queue';
  final FlutterSecureStorage _storage;

  OfflineAttendanceQueue([FlutterSecureStorage? storage])
      : _storage = storage ?? const FlutterSecureStorage();

  Future<List<QueuedOfflineAttendance>> getAll() async {
    final raw = await _storage.read(key: _queueKey);
    if (raw == null || raw.isEmpty) return [];
    final list = jsonDecode(raw) as List<dynamic>;
    return list
        .map((e) => QueuedOfflineAttendance.fromJson(e as Map<String, dynamic>))
        .toList();
  }

  Future<void> enqueue(QueuedOfflineAttendance item) async {
    final current = await getAll();
    current.add(item);
    await _storage.write(
      key: _queueKey,
      value: jsonEncode(current.map((e) => e.toJson()).toList()),
    );
  }

  Future<void> removeIds(Set<String> syncedOrDuplicateIds) async {
    final current = await getAll();
    final remaining = current
        .where((e) => !syncedOrDuplicateIds.contains(e.offlineId))
        .toList();
    await _storage.write(
      key: _queueKey,
      value: jsonEncode(remaining.map((e) => e.toJson()).toList()),
    );
  }
}

final offlineAttendanceQueueProvider = Provider<OfflineAttendanceQueue>(
  (ref) => OfflineAttendanceQueue(),
);

final pendingOfflineCountProvider = FutureProvider<int>((ref) async {
  final items = await ref.watch(offlineAttendanceQueueProvider).getAll();
  return items.length;
});
