# Seraphim Unbound // Stage 2: Flutter PWA Mobile Dashboard

The cross-platform Progressive Web Application (PWA) client shell for the *Seraphim Unbound* (*HeavenlyBound*) ecosystem, integrating native 3D character/chassis rigging via Google's Filament renderer, local multi-observer pass-and-play mechanics, encrypted SQLite offline caching, and Google Authentication with JWT Bearer handshakes.

---

## 🏗️ Architectural Topology

```text
[Flutter PWA / Jaspr Web Shell]
        │
        ├─► [Google Auth (Firebase SSO / JWT Handshake with Multi-Tenant UUIDs)]
        ├─► [Fluorite 3D View Widget (C++ ECS Core + Filament PBR Pipeline)]
        ├─► [Live Multi-Observer Pass-and-Play (Dual Terminal A/B Split-Screen)]
        ├─► [Tech Club Management Hub (Academy Glitches, Band Scheduling)]
        ├─► [Persistent WebSocket Sync (WSS Client + Heartbeat + Auto-Reconnect)]
        └─► [Encrypted Local SQLite Cache (SQLCipher / AES-256 for Grimoires & Profiles)]
```

---

## 📦 Directory Structure

```text
stage2_flutter_pwa/
├── pubspec.yaml                 # Dependencies (Provider, Jaspr, SQLite/SQLCipher, WebSockets, Firebase Auth)
├── firestore.rules              # Multi-tenant BOLA prevention security rules
├── web/
│   ├── index.html               # PWA shell with Filament WebGL canvas mounting hooks
│   ├── manifest.json            # PWA manifest with celestial cyberpunk theme
│   ├── jaspr_bridge.js          # High-performance DOM mapping & Jaspr web component bridge
│   └── styles.css               # Celestial cyberpunk UI styling & loader
├── lib/
│   ├── main.dart                # App entry point, MultiProvider configuration, and Auth gate
│   ├── core/
│   │   ├── constants/
│   │   │   └── app_constants.dart    # Cyberpunk palette, API endpoints, DC rules
│   │   ├── security/
│   │   │   ├── auth_service.dart       # Firebase Auth, Google SSO & JWT token management
│   │   │   └── encryption_service.dart # AES-256 / Secure storage key generation
│   │   └── network/
│   │       ├── api_client.dart         # Authenticated HTTP client with Bearer injection & rate limiting
│   │       └── websocket_client.dart   # Persistent WSS client with automatic SQLite fallback
│   ├── data/
│   │   ├── models/
│   │   │   ├── seraphim_schema.dart    # Strict JSON contract parity with Stage 1 & Stage 3
│   │   │   ├── operator_profile.dart   # Dual-operator pass-and-play credentials
│   │   │   ├── narrative_chapter.dart  # Encrypted grimoire chapters & dialogue trees
│   │   │   └── chassis_config.dart     # Super Sentai kinetic armor chassis & combat stances
│   │   └── local/
│   │       └── encrypted_sqlite_db.dart # Encrypted SQLite database & offline mutation queue
│   ├── providers/
│   │   ├── auth_provider.dart          # Operative authentication state
│   │   ├── terminal_provider.dart      # Dual-terminal simultaneous prompt arbitration & LIFO combo
│   │   ├── narrative_provider.dart     # Grimoire chapter reader & dialogue navigation
│   │   └── fluorite_3d_provider.dart   # 3D chassis orbit, stance, and mesh toggles
│   ├── widgets/
│   │   ├── fluorite_view.dart          # Native Fluorite 3D inspection widget
│   │   ├── observer_terminal.dart      # Tablet/foldable dual split-screen pass-and-play terminal
│   │   ├── tech_club_hub.dart          # Academy glitch tracker & band rehearsal manager
│   │   ├── grimoire_reader.dart        # Encrypted offline narrative reader
│   │   └── cyber_controls.dart         # Cyberpunk cards, neon buttons, and HUD controls
│   └── screens/
│       ├── dashboard_screen.dart       # Responsive adaptive layout (Tablet split vs Mobile tabs)
│       └── auth_screen.dart            # Google SSO & operative neural link terminal
└── native/
    ├── CMakeLists.txt                  # C++ build definition for Fluorite ECS shared library
    └── fluorite_ecs_core.cpp           # C++ ECS core handling kinetic bone rigging & stance interpolation
```

---

## ⚡ Core Features & Capabilities

### 1. Fluorite 3D View Widget (`fluorite_view.dart`)
- **Native Layout Integration:** Embeds directly into the Dart layout tree as a high-performance widget.
- **Filament & C++ ECS Bridge:** Connects to native `fluorite_ecs_core.cpp` via Dart FFI and WebAssembly bindings.
- **Interactive Rigging & Stances:** Supports real-time camera orbiting, zoom scaling, kinetic armor piece toggling (Helm, Pauldrons, Cuirass, Gauntlets, WingRig), and 5 distinct combat stances (*Seraph Ascent*, *Void Stalker*, *Kinetic Bulwark*, *Sentai Striker*, *Celestial Overdrive*).

### 2. Live Multi-Observer Pass-and-Play (`observer_terminal.dart`)
- **Tablet / Foldable Dual-Split:** Automatically splits into **Observer Terminal A** and **Observer Terminal B** side-by-side on wide screens, or vertically on smartphones.
- **Simultaneous Prompts:** Allows two local operators (e.g. band members) to register individual operator IDs, input simultaneous tactical commands, and fire them in parallel.
- **Cooperative LIFO Chain:** Resolves combined $d20$ rolls into stacked synergy maneuvers with critical resonance multipliers.

### 3. Encrypted SQLite Storage & Offline Resilience (`encrypted_sqlite_db.dart`)
- **SQLCipher / SecureStorage Encryption:** Grimoires and daily narrative trees are encrypted before committing to disk.
- **Offline Mutation Queue:** If network drops or WebSocket disconnects, actions are preserved in SQLite and automatically flushed upon reconnection.

### 4. Security & Multi-Tenant Data Isolation
- **JWT Injection:** All HTTP requests inject `Authorization: Bearer <JWT>` and `X-Tenant-UUID: <uuid>`.
- **BOLA Prevention:** Firestore rules guarantee operatives can only access and modify telemetry matching their authenticated UUID.

---

## 🚀 Building and Running

### Prerequisites
- Flutter SDK `>=3.10.0`
- Dart SDK `>=3.0.0`
- CMake `>=3.14` (for compiling native C++ ECS core)

### Run Web / PWA Locally
```bash
cd stage2_flutter_pwa
flutter pub get
flutter run -d chrome
```

### Build Production PWA
```bash
flutter build web --pwa-strategy=offline-first --release
```
The compiled PWA artifacts will be in `build/web/`, ready for deployment to Firebase Hosting, Cloudflare Pages, or GitHub Pages.
