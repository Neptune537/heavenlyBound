---
name: Cyberpunk Neon Grid Generator
colors:
  surface: '#0f131c'
  surface-dim: '#0f131c'
  surface-bright: '#353942'
  surface-container-lowest: '#0a0e16'
  surface-container-low: '#181c24'
  surface-container: '#1c2028'
  surface-container-high: '#262a33'
  surface-container-highest: '#31353e'
  on-surface: '#dfe2ee'
  on-surface-variant: '#b9cacb'
  inverse-surface: '#dfe2ee'
  inverse-on-surface: '#2c3039'
  outline: '#849495'
  outline-variant: '#3b494b'
  surface-tint: '#00dbe9'
  primary: '#dbfcff'
  on-primary: '#00363a'
  primary-container: '#00f0ff'
  on-primary-container: '#006970'
  inverse-primary: '#006970'
  secondary: '#fbabff'
  on-secondary: '#580065'
  secondary-container: '#ae05c6'
  on-secondary-container: '#ffd8fd'
  tertiary: '#fdf2ff'
  on-tertiary: '#490080'
  tertiary-container: '#eacfff'
  on-tertiary-container: '#842bd2'
  error: '#ffb4ab'
  on-error: '#690005'
  error-container: '#93000a'
  on-error-container: '#ffdad6'
  primary-fixed: '#7df4ff'
  primary-fixed-dim: '#00dbe9'
  on-primary-fixed: '#002022'
  on-primary-fixed-variant: '#004f54'
  secondary-fixed: '#ffd6fd'
  secondary-fixed-dim: '#fbabff'
  on-secondary-fixed: '#36003e'
  on-secondary-fixed-variant: '#7c008e'
  tertiary-fixed: '#f0dbff'
  tertiary-fixed-dim: '#ddb7ff'
  on-tertiary-fixed: '#2c0051'
  on-tertiary-fixed-variant: '#6900b3'
  background: '#0f131c'
  on-background: '#dfe2ee'
  surface-variant: '#31353e'
typography:
  display-hero:
    fontFamily: Space Grotesk
    fontSize: 48px
    fontWeight: '700'
    lineHeight: 56px
    letterSpacing: -0.03em
  display-hero-mobile:
    fontFamily: Space Grotesk
    fontSize: 32px
    fontWeight: '700'
    lineHeight: 40px
    letterSpacing: -0.02em
  headline-lg:
    fontFamily: Space Grotesk
    fontSize: 28px
    fontWeight: '700'
    lineHeight: 36px
    letterSpacing: -0.02em
  headline-md:
    fontFamily: Space Grotesk
    fontSize: 20px
    fontWeight: '600'
    lineHeight: 28px
    letterSpacing: -0.01em
  headline-sm:
    fontFamily: Space Grotesk
    fontSize: 16px
    fontWeight: '600'
    lineHeight: 24px
    letterSpacing: 0em
  body-lg:
    fontFamily: Geist
    fontSize: 16px
    fontWeight: '400'
    lineHeight: 24px
    letterSpacing: 0em
  body-md:
    fontFamily: Geist
    fontSize: 14px
    fontWeight: '400'
    lineHeight: 20px
    letterSpacing: 0em
  body-sm:
    fontFamily: Geist
    fontSize: 12px
    fontWeight: '400'
    lineHeight: 16px
    letterSpacing: 0.01em
  mono-data-lg:
    fontFamily: JetBrains Mono
    fontSize: 14px
    fontWeight: '600'
    lineHeight: 20px
    letterSpacing: 0.04em
  mono-data-md:
    fontFamily: JetBrains Mono
    fontSize: 12px
    fontWeight: '500'
    lineHeight: 16px
    letterSpacing: 0.05em
  mono-data-sm:
    fontFamily: JetBrains Mono
    fontSize: 10px
    fontWeight: '500'
    lineHeight: 14px
    letterSpacing: 0.08em
  tactical-badge:
    fontFamily: JetBrains Mono
    fontSize: 10px
    fontWeight: '700'
    lineHeight: 12px
    letterSpacing: 0.12em
spacing:
  grid-2xs: 0.125rem
  grid-xs: 0.25rem
  grid-sm: 0.5rem
  grid-md: 0.75rem
  grid-base: 1rem
  grid-lg: 1.5rem
  grid-xl: 2rem
  grid-2xl: 3rem
  gutter-canvas: 1rem
  margin-viewport: 1rem
