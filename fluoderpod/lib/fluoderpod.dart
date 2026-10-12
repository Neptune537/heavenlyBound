export 'providers.dart';

// Core dependencies
export 'package:flutter_riverpod/flutter_riverpod.dart';
export 'package:fluorescent_core/fluorescent_core.dart';
export 'package:fluorescent_flame/fluorescent_flame.dart';
export 'package:fluorescent_ecs/fluorescent_ecs.dart';
export 'src/vulkan_stub.dart'
    if (dart.library.io) 'package:fluorescent_vulkan/fluorescent_vulkan.dart';
export 'src/webgpu/webgpu_stub.dart'
    if (dart.library.js_interop) 'package:fluorescent_webgpu/fluorescent_webgpu.dart';
export 'package:fluorescent_fluorite/fluorescent_fluorite.dart';
export 'package:fluorescent_metal/fluorescent_metal.dart' hide Calculator;

// State management & Riverpod providers
export 'src/state/cyan_state.dart';

// Native FFI Bindings
export 'src/ffi/cyan_native_bindings.dart';

// Unified UI Layout & Tactical HUD
export 'src/ui/dashboard_layout.dart';
export 'src/ui/cyan_globe.dart';
export 'src/ui/fluorite_menu.dart';
export 'src/ui/tactical_hud.dart';
export 'src/ui/crt_phosphor_scanlines.dart';
export 'src/entity/shared_entity.dart';
