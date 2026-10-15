class NativeBindings {
  static final Map<String, int Function()> _mockOverrides = {};

  static void setMockOverride(String symbol, int Function() response) {
    _mockOverrides[symbol] = response;
  }

  static void clearMockOverrides() {
    _mockOverrides.clear();
  }

  static int _invoke(String symbol, int defaultValue) {
    if (_mockOverrides.containsKey(symbol)) {
      return _mockOverrides[symbol]!();
    }
    return defaultValue;
  }

  static int xrInitialize() => _invoke('cyan_xr_initialize', 0);
  static int xrSetupRendering() => _invoke('cyan_xr_setup_rendering', 0);
  static int xrEnableHandTracking() => _invoke('cyan_xr_enable_hand_tracking', 0);
  static int xrEnablePassthrough() => _invoke('cyan_xr_enable_passthrough', 0);

  static int autoInitialize() => _invoke('cyan_auto_initialize', 0);
  static int autoCreateScreen() => _invoke('cyan_auto_create_screen', 0);
  static int autoCreateTemplate() => _invoke('cyan_auto_create_template', 0);
  static int autoReceiveInput() => _invoke('cyan_auto_receive_input', 0);
}
