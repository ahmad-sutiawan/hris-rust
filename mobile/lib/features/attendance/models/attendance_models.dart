class OfficeLocation {
  final String id;
  final String name;
  final String address;
  final double latitude;
  final double longitude;
  final double radiusMeters;
  final bool isActive;

  const OfficeLocation({
    required this.id,
    required this.name,
    required this.address,
    required this.latitude,
    required this.longitude,
    required this.radiusMeters,
    required this.isActive,
  });

  factory OfficeLocation.fromJson(Map<String, dynamic> json) {
    return OfficeLocation(
      id: json['id'] as String,
      name: json['name'] as String,
      address: json['address'] as String,
      latitude: (json['latitude'] as num).toDouble(),
      longitude: (json['longitude'] as num).toDouble(),
      radiusMeters: (json['radius_meters'] as num).toDouble(),
      isActive: json['is_active'] as bool? ?? true,
    );
  }
}

class WorkShift {
  final String id;
  final String name;
  final String startTime;
  final String endTime;
  final int lateToleranceMinutes;

  const WorkShift({
    required this.id,
    required this.name,
    required this.startTime,
    required this.endTime,
    required this.lateToleranceMinutes,
  });

  String get formattedWindow =>
      '${startTime.substring(0, 5)} - ${endTime.substring(0, 5)}';

  factory WorkShift.fromJson(Map<String, dynamic> json) {
    return WorkShift(
      id: json['id'] as String,
      name: json['name'] as String,
      startTime: json['start_time'] as String,
      endTime: json['end_time'] as String,
      lateToleranceMinutes: (json['late_tolerance_minutes'] as num).toInt(),
    );
  }
}

class AttendanceRecord {
  final String id;
  final String workDate;
  final String? officeName;
  final DateTime? clockInAt;
  final double? clockInDistanceMeters;
  final String? clockInSelfieUrl;
  final double? clockInSmileScore;
  final DateTime? clockOutAt;
  final double? clockOutDistanceMeters;
  final String? clockOutSelfieUrl;
  final double? clockOutSmileScore;
  final String status;
  final String? notes;
  final int? workDurationMinutes;
  final bool isOfflineSync;

  const AttendanceRecord({
    required this.id,
    required this.workDate,
    this.officeName,
    this.clockInAt,
    this.clockInDistanceMeters,
    this.clockInSelfieUrl,
    this.clockInSmileScore,
    this.clockOutAt,
    this.clockOutDistanceMeters,
    this.clockOutSelfieUrl,
    this.clockOutSmileScore,
    required this.status,
    this.notes,
    this.workDurationMinutes,
    this.isOfflineSync = false,
  });

  String get formattedWorkDuration {
    final mins = workDurationMinutes;
    if (mins == null) return '-';
    final h = mins ~/ 60;
    final m = mins % 60;
    return '${h}j ${m}m';
  }

  factory AttendanceRecord.fromJson(Map<String, dynamic> json) {
    return AttendanceRecord(
      id: json['id'] as String,
      workDate: json['work_date'] as String,
      officeName: json['office_name'] as String?,
      clockInAt: json['clock_in_at'] != null
          ? DateTime.parse(json['clock_in_at'] as String).toLocal()
          : null,
      clockInDistanceMeters:
          (json['clock_in_distance_meters'] as num?)?.toDouble(),
      clockInSelfieUrl: json['clock_in_selfie_url'] as String?,
      clockInSmileScore: (json['clock_in_smile_score'] as num?)?.toDouble(),
      clockOutAt: json['clock_out_at'] != null
          ? DateTime.parse(json['clock_out_at'] as String).toLocal()
          : null,
      clockOutDistanceMeters:
          (json['clock_out_distance_meters'] as num?)?.toDouble(),
      clockOutSelfieUrl: json['clock_out_selfie_url'] as String?,
      clockOutSmileScore: (json['clock_out_smile_score'] as num?)?.toDouble(),
      status: json['status'] as String,
      notes: json['notes'] as String?,
      workDurationMinutes: (json['work_duration_minutes'] as num?)?.toInt(),
      isOfflineSync: json['is_offline_sync'] as bool? ?? false,
    );
  }
}

class TodayAttendance {
  final String workDate;
  final WorkShift shift;
  final OfficeLocation assignedOffice;
  final AttendanceRecord? record;
  final bool canClockIn;
  final bool canClockOut;

  const TodayAttendance({
    required this.workDate,
    required this.shift,
    required this.assignedOffice,
    this.record,
    required this.canClockIn,
    required this.canClockOut,
  });

  factory TodayAttendance.fromJson(Map<String, dynamic> json) {
    return TodayAttendance(
      workDate: json['work_date'] as String,
      shift: WorkShift.fromJson(json['shift'] as Map<String, dynamic>),
      assignedOffice: OfficeLocation.fromJson(
        json['assigned_office'] as Map<String, dynamic>,
      ),
      record: json['record'] != null
          ? AttendanceRecord.fromJson(json['record'] as Map<String, dynamic>)
          : null,
      canClockIn: json['can_clock_in'] as bool,
      canClockOut: json['can_clock_out'] as bool,
    );
  }
}

class AttendanceSummary {
  final String month;
  final int totalPresent;
  final int totalOnTime;
  final int totalLate;
  final int totalEarlyLeave;

  const AttendanceSummary({
    required this.month,
    required this.totalPresent,
    required this.totalOnTime,
    required this.totalLate,
    required this.totalEarlyLeave,
  });

  factory AttendanceSummary.fromJson(Map<String, dynamic> json) {
    return AttendanceSummary(
      month: json['month'] as String,
      totalPresent: (json['total_present'] as num).toInt(),
      totalOnTime: (json['total_on_time'] as num).toInt(),
      totalLate: (json['total_late'] as num).toInt(),
      totalEarlyLeave: (json['total_early_leave'] as num).toInt(),
    );
  }
}

class AttendanceHistory {
  final AttendanceSummary summary;
  final List<AttendanceRecord> records;

  const AttendanceHistory({
    required this.summary,
    required this.records,
  });

  factory AttendanceHistory.fromJson(Map<String, dynamic> json) {
    return AttendanceHistory(
      summary: AttendanceSummary.fromJson(
        json['summary'] as Map<String, dynamic>,
      ),
      records: (json['records'] as List<dynamic>)
          .map((e) => AttendanceRecord.fromJson(e as Map<String, dynamic>))
          .toList(),
    );
  }
}

class LocationValidationResult {
  final bool isValid;
  final bool isWithinRadius;
  final bool isMockLocation;
  final double distanceMeters;
  final double allowedRadiusMeters;
  final OfficeLocation nearestOffice;
  final String message;

  const LocationValidationResult({
    required this.isValid,
    required this.isWithinRadius,
    required this.isMockLocation,
    required this.distanceMeters,
    required this.allowedRadiusMeters,
    required this.nearestOffice,
    required this.message,
  });

  factory LocationValidationResult.fromJson(Map<String, dynamic> json) {
    return LocationValidationResult(
      isValid: json['is_valid'] as bool,
      isWithinRadius: json['is_within_radius'] as bool,
      isMockLocation: json['is_mock_location'] as bool,
      distanceMeters: (json['distance_meters'] as num).toDouble(),
      allowedRadiusMeters: (json['allowed_radius_meters'] as num).toDouble(),
      nearestOffice: OfficeLocation.fromJson(
        json['nearest_office'] as Map<String, dynamic>,
      ),
      message: json['message'] as String,
    );
  }
}
