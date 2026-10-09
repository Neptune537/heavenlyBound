import 'dart:ffi' as ffi;
import 'dart:io' show Platform;
import 'package:ffi/ffi.dart';

// Public typedefs for FFI function signatures
typedef BoolNativeFunc = ffi.Bool Function();
typedef FloatNativeFunc = ffi.Float Function();
typedef Int32BoolNativeFunc = ffi.Bool Function(ffi.Int32);
typedef GetControllerStateNativeFunc = ffi.Bool Function(ffi.Int32, ffi.Pointer<NativeControllerState>);

typedef BoolDartFunc = bool Function();
typedef FloatDartFunc = double Function();
typedef Int32BoolDartFunc = bool Function(int);
typedef GetControllerStateDartFunc = bool Function(int, ffi.Pointer<NativeControllerState>);

/// Native C-struct representing game controller telemetry.
final class NativeControllerState extends ffi.Struct {
  @ffi.Bool()
  external bool isConnected;

  @ffi.Float()
  external double leftStickX;

  @ffi.Float()
  external double leftStickY;

  @ffi.Float()
  external double rightStickX;

  @ffi.Float()
  external double rightStickY;

  @ffi.Float()
  external double triggerLeft;

  @ffi.Float()
  external double triggerRight;

  @ffi.Uint32()
  external int buttonsMask;

  @ffi.Float()
  external double batteryPercentage;
}

/// High-level immutable model for Cyan Game Controller state.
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

  factory CyanControllerState.fromNative(NativeControllerState native) {
    return CyanControllerState(
      isConnected: native.isConnected,
      leftStickX: native.leftStickX,
      leftStickY: native.leftStickY,
      rightStickX: native.rightStickX,
      rightStickY: native.rightStickY,
      triggerLeft: native.triggerLeft,
      triggerRight: native.triggerRight,
      buttonsMask: native.buttonsMask,
      batteryPercentage: native.batteryPercentage,
    );
  }

  @override
  String toString() =>
      'CyanControllerState(connected: $isConnected, leftStick: ($leftStickX, $leftStickY), battery: ${(batteryPercentage * 100).toStringAsFixed(1)}%)';
}

/// Bridge to native C/Rust functions in `cyan_native_bindings`.
class CyanNativeBindings {
  static CyanNativeBindings? _instance;

  factory CyanNativeBindings({ffi.DynamicLibrary? dylib, bool mockFallback = true}) {
    _instance ??= CyanNativeBindings._internal(dylib: dylib, mockFallback: mockFallback);
    return _instance!;
  }

  /// Reset the singleton instance (useful in tests).
  static void resetInstance() {
    _instance = null;
  }

  final ffi.DynamicLibrary? _dylib;
  final bool isFallbackMode;

  // XR Function pointers / delegates
  late final BoolDartFunc initOpenXR;
  late final BoolDartFunc startPassthrough;
  late final BoolDartFunc startHandTracking;
  late final BoolDartFunc initSpatialAudio;
  late final FloatDartFunc getXrBatteryLevel;
  late final BoolDartFunc isXrSessionRunning;
  late final BoolDartFunc shutdownOpenXR;

  // Android Auto Function pointers / delegates
  late final BoolDartFunc initAndroidAuto;
  late final BoolDartFunc isCarScreenConnected;
  late final Int32BoolDartFunc sendCarNavigationEvent;
  late final BoolDartFunc shutdownAndroidAuto;

  // Game Controller Function pointers / delegates
  late final BoolDartFunc initGameController;
  late final BoolDartFunc readControllerInput;
  late final BoolDartFunc triggerHapticFeedback;
  late final GetControllerStateDartFunc _getControllerState;
  late final BoolDartFunc shutdownGameController;

  CyanNativeBindings._internal({ffi.DynamicLibrary? dylib, bool mockFallback = true})
      : _dylib = dylib ?? _openLibrarySafely(mockFallback),
        isFallbackMode = (dylib == null && _isLibraryUnavailable(mockFallback)) {
    if (_dylib != null) {
      _bindNativeFunctions(_dylib);
    } else {
      _bindMockFunctions();
    }
  }

