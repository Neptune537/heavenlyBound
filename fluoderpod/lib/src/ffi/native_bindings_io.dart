import 'dart:ffi';
import 'dart:io';

// Typedefs for FFI functions
typedef _CyanInitFunc = Int32 Function();
typedef _CyanInit = int Function();

class NativeBindings {
  static final DynamicLibrary? _lib = _loadLibrary();
  static final Map<String, int Function()> _mockOverrides = {};

  static DynamicLibrary? _loadLibrary() {
    try {
      if (Platform.isAndroid) {
        return DynamicLibrary.open('libcyan_native.so');
      }
      return DynamicLibrary.process();
    } catch (_) {
      return null;
    }
  }

  static _CyanInit _bind(String symbol, int Function() fallback) {
    return () {
      if (_mockOverrides.containsKey(symbol)) {
        return _mockOverrides[symbol]!();
      }
      final lib = _lib;
      if (lib != null) {
        try {
          if (lib.providesSymbol(symbol)) {
            return lib.lookup<NativeFunction<_CyanInitFunc>>(symbol).asFunction<_CyanInit>()();
          }
        } catch (_) {}
      }
      return fallback();
    };
  }

  /// Sets an override response for testing.
  static void setMockOverride(String symbol, int Function() response) {
    _mockOverrides[symbol] = response;
  }

  /// Clears any configured test overrides.
  static void clearMockOverrides() {
    _mockOverrides.clear();
  }

  // XR functions
  static final _CyanInit _xrInitialize = _bind('cyan_xr_initialize', () => 0);
  static final _CyanInit _xrSetupRendering = _bind('cyan_xr_setup_rendering', () => 0);
  static final _CyanInit _xrEnableHandTracking = _bind('cyan_xr_enable_hand_tracking', () => 0);
  static final _CyanInit _xrEnablePassthrough = _bind('cyan_xr_enable_passthrough', () => 0);

  // Auto functions
  static final _CyanInit _autoInitialize = _bind('cyan_auto_initialize', () => 0);
  static final _CyanInit _autoCreateScreen = _bind('cyan_auto_create_screen', () => 0);
  static final _CyanInit _autoCreateTemplate = _bind('cyan_auto_create_template', () => 0);
  static final _CyanInit _autoReceiveInput = _bind('cyan_auto_receive_input', () => 0);

  // Public wrappers
  static int xrInitialize() => _xrInitialize();
  static int xrSetupRendering() => _xrSetupRendering();
  static int xrEnableHandTracking() => _xrEnableHandTracking();
  static int xrEnablePassthrough() => _xrEnablePassthrough();

  static int autoInitialize() => _autoInitialize();
  static int autoCreateScreen() => _autoCreateScreen();
  static int autoCreateTemplate() => _autoCreateTemplate();
  static int autoReceiveInput() => _autoReceiveInput();
}