---

## Brand & Style

The design system embodies a high-density, mission-critical tactical HUD interface built for procedural spatial synthesis and real-time algorithmic generation. It evokes the sensory environment of an advanced military deck, orbital reconnaissance terminal, and subterranean cyber-grid control suite. The user interface balances utilitarian operational efficiency with the aggressive, luminous visual identity of high-grade cyberpunk military hardware.

The primary visual movement blends **Tactical Cyberpunk HUD** aesthetics with **High-Contrast Digital Brutalism**. Interfaces prioritize telemetry legibility, sharp structural segmentation, precision geometric framing, and vibrant emissive signal accents against deep, layered void-grade surfaces. The experience induces sharp focus, technical mastery, and tactile control over complex parametric algorithms.

## Colors

The color architecture is built strictly on an absolute deep void foundation to allow high-luminescence photonic tokens to punch through with distinct operational hierarchy.

- **Primary (`#00f0ff` - Hyper Cyan):** Active execution states, generative pathway tracers, telemetry headers, primary action triggers, and primary grid coordinates.
- **Secondary (`#d946ef` - High-Voltage Magenta):** Seed entropy indicators, mutation highlights, algorithmic inflection points, and structural collision warnings.
- **Tertiary (`#a855f7` - Sub-Flux Violet):** Pipeline node connectors, inactive path traces, auxiliary category headers, and secondary telemetry readouts.
- **Neutral Core (`#080c14` - Obsidian Void):** Base background level (`surface-base`). Paired with `#0f172a` (`surface-subtier`) and `#1e293b` (`surface-panel`) for technical multi-tier panel depth.
- **Support Signals:**
  - **Success / Validated Path:** `#10b981` (Terminal Emerald)
  - **Critical Fault / Boundary Overflow:** `#f43f5e` (Warning Crimson)
  - **Telemetry Neutral:** `#64748b` (Muted Phosphor) and `#94a3b8` (Signal Low)

## Typography

Typography enforces a strict dichotomy between high-order generative structures, human-readable operational parameters, and machine telemetry readouts:

1. **Space Grotesk (Command & Header Layer):** Applied to major interface sections, viewport titles, and module designations. Sharp terminals, geometric proportions, and a synthetic industrial character emphasize procedural authority.
2. **Geist (Operational & Descriptive Body):** Used for configuration labels, descriptive metadata, documentation tooltips, and procedural pipeline descriptions. Delivers clean, neutral, highly legible sans-serif rendering at dense screen sizes.
3. **JetBrains Mono (Telemetry & Grid Stream):** Applied universally to coordinate data, seed hashes, algorithm performance metrics (FPS, cycle count, step latencies), room matrices, and code hooks. Rendered strictly in uppercase for tactical status tags and badges.

## Layout & Spacing

The layout model is governed by an asymmetric tactical command matrix engineered around a persistent central visualizer stage.

- **Desktop Framework (1280px+):**
  - **Left Rail (320px fixed):** Algorithmic execution suite (Generator selection, Seed randomization, Room placement thresholds, Braid ratios).
  - **Center Canvas (Flexible 1fr):** Main procedural grid/dungeon tilemap viewport with coordinate overlays and real-time generation playback controls.
  - **Right Telemetry Column (360px fixed):** Dynamic tactical mini-map visualizer, A* corridor link analysis, graph weight nodes, and real-time memory/step telemetry log.
- **Tablet Layout (768px - 1279px):**
  - Split viewport: Center canvas remains dominant, with parameters and telemetry arranged in tabbed sliding trays beneath or overlapping in collapsible utility panels.
- **Mobile Handheld (<768px):**
  - Viewport-first execution: Grid visualizer occupies top 50vh. Algorithmic controls and parameters collapse into bottom modular sheets toggled via tactical bottom navigation keys.
- **Rhythm & Grid:** Built on an absolute 4px base increment (`0.25rem`). High information density is maintained with compact internal container paddings (`grid-sm` to `grid-md`), framed by strict non-bleeding margins.

## Elevation & Depth

Visual hierarchy operates through multi-layered photonic luminescence and technical structural framing rather than standard drop shadows.

