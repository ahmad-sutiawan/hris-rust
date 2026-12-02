import '../../../core/config/app_config.dart';

class LivenessStatus {
  final int faceCount;
  final bool singleFaceDetected;
  final bool eyesOpen;
  final bool smiling;
  final double smileScore;
  final int stableValidFrames;
  final String hint;

  const LivenessStatus({
    this.faceCount = 0,
    this.singleFaceDetected = false,
    this.eyesOpen = false,
    this.smiling = false,
    this.smileScore = 0.0,
    this.stableValidFrames = 0,
    this.hint = 'Posisikan wajah Anda di dalam bingkai oval',
  });

  bool get allFaceChecksPassed => singleFaceDetected && eyesOpen && smiling;
  bool get readyForAutoCapture => allFaceChecksPassed && stableValidFrames >= 3;
}

/// Pure, deterministic evaluator for face & smile liveness checks.
class LivenessEvaluator {
  final double minSmileScore;
  final double minEyeOpenScore;

  const LivenessEvaluator({
    this.minSmileScore = AppConfig.minSmileProbability,
    this.minEyeOpenScore = AppConfig.minEyeOpenProbability,
  });

  LivenessStatus evaluate({
    required int faceCount,
    double? smilingProbability,
    double? leftEyeOpenProbability,
    double? rightEyeOpenProbability,
    required int previousStableFrames,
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

    final eyesOpen = leftEye >= minEyeOpenScore && rightEye >= minEyeOpenScore;
    final smiling = smile >= minSmileScore;

    String hint;
    if (!eyesOpen) {
      hint = 'Buka kedua mata Anda dan lihat ke arah kamera.';
    } else if (!smiling) {
      hint = 'Tersenyum lebar untuk verifikasi liveness!';
    } else {
      hint = 'Senyum terverifikasi! Tahan sebentar...';
    }

    final passed = eyesOpen && smiling;
    return LivenessStatus(
      faceCount: 1,
      singleFaceDetected: true,
      eyesOpen: eyesOpen,
      smiling: smiling,
      smileScore: smile,
      stableValidFrames: passed ? previousStableFrames + 1 : 0,
      hint: hint,
    );
  }
}
