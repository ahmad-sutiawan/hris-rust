import 'dart:async';
import 'dart:io';

import 'package:camera/camera.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:geolocator/geolocator.dart';
import 'package:google_mlkit_face_detection/google_mlkit_face_detection.dart';
import 'package:permission_handler/permission_handler.dart';
import 'package:uuid/uuid.dart';

import '../../../core/network/api_client.dart';
import '../../../core/security/device_security_service.dart';
import '../../../core/theme/app_theme.dart';
import '../../../core/utils/geo_utils.dart';
import '../models/attendance_models.dart';
import '../providers/attendance_provider.dart';
import '../services/liveness_evaluator.dart';
import '../services/offline_attendance_queue.dart';

class AttendanceCaptureScreen extends ConsumerStatefulWidget {
  final bool isClockIn;

  const AttendanceCaptureScreen({super.key, required this.isClockIn});

  @override
  ConsumerState<AttendanceCaptureScreen> createState() =>
      _AttendanceCaptureScreenState();
}

class _AttendanceCaptureScreenState
    extends ConsumerState<AttendanceCaptureScreen> {
  CameraController? _cameraController;
  CameraDescription? _frontCamera;
  late final FaceDetector _faceDetector;
  final LivenessEvaluator _evaluator = const LivenessEvaluator();

  bool _isInitializing = true;
  bool _isProcessingFrame = false;
  bool _isCapturing = false;
  bool _isSubmitting = false;
  String? _initError;

  // Location state
  Position? _position;
  LocationValidationResult? _locationValidation;
  bool _loadingLocation = true;
  String? _locationError;

  // Liveness & Security state
  LivenessStatus _liveness = const LivenessStatus();
  bool _isRootedDevice = false;
  File? _capturedFile;
  double _capturedSmileScore = 0.0;
  bool _capturedBlink = false;
  bool _capturedHeadTurn = false;
  final _notesCtrl = TextEditingController();

  @override
  void initState() {
    super.initState();
    _faceDetector = FaceDetector(
      options: FaceDetectorOptions(
        enableClassification: true, // Smile & eyes open probabilities
        enableTracking: true,
        enableLandmarks: true,
        performanceMode: FaceDetectorMode.fast,
        minFaceSize: 0.22,
      ),
    );
    _initializeAll();
  }

  @override
  void dispose() {
    _notesCtrl.dispose();
    _stopCamera();
    _faceDetector.close();
    super.dispose();
  }

  Future<void> _stopCamera() async {
    final ctrl = _cameraController;
    _cameraController = null;
    if (ctrl != null) {
      if (ctrl.value.isStreamingImages) {
        await ctrl.stopImageStream().catchError((_) {});
      }
      await ctrl.dispose().catchError((_) {});
    }
  }

  Future<void> _initializeAll() async {
    setState(() {
      _isInitializing = true;
      _initError = null;
    });

    // Security check: block rooted / jailbroken devices
    _isRootedDevice =
        await ref.read(deviceSecurityProvider).isRootedOrJailbroken();
    if (_isRootedDevice) {
      setState(() {
        _isInitializing = false;
        _initError =
            'Perangkat terdeteksi Root / Jailbreak. Absensi diblokir demi keamanan data perusahaan.';
      });
      return;
    }

    final statuses = await [
      Permission.camera,
      Permission.locationWhenInUse,
    ].request();

    if (statuses[Permission.camera] != PermissionStatus.granted) {
      setState(() {
        _isInitializing = false;
        _initError = 'Izin kamera diperlukan untuk absensi wajah.';
      });
      return;
    }

    if (statuses[Permission.locationWhenInUse] != PermissionStatus.granted) {
      setState(() {
        _isInitializing = false;
        _initError = 'Izin lokasi GPS diperlukan untuk validasi radius kantor.';
      });
      return;
    }

    await Future.wait([
      _initCamera(),
      _refreshLocation(),
    ]);

    if (mounted) {
      setState(() => _isInitializing = false);
    }
  }

  Future<void> _initCamera() async {
    try {
      final cameras = await availableCameras();
      if (cameras.isEmpty) {
        _initError = 'Kamera tidak tersedia pada perangkat ini.';
        return;
      }

      _frontCamera = cameras.firstWhere(
        (c) => c.lensDirection == CameraLensDirection.front,
        orElse: () => cameras.first,
      );

      final controller = CameraController(
        _frontCamera!,
        ResolutionPreset.medium,
        enableAudio: false,
        imageFormatGroup: Platform.isAndroid
            ? ImageFormatGroup.nv21
            : ImageFormatGroup.bgra8888,
      );

      await controller.initialize();
      _cameraController = controller;

      await controller.startImageStream(_processCameraImage);
    } catch (e) {
      _initError = 'Gagal mengaktifkan kamera: $e';
    }
  }

  Future<void> _refreshLocation() async {
    if (!mounted) return;
    setState(() {
      _loadingLocation = true;
      _locationError = null;
    });

    try {
      final serviceEnabled = await Geolocator.isLocationServiceEnabled();
      if (!serviceEnabled) {
        setState(() {
          _loadingLocation = false;
          _locationError = 'GPS tidak aktif. Nyalakan layanan lokasi terlebih dahulu.';
        });
        return;
      }

      final pos = await Geolocator.getCurrentPosition(
        locationSettings: const LocationSettings(
          accuracy: LocationAccuracy.high,
          timeLimit: Duration(seconds: 12),
        ),
      );

      final validation = await ref
          .read(attendanceRepositoryProvider)
          .validateLocation(
            latitude: pos.latitude,
            longitude: pos.longitude,
            accuracyMeters: pos.accuracy,
            isMockLocation: pos.isMocked,
          );

      if (mounted) {
        setState(() {
          _position = pos;
          _locationValidation = validation;
          _loadingLocation = false;
        });
      }
    } catch (e) {
      if (mounted) {
        setState(() {
          _loadingLocation = false;
          _locationError = e.toString();
        });
      }
    }
  }

  Future<void> _processCameraImage(CameraImage image) async {
    if (_isProcessingFrame || _isCapturing || _capturedFile != null) return;
    _isProcessingFrame = true;

    try {
      final inputImage = _toInputImage(image);
      if (inputImage == null) return;

      final faces = await _faceDetector.processImage(inputImage);
      final firstFace = faces.isNotEmpty ? faces.first : null;

      final nextStatus = _evaluator.evaluate(
        faceCount: faces.length,
        smilingProbability: firstFace?.smilingProbability,
        leftEyeOpenProbability: firstFace?.leftEyeOpenProbability,
        rightEyeOpenProbability: firstFace?.rightEyeOpenProbability,
        headEulerAngleY: firstFace?.headEulerAngleY,
        previous: _liveness,
      );

      if (mounted) {
        setState(() => _liveness = nextStatus);

        final locationOk = _locationValidation?.isValid ?? false;
        if (locationOk && nextStatus.readyForAutoCapture && !_isCapturing) {
          await _capturePhoto();
        }
      }
    } catch (_) {
      // Ignore transient frame conversion issues
    } finally {
      _isProcessingFrame = false;
    }
  }

  InputImage? _toInputImage(CameraImage image) {
    final camera = _frontCamera;
    if (camera == null) return null;

    final rotation =
        InputImageRotationValue.fromRawValue(camera.sensorOrientation);
    if (rotation == null) return null;

    final format = InputImageFormatValue.fromRawValue(image.format.raw);
    if (format == null) return null;

    final allBytes = WriteBuffer();
    for (final plane in image.planes) {
      allBytes.putUint8List(plane.bytes);
    }
    final bytes = allBytes.done().buffer.asUint8List();

    return InputImage.fromBytes(
      bytes: bytes,
      metadata: InputImageMetadata(
        size: Size(image.width.toDouble(), image.height.toDouble()),
        rotation: rotation,
        format: format,
        bytesPerRow: image.planes.first.bytesPerRow,
      ),
    );
  }

  Future<void> _capturePhoto() async {
    final ctrl = _cameraController;
    if (ctrl == null || !ctrl.value.isInitialized || _isCapturing) return;

    setState(() => _isCapturing = true);
    try {
      HapticFeedback.mediumImpact();
      if (ctrl.value.isStreamingImages) {
        await ctrl.stopImageStream();
      }
      final xfile = await ctrl.takePicture();
      if (mounted) {
        setState(() {
          _capturedFile = File(xfile.path);
          _capturedSmileScore = _liveness.smileScore;
          _capturedBlink = _liveness.blinkVerified;
          _capturedHeadTurn = _liveness.headTurnVerified;
          _isCapturing = false;
        });
      }
    } catch (e) {
      if (mounted) {
        setState(() => _isCapturing = false);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Gagal mengambil foto: $e')),
        );
      }
    }
  }

  Future<void> _retake() async {
    setState(() {
      _capturedFile = null;
      _liveness = const LivenessStatus();
    });
    if (_cameraController != null &&
        _cameraController!.value.isInitialized &&
        !_cameraController!.value.isStreamingImages) {
      await _cameraController!.startImageStream(_processCameraImage);
    }
  }

  Future<void> _submit() async {
    if (_capturedFile == null || _position == null) return;
    setState(() => _isSubmitting = true);

    try {
      final deviceId =
          await ref.read(deviceSecurityProvider).getOrCreateDeviceId();
      await ref.read(attendanceRepositoryProvider).submitAttendance(
            isClockIn: widget.isClockIn,
            selfieFile: _capturedFile!,
            latitude: _position!.latitude,
            longitude: _position!.longitude,
            accuracy: _position!.accuracy,
            smileScore: _capturedSmileScore,
            blinkVerified: _capturedBlink,
            headTurnVerified: _capturedHeadTurn,
            isMockLocation: _position!.isMocked,
            isRootedDevice: _isRootedDevice,
            deviceId: deviceId,
            notes: _notesCtrl.text,
          );

      ref.invalidate(todayAttendanceProvider);
      ref.invalidate(attendanceHistoryProvider);

      if (mounted) {
        HapticFeedback.heavyImpact();
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            backgroundColor: AppColors.success,
            content: Text(
              widget.isClockIn
                  ? 'Clock In berhasil tercatat!'
                  : 'Clock Out berhasil tercatat!',
            ),
          ),
        );
        Navigator.of(context).pop(true);
      }
    } on ApiException catch (e) {
      // Encrypted Offline Mode fallback when no internet connection
      if (e.code == 'NETWORK_ERROR') {
        final deviceId =
            await ref.read(deviceSecurityProvider).getOrCreateDeviceId();
        await ref.read(offlineAttendanceQueueProvider).enqueue(
              QueuedOfflineAttendance(
                offlineId: const Uuid().v4(),
                action: widget.isClockIn ? 'clock_in' : 'clock_out',
                latitude: _position!.latitude,
                longitude: _position!.longitude,
                accuracy: _position!.accuracy,
                smileScore: _capturedSmileScore,
                blinkVerified: _capturedBlink,
                headTurnVerified: _capturedHeadTurn,
                isMockLocation: _position!.isMocked,
                isRootedDevice: _isRootedDevice,
                deviceId: deviceId,
                clientCapturedAt: DateTime.now().toUtc().toIso8601String(),
                notes: _notesCtrl.text.trim(),
              ),
            );
        ref.invalidate(pendingOfflineCountProvider);
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            const SnackBar(
              backgroundColor: AppColors.warning,
              content: Text(
                'Sinyal offline: Absen disimpan lokal terenkripsi & akan tersinkron saat online.',
              ),
            ),
          );
          Navigator.of(context).pop(true);
        }
        return;
      }
      if (mounted) {
        setState(() => _isSubmitting = false);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(backgroundColor: AppColors.danger, content: Text(e.message)),
        );
      }
    } catch (e) {
      if (mounted) {
        setState(() => _isSubmitting = false);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            backgroundColor: AppColors.danger,
            content: Text(e.toString()),
          ),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final title = widget.isClockIn ? 'Clock In Wajah' : 'Clock Out Wajah';

    return Scaffold(
      backgroundColor: Colors.black,
      appBar: AppBar(
        backgroundColor: Colors.black,
        foregroundColor: Colors.white,
        title: Text(title, style: const TextStyle(color: Colors.white)),
        actions: [
          IconButton(
            tooltip: 'Perbarui GPS',
            icon: const Icon(Icons.my_location_rounded),
            onPressed: _refreshLocation,
          ),
        ],
      ),
      body: _isInitializing
          ? const Center(
              child: CircularProgressIndicator(color: Colors.white),
            )
          : _initError != null
              ? _buildErrorView(_initError!)
              : _capturedFile != null
                  ? _buildConfirmationView()
                  : _buildLiveCameraView(),
    );
  }

  Widget _buildErrorView(String message) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const Icon(Icons.videocam_off_rounded, color: Colors.white70, size: 56),
            const SizedBox(height: 16),
            Text(
              message,
              textAlign: TextAlign.center,
              style: const TextStyle(color: Colors.white, fontSize: 15),
            ),
            const SizedBox(height: 20),
            ElevatedButton(
              onPressed: _initializeAll,
              child: const Text('Coba Lagi'),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildLiveCameraView() {
    final locationOk = _locationValidation?.isValid ?? false;
    final canManualCapture = locationOk && _liveness.allFaceChecksPassed;
    final borderColor = canManualCapture
        ? AppColors.success
        : (_liveness.singleFaceDetected ? AppColors.warning : Colors.white70);

    return Stack(
      fit: StackFit.expand,
      children: [
        if (_cameraController != null && _cameraController!.value.isInitialized)
          Center(child: CameraPreview(_cameraController!)),

        // Oval Face Guide Overlay
        CustomPaint(
          painter: _FaceOverlayPainter(borderColor: borderColor),
        ),

        // Top Geo-Location Banner
        Positioned(
          top: 12,
          left: 16,
          right: 16,
          child: _buildLocationBanner(),
        ),

        // Bottom Liveness HUD
        Positioned(
          left: 16,
          right: 16,
          bottom: 24,
          child: Container(
            padding: const EdgeInsets.all(16),
            decoration: BoxDecoration(
              color: Colors.black.withValues(alpha: 0.78),
              borderRadius: BorderRadius.circular(20),
              border: Border.all(color: Colors.white12),
            ),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text(
                  _liveness.hint,
                  textAlign: TextAlign.center,
                  style: const TextStyle(
                    color: Colors.white,
                    fontWeight: FontWeight.w700,
                    fontSize: 14,
                  ),
                ),
                const SizedBox(height: 12),
                // Smile probability bar
                Row(
                  children: [
                    const Icon(Icons.sentiment_satisfied_alt_rounded,
                        color: Colors.amber, size: 18),
                    const SizedBox(width: 8),
                    Expanded(
                      child: ClipRRect(
                        borderRadius: BorderRadius.circular(8),
                        child: LinearProgressIndicator(
                          value: _liveness.smileScore.clamp(0.0, 1.0),
                          minHeight: 8,
                          backgroundColor: Colors.white24,
                          valueColor: AlwaysStoppedAnimation<Color>(
                            _liveness.smiling ? AppColors.success : Colors.amber,
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(width: 8),
                    Text(
                      '${(_liveness.smileScore * 100).round()}%',
                      style: const TextStyle(
                        color: Colors.white,
                        fontSize: 12,
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  alignment: WrapAlignment.center,
                  children: [
                    _checkPill('Radius OK', locationOk),
                    _checkPill('1 Wajah', _liveness.singleFaceDetected),
                    _checkPill('Kedip / Toleh', _liveness.activeChallengePassed),
                    _checkPill('Senyum', _liveness.smiling),
                  ],
                ),
                const SizedBox(height: 14),
                ElevatedButton.icon(
                  onPressed: canManualCapture && !_isCapturing ? _capturePhoto : null,
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppColors.success,
                    disabledBackgroundColor: Colors.white24,
                  ),
                  icon: const Icon(Icons.camera_alt_rounded),
                  label: Text(
                    canManualCapture
                        ? 'Ambil Foto Sekarang'
                        : 'Lengkapi Validasi Lokasi & Senyum',
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildLocationBanner() {
    if (_loadingLocation) {
      return Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
        decoration: BoxDecoration(
          color: Colors.black.withValues(alpha: 0.72),
          borderRadius: BorderRadius.circular(14),
        ),
        child: const Row(
          children: [
            SizedBox(
              width: 16,
              height: 16,
              child: CircularProgressIndicator(strokeWidth: 2, color: Colors.white),
            ),
            SizedBox(width: 10),
            Text(
              'Memvalidasi lokasi GPS & radius kantor...',
              style: TextStyle(color: Colors.white, fontSize: 13),
            ),
          ],
        ),
      );
    }

    if (_locationError != null) {
      return Container(
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(
          color: AppColors.danger.withValues(alpha: 0.9),
          borderRadius: BorderRadius.circular(14),
        ),
        child: Text(
          _locationError!,
          style: const TextStyle(color: Colors.white, fontSize: 12),
        ),
      );
    }

    final val = _locationValidation!;
    final bgColor = val.isValid
        ? AppColors.success.withValues(alpha: 0.9)
        : AppColors.danger.withValues(alpha: 0.9);

    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
      decoration: BoxDecoration(
        color: bgColor,
        borderRadius: BorderRadius.circular(14),
      ),
      child: Row(
        children: [
          Icon(
            val.isValid ? Icons.verified_rounded : Icons.location_off_rounded,
            color: Colors.white,
            size: 20,
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  val.nearestOffice.name,
                  style: const TextStyle(
                    color: Colors.white,
                    fontWeight: FontWeight.w700,
                    fontSize: 13,
                  ),
                ),
                Text(
                  '${GeoUtils.formatDistance(val.distanceMeters)} dari maks ${val.allowedRadiusMeters.toStringAsFixed(0)} m',
                  style: const TextStyle(color: Colors.white70, fontSize: 12),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _checkPill(String label, bool passed) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: passed
            ? AppColors.success.withValues(alpha: 0.25)
            : Colors.white.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(20),
        border: Border.all(
          color: passed ? AppColors.success : Colors.white24,
        ),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(
            passed ? Icons.check_circle_rounded : Icons.radio_button_unchecked,
            size: 14,
            color: passed ? Colors.greenAccent : Colors.white60,
          ),
          const SizedBox(width: 5),
          Text(
            label,
            style: TextStyle(
              color: passed ? Colors.greenAccent : Colors.white70,
              fontSize: 11,
              fontWeight: FontWeight.w600,
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildConfirmationView() {
    final val = _locationValidation;
    return Container(
      color: AppColors.background,
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            ClipRRect(
              borderRadius: BorderRadius.circular(20),
              child: AspectRatio(
                aspectRatio: 3 / 4,
                child: Image.file(_capturedFile!, fit: BoxFit.cover),
              ),
            ),
            const SizedBox(height: 16),
            Card(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Column(
                  children: [
                    _summaryRow(
                      Icons.location_on_rounded,
                      'Lokasi Kantor',
                      val?.nearestOffice.name ?? '-',
                    ),
                    const Divider(height: 20),
                    _summaryRow(
                      Icons.radar_rounded,
                      'Jarak GPS',
                      val != null
                          ? '${GeoUtils.formatDistance(val.distanceMeters)} (Dalam Radius)'
                          : '-',
                    ),
                    const Divider(height: 20),
                    _summaryRow(
                      Icons.sentiment_very_satisfied_rounded,
                      'Skor Liveness Senyum',
                      '${(_capturedSmileScore * 100).round()}% (Terverifikasi)',
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 12),
            TextField(
              controller: _notesCtrl,
              decoration: const InputDecoration(
                labelText: 'Catatan (Opsional)',
                hintText: 'Contoh: WFO lantai 3',
              ),
            ),
            const SizedBox(height: 20),
            Row(
              children: [
                Expanded(
                  child: OutlinedButton(
                    onPressed: _isSubmitting ? null : _retake,
                    style: OutlinedButton.styleFrom(
                      minimumSize: const Size.fromHeight(50),
                      shape: RoundedRectangleBorder(
                        borderRadius: BorderRadius.circular(12),
                      ),
                    ),
                    child: const Text('Foto Ulang'),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  flex: 2,
                  child: ElevatedButton(
                    onPressed: _isSubmitting ? null : _submit,
                    child: _isSubmitting
                        ? const SizedBox(
                            height: 20,
                            width: 20,
                            child: CircularProgressIndicator(
                              strokeWidth: 2,
                              color: Colors.white,
                            ),
                          )
                        : Text(
                            widget.isClockIn
                                ? 'Kirim Clock In'
                                : 'Kirim Clock Out',
                          ),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _summaryRow(IconData icon, String label, String value) {
    return Row(
      children: [
        Icon(icon, color: AppColors.primary, size: 20),
        const SizedBox(width: 12),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                label,
                style: const TextStyle(fontSize: 12, color: AppColors.textMuted),
              ),
              Text(
                value,
                style: const TextStyle(fontSize: 14, fontWeight: FontWeight.w600),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _FaceOverlayPainter extends CustomPainter {
  final Color borderColor;
  _FaceOverlayPainter({required this.borderColor});

  @override
  void paint(Canvas canvas, Size size) {
    final ovalWidth = size.width * 0.68;
    final ovalHeight = ovalWidth * 1.3;
    final ovalRect = Rect.fromCenter(
      center: Offset(size.width / 2, size.height * 0.40),
      width: ovalWidth,
      height: ovalHeight,
    );

    final bgPath = Path()..addRect(Offset.zero & size);
    final holePath = Path()..addOval(ovalRect);
    final overlayPath = Path.combine(PathOperation.difference, bgPath, holePath);

    canvas.drawPath(
      overlayPath,
      Paint()..color = Colors.black.withValues(alpha: 0.48),
    );

    canvas.drawOval(
      ovalRect,
      Paint()
        ..color = borderColor
        ..style = PaintingStyle.stroke
        ..strokeWidth = 3.5,
    );
  }

  @override
  bool shouldRepaint(covariant _FaceOverlayPainter oldDelegate) =>
      oldDelegate.borderColor != borderColor;
}
