import 'dart:io';
import 'dart:math' as math;
import 'dart:typed_data';
import 'package:flutter_test/flutter_test.dart';
import 'package:game_ui/fluoropod/bridge.dart';

void main() {
  group('Milestone 4 - FluoriteBridge FFI & C-ABI Verification', () {
    late FluoriteBridge bridge;

    setUpAll(() {
      bridge = FluoriteBridge.instance;
    });

    test('FluoriteBridge successfully discovers fluorite_core.dll or candidate binary', () {
      expect(bridge.isAvailable, isTrue, reason: 'fluorite_core.dll must be resolved across runner/package/target paths');
      expect(bridge.loadedLibraryPath, isNotNull);
      print('[FluoriteBridge Test] Bound to dynamic library: ${bridge.loadedLibraryPath}');
    });

    test('fluorite_init initializes offscreen buffer with code 0 and is idempotent', () {
      if (!bridge.isAvailable) return;
      final res1 = bridge.initialize(1280, 720);
      expect(res1, 0, reason: 'fluorite_init must succeed for 1280x720');
      expect(bridge.isInitialized, isTrue);

      final res2 = bridge.initialize(1280, 720);
      expect(res2, 0, reason: 'fluorite_init must be idempotent');
    });

    test('fluorite_load_model successfully loads CorPrince.glb from disk', () {
      if (!bridge.isAvailable) return;

      final candidates = [
        'assets/models/CorPrince.glb',
        '../../assets/models/CorPrince.glb',
        '../../../assets/models/CorPrince.glb',
        'C:/Users/blue-/projects/my_fluorescent_game/assets/models/CorPrince.glb',
      ];

      String? validPath;
      for (final c in candidates) {
        if (File(c).existsSync()) {
          validPath = File(c).absolute.path;
          break;
        }
      }

      expect(validPath, isNotNull, reason: 'CorPrince.glb model file must exist');
      final loadRes = bridge.loadModel(validPath!);
      expect(loadRes, 0, reason: 'fluorite_load_model should return 0 on valid glTF');
    });

    test('fluorite_load_model_bytes loads glTF binary from memory buffer', () {
      if (!bridge.isAvailable) return;

      final candidates = [
        'assets/models/CorPrince.glb',
        '../../assets/models/CorPrince.glb',
        '../../../assets/models/CorPrince.glb',
        'C:/Users/blue-/projects/my_fluorescent_game/assets/models/CorPrince.glb',
      ];

      File? modelFile;
      for (final c in candidates) {
        if (File(c).existsSync()) {
          modelFile = File(c);
          break;
        }
      }

      if (modelFile != null) {
        final bytes = modelFile.readAsBytesSync();
        final res = bridge.loadModelBytes(bytes);
        expect(res, 0, reason: 'fluorite_load_model_bytes should return 0 for CorPrince.glb bytes');
      }
    });

    test('fluorite_set_camera handles degrees, radians, and boundary clamps safely', () {
      if (!bridge.isAvailable) return;

      // Degree camera update
      expect(() => bridge.setCamera(yawDegrees: 180.0, pitchDegrees: 45.0, altitude: 25.0, fovDegrees: 75.0), returnsNormally);

      // Radian camera update
      expect(() => bridge.setCameraRadians(yawRad: math.pi, pitchRad: 0.5, altitude: 30.0, fovRad: 1.15), returnsNormally);

      // Singularities and extremes
      expect(() => bridge.setCamera(yawDegrees: 720.0, pitchDegrees: 120.0, altitude: -15.0, fovDegrees: 250.0), returnsNormally);
      expect(() => bridge.setCamera(yawDegrees: double.nan, pitchDegrees: double.infinity, altitude: double.nan), returnsNormally);
    });

    test('fluorite_set_weather handles type clamping and parameter normalization safely', () {
      if (!bridge.isAvailable) return;

      // Valid types
      for (final type in FluoriteWeatherType.values) {
        expect(() => bridge.setWeather(weatherType: type.value, intensity: 0.5, windSpeed: 20.0), returnsNormally);
      }

      // Out of bounds fallbacks
      expect(() => bridge.setWeather(weatherType: -1, intensity: -2.0, windSpeed: -5000.0), returnsNormally);
      expect(() => bridge.setWeather(weatherType: 99, intensity: 5.0, windSpeed: 5000.0), returnsNormally);
    });

    test('fluorite_render_frame renders 1280x720 RGBA frame into native buffer', () {
      if (!bridge.isAvailable) return;

      final res = bridge.renderFrame(width: 1280, height: 720);
      expect(res, 0, reason: 'fluorite_render_frame must succeed');

      final frameBytes = bridge.currentFrameBytes;
      expect(frameBytes, isNotNull);
      expect(frameBytes!.length, greaterThanOrEqualTo(1280 * 720 * 4));

      final directBytes = bridge.renderFrameToBytes(640, 360);
      expect(directBytes, isNotNull);
      expect(directBytes!.length, 640 * 360 * 4);
    });

    test('fluorite_poll_telemetry returns valid packet and matches commanded altitude', () {
      if (!bridge.isAvailable) return;

      // Drain any older packets from earlier render calls (ring capacity is 256)
      for (int i = 0; i < 256; i++) {
        bridge.pollTelemetry();
      }

      const targetAlt = 42.5;
      bridge.setCamera(yawDegrees: 90.0, pitchDegrees: 0.0, altitude: targetAlt, fovDegrees: 60.0);
      bridge.renderFrame(width: 320, height: 240);

      final packet = bridge.pollTelemetry();
      expect(packet, isNotNull);
      expect(packet!.cameraAltitude, closeTo(targetAlt, 0.01));
      expect(packet.frameId, greaterThan(0));
    });

    test('fluorite_shutdown performs safe release and is idempotent', () {
      if (!bridge.isAvailable) return;

      expect(() => bridge.shutdown(), returnsNormally);
      expect(bridge.isInitialized, isFalse);

      // Safe repeated call
      expect(() => bridge.shutdown(), returnsNormally);

      // Re-initialization
      final reinit = bridge.initialize(640, 480);
      expect(reinit, 0);
      expect(bridge.isInitialized, isTrue);
    });
  });
}
