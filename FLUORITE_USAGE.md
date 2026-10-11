# Fluorite Usage in Seraphim Unbound

Fluorite is the core 3D native rendering and physics engine ecosystem powering **Seraphim Unbound**. It handles real-time oriental martial arts action combat, kinetic armor chassis rigging, combat stance animations, and high-performance physics natively within the cross-platform Flutter framework.

The integration of Fluorite spans across three main layers:

## 1. Rust Native Engine (`fluorite_core`)
The backend and simulation state rely strictly on Rust. The `fluorite_core` package is the core native engine which includes:
- **Sparse-Set ECS**: An Entity Component System for high-performance game logic.
- **Rapier3D**: Physics engine for 3D collisions and interactions.
- **Sabine RT60**: Ray-traced acoustics.
- **Large World Coords**: Precision spatial tracking.
Simulation state is synced to the Flutter UI layer using Riverpod providers from `fluoderpod_render`.

## 2. C++ ECS Core & Google Filament Pipeline
For the Stage 2 Flutter PWA Mobile Dashboard, Fluorite leverages a native C++ ECS core (`fluorite_ecs_core.cpp`) alongside the Google Filament PBR pipeline:
- **Kinetic Bone Rigging & Stance Interpolation**: Modifies equipped Super Sentai / Power Ranger armor chassis and handles real-time animations for 5 distinct combat stances (*Seraph Ascent*, *Void Stalker*, *Kinetic Bulwark*, *Sentai Striker*, *Celestial Overdrive*).
- **WebAssembly / FFI Native Bridge**: Embedded directly in Dart to deliver WebGL 60 FPS performance in PWA and Native shells.

## 3. Flutter Integration Layer (`FluoriteView`)
Fluorite is surfaced to the end-user via custom Flutter widgets and state providers:
- **`FluoriteView` (`fluorite_view.dart`)**: A high-performance interactive canvas widget. It allows players to inspect their 3D character models natively in the UI. Players can orbit the camera, zoom, and toggle elemental gem sockets or kinetic armor pieces (Helm, Pauldrons, Cuirass, Gauntlets, WingRig).
- **`Fluorite3dProvider` (`fluorite_3d_provider.dart`)**: The Dart state controller that manipulates the 3D chassis orbit, stance, and mesh toggles.
- **`fluorescent_fluorite` Package**: The Dart bridge layer dispatching marshaled input packets to the native Fluorite simulation tick queue and providing reactive state hubs (`FluoriteStateHub`) to the Flutter UI.

## Summary
By combining Rust for physics and simulation, C++ for skeletal rigging, Google Filament for PBR rendering, and a robust FFI/WASM bridge to Dart, Fluorite provides the AAA visual quality and high-octane 3D action necessary for the MMORPG dashboard, while maintaining pixel-perfect parity across Web, Android, iOS, and PC.
