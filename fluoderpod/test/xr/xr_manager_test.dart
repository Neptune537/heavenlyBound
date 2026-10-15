import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';
import 'package:fluoderpod/src/ffi/native_bindings.dart';

void main() {
  group('XrManager Tool Tests', () {
    tearDown(() {
      NativeBindings.clearMockOverrides();
    });

    test('initialize succeeds when native return code is 0', () {
      NativeBindings.setMockOverride('cyan_xr_initialize', () => 0);
      expect(() => XrManager.initialize(), returnsNormally);
    });

    test('initialize throws Exception when native return code is non-zero', () {
      NativeBindings.setMockOverride('cyan_xr_initialize', () => -5);
      expect(
        () => XrManager.initialize(),
        throwsA(isA<Exception>().having(
          (e) => e.toString(),
          'message',
          contains('Failed to initialize XR. Code: -5'),
        )),
      );
    });

    test('setupRendering succeeds when code is 0 and throws on error', () {
      NativeBindings.setMockOverride('cyan_xr_setup_rendering', () => 0);
      expect(() => XrManager.setupRendering(), returnsNormally);

      NativeBindings.setMockOverride('cyan_xr_setup_rendering', () => 12);
      expect(
        () => XrManager.setupRendering(),
        throwsA(isA<Exception>().having(
          (e) => e.toString(),
          'message',
          contains('Failed to setup XR rendering. Code: 12'),
        )),
      );
    });

    test('enableHandTracking toggles tracking and throws on failure', () {
      NativeBindings.setMockOverride('cyan_xr_enable_hand_tracking', () => 0);
      expect(() => XrManager.enableHandTracking(), returnsNormally);

      NativeBindings.setMockOverride('cyan_xr_enable_hand_tracking', () => 3);
      expect(
        () => XrManager.enableHandTracking(),
        throwsA(isA<Exception>().having(
          (e) => e.toString(),
          'message',
          contains('Failed to enable XR hand tracking. Code: 3'),
        )),
      );
    });

    test('enablePassthrough toggles AR passthrough and throws on failure', () {
      NativeBindings.setMockOverride('cyan_xr_enable_passthrough', () => 0);
      expect(() => XrManager.enablePassthrough(), returnsNormally);

      NativeBindings.setMockOverride('cyan_xr_enable_passthrough', () => 99);
      expect(
        () => XrManager.enablePassthrough(),
        throwsA(isA<Exception>().having(
          (e) => e.toString(),
          'message',
          contains('Failed to enable XR passthrough. Code: 99'),
        )),
      );
    });
  });
}
