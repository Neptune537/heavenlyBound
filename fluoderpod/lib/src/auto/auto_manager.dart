import '../ffi/native_bindings.dart';

/// Manages Android Auto communication and lifecycle for the Cyan network.
class AutoManager {
  /// Initializes the Android Auto bindings.
  static void initialize() {
    final result = NativeBindings.autoInitialize();
    if (result != 0) {
      throw Exception('Failed to initialize Android Auto. Code: $result');
    }
  }

  static int createScreen() => NativeBindings.autoCreateScreen();
  static int createTemplate() => NativeBindings.autoCreateTemplate();
  static int receiveInput() => NativeBindings.autoReceiveInput();
}
