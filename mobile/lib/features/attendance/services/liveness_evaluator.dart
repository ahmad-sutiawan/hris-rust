import '../../../core/config/app_config.dart';

class LivenessStatus {
  final int faceCount;
  final bool singleFaceDetected;
  final bool eyesOpen;
  final bool eyesClosedOnce;
  final bool blinkVerified;
  final bool headTurnVerified;
  final bool smiling;
  final double smileScore;
  final int stableValidFrames;
  final String hint;

  const LivenessStatus({
    this.faceCount = 0,
    this.singleFaceDetected = false,
    this.eyesOpen = false,
    this.eyesClosedOnce = false,
    this.blinkVerified = false,
    this.headTurnVerified = false,
    this.smiling = false,
    this.smileScore = 0.0,
    this.stableValidFrames = 0,
    this.hint = 'Posisikan wajah Anda di dalam bingkai oval',
  });

  /// Active Liveness passed when 1 face detected, eyes open now, smile verified,
  /// AND at least one active anti-spoof challenge (blink OR head turn) completed.
  bool get activeChallengePassed => blinkVerified || headTurnVerified;
  bool get allFaceChecksPassed =>
      singleFaceDetected && eyesOpen && activeChallengePassed && smiling;
  bool get readyForAutoCapture => allFaceChecksPassed && stableValidFrames >= 3;
}

/// Pure, deterministic Active Liveness Evaluator (Blink + Head Turn + Smile).
class LivenessEvaluator {
  final double minSmileScore;
  final double minEyeOpenScore;
  final double blinkClosedThreshold;
  final double minHeadYawDegrees;

  const LivenessEvaluator({
    this.minSmileScore = AppConfig.minSmileProbability,
    this.minEyeOpenScore = AppConfig.minEyeOpenProbability,
    this.blinkClosedThreshold = 0.28,
    this.minHeadYawDegrees = 12.0,
  });

  LivenessStatus evaluate({
    required int faceCount,
    double? smilingProbability,
    double? leftEyeOpenProbability,
    double? rightEyeOpenProbability,
    double? headEulerAngleY,
    LivenessStatus previous = const LivenessStatus(),
  }) {
    if (faceCount == 0) {
      return const LivenessStatus(
        faceCount: 0,
        hint: 'Wajah tidak terdeteksi. Arahkan wajah ke kamera.',
      );
    }

    if (faceCount > 1) {
      return LivenessStatus(
        faceCount: faceCount,
        hint: 'Terdeteksi $faceCount wajah. Pastikan hanya wajah Anda di kamera.',
      );
    }

    final smile = smilingProbability ?? 0.0;
    final leftEye = leftEyeOpenProbability ?? 1.0;
    final rightEye = rightEyeOpenProbability ?? 1.0;
    final yaw = (headEulerAngleY ?? 0.0).abs();

    final eyesClosedNow =
        leftEye < blinkClosedThreshold && rightEye < blinkClosedThreshold;
    final eyesOpenNow =
        leftEye >= minEyeOpenScore && rightEye >= minEyeOpenScore;

    final eyesClosedOnce = previous.eyesClosedOnce || eyesClosedNow;
    final blinkVerified =
        previous.blinkVerified || (eyesClosedOnce && eyesOpenNow);
    final headTurnVerified =
        previous.headTurnVerified || yaw >= minHeadYawDegrees;
    final activePassed = blinkVerified || headTurnVerified;
    final smiling = smile >= minSmileScore;

    String hint;
    if (!activePassed) {
      hint = 'Kedipkan mata ATAU tolehkan kepala sedikit (anti-foto)';
    } else if (!eyesOpenNow) {
      hint = 'Buka kedua mata Anda dan lihat ke kamera.';
    } else if (!smiling) {
      hint = 'Bagus! Sekarang tersenyum lebar untuk verifikasi!';
    } else {
      hint = 'Liveness & senyum terverifikasi! Tahan sebentar...';
    }

    final passed = activePassed && eyesOpenNow && smiling;
    return LivenessStatus(
      faceCount: 1,
      singleFaceDetected: true,
      eyesOpen: eyesOpenNow,
      eyesClosedOnce: eyesClosedOnce,
      blinkVerified: blinkVerified,
      headTurnVerified: headTurnVerified,
      smiling: smiling,
      smileScore: smile,
      stableValidFrames: passed ? previous.stableValidFrames + 1 : 0,
      hint: hint,
    );
  }
}
