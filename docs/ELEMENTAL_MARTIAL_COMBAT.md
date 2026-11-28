# Elemental martial combat for HeavenlyBound

Status: design and first animation integration, 2026-11-14. This is an original
combat system for the four founding elemental clubs, not a reproduction of an
existing show's characters, choreography, terminology, or visual effects.

## What the player does

Each club has a body-language rule that affects play before any particle effect:

| Club | Footwork and defense | First technique | Environmental rule |
| --- | --- | --- | --- |
| Water | Circular steps and timed redirection | Flowing counter that redirects an incoming impulse | Sustained water shapes require a real nearby water source or carried supply. |
| Fire | Forward commitment and quick recovery | Short heat strike with a telegraphed lane | Heat ignites eligible surfaces and is checked against cover and oxygen. |
| Earth | Planted stance and guarded advance | Raised cover or a short ground shock | Requires stable ground; cannot create terrain while airborne. |
| Air | Lateral movement and spacing | Pressure sweep that pushes rather than dealing high damage | Effect depends on line of sight and local geometry. |

The first playable slice should have one stance, one light strike, one guard or
counter, and one movement technique per club. A technique has windup, active,
and recovery ticks; stamina cost; range and aim rules; and a counter window.
Timing, footwork, and positioning determine the result. Element selection alone
does not grant a hit or damage multiplier.

## Animation and input

The current Sentinel GLB includes standing, Run, Trans pose, Shield walk and
Walk clips. Walk is a two-key held pose. The local WebGL2 client now preserves
the articulated node hierarchy and plays Run at a slower rate for walking.
This is an interim locomotion clip. It needs authored walk, pivot, stop, guard,
strike, counter, recovery and four stance sets, with foot contacts and terrain
IK. Root movement remains under the character controller; animation expresses
the movement and must not teleport the player.

Keyboard/gamepad/touch should select the same technique intent. VR can use
tracked hands for aiming and expression, but an equivalent button action must
exist so tracking quality does not decide combat strength. The HUD should show
stance, stamina, available environmental source, and the current counter window
without filling the center of the view.

## Authoritative combat contract

The browser may predict windup and cosmetic effects. It must not award damage,
fuel, currency, or dungeon progress. A Club Home Node combat service should
accept an intent containing player/session ID, venue and match ID, input
sequence, technique ID, aim, and client tick. It derives the attack origin from
the latest accepted server pose. It validates scene membership, cooldown,
stamina, line of sight, range, terrain or water source, and target state. It
returns a sequenced cast event with accepted pose, impact, damage, and any
surface change. Clients reconcile predicted visuals against that event.

The existing `lemuria_wasm_fire_avatar_elemental_burst` changes a local tactical
match and currently rewards local fuel. It is not a shared combat authority.
Replace that path for multiplayer with server-validated technique intents before
counting any elemental hit, reward, or dungeon seal as shared progress.

## Rendering split and device budgets

Today every browser/GPU renders its own globe. The shared globe contract
synchronizes assets and parameters; it does not provide a shared framebuffer.
A future GPU anchor can prepare and stream environment tiles, lighting data,
visibility, and complex effect assets. Phones and Quest still need local
pose-responsive avatar, hands, nearby combat, UI, and final frame composition.
Remote video rendering is better suited to spectators or a car portal until
end-to-end latency and reprojection are measured on the actual network.

The seed Pi remains a radio and authority node, not the GPU renderer. GPU work
belongs on an available desktop or cloud worker with cached assets and an
offline fallback. Shared precomputation can create more local GPU room, but
device LOD and measured frame budgets are still required.

## Art path away from block geometry

Build one original modular Atlantis kit: facade, doorway, floor, column,
window, stair, tunnel, and sky-castle connectors. Each piece needs a finished
mesh, physically based material maps, collision and navigation proxy, and
LOD variants. Replace the current box fortress in route order: hangar apron,
entrance, command room, dungeon gate, floor-one chamber. Keep surveyed terrain
and gameplay anchors fixed while swapping visible meshes. Author a small set
of impact, deformation, debris, water, fire and pressure effects that read at
both player scale and God's-eye scale.

## Acceptance for the first slice

1. A player can walk, stop, pivot, guard, strike, and recover without a rigid
   body hop or visible foot skating on the Atlantis route.
2. Two signed-in clients see the same accepted cast, hit, and terrain effect;
   invalid or stale intents award nothing.
3. A fire strike near the dungeon gate and an earth cover move on the surface
   obey source, range, collision, cooldown, and stamina rules.
4. Desktop, phone and Quest frame time is measured with the environment and
   two animated players visible. The game remains playable when a GPU anchor
   or Tier 2 desktop is offline.
