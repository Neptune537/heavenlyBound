import 'dart:ffi';
import 'dart:io';

// Typedefs for FFI functions
typedef _CyanInitFunc = Int32 Function();
typedef _CyanInit = int Function();

class NativeBindings {
  static final DynamicLibrary _lib = _loadLibrary();

  static DynamicLibrary _loadLibrary() {
    if (Platform.isAndroid) {
      return DynamicLibrary.open('libcyan_native.so');
    }
    // Add fallback for other platforms or testing
    return DynamicLibrary.process();
  }

  // XR functions
  static final _CyanInit _xrInitialize = _lib
      .lookup<NativeFunction<_CyanInitFunc>>('cyan_xr_initialize')
      .asFunction();

  static final _CyanInit _xrSetupRendering = _lib
      .lookup<NativeFunction<_CyanInitFunc>>('cyan_xr_setup_rendering')
      .asFunction();

  static final _CyanInit _xrEnableHandTracking = _lib
      .lookup<NativeFunction<_CyanInitFunc>>('cyan_xr_enable_hand_tracking')
      .asFunction();

  static final _CyanInit _xrEnablePassthrough = _lib
      .lookup<NativeFunction<_CyanInitFunc>>('cyan_xr_enable_passthrough')
      .asFunction();

  // Auto functions
  static final _CyanInit _autoInitialize = _lib
      .lookup<NativeFunction<_CyanInitFunc>>('cyan_auto_initialize')
      .asFunction();

  static final _CyanInit _autoCreateScreen = _lib
      .lookup<NativeFunction<_CyanInitFunc>>('cyan_auto_create_screen')
      .asFunction();

  static final _CyanInit _autoCreateTemplate = _lib
      .lookup<NativeFunction<_CyanInitFunc>>('cyan_auto_create_template')
      .asFunction();

  static final _CyanInit _autoReceiveInput = _lib
      .lookup<NativeFunction<_CyanInitFunc>>('cyan_auto_receive_input')
      .asFunction();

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
