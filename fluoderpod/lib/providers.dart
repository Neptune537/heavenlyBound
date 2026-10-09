// Export core external dependencies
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

// Export Cyan Network Riverpod state & providers
export 'src/state/cyan_state.dart';
