import 'dart:async';

/// Interface for interacting with the Fluorescent WebGPU JavaScript bridge.
/// Stub implementation for non-web platforms.
class FluorescentWebGPU {
  static const String canvasElementId = 'fluorescent-webgpu-canvas';

  /// Initializes the WebGPU bridge on the given canvas ID.
  /// On non-web platforms, returns false.
  static Future<bool> initCanvas(String canvasId) async {
    return false;
  }
}
