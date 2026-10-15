/// High-level immutable model for Cyan Game Controller state (web/stub platform).
class CyanControllerState {
  final bool isConnected;
  final double leftStickX;
  final double leftStickY;
  final double rightStickX;
  final double rightStickY;
  final double triggerLeft;
  final double triggerRight;
  final int buttonsMask;
  final double batteryPercentage;

  const CyanControllerState({
    this.isConnected = false,
    this.leftStickX = 0.0,
    this.leftStickY = 0.0,
    this.rightStickX = 0.0,
    this.rightStickY = 0.0,
    this.triggerLeft = 0.0,
    this.triggerRight = 0.0,
    this.buttonsMask = 0,
    this.batteryPercentage = 1.0,
  });

  @override
  String toString() =>
      'CyanControllerState(connected: $isConnected, leftStick: ($leftStickX, $leftStickY), battery: ${(batteryPercentage * 100).toStringAsFixed(1)}%)';
}

/// Fallback stub for CyanNativeBindings on platforms where dart:ffi is unavailable (e.g. Flutter Web).
class CyanNativeBindings {
  static CyanNativeBindings? _instance;

  factory CyanNativeBindings(
      {dynamic dylib, bool mockFallback = true, bool? fallbackOnly}) {
    _instance ??= CyanNativeBindings._internal();
    return _instance!;
  }

  CyanNativeBindings.base();

  CyanNativeBindings._internal();

  static void resetInstance() {
    _instance = null;
  }

  final bool isFallbackMode = true;

  // XR Function pointers / delegates
  bool initOpenXR() => true;
  bool startPassthrough() => true;
  bool startHandTracking() => true;
  bool initSpatialAudio() => true;
  double getXrBatteryLevel() => 0.95;
  bool isXrSessionRunning() => true;
  bool shutdownOpenXR() => true;

  // Android Auto Function pointers / delegates
  bool initAndroidAuto() => true;
  bool isCarScreenConnected() => true;
  bool sendCarNavigationEvent(int step) => step >= 0;
  bool shutdownAndroidAuto() => true;

  // Game Controller Function pointers / delegates
  bool initGameController() => true;
  bool readControllerInput() => true;
  bool triggerHapticFeedback() => true;
  bool shutdownGameController() => true;

  CyanControllerState? getControllerState({int controllerId = 0}) {
    return const CyanControllerState(
      isConnected: true,
      leftStickX: 0.0,
      leftStickY: 0.0,
      rightStickX: 0.0,
      rightStickY: 0.0,
      triggerLeft: 0.0,
      triggerRight: 0.0,
      buttonsMask: 0,
      batteryPercentage: 1.0,
    );
  }
}
