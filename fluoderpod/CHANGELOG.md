## 0.1.0

* **Dependency Upgrades**:
  * Upgraded `flutter_riverpod` to `^3.4.3` adopting the modern `Notifier` and `NotifierProvider` state architecture.
  * Added direct dependency on `ffi: ^2.2.0`.
  * Added conditional export for `fluorescent_webgpu` to support non-web/VM platforms cleanly.
* **Expanded Native Rust & Dart FFI (`cyan_native_bindings`)**:
  * Added spatial audio initialization (`init_spatial_audio`), session query (`is_xr_session_running`), battery query (`get_xr_battery_level`), and cleanup (`shutdown_openxr`).
  * Added automotive display query (`is_car_screen_connected`), navigation event dispatching (`send_car_navigation_event`), and cleanup (`shutdown_android_auto`).
  * Added controller telemetry struct (`NativeControllerState` / `CyanControllerState`) with button masks, thumbstick coordinates, and triggers (`get_controller_state`, `shutdown_game_controller`).
  * Implemented safe fallback mode for non-native/dev environments preventing missing library crashes.
* **Cyan Riverpod State Management**:
  * Implemented `CyanNetworkNotifier` & `cyanNetworkProvider` for node selection, latency metrics, and network sync tracking.
  * Implemented `CyanHardwareNotifier` & `cyanHardwareProvider` for live XR, Automotive, and Controller telemetry.
* **UI & Fluorite Enhancements**:
  * Added `CyanTacticalHud` featuring dynamic reticle, telemetry header, and visor framing.
  * Added interactive pan-to-rotate globe controls and pulsing node markers in `CyanGlobeOverview`.
  * Updated `CyanDashboard` with multi-mode navigation (`Overview`, `Immersive`, `Tactical`) and quick HUD toggle.
  * Enhanced `FluoritePopupMenu` with action callbacks, responsive layout, and ink splash support.
  * Fixed all Flutter/Dart analysis deprecations (`withOpacity` -> `withValues`, super parameters, private types in public APIs).

## 0.0.1

* Initial release of the `fluoderpod` package.
* Unifies SDK components for Cyan Network.
* Exports `Fluorescent` and `fluoridian` packages.
* Provides basic dashboard UI, globe overview, and fluorite menus.
* Sets up Dart FFI for native Rust bindings (XR/VR, Android Auto).