  static bool _isLibraryUnavailable(bool mockFallback) {
    if (!mockFallback) return false;
    try {
      _openLibrary();
      return false;
    } catch (_) {
      return true;
    }
  }

  static ffi.DynamicLibrary? _openLibrarySafely(bool mockFallback) {
    try {
      return _openLibrary();
    } catch (e) {
      if (mockFallback) {
        return null;
      }
      rethrow;
    }
  }

  static ffi.DynamicLibrary _openLibrary() {
    if (Platform.isLinux) {
      return ffi.DynamicLibrary.open('libcyan_native_bindings.so');
    } else if (Platform.isMacOS) {
      return ffi.DynamicLibrary.open('libcyan_native_bindings.dylib');
    } else if (Platform.isWindows) {
      // Check standard locations or local build directory
      try {
        return ffi.DynamicLibrary.open('cyan_native_bindings.dll');
      } catch (_) {
        return ffi.DynamicLibrary.open('../cyan_native_bindings/target/debug/cyan_native_bindings.dll');
      }
    } else if (Platform.isAndroid) {
      return ffi.DynamicLibrary.open('libcyan_native_bindings.so');
    } else if (Platform.isIOS) {
      return ffi.DynamicLibrary.process();
    } else {
      throw UnsupportedError('Unknown platform: ${Platform.operatingSystem}');
    }
  }

  void _bindNativeFunctions(ffi.DynamicLibrary lib) {
    initOpenXR = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('init_openxr');
    startPassthrough = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('start_passthrough');
    startHandTracking = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('start_hand_tracking');
    initSpatialAudio = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('init_spatial_audio');
    getXrBatteryLevel = lib.lookupFunction<FloatNativeFunc, FloatDartFunc>('get_xr_battery_level');
    isXrSessionRunning = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('is_xr_session_running');
    shutdownOpenXR = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('shutdown_openxr');

    initAndroidAuto = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('init_android_auto');
    isCarScreenConnected = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('is_car_screen_connected');
    sendCarNavigationEvent = lib.lookupFunction<Int32BoolNativeFunc, Int32BoolDartFunc>('send_car_navigation_event');
    shutdownAndroidAuto = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('shutdown_android_auto');

    initGameController = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('init_game_controller');
    readControllerInput = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('read_controller_input');
    triggerHapticFeedback = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('trigger_haptic_feedback');
    _getControllerState = lib.lookupFunction<GetControllerStateNativeFunc, GetControllerStateDartFunc>('get_controller_state');
    shutdownGameController = lib.lookupFunction<BoolNativeFunc, BoolDartFunc>('shutdown_game_controller');
  }

  void _bindMockFunctions() {
    initOpenXR = () => true;
    startPassthrough = () => true;
    startHandTracking = () => true;
    initSpatialAudio = () => true;
    getXrBatteryLevel = () => 0.95;
    isXrSessionRunning = () => true;
    shutdownOpenXR = () => true;

    initAndroidAuto = () => true;
    isCarScreenConnected = () => true;
    sendCarNavigationEvent = (step) => step >= 0;
    shutdownAndroidAuto = () => true;

    initGameController = () => true;
    readControllerInput = () => true;
    triggerHapticFeedback = () => true;
    _getControllerState = (id, ptr) {
      if (ptr == ffi.nullptr || id < 0) return false;
      ptr.ref.isConnected = true;
      ptr.ref.leftStickX = 0.0;
      ptr.ref.leftStickY = 0.0;
      ptr.ref.rightStickX = 0.0;
      ptr.ref.rightStickY = 0.0;
      ptr.ref.triggerLeft = 0.0;
      ptr.ref.triggerRight = 0.0;
      ptr.ref.buttonsMask = 0;
      ptr.ref.batteryPercentage = 1.0;
      return true;
    };
    shutdownGameController = () => true;
  }

  /// High-level method to read controller state without manual pointer management.
  CyanControllerState? getControllerState({int controllerId = 0}) {
    final ptr = calloc<NativeControllerState>();
    try {
      final success = _getControllerState(controllerId, ptr);
      if (success) {
        return CyanControllerState.fromNative(ptr.ref);
      }
      return null;
    } finally {
      calloc.free(ptr);
    }
  }
}
