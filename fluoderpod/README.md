# Cyan Network SDK (`fluoderpod`)

This is the dedicated unified front-end client SDK for the Cyan Network.

## Description

`fluoderpod` is the unified, single SDK foundation wrapping up the entire Cyan Network project. It consolidates separate packages and acts as a dependency aggregator exporting packages from the external `fluoridian` and `fluorescent` repositories. It serves as a bridge for a unified dashboard layout, immersive 3D views (globe views), tactical HUD overlays, state management (Riverpod 3.x), and native Rust FFI bindings for advanced capabilities (XR/VR, Android Auto, Game Controllers).

## Features

* **Exposes the complete suite of `Fluorescent` packages**:
  * `fluorescent_core`
  * `fluorescent_flame`
  * `fluorescent_ecs`
  * `fluorescent_vulkan`
  * `fluorescent_webgpu` (with graceful VM/non-web conditional export)
  * `fluorescent_fluorite`
  * `fluorescent_metal`
* **Exposes `fluoridian` backend packages**.
* **Decentralized Riverpod 3.x State Management**:
  * `cyanNetworkProvider`: Live mesh connection status, average latency tracking, active node selection, and synchronization metrics.
  * `cyanHardwareProvider`: Real-time telemetry monitoring for XR headsets, automotive head-unit links, and gamepad controllers.
* **Unified UI & Tactical HUD System**:
  * `CyanDashboard`: Multi-mode dashboard supporting `Overview`, `Immersive`, and `Tactical` viewpoints with pinch-to-zoom transitions.
  * `CyanGlobeOverview`: Interactive pan-to-rotate globe with pulsing geographical relay node markers.
  * `CyanTacticalHud`: Fluorite AAA visor framing, dynamic reticle, telemetry header, and subsystem status chips.
  * `FluoritePopupMenu`: Responsive menu overlay adhering to Fluorite AAA design standards with customizable callbacks.
* **Native Rust FFI Bindings (`cyan_native_bindings`)**:
  * OpenXR (session lifecycle, passthrough, hand tracking, 3D spatial audio, battery queries).
  * Android Auto (Car App Library bindings, display screen state, navigation events).
  * Game Controller (initialization, input polling, haptic feedback, structured `CyanControllerState` telemetry).
  * Built-in safe fallback mode for non-native/test environments.

## Prerequisites

- Flutter SDK (>=1.17.0)
- Dart SDK (^3.5.0)
- Rust toolchain (optional, for compiling `cyan_native_bindings` cdylib)

## Usage

To use `fluoderpod`, add it to your `pubspec.yaml`:

```yaml
dependencies:
  fluoderpod:
    path: path/to/fluoderpod
  flutter_riverpod: ^3.4.3
```

And import it in your Dart code:

```dart
import 'package:flutter/material.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  runApp(
    const ProviderScope(
      child: MaterialApp(
        home: CyanDashboard(
          globeWidget: CyanGlobeOverview(),
          immersiveAppWidget: CyanImmersiveView(),
        ),
      ),
    ),
  );
}
```

### Accessing State & Native Telemetry

```dart
// Read network state
final network = ref.watch(cyanNetworkProvider);
print('Connected node: ${network.selectedNodeId}, Latency: ${network.averageLatencyMs}ms');

// Access native hardware bindings
final hardware = ref.watch(cyanHardwareProvider);
print('XR Battery: ${(hardware.xrBattery * 100)}%');

// Send car navigation event or trigger haptic rumble
ref.read(cyanHardwareProvider.notifier).triggerHapticFeedback();
ref.read(cyanHardwareProvider.notifier).sendCarNavStep(1);
```

## Running Tests

```bash
# Run Dart/Flutter unit and widget tests
flutter test

# Run Rust FFI tests
cd cyan_native_bindings
cargo test
```
