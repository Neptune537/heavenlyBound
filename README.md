# My Fluorescent Game

This repository contains a scaffold for a game built on the **Fluoridian** Rust core and the **Fluorescent** Flutter UI engine.

## Repository Layout
```
my_fluorescent_game/
├─ fluorite_core/          # Rust engine
│   ├─ Cargo.toml
│   ├─ src/
│   │   ├─ lib.rs
│   │   └─ weather_manager.rs
│   └─ shaders/
│       ├─ sky.vert
│       ├─ sky.frag
│       ├─ terrain.vert
│       ├─ terrain.frag
│       ├─ precipitation.vert
│       └─ precipitation.frag
├─ fluorescent/            # Flutter UI monorepo (managed by melos)
│   ├─ melos.yaml
│   └─ packages/
│       └─ game_ui/
│           ├─ pubspec.yaml
│           └─ lib/
│               └─ main.dart
└─ README.md               # This file
```

## Building the Rust Core
```bash
cd fluorite_core
cargo build --release
```
This will compile the Rust engine and produce a library/executable in `target/release`.

## Setting Up the Flutter UI
Make sure you have **Flutter** installed (>=3.10) and **Melos** (`dart pub global activate melos`).
```bash
cd ../fluorescent
melos bootstrap   # Installs all package dependencies
flutter run        # Run the `game_ui` package on a connected device or emulator
```
The Flutter UI currently displays a placeholder screen.

## Next Steps
- Implement the Vulkan rendering pipeline in `fluorite_core`.
- Flesh out the `WeatherManager` to drive sky, terrain, and precipitation shaders.
- Expand the Flutter UI with actual game scenes and connect it to the Rust core via FFI or platform channels.

---
*Scaffold generated on 2026-09-26.*
