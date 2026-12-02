import 'dart:math' as math;

class GeoUtils {
  static const double _earthRadiusMeters = 6371000.0;

  /// Great-circle Haversine distance in meters between two WGS84 coordinates.
  static double haversineMeters(
    double lat1,
    double lon1,
    double lat2,
    double lon2,
  ) {
    final dLat = _toRadians(lat2 - lat1);
    final dLon = _toRadians(lon2 - lon1);

    final a = math.pow(math.sin(dLat / 2), 2) +
        math.cos(_toRadians(lat1)) *
            math.cos(_toRadians(lat2)) *
            math.pow(math.sin(dLon / 2), 2);
    final c = 2 * math.atan2(math.sqrt(a), math.sqrt(1 - a));
    return ((_earthRadiusMeters * c) * 100).roundToDouble() / 100;
  }

  static double _toRadians(double deg) => deg * (math.pi / 180.0);

  static String formatDistance(double meters) {
    if (meters >= 1000) {
      return '${(meters / 1000).toStringAsFixed(2)} km';
    }
    return '${meters.toStringAsFixed(1)} m';
  }
}
