(function (root) {
  'use strict';

  const STORAGE_KEY = 'kuroshio_herdr_office_url';
  const DEFAULT_LOCAL_URL = 'http://127.0.0.1:8899';

  const FORTRESS_STATIONS = [
    { id: 'scuttle', name: 'Scuttle', avatar: '🦅', role: 'Head Overseer • Herdr Orchestrator & Sovereign Tyler', team: 'Command & Oversight', x: -1.7, z: -16.8, heading: 0.0, rig: 'coop', zone: 'Central Atrium · Sovereign Tyler Gate', node: 'Olympus Root (:8899)', color: '#f59e0b', is_leader: true },
    { id: 'triton', name: 'Triton', avatar: '🔱', role: 'Chief of Staff & Core Verifier', team: 'Executive & Consensus', x: -9.0, z: -32.4, heading: 0.0, rig: 'storm', zone: 'Executive & Marketing · Leader Desk', node: 'Seed Pi (10.0.0.58)', color: '#38bdf8', is_leader: true },
    { id: 'sebastian', name: 'Sebastian', avatar: '🦀', role: 'Marketing Director & Edge Sentinel', team: 'Executive & Consensus', x: -12.2, z: -29.0, heading: Math.PI / 2, rig: 'gold', zone: 'Executive & Marketing · West Desk 1', node: 'Screen Pi (10.0.0.60)', color: '#f43f5e', is_leader: false },
    { id: 'siren', name: 'Siren', avatar: '🎙️', role: '24/7 Audio Stream Producer', team: 'Executive & Consensus', x: -12.2, z: -24.8, heading: Math.PI / 2, rig: 'violet', zone: 'Executive & Marketing · West Desk 2 (Radio Wing)', node: 'Audio Pi (10.0.0.61)', color: '#a855f7', is_leader: false },
    { id: 'kael', name: 'Kael', avatar: '✍️', role: 'Content & Narrative Architect', team: 'Executive & Consensus', x: -12.2, z: -20.6, heading: Math.PI / 2, rig: 'gold', zone: 'Executive & Marketing · West Desk 3', node: 'Workstation Node 02', color: '#06b6d4', is_leader: false },
    { id: 'nautilus', name: 'Nautilus', avatar: '📡', role: 'Community & Telemetry Analyst', team: 'Executive & Consensus', x: -6.1, z: -29.0, heading: -Math.PI / 2, rig: 'storm', zone: 'Executive & Marketing · East Desk 1', node: 'Telemetry Relay (10.0.0.59)', color: '#eab308', is_leader: false },
    { id: 'echo', name: 'Echo', avatar: '🎨', role: 'Brand & Visual Designer', team: 'Executive & Marketing', x: -6.1, z: -20.6, heading: -Math.PI / 2, rig: 'violet', zone: 'Executive & Marketing · Design Studio Desk', node: 'Design Workstation', color: '#ec4899', is_leader: false },
    { id: 'ursula', name: 'Ursula', avatar: '🔮', role: 'Chief Growth Strategist & Allocator', team: 'Strategy & Trading', x: 9.5, z: -27.3, heading: 0.0, rig: 'violet', zone: 'Trading & Sales · East Wing Leader Desk', node: 'Workstation Dual-GPU', color: '#c084fc', is_leader: true },
    { id: 'herdr_arb', name: 'tr7n7y7 Arb', avatar: '⚡', role: 'Jupiter DEX Liquidity Sentinel', team: 'Strategy & Trading', x: 6.1, z: -21.5, heading: Math.PI / 2, rig: 'coop', zone: 'Trading & Sales · DEX Arbitrage Desk', node: 'Seed Pi (10.0.0.58)', color: '#22c55e', is_leader: false },
    { id: 'aegis', name: 'Aegis', avatar: '🛡️', role: 'Risk & Treasury Invariant Guard', team: 'Strategy & Trading', x: 6.1, z: -17.8, heading: Math.PI / 2, rig: 'storm', zone: 'Trading & Sales · Vault Sentinel Desk', node: 'Vault Sentinel', color: '#3b82f6', is_leader: false },
    { id: 'kraken', name: 'Kraken', avatar: '🐙', role: 'MEV & Spread Route Executor', team: 'Strategy & Trading', x: 11.2, z: -15.8, heading: Math.PI, rig: 'flame', zone: 'Lounge & Recreation · Break Lounge', node: 'Execution Blade 01', color: '#14b8a6', is_leader: false },
  ];

  const GAME_PATROL_LANDMARKS = [
    { id: 'exec_suite', label: 'Executive Suite', x: -9.0, z: -27.2, wing: 'west', checks: ['Executive wall display & browser capability', 'Chrysalis Approver terminal contrast & queue ring', 'Triton triple-monitor telemetry & OpenRaft sync'] },
    { id: 'radio_studio', label: 'Siren Radio Booth', x: -9.5, z: -17.2, wing: 'west', checks: ['12-band equalizer alignment & DJ platter spin', 'Seven Daughters 432Hz-963Hz stream buffer latency', 'Acoustic glass baffle & studio lighting contrast'] },
    { id: 'atrium_globe', label: 'Nautilus Globe Atrium', x: 0.0, z: -20.5, wing: 'center', checks: ['Nautilus planetary globe rotation & orbital rings', 'Central Atrium doorway steering clearance', 'Tyler Gate command podium telemetry readout'] },
    { id: 'trading_vault', label: 'Coral Escrow & Trading', x: 7.8, z: -22.5, wing: 'east', checks: ['Coral Escrow lock ring & floating diamond sync', 'DEX triangular spread monitor & slippage guard', 'East Wing dual-aisle desk spacing & glass gloss'] },
    { id: 'holodeck_chamber', label: 'Star Trek Holodeck Arch', x: -11.2, z: -40.5, wing: 'meeting', checks: ['Holodeck Archway LCARS grid alignment & E trigger', 'Kuroshio Studio SSE holodeck program state', 'Amber safety grid luminance & acoustic RT60 lock'] },
    { id: 'dungeon_gate', label: 'Dungeon Portal & Map Table', x: 0.0, z: -39.5, wing: 'center', checks: ['Tactical Command Map table unit orders & WASM sync', 'Dungeon Floor 1 gate descent trigger & boundary', 'Command Hall ceiling strip & pillar emissives'] },
    { id: 'fortress_ramp', label: 'Fortress Entrance Ramp', x: 0.0, z: -4.5, wing: 'exterior', checks: ['Fortress ramp terrain height blend & edge rails', 'South facade layered trim & glowing portal arch', 'Approach path alignment toward West Hangar'] },
    { id: 'dart_pad', label: 'Atlantis Dart Flight Pad', x: 16.0, z: 12.0, wing: 'exterior', checks: ['Atlantis Dart deck elevation & ramp slope', 'Flight pad service gantry & thruster exhaust prep', 'Autonomous Dart takeoff & landing pad markers'] },
    { id: 'asphalt_runway', label: 'Asphalt Runway Strip', x: 0.0, z: 22.0, wing: 'exterior', checks: ['Asphalt runway markings & taxiway continuity', 'Surface height sampling & contact shadow offset', 'Perimeter vehicle Pacejka traction envelope'] },
    { id: 'radar_tower', label: 'Radar Control Tower', x: 44.0, z: 35.0, wing: 'exterior', checks: ['Rotating radar sweep & tower foundation seam', 'Sonar telemetry WebSocket relay handshake', 'Sector-wide line-of-sight beacon visibility'] },
    { id: 'west_hangar', label: 'West Military Hangar', x: -42.0, z: 28.0, wing: 'exterior', checks: ['Hangar approach terrain & Gaussian splat flora LOD', 'Solid collision box parity with visual hull', 'Tactical vehicle staging bay lighting & clearance'] },
    { id: 'north_sector', label: 'North Sector Perimeter', x: -32.0, z: -60.0, wing: 'exterior', checks: ['64km regional imagery & 3DEP elevation seam', 'North fortress perimeter LED bollard beacons', 'Distant LOD culling & horizon impostor transition'] },
  ];

  function classifyFortressZone(x, z) {
    if (z > -12.3 || Math.abs(x) > 15.0 || z < -44.0) return 'exterior';
    if (x < -4.0 && z < -35.0) return 'meeting';
    if (x < -4.0) return 'west';
    if (x > 4.0 && z < -35.0) return 'east_north';
    if (x > 4.0) return 'east';
    return 'center';
  }

  const FORTRESS_WALL_BOXES = [
    { x: -14.75, z: -28.0, hx: 0.25, hz: 16.0 },
    { x: 14.75, z: -28.0, hx: 0.25, hz: 16.0 },
    { x: -8.75, z: -12.25, hx: 6.25, hz: 0.25 },
    { x: 8.75, z: -12.25, hx: 6.25, hz: 0.25 },
    { x: -8.2, z: -43.75, hx: 6.8, hz: 0.25 },
    { x: 8.2, z: -43.75, hx: 6.8, hz: 0.25 },
    { x: -4.0, z: -17.75, hx: 0.16, hz: 5.5 },
    { x: -4.0, z: -35.25, hx: 0.16, hz: 8.25 },
    { x: 4.0, z: -17.75, hx: 0.16, hz: 5.5 },
    { x: 4.0, z: -35.25, hx: 0.16, hz: 8.25 },
    { x: -13.5, z: -35.0, hx: 1.25, hz: 0.16 },
    { x: -7.0, z: -35.0, hx: 3.0, hz: 0.16 },
    { x: 6.5, z: -35.0, hx: 2.5, hz: 0.16 },
    { x: 13.35, z: -35.0, hx: 1.4, hz: 0.16 },
  ];

  function createFallbackCollider() {
    const blocked = (x, z, radius = 0.3) => FORTRESS_WALL_BOXES.some(
      (w) => Math.abs(x - w.x) < w.hx + radius && Math.abs(z - w.z) < w.hz + radius
    );
    const clearPath = (x0, z0, x1, z1, radius = 0.3) => {
      const steps = Math.max(1, Math.ceil(Math.hypot(x1 - x0, z1 - z0) / 0.2));
      for (let s = 1; s <= steps; s++) {
        const t = s / steps;
        if (blocked(x0 + (x1 - x0) * t, z0 + (z1 - z0) * t, radius)) return (s - 1) / steps;
      }
      return 1;
    };
    return { blocked, clearPath };
  }

  function findCollisionFreePath(fromX, fromZ, toX, toZ, collider) {
    const col = collider || createFallbackCollider();
    if (col.clearPath(fromX, fromZ, toX, toZ, 0.32) >= 1) return [{ x: toX, z: toZ }];
    const minX = -22, maxX = 22, minZ = -50, maxZ = -3, step = 0.5;
    if (fromX < minX || fromX > maxX || fromZ < minZ || fromZ > maxZ ||
        toX < minX || toX > maxX || toZ < minZ || toZ > maxZ) {
      return null;
    }
    const cols = Math.round((maxX - minX) / step) + 1;
    const rows = Math.round((maxZ - minZ) / step) + 1;
    const toCell = (wx, wz) => [
      Math.max(0, Math.min(cols - 1, Math.round((wx - minX) / step))),
      Math.max(0, Math.min(rows - 1, Math.round((wz - minZ) / step))),
    ];
    const toWorld = (gx, gz) => ({ x: minX + gx * step, z: minZ + gz * step });
    const key = (gx, gz) => gz * cols + gx;
    const cellOpen = (gx, gz) => {
      const p = toWorld(gx, gz);
      return !(col.blocked ? col.blocked(p.x, p.z, 0.34) : col.clearPath(p.x, p.z, p.x, p.z, 0.34) < 1);
    };
    const snapCell = (wx, wz) => {
      const [sx, sz] = toCell(wx, wz);
      if (cellOpen(sx, sz)) return [sx, sz];
      for (let r = 1; r <= 5; r++) {
        for (let dz = -r; dz <= r; dz++) {
          for (let dx = -r; dx <= r; dx++) {
            const nx = sx + dx, nz = sz + dz;
            if (nx >= 0 && nx < cols && nz >= 0 && nz < rows && cellOpen(nx, nz)) return [nx, nz];
          }
        }
      }
      return [sx, sz];
    };
    const [sx, sz] = snapCell(fromX, fromZ);
    const [ex, ez] = snapCell(toX, toZ);
    const total = cols * rows;
    const gScore = new Float32Array(total).fill(Infinity);
    const parent = new Int32Array(total).fill(-1);
    const closed = new Uint8Array(total);
    const startKey = key(sx, sz);
    const goalKey = key(ex, ez);
    gScore[startKey] = 0;
    const open = [[sx, sz, Math.hypot(ex - sx, ez - sz)]];
    const dirs = [[1,0,1],[-1,0,1],[0,1,1],[0,-1,1],[1,1,1.414],[1,-1,1.414],[-1,1,1.414],[-1,-1,1.414]];
    while (open.length > 0) {
      let bestI = 0;
      for (let i = 1; i < open.length; i++) {
        if (open[i][2] < open[bestI][2]) bestI = i;
      }
      const [cx, cz] = open.splice(bestI, 1)[0];
      const cKey = key(cx, cz);
      if (cKey === goalKey) {
        const pts = [];
        let cur = cKey;
        while (cur !== -1 && cur !== startKey) {
          pts.push(toWorld(cur % cols, Math.floor(cur / cols)));
          cur = parent[cur];
        }
        pts.reverse();
        const goalWp = toWorld(ex, ez);
        if (col.clearPath(goalWp.x, goalWp.z, toX, toZ, 0.25) >= 1) {
          pts.push({ x: toX, z: toZ });
        }
        return pts;
      }
      if (closed[cKey]) continue;
      closed[cKey] = 1;
      const p0 = toWorld(cx, cz);
      for (const [dx, dz, cost] of dirs) {
        const nx = cx + dx, nz = cz + dz;
        if (nx < 0 || nx >= cols || nz < 0 || nz >= rows) continue;
        const nKey = key(nx, nz);
        if (closed[nKey]) continue;
        const p1 = toWorld(nx, nz);
        if (col.clearPath(p0.x, p0.z, p1.x, p1.z, 0.30) < 1) continue;
        const ng = gScore[cKey] + cost;
        if (ng < gScore[nKey]) {
          gScore[nKey] = ng;
          parent[nKey] = cKey;
          open.push([nx, nz, ng + Math.hypot(ex - nx, ez - nz)]);
        }
      }
    }
    return null;
  }

  function buildPatrolPath(fromX, fromZ, toX, toZ, collider = null) {
    const col = collider || createFallbackCollider();
    const startZone = classifyFortressZone(fromX, fromZ);
    const endZone = classifyFortressZone(toX, toZ);
    const pts = [];
    const pushPt = (px, pz) => {
      const prev = pts[pts.length - 1];
      if (!prev || Math.hypot(prev.x - px, prev.z - pz) > 0.25) {
        pts.push({ x: px, z: pz });
      }
    };

    if (startZone === endZone) {
      if (startZone === 'exterior' && col.clearPath(fromX, fromZ, toX, toZ, 0.34) < 1) {
        const sideX = (fromX + toX) * 0.5 < 0 ? -19.5 : 19.5;
        pushPt(sideX, Math.max(-48.0, Math.min(-5.5, fromZ)));
        pushPt(sideX, Math.max(-48.0, Math.min(-5.5, toZ)));
      }
      pushPt(toX, toZ);
    } else {
      // Step 1: Exit current enclosed wing into central spine or exterior hub
      if (startZone === 'meeting') {
        pushPt(-11.1, -35.0);
        pushPt(-5.8, -25.1);
        pushPt(0.0, -25.1);
      } else if (startZone === 'west') {
        pushPt(-5.8, -25.1);
        pushPt(0.0, -25.1);
      } else if (startZone === 'east_north') {
        pushPt(10.5, -35.0);
        pushPt(5.8, -25.1);
        pushPt(0.0, -25.1);
      } else if (startZone === 'east') {
        pushPt(5.8, -25.1);
        pushPt(0.0, -25.1);
      } else if (startZone === 'exterior') {
        if (col.clearPath(fromX, fromZ, 0.0, -6.0, 0.34) < 1) {
          const sideX = fromX < 0 ? -19.5 : 19.5;
          if (fromZ < -42.0) {
            pushPt(fromX, -48.0);
            pushPt(sideX, -48.0);
          } else {
            pushPt(sideX, Math.max(-48.0, Math.min(-6.0, fromZ)));
          }
          pushPt(sideX, -6.0);
        }
        pushPt(0.0, -6.0);
        pushPt(0.0, -13.0);
      }

      // Step 2: Enter target wing from central spine (or exit fortress to exterior)
      if (endZone === 'exterior') {
        pushPt(0.0, -13.0);
        pushPt(0.0, -5.5);
        if (col.clearPath(0.0, -5.5, toX, toZ, 0.34) < 1) {
          const sideX = toX < 0 ? -19.5 : 19.5;
          pushPt(sideX, -5.5);
          if (toZ < -42.0) {
            pushPt(sideX, -48.0);
          } else {
            pushPt(sideX, toZ);
          }
        }
      } else if (endZone === 'west') {
        pushPt(0.0, -25.1);
        pushPt(-5.8, -25.1);
      } else if (endZone === 'meeting') {
        pushPt(0.0, -25.1);
        pushPt(-5.8, -25.1);
        pushPt(-11.1, -35.0);
      } else if (endZone === 'east') {
        pushPt(0.0, -25.1);
        pushPt(5.8, -25.1);
      } else if (endZone === 'east_north') {
        pushPt(0.0, -25.1);
        pushPt(5.8, -25.1);
        pushPt(10.5, -35.0);
      } else if (endZone === 'center') {
        pushPt(0.0, Math.max(-39.0, Math.min(-15.0, toZ)));
      }
      pushPt(toX, toZ);
    }

    // Refine any segment inside [-22..22]x[-50..-3] that still intersects an interior desk/wall
    const refined = [];
    let curX = fromX;
    let curZ = fromZ;
    for (const segTarget of pts) {
      if (col.clearPath(curX, curZ, segTarget.x, segTarget.z, 0.32) < 1) {
        const aStar = findCollisionFreePath(curX, curZ, segTarget.x, segTarget.z, col);
        if (aStar && aStar.length > 0) {
          for (const wp of aStar) {
            const prev = refined[refined.length - 1];
            if (!prev || Math.hypot(prev.x - wp.x, prev.z - wp.z) > 0.2) refined.push(wp);
          }
          curX = segTarget.x;
          curZ = segTarget.z;
          continue;
        }
      }
      const prev = refined[refined.length - 1];
      if (!prev || Math.hypot(prev.x - segTarget.x, prev.z - segTarget.z) > 0.2) {
        refined.push(segTarget);
      }
      curX = segTarget.x;
      curZ = segTarget.z;
    }
    return refined;
  }

  function sanitizeBaseUrl(raw) {
    if (typeof raw !== 'string') return '';
    const trimmed = raw.trim();
    if (!trimmed) return '';
    try {
      const parsed = new URL(trimmed);
      if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return '';
      if (parsed.username || parsed.password) return '';
      return parsed.origin + parsed.pathname.replace(/\/+$/, '');
    } catch (_) {
      return '';
    }
  }

  function escapeHtml(value) {
    return String(value ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function resolveInitialBaseUrl() {
    try {
      if (root.location && root.location.search) {
        const params = new URLSearchParams(root.location.search);
        const paramUrl = sanitizeBaseUrl(params.get('herdr') || '');
        if (paramUrl) return paramUrl;
      }
      if (root.localStorage) {
        const saved = sanitizeBaseUrl(root.localStorage.getItem(STORAGE_KEY) || '');
        if (saved) return saved;
      }
      const host = root.location && root.location.hostname ? root.location.hostname : '';
      if (['localhost', '127.0.0.1', '[::1]'].includes(host)) {
        return DEFAULT_LOCAL_URL;
      }
    } catch (_) {}
    return '';
  }

  class HerdrOfficeClient {
    constructor(opts = {}) {
      this._fetch =
        opts.fetch !== undefined
          ? opts.fetch
          : typeof root.fetch === 'function'
            ? root.fetch.bind(root)
            : null;
      this._EventSource =
        opts.EventSource !== undefined ? opts.EventSource : root.EventSource || null;
      this._storage =
        opts.storage !== undefined
          ? opts.storage
          : (() => {
              try {
                return root.localStorage || null;
              } catch (_) {
                return null;
              }
            })();
      this._baseUrl =
        opts.baseUrl !== undefined ? sanitizeBaseUrl(opts.baseUrl) : resolveInitialBaseUrl();
      this._listeners = new Set();
      if (typeof opts.onUpdate === 'function') this._listeners.add(opts.onUpdate);

      this.eventSource = null;
      this.pollTimer = null;
      this.consoleOpen = false;
      this.inFortress = false;

      this.patrolConfig = {
        enabled: true,
        speedMps: 3.4,
        apiCycleIdx: 0,
        lastTickMs: 0,
        lastTelemetrySyncMs: 0,
        lastGameOpDispatchMs: 0,
        inFlightOps: 0,
      };
      this._patrolSims = Object.create(null);
      this._initPatrolSims();

      this.state = {
        baseUrl: this._baseUrl,
        online: false,
        syncing: false,
        lastSyncMs: 0,
        lastError: '',
        activeTab: 'tab-workforce',
        selectedAgentId: 'triton',
        embedFrameLoaded: false,
        workforce: {},
        herdr: null,
        blackboard: [],
        clusterHealth: null,
        radio: null,
        logs: [],
        holodeck: {
          preset_id: 'holodeck_grid',
          program_name: 'Holodeck Grid 00 — Standby',
          sky_top: [0.02, 0.024, 0.043],
          sky_bottom: [0.015, 0.018, 0.032],
          floor_color: [0.02, 0.025, 0.04],
          grid_color: [0.96, 0.62, 0.04],
          grid_opacity: 0.95,
          arch_visible: true,
          frozen: false,
          safety_protocols: true,
          gravity_g: 1.0,
          siren_hz: 432.0,
          rt60_s: 0.62,
          entities: [],
        },
        gameOpHistory: [],
        actionNotice: '',
      };
    }

    _initPatrolSims() {
      FORTRESS_STATIONS.forEach((st, idx) => {
        const lm = GAME_PATROL_LANDMARKS[(idx * 2) % GAME_PATROL_LANDMARKS.length];
        this._patrolSims[st.id] = {
          id: st.id,
          deskX: st.x,
          deskZ: st.z,
          deskHeading: st.heading,
          x: st.x,
          z: st.z,
          heading: st.heading,
          phase: 'at_desk',
          path: [],
          pathIdx: 0,
          phaseUntilMs: 0,
          nextStartOffsetMs: 1200 + idx * 1800,
          landmarkIdx: (idx * 2) % GAME_PATROL_LANDMARKS.length,
          currentLandmark: lm,
          notedIssue: '',
          lastApiKey: idx % 2 === 0 ? 'GEMINI_API_KEY' : 'OPENAI_API_KEY',
          lastModel: '',
          lastOpReply: '',
          tasksCompleted: 0,
          isMoving: false,
          inFlight: false,
          visitedCount: 0,
        };
      });
    }

    onUpdate(fn) {
      if (typeof fn === 'function') this._listeners.add(fn);
      return () => this._listeners.delete(fn);
    }

    _notify(reason = 'update') {
      for (const fn of this._listeners) {
        try {
          fn(this.state, reason);
        } catch (_) {}
      }
    }

    getBaseUrl() {
      return this._baseUrl;
    }

    setBaseUrl(rawUrl, persist = true) {
      const clean = sanitizeBaseUrl(rawUrl);
      this._baseUrl = clean;
      this.state.baseUrl = clean;
      this.state.embedFrameLoaded = false;
      this.state.online = false;
      this.state.lastError = clean ? '' : 'Office endpoint not configured';
      if (persist && this._storage) {
        try {
          if (clean) this._storage.setItem(STORAGE_KEY, clean);
          else this._storage.removeItem(STORAGE_KEY);
        } catch (_) {}
      }
      this.disconnectStream();
      this._notify('endpoint');
      if (clean) {
        return this.refreshAll().then((ok) => {
          if (ok && this.consoleOpen) this.connectStream();
          return ok;
        });
      }
      return Promise.resolve(false);
    }

    async fetchJson(path, opts = {}) {
      if (!this._baseUrl) {
        throw new Error('Herdr Office endpoint not configured');
      }
      if (!this._fetch) {
        throw new Error('Fetch API unavailable');
      }
      const controller = typeof AbortController !== 'undefined' ? new AbortController() : null;
      const timer = controller
        ? setTimeout(() => {
            try {
              controller.abort();
            } catch (_) {}
          }, opts.timeoutMs || 4500)
        : null;
      try {
        const fetchOpts = {
          method: opts.method || 'GET',
          headers: opts.body ? { 'Content-Type': 'application/json', ...(opts.headers || {}) } : (opts.headers || {}),
        };
        if (opts.body !== undefined) {
          fetchOpts.body = typeof opts.body === 'string' ? opts.body : JSON.stringify(opts.body);
        }
        if (controller) fetchOpts.signal = controller.signal;

        const resp = await this._fetch(this._baseUrl + path, fetchOpts);
        const text = typeof resp.text === 'function' ? await resp.text() : JSON.stringify(await resp.json());
        let data = null;
        try {
          data = text ? JSON.parse(text) : {};
        } catch (_) {
          data = { raw: text };
        }
        if (!resp.ok) {
          const err = new Error(data?.error || `HTTP ${resp.status} for ${path}`);
          err.status = resp.status;
          err.data = data;
          throw err;
        }
        return data;
      } finally {
        if (timer) clearTimeout(timer);
      }
    }

    async refreshAll() {
      if (!this._baseUrl) {
        this.state.online = false;
        this.state.lastError = 'No Herdr Office URL configured for remote host';
        this._notify('sync');
        return false;
      }
      this.state.syncing = true;
      this._notify('sync-start');
      try {
        const [wfRes, herdrRes, bbRes, healthRes, radioRes, logsRes] = await Promise.allSettled([
          this.fetchJson('/api/workforce'),
          this.fetchJson('/api/herdr/status'),
          this.fetchJson('/api/blackboard'),
          this.fetchJson('/api/cluster/health'),
          this.fetchJson('/api/radio/status'),
          this.fetchJson('/api/logs'),
        ]);

        let anyOk = false;
        if (wfRes.status === 'fulfilled' && wfRes.value && typeof wfRes.value === 'object') {
          this.state.workforce = wfRes.value;
          anyOk = true;
        }
        if (herdrRes.status === 'fulfilled' && herdrRes.value && typeof herdrRes.value === 'object') {
          this.state.herdr = herdrRes.value;
          anyOk = true;
        }
        if (bbRes.status === 'fulfilled' && Array.isArray(bbRes.value)) {
          this.state.blackboard = bbRes.value;
          anyOk = true;
        }
        if (healthRes.status === 'fulfilled' && healthRes.value && typeof healthRes.value === 'object') {
          this.state.clusterHealth = healthRes.value;
          anyOk = true;
        }
        if (radioRes.status === 'fulfilled' && radioRes.value && typeof radioRes.value === 'object') {
          this.state.radio = radioRes.value;
          anyOk = true;
        }
        if (logsRes.status === 'fulfilled' && Array.isArray(logsRes.value)) {
          this.state.logs = logsRes.value;
          anyOk = true;
        }

        this.state.online = anyOk;
        if (anyOk) {
          this.state.lastSyncMs = Date.now();
          this.state.lastError = '';
        } else {
          const firstErr = [wfRes, herdrRes, healthRes].find((r) => r.status === 'rejected');
          this.state.lastError =
            (firstErr && firstErr.reason && firstErr.reason.message) ||
            'Unable to reach Herdr Office';
        }
      } catch (err) {
        this.state.online = false;
        this.state.lastError = err?.message || 'Unable to reach Herdr Office';
      } finally {
        this.state.syncing = false;
        this._notify('sync');
      }
      return this.state.online;
    }

    connectStream() {
      if (!this._baseUrl || !this._EventSource || this.eventSource) return;
      try {
        const es = new this._EventSource(this._baseUrl + '/api/herdr/stream');
        let debounceTimer = null;
        es.onmessage = (ev) => {
          try {
            const payload = JSON.parse(ev.data);
            if (payload && payload.type === 'holodeck_updated' && payload.holodeck) {
              this.state.holodeck = payload.holodeck;
              this._notify('holodeck');
            } else if (payload && payload.status && typeof payload.status === 'object') {
              this.state.herdr = payload.status;
              this.state.online = true;
              this.state.lastSyncMs = Date.now();
              this._notify('stream');
            } else {
              if (!debounceTimer) {
                debounceTimer = setTimeout(() => {
                  debounceTimer = null;
                  this.refreshAll().catch(() => {});
                }, 250);
              }
            }
          } catch (_) {}
        };
        es.onerror = () => {
          this.disconnectStream();
        };
        this.eventSource = es;
      } catch (_) {
        this.eventSource = null;
      }
    }

    disconnectStream() {
      if (this.eventSource) {
        try {
          this.eventSource.close();
        } catch (_) {}
        this.eventSource = null;
      }
    }

    startPolling(intervalMs) {
      this.stopPolling();
      if (!this._baseUrl) return;
      const period = intervalMs || (this.consoleOpen ? 5000 : 15000);
      this.pollTimer = setInterval(() => {
        this.refreshAll().catch(() => {});
      }, period);
    }

    stopPolling() {
      if (this.pollTimer) {
        clearInterval(this.pollTimer);
        this.pollTimer = null;
      }
    }

    async dispatchDirective(targetId, directive, sender = 'Operator') {
      const resp = await this.fetchJson('/api/dispatch', {
        method: 'POST',
        body: { target_id: targetId, directive, sender },
      });
      if (resp.workforce && typeof resp.workforce === 'object') {
        this.state.workforce = resp.workforce;
      }
      this.state.online = true;
      this.state.actionNotice = `Dispatched to ${targetId} (board #${resp.herdr_board_seq ?? '?'})`;
      this._notify('dispatch');
      this.fetchJson('/api/herdr/status')
        .then((s) => {
          this.state.herdr = s;
          this._notify('herdr');
        })
        .catch(() => {});
      return resp;
    }

    async postHerdrMessage({ to, content, tool = '', from = 'Operator', topic = 'herdr:board' }) {
      const resp = await this.fetchJson('/api/herdr/message', {
        method: 'POST',
        body: { from, to, topic, content, tool },
      });
      if (resp.status) this.state.herdr = resp.status;
      this.state.online = true;
      this.state.actionNotice = `Posted slice #${resp.message?.seq ?? '?'} -> ${to || 'triton'}`;
      this._notify('herdr');
      return resp;
    }

    async orchestrateGoal(goal, sender = 'Operator') {
      const resp = await this.fetchJson('/api/herdr/orchestrate', {
        method: 'POST',
        body: { goal, sender },
      });
      if (resp.status) this.state.herdr = resp.status;
      this.state.online = true;
      this.state.actionNotice = `Scuttle orchestrated mission (seq #${resp.message?.seq ?? '?'})`;
      this._notify('herdr');
      return resp;
    }

    async spawnSubagents({ parent_id = 'triton', role = 'Parallel Subagent Worker', directive = '', count = 1 }) {
      try {
        const resp = await this.fetchJson('/api/herdr/spawn', {
          method: 'POST',
          body: { parent_id, role, directive, count: Number(count) || 1 },
        });
        if (resp.status) this.state.herdr = resp.status;
        this.state.online = true;
        this.state.actionNotice = `Spawned ${resp.spawned_count || 0} worker(s) under ${parent_id}`;
        this._notify('herdr');
        return {
          ok: true,
          tylerBlocked: false,
          spawnedIds: resp.spawned_thread_ids || [],
          status: resp.status || this.state.herdr,
        };
      } catch (err) {
        if (err && (err.status === 403 || err.data?.tyler_blocked)) {
          if (err.data?.status) this.state.herdr = err.data.status;
          this.state.actionNotice = `Tyler Gate blocked spawn: ${err.data?.error || err.message}`;
          this._notify('herdr');
          return {
            ok: false,
            tylerBlocked: true,
            error: err.data?.error || err.message,
            spawnedIds: [],
            status: err.data?.status || this.state.herdr,
          };
        }
        throw err;
      }
    }

    async runTylerAction(action, extra = {}) {
      const resp = await this.fetchJson('/api/herdr/tyler', {
        method: 'POST',
        body: { action, ...extra },
      });
      if (resp.status) this.state.herdr = resp.status;
      this.state.online = true;
      if (action === 'health_sweep' && resp.result && resp.result.services_online !== undefined) {
        this.state.actionNotice = `Tyler health sweep: ${resp.result.services_online}/${resp.result.services_total} services online (${resp.result.pool_threads ?? '?'} threads)`;
      } else {
        this.state.actionNotice = `Tyler action '${action}' completed`;
      }
      this._notify('herdr');
      return resp;
    }

    async blackboardAction(payload) {
      const resp = await this.fetchJson('/api/blackboard', {
        method: 'POST',
        body: payload,
      });
      if (Array.isArray(resp.items)) {
        this.state.blackboard = resp.items;
      }
      this.state.online = true;
      this.state.actionNotice = `Blackboard updated (${payload.action || 'add'})`;
      this._notify('blackboard');
      return resp;
    }

    async radioControl(payload) {
      const resp = await this.fetchJson('/api/radio/control', {
        method: 'POST',
        body: payload,
      });
      this.fetchJson('/api/radio/status')
        .then((r) => {
          this.state.radio = r;
          this._notify('radio');
        })
        .catch(() => {});
      return resp;
    }

    getFortressAgents() {
      const wf = this.state.workforce || {};
      const threads = (this.state.herdr && Array.isArray(this.state.herdr.threads))
        ? this.state.herdr.threads
        : [];
      const threadMap = new Map();
      for (const t of threads) {
        const key = String(t.thread_id || t.agent_id || '').toLowerCase();
        if (key) threadMap.set(key, t);
      }
      return FORTRESS_STATIONS.map((st) => {
        const live = wf[st.id] || {};
        const th = threadMap.get(st.id) || {};
        const sim = this._patrolSims[st.id];
        const phase = sim ? sim.phase : 'at_desk';
        const lmLabel = sim && sim.currentLandmark ? sim.currentLandmark.label : st.zone;
        let derivedSpeech = live.speech || '';
        if (sim && sim.visitedCount > 0) {
          if (phase === 'roaming_game') derivedSpeech = `Roaming → ${lmLabel}`;
          else if (phase === 'inspecting_site') derivedSpeech = `Noting: ${sim.notedIssue || lmLabel}`;
          else if (phase === 'returning_to_desk') derivedSpeech = `Returning to PC: ${sim.notedIssue || lmLabel}`;
          else if (phase === 'working_at_computer') derivedSpeech = `PC [${sim.lastApiKey}]: ${sim.notedIssue || lmLabel}`;
          else if (phase === 'task_complete' && sim.lastModel) derivedSpeech = `Done (${sim.lastModel}): ${lmLabel}`;
        }
        return {
          id: st.id,
          x: sim ? sim.x : st.x,
          z: sim ? sim.z : st.z,
          heading: sim ? sim.heading : st.heading,
          deskX: st.x,
          deskZ: st.z,
          rig: st.rig,
          zone: st.zone,
          team: live.team || st.team || 'Executive & Consensus',
          is_leader: Boolean(live.is_leader ?? st.is_leader),
          name: live.name || st.name,
          avatar: live.avatar || st.avatar,
          role: live.role || st.role,
          room: live.room || st.zone,
          node: live.node || st.node,
          color: live.color || st.color,
          status: (sim && (phase === 'working_at_computer' || phase === 'inspecting_site')) ? 'working' : (live.status || (this.state.online ? 'available' : 'offline')),
          activity: live.activity || (this.state.online ? 'Stationed in Atlantis Fortress' : 'Herdr Office offline'),
          speech: derivedSpeech,
          last_directive: live.last_directive || (sim?.notedIssue || ''),
          last_reply: sim?.lastOpReply || live.last_reply || '',
          threadState: (sim && phase === 'working_at_computer') ? 'running_slice' : (th.state || 'parked'),
          slicesExecuted: Number(th.slices_executed || 0) + (sim ? sim.tasksCompleted : 0),
          isMoving: Boolean(sim && sim.isMoving),
          patrolPhase: phase,
          currentLandmark: lmLabel,
          notedIssue: sim ? sim.notedIssue : '',
          lastApiKey: sim ? sim.lastApiKey : 'GEMINI_API_KEY',
          lastModel: sim ? sim.lastModel : '',
          tasksCompleted: sim ? sim.tasksCompleted : 0,
        };
      });
    }

    findNearbyAgent(px, pz, maxDist = 2.8) {
      let best = null;
      let bestDist = maxDist;
      for (const ag of this.getFortressAgents()) {
        const d = Math.hypot(px - ag.x, pz - ag.z);
        if (d <= bestDist) {
          bestDist = d;
          best = ag;
        }
      }
      return best;
    }

    _buildNotedIssueForLandmark(lm, telemetry = {}, idx = 0) {
      const checks = Array.isArray(lm.checks) && lm.checks.length ? lm.checks : ['Inspect geometry & runtime telemetry'];
      const base = checks[idx % checks.length];
      if (lm.id === 'dart_pad' && telemetry.dartAlt !== undefined) {
        return `${base} (Dart alt ${Number(telemetry.dartAlt).toFixed(1)}m)`;
      }
      if (lm.id === 'dungeon_gate' && telemetry.wasmUnits !== undefined) {
        return `${base} (${telemetry.wasmUnits} WASM units, ${telemetry.wasmBuildings ?? 0} structs)`;
      }
      if (lm.id === 'holodeck_chamber' && telemetry.holodeckProgram) {
        return `${base} (Program: ${String(telemetry.holodeckProgram).slice(0, 28)})`;
      }
      if (telemetry.fps) {
        return `${base} (${Math.round(telemetry.fps)} FPS)`;
      }
      return base;
    }

    _dispatchGameComputerOp(sim, telemetry = {}) {
      if (sim.inFlight) return;
      const now = Date.now();
      sim.inFlight = true;
      const lm = sim.currentLandmark || GAME_PATROL_LANDMARKS[0];
      const useOpenAi = (this.patrolConfig.apiCycleIdx % 2) === 1;
      this.patrolConfig.apiCycleIdx += 1;
      const preferredKey = useOpenAi ? 'openai' : 'gemini';
      sim.lastApiKey = useOpenAi ? 'OPENAI_API_KEY' : 'GEMINI_API_KEY';

      if (!this._baseUrl || !this._fetch) {
        sim.lastModel = useOpenAi ? 'openai:offline-sim' : 'gemini:offline-sim';
        sim.lastOpReply = `Offline simulation queued op for ${lm.label}: ${sim.notedIssue}`;
        sim.phase = 'task_complete';
        sim.phaseUntilMs = this.patrolConfig.lastTickMs + 4500;
        sim.tasksCompleted += 1;
        sim.inFlight = false;
        return;
      }

      this.patrolConfig.inFlightOps += 1;
      this.patrolConfig.lastGameOpDispatchMs = now;

      this.fetchJson('/api/herdr/game-task', {
        method: 'POST',
        timeoutMs: 12000,
        body: {
          agent_id: sim.id,
          zone_id: lm.id,
          zone_label: lm.label,
          x: Number(sim.x.toFixed(2)),
          z: Number(sim.z.toFixed(2)),
          noted_issue: sim.notedIssue || `Audit ${lm.label}`,
          preferred_key: preferredKey,
          game_telemetry: telemetry || {},
        },
      })
        .then((res) => {
          sim.lastModel = res?.model_used || sim.lastApiKey;
          sim.lastOpReply = res?.reply || 'Computer op completed.';
          sim.tasksCompleted += 1;
          sim.phase = 'task_complete';
          sim.phaseUntilMs = (this.patrolConfig.lastTickMs || now) + 5000;
          this.state.gameOpHistory = [
            {
              agentId: sim.id,
              zoneLabel: lm.label,
              notedIssue: sim.notedIssue,
              apiKeyUsed: res?.api_key_used || sim.lastApiKey,
              modelUsed: sim.lastModel,
              reply: sim.lastOpReply,
              cardId: res?.card_id || '',
              ts: Date.now(),
            },
            ...(this.state.gameOpHistory || []),
          ].slice(0, 18);
          this.fetchJson('/api/blackboard')
            .then((bb) => {
              if (Array.isArray(bb)) this.state.blackboard = bb;
              this._notify('game-task');
            })
            .catch(() => this._notify('game-task'));
        })
        .catch(() => {
          sim.lastModel = 'local-desk-fallback';
          sim.lastOpReply = `Queued ${lm.label} fix (${sim.notedIssue}) locally.`;
          sim.tasksCompleted += 1;
          sim.phase = 'task_complete';
          sim.phaseUntilMs = (this.patrolConfig.lastTickMs || now) + 4500;
        })
        .finally(() => {
          sim.inFlight = false;
          this.patrolConfig.inFlightOps = Math.max(0, this.patrolConfig.inFlightOps - 1);
        });
    }

    _stepSimAlongPath(sim, dt, collider = null) {
      if (!Array.isArray(sim.path) || sim.pathIdx >= sim.path.length) {
        sim.isMoving = false;
        return true;
      }
      const col = collider || createFallbackCollider();
      const target = sim.path[sim.pathIdx];
      let dx = target.x - sim.x;
      let dz = target.z - sim.z;
      const dist = Math.hypot(dx, dz);
      const step = this.patrolConfig.speedMps * dt;
      if (dist <= Math.max(0.28, step)) {
        if (col.clearPath(sim.x, sim.z, target.x, target.z, 0.30) >= 1) {
          sim.x = target.x;
          sim.z = target.z;
          sim.pathIdx += 1;
          if (sim.pathIdx >= sim.path.length) {
            sim.isMoving = false;
            return true;
          }
          sim.isMoving = true;
          return false;
        }
      }
      const rawVx = (dx / Math.max(0.001, dist)) * step;
      const rawVz = (dz / Math.max(0.001, dist)) * step;
      let vx = rawVx;
      let vz = rawVz;
      // 1.1m predictive crowd separation across roaming agents
      for (const otherId of Object.keys(this._patrolSims)) {
        if (otherId === sim.id) continue;
        const other = this._patrolSims[otherId];
        const sx = sim.x - other.x;
        const sz = sim.z - other.z;
        const sDist = Math.hypot(sx, sz);
        if (sDist > 0.02 && sDist < 1.1) {
          const push = ((1.1 - sDist) / 1.1) * step * 0.42;
          vx += (sx / sDist) * push;
          vz += (sz / sDist) * push;
        }
      }
      let moved = false;
      if (col.clearPath(sim.x, sim.z, sim.x + vx, sim.z + vz, 0.30) >= 1) {
        sim.x += vx;
        sim.z += vz;
        moved = true;
      } else if (col.clearPath(sim.x, sim.z, sim.x + rawVx, sim.z + rawVz, 0.30) >= 1) {
        vx = rawVx; vz = rawVz;
        sim.x += rawVx;
        sim.z += rawVz;
        moved = true;
      } else if (Math.abs(rawVx) > 1e-4 && col.clearPath(sim.x, sim.z, sim.x + rawVx, sim.z, 0.30) >= 1) {
        vx = rawVx; vz = 0;
        sim.x += rawVx;
        moved = true;
      } else if (Math.abs(rawVz) > 1e-4 && col.clearPath(sim.x, sim.z, sim.x, sim.z + rawVz, 0.30) >= 1) {
        vx = 0; vz = rawVz;
        sim.z += rawVz;
        moved = true;
      } else {
        const finalPt = sim.path[sim.path.length - 1];
        const rerouted = buildPatrolPath(sim.x, sim.z, finalPt.x, finalPt.z, col);
        if (rerouted.length > 0) {
          sim.path = rerouted;
          sim.pathIdx = 0;
        }
      }
      if (moved) {
        sim.heading = Math.atan2(vx, vz);
      }
      sim.isMoving = true;
      return false;
    }

    tickGamePatrol(nowMs, telemetry = {}, collider = null) {
      if (!this.patrolConfig.enabled || typeof nowMs !== 'number' || !Number.isFinite(nowMs)) return;
      const col = collider || createFallbackCollider();
      const prev = this.patrolConfig.lastTickMs;
      this.patrolConfig.lastTickMs = nowMs;
      if (!prev) {
        for (const sim of Object.values(this._patrolSims)) {
          if (sim.phase === 'at_desk' && !sim.phaseUntilMs) {
            sim.phaseUntilMs = nowMs + sim.nextStartOffsetMs;
          }
        }
        return;
      }
      const dt = Math.min(0.1, Math.max(0.001, (nowMs - prev) / 1000));
      const wallNow = Date.now();

      for (const sim of Object.values(this._patrolSims)) {
        if (sim.phase === 'at_desk') {
          sim.isMoving = false;
          sim.heading = sim.deskHeading;
          if (nowMs >= sim.phaseUntilMs) {
            sim.landmarkIdx = (sim.landmarkIdx + 1) % GAME_PATROL_LANDMARKS.length;
            const lm = GAME_PATROL_LANDMARKS[sim.landmarkIdx];
            sim.currentLandmark = lm;
            sim.path = buildPatrolPath(sim.x, sim.z, lm.x, lm.z, col);
            sim.pathIdx = 0;
            sim.visitedCount += 1;
            sim.phase = 'roaming_game';
          }
        } else if (sim.phase === 'roaming_game') {
          const arrived = this._stepSimAlongPath(sim, dt, col);
          if (arrived) {
            sim.phase = 'inspecting_site';
            sim.phaseUntilMs = nowMs + 3500;
            sim.notedIssue = this._buildNotedIssueForLandmark(
              sim.currentLandmark || GAME_PATROL_LANDMARKS[0],
              telemetry,
              sim.visitedCount
            );
          }
        } else if (sim.phase === 'inspecting_site') {
          sim.isMoving = false;
          sim.heading += dt * 1.4;
          if (nowMs >= sim.phaseUntilMs) {
            sim.path = buildPatrolPath(sim.x, sim.z, sim.deskX, sim.deskZ, col);
            sim.pathIdx = 0;
            sim.phase = 'returning_to_desk';
          }
        } else if (sim.phase === 'returning_to_desk') {
          const arrived = this._stepSimAlongPath(sim, dt, col);
          if (arrived) {
            sim.x = sim.deskX;
            sim.z = sim.deskZ;
            sim.heading = sim.deskHeading;
            sim.phase = 'working_at_computer';
            sim.phaseUntilMs = nowMs + 15000;
          }
        } else if (sim.phase === 'working_at_computer') {
          sim.isMoving = false;
          sim.heading = sim.deskHeading;
          if (!sim.inFlight && this.patrolConfig.inFlightOps < 2 && wallNow - this.patrolConfig.lastGameOpDispatchMs >= 4200) {
            this._dispatchGameComputerOp(sim, telemetry);
          } else if (!sim.inFlight && nowMs >= sim.phaseUntilMs) {
            sim.phase = 'task_complete';
            sim.phaseUntilMs = nowMs + 4000;
          }
        } else if (sim.phase === 'task_complete') {
          sim.isMoving = false;
          sim.heading = sim.deskHeading;
          if (nowMs >= sim.phaseUntilMs) {
            sim.phase = 'at_desk';
            sim.phaseUntilMs = nowMs + 1800;
          }
        }
      }

      if (this._baseUrl && this._fetch && wallNow - this.patrolConfig.lastTelemetrySyncMs >= 2500) {
        this.patrolConfig.lastTelemetrySyncMs = wallNow;
        const payloadAgents = Object.values(this._patrolSims).map((s) => ({
          agent_id: s.id,
          x: Number(s.x.toFixed(2)),
          z: Number(s.z.toFixed(2)),
          phase: s.phase,
          zone_id: s.currentLandmark?.id || '',
          zone_label: s.currentLandmark?.label || '',
          noted_issue: s.notedIssue || '',
          api_key_used: s.lastApiKey,
          tasks_completed: s.tasksCompleted,
        }));
        this.fetchJson('/api/herdr/agent-telemetry', {
          method: 'POST',
          timeoutMs: 2500,
          body: { agents: payloadAgents },
        }).catch(() => {});
      }
    }

    setPatrolEnabled(enabled) {
      this.patrolConfig.enabled = Boolean(enabled);
      if (!this.patrolConfig.enabled) {
        for (const sim of Object.values(this._patrolSims)) {
          sim.x = sim.deskX;
          sim.z = sim.deskZ;
          sim.heading = sim.deskHeading;
          sim.isMoving = false;
          sim.phase = 'at_desk';
        }
      }
      this.state.actionNotice = `Autonomous Game Patrol ${this.patrolConfig.enabled ? 'ENABLED' : 'PAUSED'}`;
      this._notify('patrol-toggle');
    }

    triggerGameAuditNow(agentId = null, telemetry = {}) {
      const targetId = agentId || this.state.selectedAgentId || 'triton';
      const sim = this._patrolSims[targetId] || Object.values(this._patrolSims)[0];
      if (!sim) return Promise.resolve(null);
      const lm = sim.currentLandmark || GAME_PATROL_LANDMARKS[0];
      sim.notedIssue = sim.notedIssue || this._buildNotedIssueForLandmark(lm, telemetry, sim.visitedCount + 1);
      sim.x = sim.deskX;
      sim.z = sim.deskZ;
      sim.heading = sim.deskHeading;
      sim.phase = 'working_at_computer';
      sim.visitedCount = Math.max(1, sim.visitedCount);
      this._dispatchGameComputerOp(sim, telemetry);
      this.state.actionNotice = `Dispatched desk API op for ${sim.id} (${lm.label})`;
      this._notify('game-audit');
      return Promise.resolve(sim);
    }

    async getHolodeckState() {
      if (this._baseUrl && this._fetch) {
        try {
          const hd = await this.fetchJson('/api/studio/holodeck/state');
          if (hd && hd.program_name) {
            this.state.holodeck = hd;
            this._notify('holodeck');
          }
        } catch (_) {}
      }
      return this.state.holodeck;
    }

    async materializeHolodeck(payload = {}) {
      if (this._baseUrl && this._fetch) {
        try {
          const res = await this.fetchJson('/api/studio/holodeck/materialize', {
            method: 'POST',
            timeoutMs: 12000,
            body: payload,
          });
          if (res && res.holodeck) {
            this.state.holodeck = res.holodeck;
            this.state.actionNotice = `Holodeck materialized: ${res.holodeck.program_name} (${res.model_used || 'matrix'})`;
            this._notify('holodeck');
            return res;
          }
        } catch (_) {}
      }
      return { success: false, holodeck: this.state.holodeck };
    }

    async updateHolodeckState(patch = {}) {
      this.state.holodeck = { ...this.state.holodeck, ...patch };
      this._notify('holodeck');
      if (this._baseUrl && this._fetch) {
        try {
          const res = await this.fetchJson('/api/studio/holodeck/state', {
            method: 'POST',
            body: patch,
          });
          if (res && res.holodeck) {
            this.state.holodeck = res.holodeck;
            this._notify('holodeck');
          }
          return res;
        } catch (_) {}
      }
      return { success: true, holodeck: this.state.holodeck };
    }

    selectAgent(agentId) {
      if (FORTRESS_STATIONS.some((s) => s.id === agentId) || (this.state.workforce && this.state.workforce[agentId])) {
        this.state.selectedAgentId = agentId;
        this._notify('select');
      }
    }

    setTab(tabId) {
      this.state.activeTab = tabId;
      this._notify('tab');
    }

    onConsoleOpen(agentId = null) {
      this.consoleOpen = true;
      if (agentId) {
        this.state.selectedAgentId = agentId;
        this.state.activeTab = 'tab-workforce';
      }
      this._notify('open');
      this.refreshAll().then((ok) => {
        if (ok && this.consoleOpen) this.connectStream();
      });
      this.startPolling(5000);
    }

    onConsoleClose() {
      this.consoleOpen = false;
      this.disconnectStream();
      if (this.inFortress) this.startPolling(15000);
      else this.stopPolling();
    }

    startBackgroundSync(inFortress = false) {
      this.inFortress = inFortress;
      if (!this._baseUrl) return;
      this.refreshAll().catch(() => {});
      if (inFortress && !this.consoleOpen) {
        this.startPolling(15000);
      }
    }

    getState() {
      return this.state;
    }
  }

  function installDomController(client) {
    if (typeof document === 'undefined') return null;

    const drafts = Object.create(null);

    function captureDrafts(rootEl) {
      if (!rootEl) return null;
      const active = document.activeElement;
      const focusedId = active && rootEl.contains(active) && active.id ? active.id : null;
      const selStart = focusedId && typeof active.selectionStart === 'number' ? active.selectionStart : null;
      const selEnd = focusedId && typeof active.selectionEnd === 'number' ? active.selectionEnd : null;
      for (const el of rootEl.querySelectorAll('input[id], textarea[id], select[id]')) {
        drafts[el.id] = el.value;
      }
      return { focusedId, selStart, selEnd };
    }

    function restoreDrafts(rootEl, focusState) {
      if (!rootEl) return;
      for (const el of rootEl.querySelectorAll('input[id], textarea[id], select[id]')) {
        if (Object.prototype.hasOwnProperty.call(drafts, el.id)) {
          el.value = drafts[el.id];
        }
      }
      if (focusState && focusState.focusedId) {
        const target = document.getElementById(focusState.focusedId);
        if (target && typeof target.focus === 'function') {
          try {
            target.focus({ preventScroll: true });
            if (focusState.selStart !== null && typeof target.setSelectionRange === 'function') {
              target.setSelectionRange(focusState.selStart, focusState.selEnd);
            }
          } catch (_) {}
        }
      }
    }

    function updateBadges() {
      const s = client.state;
      const hudBtn = document.getElementById('herdr-office-hud-btn');
      const agents = client.getFortressAgents();
      if (hudBtn) {
        if (!s.baseUrl) hudBtn.textContent = '🏢 Kuroshio Boardroom';
        else if (s.online) hudBtn.textContent = `🏢 Kuroshio Boardroom · Live (${agents.length})`;
        else hudBtn.textContent = '🏢 Kuroshio Boardroom · Offline';
      }
      const badge = document.getElementById('herdr-office-conn-badge');
      if (badge) {
        if (!s.baseUrl) {
          badge.textContent = 'UNCONFIGURED';
          badge.style.color = '#fbbf24';
          badge.style.borderColor = '#92400e';
        } else if (s.online) {
          const seq = s.herdr?.board_head_seq ?? 0;
          badge.textContent = `ONLINE · ${agents.length} AGENTS · SEQ #${seq}`;
          badge.style.color = '#00ff9d';
          badge.style.borderColor = '#059669';
        } else {
          badge.textContent = 'OFFLINE';
          badge.style.color = '#f87171';
          badge.style.borderColor = '#991b1b';
        }
      }
    }

    function renderWorkforceTab(agents) {
      const s = client.state;
      const selected = agents.find((a) => a.id === s.selectedAgentId) || agents[0];

      const teamOrder = ['Command & Oversight', 'Executive & Consensus', 'Executive & Marketing', 'Strategy & Trading'];
      const teamsMap = new Map();
      for (const a of agents) {
        const team = a.team || 'Operations';
        if (!teamsMap.has(team)) teamsMap.set(team, []);
        teamsMap.get(team).push(a);
      }
      const orderedTeams = [
        ...teamOrder.filter((t) => teamsMap.has(t)),
        ...[...teamsMap.keys()].filter((t) => !teamOrder.includes(t)),
      ];

      const orgHtml = orderedTeams
        .map((teamName) => {
          const list = teamsMap
            .get(teamName)
            .slice()
            .sort((a, b) => Number(b.is_leader) - Number(a.is_leader));
          const rows = list
            .map((a) => {
              const isSel = selected && a.id === selected.id;
              const isOnline = a.status !== 'offline';
              const statusColor = a.status === 'working' ? '#00ff9d' : a.status === 'waiting' ? '#feca57' : isOnline ? '#6ce9ff' : '#94a3b8';
              return `
                <button type="button" data-herdr-select="${escapeHtml(a.id)}" style="width:100%;text-align:left;background:${isSel ? 'rgba(0,242,254,0.14)' : '#0a1626'};border:1px solid ${isSel ? '#00f2fe' : '#16314c'};border-radius:7px;padding:6px 8px;color:#e2f3ff;cursor:pointer;display:flex;align-items:center;gap:7px">
                  <span style="width:24px;height:24px;border-radius:6px;background:#06101c;border:1.5px solid ${escapeHtml(a.color)};display:flex;align-items:center;justify-content:center;font-size:13px;flex-shrink:0">${escapeHtml(a.avatar)}</span>
                  <span style="min-width:0;flex:1">
                    <span style="display:flex;justify-content:space-between;align-items:center;gap:4px">
                      <span style="font-weight:800;font-size:11px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${escapeHtml(a.name)}${a.is_leader && !/[★⚜]/.test(a.name) ? ' ★' : ''}</span>
                      <span style="font-size:9px;font-weight:800;color:${statusColor};text-transform:uppercase;flex-shrink:0">● ${escapeHtml(a.status)}</span>
                    </span>
                    <span style="display:block;font-size:9.5px;color:#8ba4be;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${escapeHtml(a.role)}</span>
                  </span>
                </button>`;
            })
            .join('');
          return `
            <div style="margin-bottom:8px">
              <div style="display:flex;justify-content:space-between;font-size:9.5px;font-weight:800;letter-spacing:0.05em;text-transform:uppercase;color:#6ce9ff;padding:2px 2px 4px">
                <span>▾ ${escapeHtml(teamName)}</span>
                <span style="color:#8ba4be">${list.length}</span>
              </div>
              <div style="display:flex;flex-direction:column;gap:4px">${rows}</div>
            </div>`;
        })
        .join('');

      const floorPinsHtml = agents
        .map((a) => {
          const isSel = selected && a.id === selected.id;
          const leftPct = Math.max(4, Math.min(96, ((a.x + 15) / 30) * 100));
          const topPct = Math.max(5, Math.min(95, ((a.z + 44) / 32) * 100));
          const statusColor = a.status === 'working' ? '#00ff9d' : a.status === 'waiting' ? '#feca57' : a.status !== 'offline' ? '#6ce9ff' : '#94a3b8';
          return `
            <button type="button" data-herdr-select="${escapeHtml(a.id)}" title="${escapeHtml(a.name)} · ${escapeHtml(a.zone)}" style="position:absolute;left:${leftPct.toFixed(2)}%;top:${topPct.toFixed(2)}%;transform:translate(-50%,-50%);background:${isSel ? '#0c2d45' : 'rgba(6,15,28,0.92)'};border:1.5px solid ${isSel ? '#00f2fe' : statusColor};border-radius:999px;padding:2px 6px;color:#f1f5f9;cursor:pointer;display:flex;align-items:center;gap:3px;font-size:10px;font-weight:800;white-space:nowrap;box-shadow:${isSel ? '0 0 10px rgba(0,242,254,0.55)' : '0 2px 6px rgba(0,0,0,0.65)'};z-index:${isSel ? 5 : 3}">
              <span>${escapeHtml(a.avatar)}</span>
              <span>${escapeHtml(a.name)}</span>
            </button>`;
        })
        .join('');

      const floorPlanHtml = `
        <div style="background:#050c17;border:1px solid #1a3c5a;border-radius:10px;padding:10px;display:flex;flex-direction:column;gap:6px">
          <div style="display:flex;justify-content:space-between;align-items:center;font-size:10.5px;color:#8ba4be">
            <span style="font-weight:800;color:#6ce9ff">🧊 Kuroshio Boardroom 3D Wing Map (Click Agent to Inspect &amp; Dispatch)</span>
            <span>x ∈ [-15, 15] · z ∈ [-44, -12]</span>
          </div>
          <div data-herdr-floorplan="1" style="position:relative;width:100%;height:310px;background:radial-gradient(circle at 50% 55%,rgba(14,45,72,0.45),#030912);border:1px solid #1f4b6e;border-radius:8px;overflow:hidden">
            <div style="position:absolute;left:0;top:0;width:36.67%;height:28.12%;border-right:1px dashed #255a74;border-bottom:1px dashed #255a74;background:rgba(6,182,212,0.06);padding:4px 6px;box-sizing:border-box">
              <div style="font-size:9px;font-weight:800;color:#6ce9ff">MEETING ROOM</div>
              <div style="font-size:8.5px;color:#8ba4be">📡 Sonar Radar · 🎮 Studio Portal</div>
            </div>
            <div style="position:absolute;left:36.67%;top:0;width:26.66%;height:28.12%;border-right:1px dashed #255a74;border-bottom:1px dashed #255a74;background:rgba(56,189,248,0.05);padding:4px 6px;box-sizing:border-box;text-align:center">
              <div style="font-size:9px;font-weight:800;color:#93c5fd">COMMAND &amp; GATE</div>
              <div style="font-size:8.5px;color:#8ba4be">🗺️ Map Table · Dungeon</div>
            </div>
            <div style="position:absolute;left:63.33%;top:0;width:36.67%;height:28.12%;border-bottom:1px dashed #255a74;background:rgba(168,85,247,0.05);padding:4px 6px;box-sizing:border-box;text-align:right">
              <div style="font-size:9px;font-weight:800;color:#c084fc">ARCADE BAY</div>
              <div style="font-size:8.5px;color:#8ba4be">🕹️ East Cabinets</div>
            </div>
            <div style="position:absolute;left:0;top:28.12%;width:36.67%;height:71.88%;border-right:1px solid #267386;background:rgba(56,189,248,0.05);padding:5px 6px;box-sizing:border-box">
              <div style="font-size:9px;font-weight:800;color:#38bdf8">WEST WING · EXEC &amp; MARKETING</div>
              <div style="position:absolute;left:6px;bottom:5px;right:6px;padding:3px 5px;border-radius:5px;border:1px dashed #a855f7;background:rgba(168,85,247,0.1);font-size:8.5px;color:#e9d5ff;text-align:center">📻 Seven Daughters 24/7 Siren Radio DJ Booth</div>
            </div>
            <div style="position:absolute;left:36.67%;top:28.12%;width:26.66%;height:71.88%;border-right:1px solid #267386;background:rgba(15,23,42,0.28);padding:5px 6px;box-sizing:border-box;text-align:center">
              <div style="font-size:9px;font-weight:800;color:#feca57">CENTRAL ATRIUM</div>
              <div style="font-size:8.5px;color:#93c5fd;margin-top:2px">🌐 Nautilus Globe</div>
              <div style="position:absolute;left:6px;bottom:5px;right:6px;font-size:8.5px;color:#fde68a">🦅 Tyler Gate Entrance</div>
            </div>
            <div style="position:absolute;left:63.33%;top:28.12%;width:36.67%;height:71.88%;background:rgba(192,132,252,0.05);padding:5px 6px;box-sizing:border-box;text-align:right">
              <div style="font-size:9px;font-weight:800;color:#c084fc">EAST WING · TRADING &amp; LOUNGE</div>
              <div style="font-size:8.5px;color:#86efac;margin-top:2px">🔒 Coral Escrow · 🎲 Game Table</div>
              <div style="position:absolute;left:6px;bottom:5px;right:6px;padding:3px 5px;border-radius:5px;border:1px dashed #14b8a6;background:rgba(20,184,166,0.1);font-size:8.5px;color:#99f6e4;text-align:center">🛋️ Break Lounge &amp; Ping-Pong</div>
            </div>
            ${floorPinsHtml}
          </div>
        </div>`;

      const detailHtml = selected
        ? `
          <div style="background:#071424;border:1px solid #267386;border-radius:10px;padding:12px;margin-top:10px">
            <div style="display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;align-items:center;margin-bottom:8px">
              <div>
                <div style="font-size:14px;font-weight:800;color:#6ce9ff">${escapeHtml(selected.avatar)} ${escapeHtml(selected.name)} — ${escapeHtml(selected.role)}</div>
                <div style="font-size:11px;color:#8ba4be">Team: <b style="color:#93c5fd">${escapeHtml(selected.team)}</b> · Station: ${escapeHtml(selected.zone)} · Node: <code>${escapeHtml(selected.node)}</code> · Thread: <b>${escapeHtml(selected.threadState)}</b> (${selected.slicesExecuted} slices)</div>
              </div>
            </div>
            <div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:8px">
              <input id="herdr-dispatch-input" type="text" placeholder="Send live directive to ${escapeHtml(selected.name)}…" style="flex:1;min-width:220px;background:#040a14;border:1px solid #255a74;border-radius:6px;padding:7px 10px;color:#fff;font-size:12px" />
              <button type="button" id="herdr-dispatch-send" style="background:#00c48c;border:0;border-radius:6px;padding:7px 14px;color:#021018;font-weight:800;cursor:pointer;font-size:12px">Send Directive</button>
              <button type="button" data-herdr-quick="Status report" style="background:#0d2238;border:1px solid #1a3c5a;border-radius:6px;padding:6px 9px;color:#9bdfff;font-size:11px;cursor:pointer">Status report</button>
              <button type="button" data-herdr-quick="Audit cluster" style="background:#0d2238;border:1px solid #1a3c5a;border-radius:6px;padding:6px 9px;color:#9bdfff;font-size:11px;cursor:pointer">Audit cluster</button>
              <button type="button" data-herdr-quick="What song is playing on the radio right now?" style="background:#0d2238;border:1px solid #1a3c5a;border-radius:6px;padding:6px 9px;color:#9bdfff;font-size:11px;cursor:pointer">Radio track</button>
            </div>
            <div style="font-size:11px;color:#a0b8d0;background:#040b16;border:1px solid #152c44;border-radius:6px;padding:8px;line-height:1.45">
              <div><b style="color:#6ce9ff">Activity:</b> ${escapeHtml(selected.activity)}</div>
              <div><b style="color:#feca57">Last Directive:</b> ${escapeHtml(selected.last_directive || 'None yet')}</div>
              <div style="margin-top:4px"><b style="color:#00ff9d">Latest Reply:</b> ${escapeHtml(selected.last_reply || 'No reply yet')}</div>
            </div>
          </div>`
        : '';

      const patrolRowsHtml = agents
        .map((a) => {
          const ph = a.patrolPhase || 'at_desk';
          const phColor = ph === 'working_at_computer' ? '#00ff9d' : ph === 'inspecting_site' ? '#feca57' : ph === 'task_complete' ? '#34d399' : '#6ce9ff';
          const keyBadge = a.lastApiKey === 'OPENAI_API_KEY' ? 'OAI' : 'GEM';
          return `<div style="display:flex;justify-content:space-between;align-items:center;gap:6px;padding:3px 6px;border-bottom:1px solid #12263c;font-size:10px">
            <span style="font-weight:700;color:#fff">${escapeHtml(a.avatar)} ${escapeHtml(a.name)}</span>
            <span style="color:${phColor};font-weight:800">${escapeHtml(ph)}</span>
            <span style="color:#93c5fd">${escapeHtml(a.currentLandmark || a.zone)}</span>
            <span style="color:#feca57;font-family:monospace">[${keyBadge} · ${a.tasksCompleted || 0}]</span>
          </div>`;
        })
        .join('');

      const opHistHtml = (s.gameOpHistory || [])
        .slice(0, 5)
        .map(
          (op) => `<div style="padding:4px 6px;border-bottom:1px solid #12263c;font-size:10px;color:#cbd5e1">
            <b style="color:#00ff9d">${escapeHtml(op.agentId)}</b> @ <b>${escapeHtml(op.zoneLabel)}</b> [${escapeHtml(op.modelUsed || op.apiKeyUsed)}]: ${escapeHtml((op.reply || op.notedIssue || '').slice(0, 140))}
          </div>`
        )
        .join('') || '<div style="padding:6px;color:#8ba4be;font-size:10px">Agents are roaming the game world to log findings…</div>';

      const patrolPanelHtml = `
        <div style="background:#071424;border:1px solid #1f4b6e;border-radius:10px;padding:10px;margin-top:10px">
          <div style="display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:6px;margin-bottom:6px">
            <span style="font-size:11.5px;font-weight:800;color:#00ff9d">🎮 Autonomous Game Patrol &amp; Desk Computer API Ops</span>
            <div style="display:flex;gap:6px">
              <button type="button" id="herdr-patrol-toggle" style="background:${client.patrolConfig.enabled ? '#064e3b' : '#2b1116'};border:1px solid ${client.patrolConfig.enabled ? '#00ff9d' : '#f87171'};border-radius:5px;padding:4px 9px;color:#fff;font-size:10.5px;font-weight:700;cursor:pointer">${client.patrolConfig.enabled ? '⏸ Pause Game Patrol' : '▶ Resume Game Patrol'}</button>
              <button type="button" id="herdr-patrol-audit-now" style="background:#0d2238;border:1px solid #feca57;border-radius:5px;padding:4px 9px;color:#feca57;font-size:10.5px;font-weight:700;cursor:pointer">⚡ Dispatch Immediate Game Audit</button>
            </div>
          </div>
          <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(270px,1fr));gap:8px">
            <div style="max-height:130px;overflow:auto;background:#040b16;border:1px solid #152c44;border-radius:6px">${patrolRowsHtml}</div>
            <div style="max-height:130px;overflow:auto;background:#040b16;border:1px solid #152c44;border-radius:6px">${opHistHtml}</div>
          </div>
        </div>`;

      return `
        <div style="display:flex;flex-wrap:wrap;gap:10px;align-items:stretch">
          <div style="flex:1 1 240px;max-height:350px;overflow:auto;background:#050c17;border:1px solid #1a3c5a;border-radius:10px;padding:8px">${orgHtml}</div>
          <div style="flex:2 1 380px;min-width:280px">${floorPlanHtml}</div>
        </div>${detailHtml}${patrolPanelHtml}`;
    }

    function renderHerdrTab(agents) {
      const h = client.state.herdr;
      const counts = (h && h.counts) || {};
      const ov = (h && h.overseer) || {};
      const board = (h && Array.isArray(h.board_messages)) ? h.board_messages : [];
      const threads = (h && Array.isArray(h.threads)) ? h.threads : [];
      const keys = (h && h.ai_keys) || {};
      const lockdown = Boolean(ov.tyler_lockdown);

      const agentOpts = agents
        .map((a) => `<option value="${escapeHtml(a.id)}">${escapeHtml(a.name)} (${escapeHtml(a.id)})</option>`)
        .join('');

      const boardHtml = board
        .slice(0, 14)
        .map(
          (m) => `
          <div style="padding:6px 8px;border-bottom:1px solid #12263c;font-size:11px">
            <div style="display:flex;justify-content:space-between;color:#6ce9ff;font-size:10px">
              <span><b>#${escapeHtml(m.seq)}</b> · ${escapeHtml(m.from)} → <b>${escapeHtml(m.to)}</b> [${escapeHtml(m.kind)}]</span>
              <span style="color:#8ba4be">${escapeHtml(m.topic)}</span>
            </div>
            <div style="color:#e2f3ff;margin-top:2px;white-space:pre-wrap">${escapeHtml(m.content)}</div>
          </div>`
        )
        .join('') || '<div style="padding:10px;color:#8ba4be;font-size:11px">No board messages yet.</div>';

      const threadsHtml = threads
        .map(
          (t) => `
          <tr style="border-bottom:1px solid #12263c;font-size:11px">
            <td style="padding:5px 6px;color:#fff;font-weight:700">${escapeHtml(t.avatar || '')} ${escapeHtml(t.name)}</td>
            <td style="padding:5px 6px;color:${t.state === 'running_slice' ? '#00ff9d' : '#6ce9ff'}">${escapeHtml(t.state)}</td>
            <td style="padding:5px 6px;color:#feca57">${escapeHtml(t.slices_executed ?? 0)}</td>
            <td style="padding:5px 6px;color:#a0b8d0;max-width:340px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${escapeHtml(t.last_output || '')}</td>
          </tr>`
        )
        .join('');

      return `
        <div style="display:flex;flex-wrap:wrap;gap:8px;margin-bottom:10px;font-size:11px">
          <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">Runtime: <b style="color:#6ce9ff">${escapeHtml(h?.runtime || 'Disconnected')}</b></div>
          <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">Threads: <b>${escapeHtml(h?.total_agent_threads ?? 0)}</b> (Parked ${counts.parked ?? 0} / Run ${counts.running_slice ?? 0})</div>
          <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">Slices: <b style="color:#00ff9d">${escapeHtml(h?.total_slices_executed ?? 0)}</b></div>
          <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">Tyler Gate: <b style="color:${lockdown ? '#f87171' : '#00ff9d'}">${lockdown ? 'LOCKED' : 'OPEN'}</b> (Checks: ${escapeHtml(ov.gate_checks_passed ?? 0)})</div>
          <div style="background:#0b192a;border:1px solid #1a3c5a;border-radius:7px;padding:6px 10px">AI Vault: <b style="color:${keys.gemini_api_key_ready ? '#00ff9d' : '#feca57'}">Gemini ${keys.gemini_api_key_ready ? 'READY' : 'WAIT'}</b> · <b style="color:${keys.openai_api_key_ready ? '#00ff9d' : '#feca57'}">OpenAI ${keys.openai_api_key_ready ? 'READY' : 'WAIT'}</b></div>
        </div>

        <div style="display:flex;flex-wrap:wrap;gap:6px;margin-bottom:10px">
          <button type="button" data-herdr-tyler="health_sweep" style="background:#0d2238;border:1px solid #00ff9d;border-radius:6px;padding:5px 10px;color:#00ff9d;font-weight:700;font-size:11px;cursor:pointer">🦅 Run Health Sweep</button>
          <button type="button" data-herdr-tyler="reap_subagents" style="background:#0d2238;border:1px solid #6ce9ff;border-radius:6px;padding:5px 10px;color:#6ce9ff;font-weight:700;font-size:11px;cursor:pointer">🧹 Reap Subagents</button>
          <button type="button" data-herdr-tyler="${lockdown ? 'unlock' : 'lock'}" style="background:#0d2238;border:1px solid #feca57;border-radius:6px;padding:5px 10px;color:#feca57;font-weight:700;font-size:11px;cursor:pointer">${lockdown ? '🔓 Unlock Tyler Gate' : '🔒 Lock Tyler Gate'}</button>
        </div>

        <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:10px;margin-bottom:10px">
          <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px">
            <div style="font-size:11px;font-weight:800;color:#6ce9ff;margin-bottom:6px">🦅 Scuttle Multi-Agent Orchestrator</div>
            <div style="display:flex;gap:6px">
              <input id="herdr-orch-goal" type="text" placeholder="Mission goal for Scuttle…" style="flex:1;background:#040a14;border:1px solid #255a74;border-radius:6px;padding:6px 8px;color:#fff;font-size:11px" />
              <button type="button" id="herdr-orch-send" style="background:#43d4e5;border:0;border-radius:6px;padding:6px 10px;color:#021018;font-weight:800;font-size:11px;cursor:pointer">Orchestrate</button>
            </div>
          </div>

          <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px">
            <div style="font-size:11px;font-weight:800;color:#00ff9d;margin-bottom:6px">📨 Post Cooperative Slice Message</div>
            <div style="display:flex;gap:4px;flex-wrap:wrap">
              <select id="herdr-msg-to" style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px;color:#fff;font-size:11px">${agentOpts}<option value="scuttle">Scuttle (scuttle)</option></select>
              <select id="herdr-msg-tool" style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px;color:#fff;font-size:11px">
                <option value="">normal</option>
                <option value="shell">shell</option>
                <option value="spawn_thread">spawn_thread</option>
                <option value="sleep">sleep</option>
                <option value="gemini_heavy">gemini_heavy</option>
                <option value="orchestrate">orchestrate</option>
                <option value="oversee">oversee</option>
              </select>
              <input id="herdr-msg-content" type="text" placeholder="Slice prompt…" style="flex:1;min-width:130px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px 8px;color:#fff;font-size:11px" />
              <button type="button" id="herdr-msg-send" style="background:#00ff9d;border:0;border-radius:5px;padding:5px 10px;color:#021018;font-weight:800;font-size:11px;cursor:pointer">Post</button>
            </div>
          </div>
        </div>

        <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px;margin-bottom:10px">
          <div style="font-size:11px;font-weight:800;color:#feca57;margin-bottom:6px">🧵 Spawn Parallel Subagents</div>
          <div style="display:flex;gap:6px;flex-wrap:wrap">
            <select id="herdr-spawn-parent" style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px;color:#fff;font-size:11px">
              <option value="triton">triton</option>
              <option value="ursula">ursula</option>
              <option value="sebastian">sebastian</option>
              <option value="scuttle">scuttle</option>
            </select>
            <input id="herdr-spawn-role" type="text" placeholder="Worker role (e.g. Mesh Auditor)" style="width:180px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px 8px;color:#fff;font-size:11px" />
            <input id="herdr-spawn-directive" type="text" placeholder="Task directive…" style="flex:1;min-width:180px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px 8px;color:#fff;font-size:11px" />
            <input id="herdr-spawn-count" type="number" min="1" max="8" value="1" style="width:54px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:5px;color:#fff;font-size:11px" />
            <button type="button" id="herdr-spawn-send" style="background:#feca57;border:0;border-radius:5px;padding:5px 12px;color:#021018;font-weight:800;font-size:11px;cursor:pointer">Spawn</button>
          </div>
        </div>

        <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:10px">
          <div style="background:#040b16;border:1px solid #162c46;border-radius:8px;max-height:240px;overflow:auto">
            <div style="padding:7px 9px;font-size:11px;font-weight:800;color:#6ce9ff;border-bottom:1px solid #12263c">In-Order Message Board</div>
            ${boardHtml}
          </div>
          <div style="background:#040b16;border:1px solid #162c46;border-radius:8px;max-height:240px;overflow:auto">
            <div style="padding:7px 9px;font-size:11px;font-weight:800;color:#00ff9d;border-bottom:1px solid #12263c">Executor Thread Pool (${threads.length})</div>
            <table style="width:100%;border-collapse:collapse"><tbody>${threadsHtml}</tbody></table>
          </div>
        </div>`;
    }

    function renderBlackboardTab(agents) {
      const cards = Array.isArray(client.state.blackboard) ? client.state.blackboard : [];
      const ownerOpts = agents
        .map((a) => `<option value="${escapeHtml(a.id)}">${escapeHtml(a.name)}</option>`)
        .join('');
      const cardsHtml = cards
        .map((c) => {
          const stColor = c.status === 'done' ? '#00ff9d' : c.status === 'in_progress' ? '#feca57' : '#6ce9ff';
          return `
            <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px;display:flex;flex-direction:column;gap:5px">
              <div style="display:flex;justify-content:space-between;gap:8px;align-items:center">
                <span style="font-weight:800;font-size:12px;color:#fff">${escapeHtml(c.title)}</span>
                <div style="display:flex;gap:6px;align-items:center;font-size:10px">
                  <span style="padding:2px 6px;border-radius:4px;background:#0d2238;color:#feca57">${escapeHtml(c.priority || 'MEDIUM')}</span>
                  <span style="padding:2px 6px;border-radius:4px;background:#0d2238;color:${stColor};text-transform:uppercase">${escapeHtml(c.status || 'todo')}</span>
                </div>
              </div>
              <div style="font-size:10.5px;color:#6ce9ff">${escapeHtml(c.track || 'General')} · Owner: <b>${escapeHtml(c.owner || 'triton')}</b> · ID: <code>${escapeHtml(c.id)}</code></div>
              ${c.details ? `<div style="font-size:11px;color:#a0b8d0;line-height:1.4">${escapeHtml(c.details)}</div>` : ''}
              <div style="display:flex;gap:6px;margin-top:4px">
                <button type="button" data-bb-toggle="${escapeHtml(c.id)}" style="background:#0d2238;border:1px solid #267386;border-radius:5px;padding:4px 9px;color:#6ce9ff;font-size:10.5px;cursor:pointer">Cycle Status</button>
                <button type="button" data-bb-delete="${escapeHtml(c.id)}" style="background:#2b1116;border:1px solid #7f1d1d;border-radius:5px;padding:4px 9px;color:#fca5a5;font-size:10.5px;cursor:pointer">Delete</button>
              </div>
            </div>`;
        })
        .join('') || '<div style="color:#8ba4be;font-size:12px;padding:12px">No blackboard cards loaded.</div>';

      return `
        <div style="background:#071424;border:1px solid #267386;border-radius:8px;padding:10px;margin-bottom:10px">
          <div style="font-size:11px;font-weight:800;color:#6ce9ff;margin-bottom:6px">Add Swarm Blackboard Card</div>
          <div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:6px">
            <input id="bb-new-title" type="text" placeholder="Task title…" style="flex:2;min-width:180px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px 8px;color:#fff;font-size:11px" />
            <input id="bb-new-track" type="text" value="Strategic Product Suggestions" style="width:190px;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px 8px;color:#fff;font-size:11px" />
            <select id="bb-new-owner" style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px;color:#fff;font-size:11px">${ownerOpts}</select>
            <select id="bb-new-prio" style="background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px;color:#fff;font-size:11px">
              <option value="CRITICAL">CRITICAL</option>
              <option value="HIGH" selected>HIGH</option>
              <option value="MEDIUM">MEDIUM</option>
            </select>
          </div>
          <div style="display:flex;gap:6px">
            <input id="bb-new-details" type="text" placeholder="Details / verification criteria…" style="flex:1;background:#040a14;border:1px solid #255a74;border-radius:5px;padding:6px 8px;color:#fff;font-size:11px" />
            <button type="button" id="bb-add-send" style="background:#00ff9d;border:0;border-radius:5px;padding:6px 12px;color:#021018;font-weight:800;font-size:11px;cursor:pointer">+ Add Card</button>
          </div>
        </div>
        <div style="display:flex;flex-direction:column;gap:8px;max-height:360px;overflow:auto">${cardsHtml}</div>`;
    }

    function renderClusterTab() {
      const services = (client.state.clusterHealth && client.state.clusterHealth.services) || {};
      const entries = Object.entries(services);
      const svcHtml = entries.length
        ? entries
            .map(
              ([name, info]) => `
            <div style="background:#091424;padding:8px;border-radius:6px;border-left:3px solid ${info.online ? '#00ff9d' : '#f87171'}">
              <div style="display:flex;justify-content:space-between;font-weight:700;color:#fff;font-size:11.5px">
                <span>${escapeHtml(name)}</span>
                <span style="color:${info.online ? '#00ff9d' : '#f87171'}">${info.online ? 'ONLINE' : 'OFFLINE'}</span>
              </div>
              <div style="color:#8ba4be;font-size:10.5px"><code>${escapeHtml(info.endpoint || '')}</code></div>
            </div>`
            )
            .join('')
        : '<div style="color:#8ba4be;font-size:11px">Cluster health unavailable — check endpoint connection.</div>';

      const radio = client.state.radio;
      const active = radio?.active_daughter;
      const daughters = Array.isArray(radio?.daughters) ? radio.daughters : [];
      const daughterBtns = daughters
        .map(
          (d, idx) =>
            `<button type="button" data-radio-daughter="${idx}" style="background:${active?.name === d.name ? '#164e63' : '#0b192a'};border:1px solid ${active?.name === d.name ? '#00f2fe' : '#1a3c5a'};border-radius:6px;padding:4px 8px;color:#e2f3ff;font-size:10.5px;cursor:pointer">${escapeHtml(d.name)} · ${escapeHtml(d.frequency_hz)}Hz</button>`
        )
        .join('');

      const logs = Array.isArray(client.state.logs) ? client.state.logs.slice(-25).reverse() : [];
      const logsHtml = logs
        .map(
          (l) =>
            `<div style="padding:4px 6px;border-bottom:1px solid #12263c;font-size:10.5px;color:#c7ecff"><b style="color:#6ce9ff">[${escapeHtml(l.action || 'LOG')}]</b> ${escapeHtml(l.target_id || '')}: ${escapeHtml(l.directive || l.reply || JSON.stringify(l))}</div>`
        )
        .join('') || '<div style="padding:8px;color:#8ba4be;font-size:11px">No recent office logs.</div>';

      return `
        <div style="margin-bottom:10px">
          <div style="font-size:12px;font-weight:800;color:#6ce9ff;margin-bottom:6px">📡 Live Cluster Health (:8899/api/cluster/health)</div>
          <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:8px">${svcHtml}</div>
        </div>
        <div style="background:#071424;border:1px solid #1a3c5a;border-radius:8px;padding:10px;margin-bottom:10px">
          <div style="font-size:12px;font-weight:800;color:#feca57;margin-bottom:4px">📻 Seven Daughters 24/7 Siren Theater</div>
          <div style="font-size:11px;color:#e2f3ff;margin-bottom:6px">${active ? `<b>${escapeHtml(active.name)}</b> (${escapeHtml(active.callsign || '')}) · ${escapeHtml(active.freq)} Hz · ${escapeHtml(active.genre)} · Shift ${escapeHtml(active.shift)}` : 'Radio status unavailable'}</div>
          <div style="display:flex;gap:5px;flex-wrap:wrap">${daughterBtns}</div>
        </div>
        <div style="background:#040b16;border:1px solid #162c46;border-radius:8px;max-height:200px;overflow:auto">
          <div style="padding:6px 8px;font-size:11px;font-weight:800;color:#00ff9d;border-bottom:1px solid #12263c">Audit Log Tail (Last 25)</div>
          ${logsHtml}
        </div>`;
    }

    function renderEndpointsTab() {
      const s = client.state;
      const base = s.baseUrl || '';
      const safeWiki = base ? `${base}/wiki` : '#';
      const frameHtml = s.embedFrameLoaded && base
        ? `<div style="margin-top:10px"><div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px"><span style="font-size:11px;color:#00ff9d">Embedded Herdr 3D Office Frame (${escapeHtml(base)})</span><button type="button" id="herdr-unload-frame" style="background:#2b1116;border:1px solid #7f1d1d;border-radius:5px;padding:4px 9px;color:#fca5a5;font-size:11px;cursor:pointer">Unload Frame</button></div><iframe src="${escapeHtml(base)}/" title="Kuroshio 3D Office" style="width:100%;height:520px;border:1px solid #267386;border-radius:8px;background:#02060d"></iframe></div>`
        : `<div style="margin-top:10px"><button type="button" id="herdr-load-frame" ${base ? '' : 'disabled'} style="background:#0d2238;border:1px solid #43d4e5;border-radius:6px;padding:7px 12px;color:#6ce9ff;font-weight:700;font-size:11.5px;cursor:pointer">Load Embedded 3D Office Frame</button></div>`;

      return `
        <div style="background:#071424;border:1px solid #267386;border-radius:8px;padding:12px">
          <div style="font-size:12px;font-weight:800;color:#6ce9ff;margin-bottom:6px">Herdr Rust Office Endpoint Configuration</div>
          <div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:8px">
            <input id="herdr-url-input" type="url" value="${escapeHtml(base)}" placeholder="http://127.0.0.1:8899 or https://office.example.com" style="flex:1;min-width:240px;background:#040a14;border:1px solid #255a74;border-radius:6px;padding:7px 10px;color:#fff;font-size:12px" />
            <button type="button" id="herdr-url-save" style="background:#00ff9d;border:0;border-radius:6px;padding:7px 12px;color:#021018;font-weight:800;font-size:11.5px;cursor:pointer">Connect &amp; Save</button>
            <button type="button" id="herdr-url-reset" style="background:#0d2238;border:1px solid #1a3c5a;border-radius:6px;padding:7px 12px;color:#9bdfff;font-size:11.5px;cursor:pointer">Reset Default</button>
          </div>
          <div style="font-size:11px;color:#a0b8d0;margin-bottom:8px">Status: <b style="color:${s.online ? '#00ff9d' : '#fbbf24'}">${s.online ? 'Connected' : escapeHtml(s.lastError || 'Disconnected')}</b></div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;font-size:11px">
            ${base ? `<a href="${escapeHtml(base)}/" target="_blank" rel="noopener noreferrer" style="color:#6ce9ff;text-decoration:none;padding:5px 10px;background:#0d2238;border:1px solid #1a3c5a;border-radius:6px">Open Full 3D Office ↗</a>` : ''}
            ${base ? `<a href="${escapeHtml(safeWiki)}" target="_blank" rel="noopener noreferrer" style="color:#00ff9d;text-decoration:none;padding:5px 10px;background:#0d2238;border:1px solid #00ff9d;border-radius:6px">Open Live Wiki ↗</a>` : ''}
            <a href="http://127.0.0.1:5050/" target="_blank" rel="noopener noreferrer" style="color:#feca57;text-decoration:none;padding:5px 10px;background:#0d2238;border:1px solid #feca57;border-radius:6px">Open Codex Studio (:5050) ↗</a>
          </div>
          ${frameHtml}
        </div>`;
    }

    function renderConsole() {
      updateBadges();
      const container = document.getElementById('herdr-office-root');
      if (!container) return;

      const s = client.state;
      const agents = client.getFortressAgents();
      const focusState = captureDrafts(container);

      const tabs = [
        ['tab-workforce', `👥 Workforce & Dispatch (${agents.length})`],
        ['tab-herdr', `🦅 Herdr M:N Pool (${s.herdr?.board_head_seq ?? 0})`],
        ['tab-blackboard', `📋 Swarm Blackboard (${s.blackboard.length})`],
        ['tab-cluster', '📡 Cluster, Radio & Logs'],
        ['tab-endpoints', '🔗 Endpoints & Full Office'],
      ];

      const tabBar = tabs
        .map(([id, label]) => {
          const active = s.activeTab === id;
          return `<button type="button" data-herdr-tab="${id}" style="background:${active ? '#12364d' : '#081526'};border:1px solid ${active ? '#00f2fe' : '#1a3c5a'};border-radius:6px;padding:6px 10px;color:${active ? '#fff' : '#8ecae6'};font-weight:700;font-size:11px;cursor:pointer">${label}</button>`;
        })
        .join('');

      let bodyHtml = '';
      if (s.activeTab === 'tab-herdr') bodyHtml = renderHerdrTab(agents);
      else if (s.activeTab === 'tab-blackboard') bodyHtml = renderBlackboardTab(agents);
      else if (s.activeTab === 'tab-cluster') bodyHtml = renderClusterTab();
      else if (s.activeTab === 'tab-endpoints') bodyHtml = renderEndpointsTab();
      else bodyHtml = renderWorkforceTab(agents);

      const noticeBar = s.actionNotice
        ? `<div style="margin-bottom:8px;padding:5px 9px;border-radius:6px;background:rgba(0,255,157,0.1);border:1px solid rgba(0,255,157,0.35);color:#86efac;font-size:11px">${escapeHtml(s.actionNotice)}</div>`
        : s.lastError && !s.online
          ? `<div style="margin-bottom:8px;padding:5px 9px;border-radius:6px;background:rgba(248,113,113,0.1);border:1px solid rgba(248,113,113,0.35);color:#fca5a5;font-size:11px">${escapeHtml(s.lastError)}</div>`
          : '';

      container.innerHTML = `
        <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:6px;margin-bottom:10px">
          <div style="display:flex;flex-wrap:wrap;gap:5px">${tabBar}</div>
          <button type="button" id="herdr-refresh-btn" style="background:#0d2238;border:1px solid #43d4e5;border-radius:6px;padding:5px 10px;color:#6ce9ff;font-size:11px;font-weight:700;cursor:pointer">${s.syncing ? 'Syncing…' : '↻ Refresh Live State'}</button>
        </div>
        ${noticeBar}
        ${bodyHtml}`;

      restoreDrafts(container, focusState);
    }

    function wireEvents() {
      const container = document.getElementById('herdr-office-root');
      if (!container || container.dataset.herdrWired === '1') return;
      container.dataset.herdrWired = '1';

      container.addEventListener('input', (ev) => {
        if (ev.target && ev.target.id) {
          drafts[ev.target.id] = ev.target.value;
        }
      });

      container.addEventListener('change', (ev) => {
        if (ev.target && ev.target.id) {
          drafts[ev.target.id] = ev.target.value;
        }
      });

      container.addEventListener('keydown', (ev) => {
        if (ev.key !== 'Enter' || !ev.target || !ev.target.id) return;
        const enterMap = {
          'herdr-dispatch-input': 'herdr-dispatch-send',
          'herdr-orch-goal': 'herdr-orch-send',
          'herdr-msg-content': 'herdr-msg-send',
          'bb-new-title': 'bb-add-send',
          'bb-new-details': 'bb-add-send',
          'herdr-url-input': 'herdr-url-save',
        };
        const btnId = enterMap[ev.target.id];
        if (btnId) {
          ev.preventDefault();
          document.getElementById(btnId)?.click();
        }
      });

      container.addEventListener('click', async (ev) => {
        const btn = ev.target.closest('button');
        if (!btn) return;

        try {
          if (btn.dataset.herdrTab) {
            client.setTab(btn.dataset.herdrTab);
            return;
          }
          if (btn.id === 'herdr-refresh-btn') {
            await client.refreshAll();
            return;
          }
          if (btn.dataset.herdrSelect) {
            client.selectAgent(btn.dataset.herdrSelect);
            return;
          }
          if (btn.dataset.herdrQuick) {
            const target = client.state.selectedAgentId || 'triton';
            await client.dispatchDirective(target, btn.dataset.herdrQuick);
            return;
          }
          if (btn.id === 'herdr-dispatch-send') {
            const input = document.getElementById('herdr-dispatch-input');
            const msg = (input?.value || '').trim();
            if (!msg) return;
            const target = client.state.selectedAgentId || 'triton';
            drafts['herdr-dispatch-input'] = '';
            if (input) input.value = '';
            await client.dispatchDirective(target, msg);
            return;
          }
          if (btn.dataset.herdrTyler) {
            const act = btn.dataset.herdrTyler;
            if (act === 'lock' || act === 'unlock') {
              await client.runTylerAction('set_lockdown', { lockdown: act === 'lock' });
            } else {
              await client.runTylerAction(act);
            }
            return;
          }
          if (btn.id === 'herdr-orch-send') {
            const goal = (document.getElementById('herdr-orch-goal')?.value || '').trim();
            if (!goal) return;
            await client.orchestrateGoal(goal);
            return;
          }
          if (btn.id === 'herdr-msg-send') {
            const to = document.getElementById('herdr-msg-to')?.value || 'triton';
            const tool = document.getElementById('herdr-msg-tool')?.value || '';
            const content = (document.getElementById('herdr-msg-content')?.value || '').trim();
            if (!content && !tool) return;
            await client.postHerdrMessage({ to, tool, content });
            return;
          }
          if (btn.id === 'herdr-spawn-send') {
            const parent_id = document.getElementById('herdr-spawn-parent')?.value || 'triton';
            const role = (document.getElementById('herdr-spawn-role')?.value || 'Parallel Subagent Worker').trim();
            const directive = (document.getElementById('herdr-spawn-directive')?.value || 'Verify zero-GC slice execution').trim();
            const count = Number(document.getElementById('herdr-spawn-count')?.value || 1);
            await client.spawnSubagents({ parent_id, role, directive, count });
            return;
          }
          if (btn.id === 'bb-add-send') {
            const title = (document.getElementById('bb-new-title')?.value || '').trim();
            if (!title) return;
            const track = (document.getElementById('bb-new-track')?.value || 'Strategic Product Suggestions').trim();
            const owner = document.getElementById('bb-new-owner')?.value || 'triton';
            const priority = document.getElementById('bb-new-prio')?.value || 'HIGH';
            const details = (document.getElementById('bb-new-details')?.value || '').trim();
            drafts['bb-new-title'] = '';
            drafts['bb-new-details'] = '';
            await client.blackboardAction({ action: 'add', title, track, owner, priority, details });
            return;
          }
          if (btn.dataset.bbToggle) {
            await client.blackboardAction({ action: 'toggle', id: btn.dataset.bbToggle });
            return;
          }
          if (btn.dataset.bbDelete) {
            await client.blackboardAction({ action: 'delete', id: btn.dataset.bbDelete });
            return;
          }
          if (btn.dataset.radioDaughter !== undefined) {
            await client.radioControl({ action: 'set_daughter', index: Number(btn.dataset.radioDaughter) });
            return;
          }
          if (btn.id === 'herdr-url-save') {
            const raw = document.getElementById('herdr-url-input')?.value || '';
            await client.setBaseUrl(raw, true);
            return;
          }
          if (btn.id === 'herdr-url-reset') {
            await client.setBaseUrl(DEFAULT_LOCAL_URL, true);
            return;
          }
          if (btn.id === 'herdr-load-frame') {
            client.state.embedFrameLoaded = true;
            renderConsole();
            return;
          }
          if (btn.id === 'herdr-patrol-toggle') {
            client.setPatrolEnabled(!client.patrolConfig.enabled);
            return;
          }
          if (btn.id === 'herdr-patrol-audit-now') {
            await client.triggerGameAuditNow(client.state.selectedAgentId || 'triton');
            return;
          }
          if (btn.id === 'herdr-unload-frame') {
            client.state.embedFrameLoaded = false;
            renderConsole();
          }
        } catch (err) {
          client.state.actionNotice = `Action error: ${err?.message || err}`;
          renderConsole();
        }
      });

      const dialog = document.getElementById('node-office-console');
      if (dialog && dialog.dataset.herdrCloseWired !== '1') {
        dialog.dataset.herdrCloseWired = '1';
        dialog.addEventListener('close', () => client.onConsoleClose());
      }
    }

    client.onUpdate(() => {
      renderConsole();
    });

    const boot = () => {
      wireEvents();
      renderConsole();
      if (client.getBaseUrl()) {
        client.refreshAll().catch(() => {});
      }
    };
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', boot, { once: true });
    } else {
      boot();
    }

    return { renderConsole };
  }

  let defaultClient = null;
  if (typeof window !== 'undefined' && typeof document !== 'undefined') {
    defaultClient = new HerdrOfficeClient();
    installDomController(defaultClient);
  }

  const exported = {
    HerdrOfficeClient,
    FORTRESS_STATIONS,
    GAME_PATROL_LANDMARKS,
    buildPatrolPath,
    sanitizeBaseUrl,
    escapeHtml,
    open(agentId = null) {
      if (!defaultClient) return;
      const dialog = document.getElementById('node-office-console');
      if (dialog && !dialog.open && typeof dialog.showModal === 'function') {
        dialog.showModal();
      }
      if (typeof root.refreshOfficeBrowserCapability === 'function') {
        root.refreshOfficeBrowserCapability();
      }
      defaultClient.onConsoleOpen(agentId);
    },
    onConsoleOpen(agentId = null) {
      if (defaultClient) defaultClient.onConsoleOpen(agentId);
    },
    startBackgroundSync(inFortress = false) {
      if (defaultClient) defaultClient.startBackgroundSync(inFortress);
    },
    refreshAll() {
      return defaultClient ? defaultClient.refreshAll() : Promise.resolve(false);
    },
    getFortressAgents() {
      return defaultClient ? defaultClient.getFortressAgents() : FORTRESS_STATIONS;
    },
    findNearbyAgent(px, pz, maxDist = 2.8) {
      return defaultClient ? defaultClient.findNearbyAgent(px, pz, maxDist) : null;
    },
    getState() {
      return defaultClient ? defaultClient.getState() : null;
    },
    getClient() {
      return defaultClient;
    },
    tickGamePatrol(nowMs, telemetry = {}, collider = null) {
      if (defaultClient) defaultClient.tickGamePatrol(nowMs, telemetry, collider);
    },
    setPatrolEnabled(enabled) {
      if (defaultClient) defaultClient.setPatrolEnabled(enabled);
    },
    triggerGameAuditNow(agentId = null, telemetry = {}) {
      return defaultClient ? defaultClient.triggerGameAuditNow(agentId, telemetry) : Promise.resolve(null);
    },
    getHolodeckState() {
      return defaultClient ? defaultClient.getHolodeckState() : Promise.resolve(null);
    },
    materializeHolodeck(payload = {}) {
      return defaultClient ? defaultClient.materializeHolodeck(payload) : Promise.resolve(null);
    },
    updateHolodeckState(patch = {}) {
      return defaultClient ? defaultClient.updateHolodeckState(patch) : Promise.resolve(null);
    },
  };

  root.HerdrOffice = exported;
  root.CarouselOffice = exported;
  if (typeof module !== 'undefined') {
    module.exports = exported;
  }
})(globalThis);
