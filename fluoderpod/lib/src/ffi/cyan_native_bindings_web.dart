export 'cyan_native_bindings_stub.dart';
import 'cyan_native_bindings_stub.dart' as stub;

class CyanNativeBindings extends stub.CyanNativeBindings {
  static CyanNativeBindings? _instance;

  factory CyanNativeBindings(
      {dynamic dylib, bool mockFallback = true, bool? fallbackOnly}) {
    _instance ??= CyanNativeBindings._internal();
    return _instance!;
  }

  CyanNativeBindings._internal() : super.base();

  // You can interop with JS Web APIs here using `dart:js_interop` if needed,
  // but for now we rely on the stub methods because it's a fallback on web.
}
