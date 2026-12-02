import 'package:flutter_test/flutter_test.dart';
import 'package:hris_mobile/core/utils/geo_utils.dart';
import 'package:hris_mobile/features/attendance/services/liveness_evaluator.dart';

void main() {
  group('Active LivenessEvaluator (Blink + Head Turn + Smile)', () {
    const evaluator = LivenessEvaluator();

    test('fails when no face detected', () {
      final res = evaluator.evaluate(faceCount: 0);
      expect(res.singleFaceDetected, isFalse);
      expect(res.allFaceChecksPassed, isFalse);
    });

    test('fails when multiple faces detected', () {
      final res = evaluator.evaluate(
        faceCount: 2,
        smilingProbability: 0.95,
        leftEyeOpenProbability: 0.9,
        rightEyeOpenProbability: 0.9,
        headEulerAngleY: 18.0,
      );
      expect(res.singleFaceDetected, isFalse);
      expect(res.allFaceChecksPassed, isFalse);
    });

    test('verifies blink + smile sequence to prevent static photo spoofing', () {
      // Frame 1: smiling static photo without blink or head turn -> NOT passed
      final f1 = evaluator.evaluate(
        faceCount: 1,
        smilingProbability: 0.90,
        leftEyeOpenProbability: 0.92,
        rightEyeOpenProbability: 0.91,
        headEulerAngleY: 0.0,
      );
      expect(f1.activeChallengePassed, isFalse);
      expect(f1.allFaceChecksPassed, isFalse);

      // Frame 2: eyes close (blink start)
      final f2 = evaluator.evaluate(
        faceCount: 1,
        smilingProbability: 0.50,
        leftEyeOpenProbability: 0.10,
        rightEyeOpenProbability: 0.12,
        headEulerAngleY: 0.0,
        previous: f1,
      );
      expect(f2.eyesClosedOnce, isTrue);

      // Frame 3: eyes reopen + smile -> blink verified & all checks passed!
      final f3 = evaluator.evaluate(
        faceCount: 1,
        smilingProbability: 0.85,
        leftEyeOpenProbability: 0.90,
        rightEyeOpenProbability: 0.88,
        headEulerAngleY: 0.0,
        previous: f2,
      );
      expect(f3.blinkVerified, isTrue);
      expect(f3.allFaceChecksPassed, isTrue);
    });

    test('verifies head turn + smile as alternative active liveness', () {
      final f1 = evaluator.evaluate(
        faceCount: 1,
        smilingProbability: 0.82,
        leftEyeOpenProbability: 0.9,
        rightEyeOpenProbability: 0.9,
        headEulerAngleY: 16.5,
      );
      expect(f1.headTurnVerified, isTrue);
      expect(f1.allFaceChecksPassed, isTrue);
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
