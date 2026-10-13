import '../ffi/native_bindings.dart';

/// Manages the XR lifecycle and input for the Cyan network.
class XrManager {
  /// Initializes the OpenXR environment.
  static void initialize() {
    final result = NativeBindings.xrInitialize();
    if (result != 0) {
      throw Exception('Failed to initialize XR. Code: $result');
    }
  }

  /// Sets up stereoscopic rendering.
  static void setupRendering() {
    final result = NativeBindings.xrSetupRendering();
    if (result != 0) {
      throw Exception('Failed to setup XR rendering. Code: $result');
    }
  }

  /// Enables hand tracking via OpenXR.
  static void enableHandTracking() {
    final result = NativeBindings.xrEnableHandTracking();
    if (result != 0) {
      throw Exception('Failed to enable XR hand tracking. Code: $result');
    }
  }

  /// Enables AR passthrough capabilities.
  static void enablePassthrough() {
    final result = NativeBindings.xrEnablePassthrough();
    if (result != 0) {
      throw Exception('Failed to enable XR passthrough. Code: $result');
    }
  }
}
