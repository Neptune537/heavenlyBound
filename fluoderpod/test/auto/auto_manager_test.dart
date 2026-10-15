import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';
import 'package:fluoderpod/src/ffi/native_bindings.dart';

void main() {
  group('AutoManager Tool Tests', () {
    tearDown(() {
      NativeBindings.clearMockOverrides();
    });

    test('initialize succeeds when native return code is 0', () {
      NativeBindings.setMockOverride('cyan_auto_initialize', () => 0);
      expect(() => AutoManager.initialize(), returnsNormally);
    });

    test('initialize throws Exception when native return code is non-zero', () {
      NativeBindings.setMockOverride('cyan_auto_initialize', () => -1);
      expect(
        () => AutoManager.initialize(),
        throwsA(isA<Exception>().having(
          (e) => e.toString(),
          'message',
          contains('Failed to initialize Android Auto. Code: -1'),
        )),
      );
    });

    test('createScreen returns native integer handle', () {
      NativeBindings.setMockOverride('cyan_auto_create_screen', () => 42);
      expect(AutoManager.createScreen(), equals(42));
    });

    test('createTemplate returns native template identifier', () {
      NativeBindings.setMockOverride('cyan_auto_create_template', () => 101);
      expect(AutoManager.createTemplate(), equals(101));
    });

    test('receiveInput queries native input state code', () {
      NativeBindings.setMockOverride('cyan_auto_receive_input', () => 7);
      expect(AutoManager.receiveInput(), equals(7));
    });
  });
}