- **Level 0 (Canvas Void):** Deep Obsidian `#080c14` overlaid with a subtle 16px geometric grid pattern (`rgba(0, 240, 255, 0.03)`).
- **Level 1 (Dock & Surface Layers):** Slate panels `#0f172a` bordered with crisp 1px hairpins (`#1e293b`).
- **Level 2 (Interactive Modules):** Floating parameter cards and control nodes (`rgba(15, 23, 42, 0.85)`) with backdrop blur filters (12px) and selective boundary accent lines.
- **Photonic Emissive Glows (Active Signals):**
  - Primary Active Elements: `0 0 12px rgba(0, 240, 255, 0.35)`, expanding to `0 0 20px rgba(0, 240, 255, 0.6)` on hover/focus.
  - Danger / Loop Warning Nodes: `0 0 10px rgba(217, 70, 239, 0.4)`.
- **Low-Contrast Technical Outlines:** Components utilize technical chamfers, bracketed corner ticks (`border-corner`), and sharp 1px technical separator borders to convey hardware chassis rigidity without visual bulk.

## Shapes

The design system is strictly **Sharp (`roundedness: 0`)**. Every element features zero-radius rectilinear geometry, punctuated by tactical 45-degree angle chamfers (angled corner cut-offs: `clip-path: polygon(...)`) on primary button edges, modal corners, and viewport borders. This reinforces the raw, monolithic feel of a cybernetic weapons-system console or procedural node terminal.

## Components

### Buttons & Algorithm Triggers
- **Primary Generator Trigger (e.g., "INITIALIZE GENERATION"):** High-visibility Hyper Cyan fill (`#00f0ff`) with stark Obsidian text (`#080c14`), chamfered top-right and bottom-left corners (6px cut), paired with a constant cyan outer trace glow.
- **Secondary Action (e.g., "STEP PIPELINE"):** Transparent slate background, 1px border (`#00f0ff`), cyan monospace text. Hover shifts background to `rgba(0, 240, 255, 0.12)`.
- **Destructive / Reset:** Deep black base with `#f43f5e` boundary and text. Hover activates crimson chromatic edge flare.

### Algorithm Selector Tabs
- Segmented linear rack (Recursive Backtracker, Recursive Division, Prim's, Eller's).
- Inactive state: `#0f172a` base, `#64748b` text, 1px top border `#1e293b`.
- Active state: `#00f0ff` bottom anchor bar (2px), text highlighted in `#00f0ff`, micro-bracket prefix indicators (`[01]`, `[02]`, `[03]`, `[04]`).

### Parameter Sliders & Pipeline Toggles
- **Continuous Sliders (Braid % loops, Room placement count):**
  - Track: 4px height, `#1e293b` fill with segmented 10% calibration marks.
  - Active Fill: Glowing gradient from `#00f0ff` to `#d946ef`.
  - Thumb: 12px × 18px rectangular hard block in pure `#ffffff` with cyan edge lines, displaying live readout tag above.
- **Pipeline Switches (A* Corridor Link):** Rectangular dual-state toggle boxes featuring glowing LED pip indicators (cyan for connected, dark slate for open circuit).

### Tactical Badges & Telemetry Readouts
- Monospace metadata capsules with brackets: `[SEED: 0x7F4A]`, `[GEN_TIME: 14.2ms]`, `[BRAID: 35%]`.
- High-contrast status chips with blinking terminal square indicator (`■ ACTIVE`, `□ IDLE`).

### Procedural Grid Visualizer & Mini-Map
- **Tilemap Canvas:** Vector-rendered grid cells on `#080c14`.
  - Unvisited / Solid Void: Deep slate fill (`#0b1120`).
  - Carved Corridors: High-contrast midnight (`#020617`) framed by 1px cyan edge paths.
  - Carved Rooms: Subtle `#d946ef` translucent fill overlay (`rgba(217, 70, 239, 0.08)`) with magenta corner crosshair pins.
  - A* Path Solution: Solid 2px `#00f0ff` neon laser line with dynamic directional arrowheads.
- **Mini-Map Viewport:** Scaled orthographic HUD projection in the telemetry rail, encased in a four-corner crosshair reticle with pan/zoom telemetry coordinates (`X: 124, Y: 842, Z: 1.0x`).

### Data Inputs & Seed Fields
- Raw monospaced terminal inputs with permanent prefix cues (`INPUT_SEED >_`).
- Background `#0b1329`, 1px border `#334155`. On active focus: border transitions to `#00f0ff` with an interior corner-tick animation.