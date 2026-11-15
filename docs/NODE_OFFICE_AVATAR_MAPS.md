# Home Node office, avatar, and map data plan

Reviewed 2026-11-14. This separates the playable implementation from the target.

## Office computer

The Atlantis office now has a wall display and an `E` interaction at the desk.
The panel links to the Node portal. It is not a remote browser or desktop session.
The source-only auth API now exposes an authenticated
`GET /api/auth/node-browser/capability` probe. It compares the caller's DID with
the optional `ATLANTIS_NODE_BROWSER_OWNER_DID` binding and always reports the
browser worker unavailable. The client displays that response without claiming
to have a private screen connection. This endpoint has not been deployed.

The target is a private browser session running on the member's own Node, shown
on that wall. A Node service should create an isolated per-user browser profile,
authenticate the player through the existing API session, and issue a short-lived
session ticket scoped to the owner, Node, and office. A WebRTC video/data channel
can carry pixels, pointer, keyboard, and clipboard requests. The Node must validate
each input and close the session on logout, timeout, or venue departure. No browser
cookies, bearer token, or desktop file access should be sent to other players.
Spectators see a blank or owner-approved shared presentation texture. The owner
gets a full-screen focus mode for precise input, especially on phones and Quest.
The browser session must never expose the Node's administrative LAN interface.

Build order: authenticated session API and authorization tests; one isolated
browser worker on a test Node; WebRTC connection and input; private in-world wall
texture; reconnect and device acceptance. Keep the seed Pi's radio/auth service
load separate from per-user browser workers.

Concrete service contract:

1. `POST /api/node-browser/sessions` accepts the existing authenticated bearer
   session and an office/Node ID. The server looks up Node ownership and returns
   a short-lived opaque session ID, expiry, and signaling endpoint. No browser
   URL, OS shell, or LAN address comes from the game client unchecked.
2. The Node starts a constrained browser profile for this session. The service
   exposes only page pixels and scoped input through the signaling channel; it
   keeps cookies and account secrets on the Node. Navigation is limited by an
   owner-controlled allowlist, and the browser cannot reach Node admin endpoints.
3. The game receives the video as a private texture while the owner is in the
   office. Focus mode maps pointer, keyboard and touch to that session. All other
   viewers receive a neutral wall unless the owner explicitly shares a view.
4. `DELETE /api/node-browser/sessions/{id}`, disconnect expiry, and logout stop
   the worker. Test a second account's denial, lost connectivity, stale tickets,
   input spoofing and Node restarts before publishing.

On the seed Pi, first benchmark one browser worker's memory/CPU and radio impact.
If it harms the main radio, place browser workers on a separate member Node or
larger host. The office wall must show a clear unavailable state until this path
is verified end to end.

## Default avatar

The local default is now `originals/owned_humanoid_lod0.glb`, built by
`scripts/optimize_owned_humanoid.py` from the user's owned source. It is about
8 MB and 67,499 triangles, retains the 22-joint skin, and has standing, Walk,
and Run clips plus basic Cast and left/right turn gestures. The web renderer
now applies weighted joint transforms. A local
browser capture confirmed skin palette motion. The original source is intact.
The project-generated 228 KB civilian is the load-failure fallback; custom GLB
uploads still work. The new default has a stronger silhouette but needs material
and lighting tuning, refined animation, proper per-foot IK and device benchmarks.
The user confirmed ownership of the 101 MB hashed GLB in
`heavenlyBound/game assets`. It has a 22-joint humanoid rig (`Head`, `Hips`,
arm and leg joints), roughly 1.5 million triangles, three embedded textures,
and no animation clips. Ownership is confirmed by the user. The optimized
runtime copy addresses initial size and skinning; its new movement clips are
basic and are not a finished combat animation set.
It also has `Char.fbx`, `Deliverer.fbx`, and `cyberpunk+samurai.glb`. Their
rig compatibility, animation and runtime cost have not been verified. They are
candidates for a later asset pass. The final model needs consistent scale,
idle/walk/run/turn/combat clips, humanoid
joints, LODs, and texture budgets. The optimized near camera LOD is complete;
lower LODs for distance, final texture compression and combat clips remain.
Test feet, collision, frame time, and Quest pose before release.

## Globe data and cache

Google Photorealistic 3D Tiles must be used according to the Map Tiles API policy
and the project's agreement. Do not bulk prefetch, rehost, distribute, or retain a
persistent offline mesh/texture copy. A request cache may honor Google's
`Cache-Control` and `ETag` response directives, including expiry, private scope,
and revalidation. Preserve required attribution in the visualization. This is a
bounded delivery cache, not a world asset repository.

Atlantis already composes bundled USGS/USDA imagery and 3DEP elevation with
locally generated roads, the fortress, dungeon and game structures in the same
renderer. The previous Google key prompt falsely claimed that tiles were live;
it has been removed. The world data panel now reports the actual sources.

Persist our own node placement, roads, original architecture, dungeon geometry,
and user edits separately. For a persistent/offline base, use datasets with rights
that explicitly permit caching and redistribution, such as the currently bundled
USGS regional imagery/elevation subject to its attribution and source terms, or
licensed open geodata. Store source, license, version, bounds, checksum and LOD
with each tile. The Node can share those owned/permitted assets across devices;
the device still renders the current view and avatar.
