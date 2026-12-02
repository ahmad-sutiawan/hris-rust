import 'package:flutter_test/flutter_test.dart';
import 'package:hris_mobile/core/utils/geo_utils.dart';
import 'package:hris_mobile/features/attendance/services/liveness_evaluator.dart';

void main() {
  group('LivenessEvaluator (Face + Smile)', () {
    const evaluator = LivenessEvaluator();

    test('fails when no face detected', () {
      final res = evaluator.evaluate(faceCount: 0, previousStableFrames: 0);
      expect(res.singleFaceDetected, isFalse);
      expect(res.allFaceChecksPassed, isFalse);
    });

    test('fails when multiple faces detected', () {
      final res = evaluator.evaluate(
        faceCount: 2,
        smilingProbability: 0.95,
        leftEyeOpenProbability: 0.9,
        rightEyeOpenProbability: 0.9,
        previousStableFrames: 0,
      );
      expect(res.singleFaceDetected, isFalse);
      expect(res.allFaceChecksPassed, isFalse);
    });

    test('requires smile score >= 0.72 and eyes open', () {
      final noSmile = evaluator.evaluate(
        faceCount: 1,
        smilingProbability: 0.30,
        leftEyeOpenProbability: 0.9,
        rightEyeOpenProbability: 0.9,
        previousStableFrames: 0,
      );
      expect(noSmile.singleFaceDetected, isTrue);
      expect(noSmile.eyesOpen, isTrue);
      expect(noSmile.smiling, isFalse);
      expect(noSmile.allFaceChecksPassed, isFalse);

      final smiling = evaluator.evaluate(
        faceCount: 1,
        smilingProbability: 0.85,
        leftEyeOpenProbability: 0.9,
        rightEyeOpenProbability: 0.88,
        previousStableFrames: 2,
      );
      expect(smiling.allFaceChecksPassed, isTrue);
      expect(smiling.readyForAutoCapture, isTrue);
    });
  });

  group('GeoUtils Haversine', () {
    test('returns 0 for identical coordinates', () {
      expect(
        GeoUtils.haversineMeters(-6.225014, 106.809570, -6.225014, 106.809570),
        0.0,
      );
    });

    test('calculates short distance within office radius accurately', () {
      final dist = GeoUtils.haversineMeters(
        -6.225014,
        106.809570,
        -6.224514,
        106.809570,
      );
      expect(dist, greaterThan(50.0));
      expect(dist, lessThan(60.0));
    });
  });
}
