# Nautilus globe render contract

The versioned [render contract](../dist/assets/globe-render-v1.json) is the source for the WGS84 model, Earth image set, sun direction and orbital cloud drift. HeavenlyBound reads it at runtime; Dashboard embeds it at build time. Dashboard also embeds the exact four HeavenlyBound Earth images. Each device renders its own view locally, so camera angle, zoom and frame rate can differ without streaming pixels between users.

The clients have separate graphics backends: HeavenlyBound uses WebGL2 and Dashboard uses wgpu/WGSL. This contract aligns their inputs and selected lighting settings; it does not create one shared GPU mesh or make the two shader implementations bit-for-bit identical. The Nautilus world crate supplies the common WGS84 coordinate conversion. Publishing a contract revision requires rebuilding Dashboard and deploying both clients. Keep the prior contract URL available for older clients.

Locations and presence are separate from rendering. A shared globe can display the same venue only after both clients receive the same authorized venue record; private Home Node coordinates still require disclosure policy. A real-time multiplayer view also requires a functioning authenticated relay and fresh signed positions. The current public Sonar WebSocket was observed returning 403 during local browser checks.

Validation from the projects directory:

```powershell
node dashboard/scripts/test_globe_contract.cjs
node heavenlyBound/scripts/test_globe_camera.cjs
trunk build --release
```

The Trunk command runs from `dashboard`. Validate WebGL2 and wgpu startup in browsers and measure phone/Quest frame times before claiming device parity.
