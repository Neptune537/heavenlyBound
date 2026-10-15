export 'providers.dart';

// Core external dependencies
export 'package:flutter_riverpod/flutter_riverpod.dart';
export 'package:fluorescent_core/fluorescent_core.dart';
export 'package:fluorescent_flame/fluorescent_flame.dart';
export 'package:fluorescent_ecs/fluorescent_ecs.dart';
export 'src/vulkan_stub.dart'
    if (dart.library.io) 'package:fluorescent_vulkan/fluorescent_vulkan.dart';
export 'src/webgpu/webgpu_stub.dart'
    if (dart.library.js_interop) 'package:fluorescent_webgpu/fluorescent_webgpu.dart';
export 'package:fluorescent_fluorite/fluorescent_fluorite.dart';
export 'src/metal_stub.dart'
    if (dart.library.io) 'package:fluorescent_metal/fluorescent_metal.dart';

// State management & Riverpod providers
export 'src/state/cyan_state.dart';
export 'src/network/cyan_identity.dart';
export 'src/network/cyan_transport.dart';
export 'src/network/cyan_node_client.dart';
export 'src/network/cyan_p2p_link.dart';
export 'src/world/knight_world.dart';

// Export XR and Auto APIs
export 'src/xr/xr_manager.dart';
export 'src/auto/auto_manager.dart';

// Native FFI Bindings
export 'src/ffi/cyan_native_bindings.dart';
// export 'src/ffi/native_bindings.dart';

// Unified UI Layout & Tactical HUD
export 'src/ui/dashboard_layout.dart';
export 'src/ui/cyan_globe.dart';
export 'src/ui/fluorite_menu.dart';
export 'src/ui/tactical_hud.dart';
export 'src/ui/crt_phosphor_scanlines.dart';
export 'src/ui/fluoderpod_fallback_view.dart';

// Entity Ingestion & Flight Telemetry
export 'src/entity/shared_entity.dart';

// ATAK Global Config
export 'src/atak_map_config.dart';

// Fluonder Planetary Simulation Foundation & Coordinates
export 'src/fluonder/fluonder_coordinates.dart';
export 'src/fluonder/fluonder_astronomy.dart';
export 'src/fluonder/fluonder_engine.dart';
export 'src/fluonder/fluonder_globe.dart';
export 'src/fluonder/geojson_parser.dart';
export 'src/fluonder/natural_earth_data.dart';
export 'src/fluonder/fluonder_vector_map.dart';

