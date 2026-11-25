const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const dist = path.join(__dirname, '../dist');
const HerdrOffice = require(path.join(dist, 'herdr-office.js'));
const { HerdrOfficeClient, FORTRESS_STATIONS, sanitizeBaseUrl, escapeHtml } = HerdrOffice;

async function runTests() {
  // 1. sanitizeBaseUrl validation
  assert.equal(sanitizeBaseUrl('http://127.0.0.1:8899/'), 'http://127.0.0.1:8899');
  assert.equal(sanitizeBaseUrl('https://office.tr7n7t7.com///'), 'https://office.tr7n7t7.com');
  assert.equal(sanitizeBaseUrl('javascript:alert(1)'), '');
  assert.equal(sanitizeBaseUrl('not-a-url'), '');
  assert.equal(sanitizeBaseUrl('http://user:pass@127.0.0.1:8899'), '');

  // 2. escapeHtml XSS safety
  assert.equal(
    escapeHtml('<script>alert("x")</script> & \'ok\''),
    '&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &#39;ok&#39;'
  );

  // 3. Extract actual buildAtlantisFortress from dist/index.html and verify zero obstacle overlaps
  const html = fs.readFileSync(path.join(dist, 'index.html'), 'utf8');
  const extract = (name) => html.match(new RegExp('    function ' + name + '\\([\\s\\S]*?\\n    }'))[0];
  const fortressCtx = vm.createContext({
    pushBox() {},
    createMeshVao: () => ({ vao: {}, count: 0 }),
  });
  vm.runInContext(extract('buildAtlantisFortress'), fortressCtx);
  const fortress = fortressCtx.buildAtlantisFortress(() => 10.0);

  assert.equal(FORTRESS_STATIONS.length, 11, 'all 11 Herdr workforce agents must be stationed');
  for (const agent of FORTRESS_STATIONS) {
    assert.ok(Math.abs(agent.x) <= 14.2 && agent.z >= -43.2 && agent.z <= -12.8,
      `${agent.id} (${agent.x}, ${agent.z}) must stay inside fortress interior`);
    assert.ok(fortress.inside(agent.x, agent.z), `${agent.id} must be inside fortress`);
    // Probe a 0.05m step at radius 0.3m via clearPath to prove zero overlap with solid obstacles
    assert.equal(
      fortress.clearPath(agent.x - 0.05, agent.z, agent.x + 0.05, agent.z, 0.3),
      1,
      `${agent.id} at (${agent.x}, ${agent.z}) overlaps a fortress obstacle`
    );
    assert.ok(
      Math.hypot(agent.x - 0, agent.z + 37) >= 4.0,
      `${agent.id} overlaps tactical table interact trigger (0, -37, r=4)`
    );
    assert.ok(
      !(Math.abs(agent.x) < 2.5 && agent.z < -40 && agent.z > -44),
      `${agent.id} overlaps dungeon gate trigger`
    );
    assert.ok(
      Math.hypot(agent.x - 9, agent.z + 32) >= 4.0,
      `${agent.id} overlaps game table interact trigger (9, -32, r=4)`
    );
  }

  // 3b. Canonical wing alignment matching herdr_rust_office & doorway clearance
  const byId = Object.fromEntries(FORTRESS_STATIONS.map((a) => [a.id, a]));
  assert.ok(Math.abs(byId.scuttle.x) < 4, 'scuttle must anchor the Central Atrium');
  for (const id of ['triton', 'sebastian', 'siren', 'kael', 'nautilus', 'echo']) {
    assert.ok(byId[id].x < -4, `${id} must be stationed in the West Wing (Executive & Marketing)`);
  }
  for (const id of ['ursula', 'herdr_arb', 'aegis', 'kraken']) {
    assert.ok(byId[id].x > 4, `${id} must be stationed in the East Wing (Trading & Sales / Lounge)`);
  }
  assert.equal(fortress.clearPath(0, -13, 0, -33.5, 0.3), 1, 'central north-south walk spine must stay clear');
  assert.equal(fortress.clearPath(-5.8, -25.1, 0, -25.1, 0.3), 1, 'west wing doorway must stay clear');
  assert.equal(fortress.clearPath(5.8, -25.1, 0, -25.1, 0.3), 1, 'east wing doorway must stay clear');

  // 3c. Verify 3D Herdr agent scale is human-proportioned (< 1.0, specifically 0.78) in drawHerdrFortressAgents
  const drawScales = [];
  const drawCtx = vm.createContext({
    atlantisDungeonFloor: 0,
    atlantisSurface: { fortress },
    camPos: { x: 0, y: 12, z: -20 },
    footmanPos: { x: 0, z: -20 },
    atlantisGround: true,
    tacticalMapOpen: false,
    xrSession: null,
    canvas: { clientWidth: 1280, clientHeight: 720 },
    window: { innerWidth: 1280, innerHeight: 720 },
    document: { getElementById: () => null },
    meshes: new Proxy({}, { get: (_, name) => name }),
    mat4Model: (...args) => args,
    drawMesh() {},
    drawArticulatedCharacter(_rig, _x, _y, _z, _h, _m, _n, scale) { drawScales.push(scale); },
    globalThis: { HerdrOffice },
  });
  vm.runInContext(extract('drawHerdrFortressAgents'), drawCtx);
  drawCtx.drawHerdrFortressAgents(1000, new Float32Array(16), true);
  assert.equal(drawScales.length, 11, 'drawHerdrFortressAgents should render all 11 agents');
  for (const scale of drawScales) {
    assert.ok(scale > 0.6 && scale < 1.0, `agent scale must be human-sized (< 1.0), got ${scale}`);
    assert.equal(scale, 0.78);
  }

  // 3d. Deterministic 11-agent collision-free patrol test across landmarks using real buildAtlantisFortress collider
  const patrolClient = new HerdrOfficeClient({ baseUrl: '', fetch: null, EventSource: null });
  let simMs = 2000;
  patrolClient.tickGamePatrol(simMs, {}, fortress);
  for (const s of Object.values(patrolClient._patrolSims)) {
    s.phaseUntilMs = simMs; // wake immediately for deterministic walk
  }
  const prevPos = new Map(Object.entries(patrolClient._patrolSims).map(([id, s]) => [id, { x: s.x, z: s.z }]));
  for (let tick = 0; tick < 1800; tick++) {
    simMs += 80;
    patrolClient.tickGamePatrol(simMs, {}, fortress);
    for (const [id, s] of Object.entries(patrolClient._patrolSims)) {
      const prev = prevPos.get(id);
      assert.equal(fortress.blocked(s.x, s.z, 0.25), false, `${id} landed inside obstacle at (${s.x}, ${s.z})`);
      assert.equal(fortress.clearPath(prev.x, prev.z, s.x, s.z, 0.25), 1, `${id} crossed wall from (${prev.x},${prev.z}) to (${s.x},${s.z})`);
      prevPos.set(id, { x: s.x, z: s.z });
    }
  }

  // 4. Verify HerdrOfficeClient against mocked :8899 REST responses
  const calls = [];
  let seqCounter = 2;
  const mockWorkforce = {
    triton: { id: 'triton', name: 'Triton ★', avatar: '🔱', role: 'Chief of Staff & Core Verifier', status: 'working', activity: 'Auditing OpenRaft', room: 'Executive & Marketing', node: 'Seed Pi (10.0.0.58)', speech: 'Quorum Healthy', last_directive: 'None yet', last_reply: 'Online.' },
  };
  let mockHerdr = {
    runtime: 'Herdr M:N Cooperative Slice Executor (Pure Rust)',
    board_head_seq: 2,
    total_agent_threads: 11,
    total_slices_executed: 1,
    counts: { parked: 11, runnable: 0, running_slice: 0, sleeping: 0, subscribed: 0 },
    overseer: { agent_id: 'scuttle', name: 'Scuttle ⚜️', tyler_lockdown: false },
    ai_keys: { gemini_api_key_ready: true, openai_api_key_ready: true },
    board_messages: [{ seq: 2, from: 'scuttle', to: 'scuttle', kind: 'slice_completion', topic: 'herdr:slice_completion', content: 'Boot OK' }],
    threads: [{ thread_id: 'triton', name: 'Triton ★', state: 'parked', slices_executed: 0, last_output: 'Ready' }],
  };
  let mockBb = [{ id: 'fed_1', track: 'Federal', title: 'SAM.gov', owner: 'triton', priority: 'CRITICAL', status: 'todo', details: 'Check' }];

  const mockFetch = async (url, opts = {}) => {
    const u = new URL(url);
    const body = opts.body ? JSON.parse(opts.body) : null;
    calls.push({ method: opts.method || 'GET', path: u.pathname, body });

    const respond = (status, data) => ({
      ok: status >= 200 && status < 300,
      status,
      async text() { return JSON.stringify(data); },
    });

    if (u.pathname === '/api/workforce') return respond(200, mockWorkforce);
    if (u.pathname === '/api/herdr/status') return respond(200, mockHerdr);
    if (u.pathname === '/api/blackboard' && (!opts.method || opts.method === 'GET')) return respond(200, mockBb);
    if (u.pathname === '/api/cluster/health') return respond(200, { status: 'ok', services: { home_node_api: { endpoint: '127.0.0.1:8081', online: true } } });
    if (u.pathname === '/api/radio/status') return respond(200, { active_daughter: { name: 'Alcyone', freq: 528, genre: 'D&B', shift: '08-12' }, daughters: [] });
    if (u.pathname === '/api/logs') return respond(200, [{ action: 'BOOT', target_id: 'office', directive: 'up' }]);

    if (u.pathname === '/api/dispatch') {
      assert.deepEqual(body, { target_id: 'triton', directive: 'audit', sender: 'Operator' });
      seqCounter++;
      mockWorkforce.triton.last_directive = body.directive;
      mockWorkforce.triton.last_reply = 'Audit passed.';
      return respond(200, { success: true, target_id: 'triton', reply: 'Audit passed.', herdr_board_seq: seqCounter, workforce: mockWorkforce });
    }
    if (u.pathname === '/api/herdr/message') {
      seqCounter++;
      mockHerdr = { ...mockHerdr, board_head_seq: seqCounter };
      return respond(200, { success: true, message: { seq: seqCounter }, status: mockHerdr });
    }
    if (u.pathname === '/api/herdr/orchestrate') {
      seqCounter++;
      mockHerdr = { ...mockHerdr, board_head_seq: seqCounter };
      return respond(200, { success: true, message: { seq: seqCounter }, status: mockHerdr });
    }
    if (u.pathname === '/api/herdr/tyler') {
      return respond(200, { success: true, action: body.action, status: mockHerdr });
    }
    if (u.pathname === '/api/herdr/spawn') {
      if (body.role === 'Forbidden') {
        return respond(403, { success: false, tyler_blocked: true, error: 'Tyler Lockdown Active', status: mockHerdr });
      }
      return respond(200, { success: true, spawned_count: body.count, spawned_thread_ids: ['sub_1'], status: mockHerdr });
    }
    if (u.pathname === '/api/blackboard' && opts.method === 'POST') {
      if (body.action === 'add') {
        mockBb = [...mockBb, { id: 'bb_9', title: body.title, status: 'todo', priority: body.priority, owner: body.owner, track: body.track, details: body.details }];
      } else if (body.action === 'toggle') {
        mockBb = mockBb.map((c) => c.id === body.id ? { ...c, status: 'in_progress' } : c);
      } else if (body.action === 'delete') {
        mockBb = mockBb.filter((c) => c.id !== body.id);
      }
      return respond(200, { success: true, items: mockBb });
    }
    return respond(404, { error: 'Not found' });
  };

  const client = new HerdrOfficeClient({ baseUrl: 'http://127.0.0.1:8899', fetch: mockFetch, EventSource: null });
  const ok = await client.refreshAll();
  assert.equal(ok, true);
  assert.equal(client.state.online, true);
  assert.equal(client.state.blackboard.length, 1);
  assert.equal(client.state.clusterHealth.services.home_node_api.online, true);

  await client.dispatchDirective('triton', 'audit');
  assert.equal(client.state.workforce.triton.last_reply, 'Audit passed.');

  await client.postHerdrMessage({ to: 'ursula', content: 'bake', tool: 'shell' });
  assert.ok(calls.some((c) => c.method === 'POST' && c.path === '/api/herdr/message'));

  await client.orchestrateGoal('Verify cluster');
  assert.ok(calls.some((c) => c.method === 'POST' && c.path === '/api/herdr/orchestrate'));

  await client.runTylerAction('health_sweep');
  assert.ok(calls.some((c) => c.method === 'POST' && c.path === '/api/herdr/tyler'));

  const blocked = await client.spawnSubagents({ parent_id: 'triton', role: 'Forbidden', directive: 'x', count: 1 });
  assert.equal(blocked.ok, false);
  assert.equal(blocked.tylerBlocked, true);

  await client.blackboardAction({ action: 'add', title: 'New Card', track: 'Ops', owner: 'triton', priority: 'HIGH', details: 'Check' });
  assert.equal(client.state.blackboard.length, 2);
  await client.blackboardAction({ action: 'toggle', id: 'bb_9' });
  assert.equal(client.state.blackboard[1].status, 'in_progress');
  await client.blackboardAction({ action: 'delete', id: 'bb_9' });
  assert.equal(client.state.blackboard.length, 1);

  // 5. Offline failure sets online: false gracefully without throwing
  const offlineClient = new HerdrOfficeClient({
    baseUrl: 'http://127.0.0.1:8899',
    fetch: async () => { throw new Error('ECONNREFUSED'); },
    EventSource: null,
  });
  const offlineOk = await offlineClient.refreshAll();
  assert.equal(offlineOk, false);
  assert.equal(offlineClient.state.online, false);

  // 6. DOM controller renders Organization teams and 2D Floor Plan pins in #herdr-office-root
  const officeSource = fs.readFileSync(path.join(dist, 'herdr-office.js'), 'utf8');
  const mkDomNode = (id) => ({
    id,
    innerHTML: '',
    textContent: '',
    style: {},
    dataset: {},
    addEventListener() {},
    querySelectorAll: () => [],
  });
  const domNodes = {
    'herdr-office-root': mkDomNode('herdr-office-root'),
    'herdr-office-hud-btn': mkDomNode('herdr-office-hud-btn'),
    'herdr-office-conn-badge': mkDomNode('herdr-office-conn-badge'),
    'node-office-console': mkDomNode('node-office-console'),
  };
  const domGlobal = {
    location: { hostname: '127.0.0.1', search: '' },
    URL,
    URLSearchParams,
    console,
    setInterval: () => 0,
    clearInterval() {},
    document: {
      readyState: 'complete',
      activeElement: null,
      getElementById: (id) => domNodes[id] || null,
      addEventListener() {},
    },
    window: {},
  };
  domGlobal.globalThis = domGlobal;
  vm.runInNewContext(officeSource, domGlobal);
  const renderedHtml = domNodes['herdr-office-root'].innerHTML;
  for (const team of ['Command & Oversight', 'Executive & Consensus', 'Executive & Marketing', 'Strategy & Trading']) {
    assert.ok(renderedHtml.includes(escapeHtml(team)), `rendered console missing team: ${team}`);
  }
  assert.ok(renderedHtml.includes('data-herdr-floorplan="1"'), 'rendered console missing 2D floor plan map');
  for (const agent of FORTRESS_STATIONS) {
    assert.ok(renderedHtml.includes(`data-herdr-select="${agent.id}"`), `missing floor/org pin for ${agent.id}`);
  }

  console.log('HerdrOffice (endpoints, 11 obstacle-free 3D stations, REST dispatch/Herdr/Blackboard/Tyler & offline handling) passed.');
}

runTests().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
