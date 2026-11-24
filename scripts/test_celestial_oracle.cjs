const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { test } = require('node:test');

const oraclePath = path.join(__dirname, '../dist/celestial-oracle.js');
const htmlPath = path.join(__dirname, '../dist/index.html');
const oracleSrc = fs.readFileSync(oraclePath, 'utf8');
const html = fs.readFileSync(htmlPath, 'utf8');
const CelestialOracle = require(oraclePath);

test('dist/celestial-oracle.js and all inline <script> blocks in dist/index.html parse cleanly', () => {
  new Function(oracleSrc);
  const scripts = [...html.matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script>/g)];
  assert.ok(scripts.length > 0, 'Expected inline scripts in dist/index.html');
  for (const [, code] of scripts) {
    if (code.trim()) new Function(code);
  }
});

test('CelestialOracle exposes all 8 canonical personas and Solfeggio frequencies', () => {
  const expected = {
    julian: 'Bandleader',
    maia: '432 Hz',
    alcyone: '528 Hz',
    asterope: '639 Hz',
    celaeno: '741 Hz',
    electra: '852 Hz',
    taygete: '963 Hz',
    merope: '396 Hz'
  };
  for (const [id, freq] of Object.entries(expected)) {
    const p = CelestialOracle.ORACLE_PERSONAS[id];
    assert.ok(p, `Missing persona ${id}`);
    assert.equal(p.freq, freq);
  }
  assert.equal(Object.keys(CelestialOracle.ORACLE_PERSONAS).length, 8);
});

test('commune() supports mocked SSE streaming and deterministic 4-Act offline fallback', async () => {
  const store = new Map();
  const storage = { getItem: k => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) };

  const sseBody = new ReadableStream({
    start(controller) {
      const enc = new TextEncoder();
      controller.enqueue(enc.encode('data: {"model":"gemini-4-hydrogen","choices":[{"delta":{"content":"First chord "}}]}\n\n'));
      controller.enqueue(enc.encode('data: {"model":"gemini-4-hydrogen","choices":[{"delta":{"content":"locked."}}]}\n\ndata: [DONE]\n\n'));
      controller.close();
    }
  });

  const liveClient = new CelestialOracle.CelestialOracleClient({
    storage,
    location: { hostname: '127.0.0.1', protocol: 'http:' },
    fetch: async (url, opts) => {
      assert.ok(url.includes(':8084/v1/chat/completions'));
      const parsed = JSON.parse(opts.body);
      assert.equal(parsed.stream, true);
      return { ok: true, body: sseBody };
    }
  });

  const streamed = await liveClient.commune({
    sisterId: 'alcyone',
    mode: 'npc_dialogue',
    model: 'gemini-4-hydrogen',
    prompt: 'Report status'
  });
  assert.equal(streamed.source, 'revolver-sse');
  assert.ok(streamed.text.includes('Alcyone'));
  assert.ok(streamed.text.includes('First chord locked.'));

  const offlineClient = new CelestialOracle.CelestialOracleClient({
    storage,
    location: { hostname: '127.0.0.1', protocol: 'http:' },
    fetch: async () => { throw new Error('offline'); }
  });

  const ep = await offlineClient.commune({
    sisterId: 'maia',
    mode: 'episode_4act',
    prompt: 'Breach perimeter'
  });
  assert.equal(ep.source, 'offline');
  for (const act of ['Act1Intro', 'Act2Complication', 'Act3Climax', 'Act4Resolution']) {
    assert.ok(ep.text.includes(act), `Missing ${act} in 4-Act fallback`);
  }

  const codex = await offlineClient.commune({ sisterId: 'taygete', mode: 'lore_codex', prompt: 'Pearl' });
  assert.ok(codex.text.includes('OFFLINE LORE CODEX'));
  const npc = await offlineClient.commune({ sisterId: 'julian', mode: 'npc_dialogue', prompt: 'Orders' });
  assert.ok(npc.text.includes('OFFLINE DIALOGUE'));
});

test('compileSpellFromPrompt() parses names, scales intensity, computes d20 breach bonus, and persists Grimoire', () => {
  const store = new Map();
  const storage = { getItem: k => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) };
  const client = new CelestialOracle.CelestialOracleClient({ storage });

  const compiled = client.compileSpellFromPrompt(
    'Channel "Aether Overclock Surge" to disintegrate firewall barrier ICE with critical force',
    'Fire',
    true
  );
  assert.equal(compiled.name, 'AETHER OVERCLOCK SURGE');
  assert.equal(compiled.element, 'Fire');
  assert.equal(compiled.impactNum, 45 + 25 + 15 + 20);
  assert.equal(compiled.tier, 'RANK VI');
  assert.equal(compiled.breachBonus, Math.floor(105 / 25));
  assert.equal(client.getActiveSpellBreachBonus(), 4);

  const saved = JSON.parse(store.get('seraphim_saved_grimoire'));
  assert.ok(Array.isArray(saved) && saved[0].name === 'AETHER OVERCLOCK SURGE');
});

test('dist/index.html wires CelestialOracle, dialog keydown guards, Steady Aim, ballistic drop, and headshots', () => {
  assert.ok(html.includes('<script src="celestial-oracle.js"></script>'));
  assert.ok(html.includes('id="celestial-oracle-console"'));
  assert.ok(html.includes("document.getElementById('celestial-oracle-console')?.open"));
  assert.ok(html.includes('id="steady-aim-meter-fill"'));
  assert.ok(html.includes('p.vel[1] -= 9.8 * dt;'));
  assert.ok(html.includes('const isHeadshot = Boolean(p.isBallistic) && (p.pos[1] - unitGroundY) >= 1.65;'));
  assert.ok(html.includes('const headshotMult = isHeadshot ? 2.5 : 1.0;'));
  assert.ok(html.includes('function showTacticalHitFeedback('));
});
