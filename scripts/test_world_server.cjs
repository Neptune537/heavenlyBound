const test = require('node:test');
const assert = require('node:assert/strict');
const http = require('node:http');
const crypto = require('node:crypto');
const { createWorldServer } = require('./world_server.cjs');

function connectWs(port) {
  return new Promise((resolve, reject) => {
    const key = crypto.randomBytes(16).toString('base64');
    const req = http.request({
      host: '127.0.0.1',
      port,
      headers: {
        Connection: 'Upgrade',
        Upgrade: 'websocket',
        'Sec-WebSocket-Version': '13',
        'Sec-WebSocket-Key': key,
      },
    });
    req.on('upgrade', (_res, sock) => {
      const queue = [];
      let buf = Buffer.alloc(0);
      sock.on('data', (chunk) => {
        buf = Buffer.concat([buf, chunk]);
        while (buf.length >= 2) {
          let len = buf[1] & 0x7f;
          let off = 2;
          if (len === 126) {
            if (buf.length < 4) return;
            len = buf.readUInt16BE(2);
            off = 4;
          }
          if (buf.length < off + len) return;
          const msg = buf.subarray(off, off + len).toString('utf8');
          buf = buf.subarray(off + len);
          queue.push(JSON.parse(msg));
        }
      });
      function send(obj) {
        const payload = Buffer.from(JSON.stringify(obj), 'utf8');
        const mask = crypto.randomBytes(4);
        const header = Buffer.alloc(payload.length < 126 ? 2 : 4);
        header[0] = 0x81;
        if (payload.length < 126) {
          header[1] = 0x80 | payload.length;
        } else {
          header[1] = 0x80 | 126;
          header.writeUInt16BE(payload.length, 2);
        }
        const masked = Buffer.from(payload);
        for (let i = 0; i < masked.length; i++) masked[i] ^= mask[i % 4];
        sock.write(Buffer.concat([header, mask, masked]));
      }
      async function nextOfType(type) {
        for (let i = 0; i < 40; i++) {
          const idx = queue.findIndex((m) => m.type === type);
          if (idx !== -1) return queue.splice(idx, 1)[0];
          await new Promise((r) => setTimeout(r, 15));
        }
        throw new Error(`Timed out waiting for ${type}`);
      }
      resolve({ sock, send, nextOfType });
    });
    req.on('error', reject);
    req.end();
  });
}

test('world_server relays coordinate frames, tracks presence, and mutates authoritative world state', async () => {
  const { server } = createWorldServer();
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const { port } = server.address();

  const a = await connectWs(port);
  const b = await connectWs(port);

  a.send({ type: 'HELLO', callsign: 'Triton', sector: 'Cappadocia', activeHero: 'Julian', isShip: true });
  b.send({ type: 'HELLO', callsign: 'Ursula', sector: 'Houston', activeHero: 'Seraph', isShip: false });

  await b.nextOfType('WORLD_STATE'); // initial state on HELLO
  const pres = await b.nextOfType('PRESENCE_SNAPSHOT');
  assert.ok(pres.players.some((p) => p.callsign === 'Triton' && p.sector === 'Cappadocia'));

  a.send({
    type: 'FRAME_UPDATE',
    x: 12.5, y: 40, z: -8, heading: 1.2, pitch: 0.1,
    isShip: true, sector: 'Cappadocia', activeHero: 'Julian',
  });
  const frame = await b.nextOfType('FRAME_UPDATE');
  assert.equal(frame.x, 12.5);
  assert.equal(frame.isShip, true);
  assert.equal(frame.sector, 'Cappadocia');

  a.send({ type: 'WORLD_ACTION', action: 'DAMAGE_BOSS', bossId: 'seraph_guardian', amount: 250 });
  const bossState = await b.nextOfType('WORLD_STATE');
  assert.equal(bossState.state.bosses.seraph_guardian.hp, 750);

  a.send({ type: 'WORLD_ACTION', action: 'UNLOCK_CHEST', chestId: 'vault_01' });
  const chestState = await b.nextOfType('WORLD_STATE');
  assert.equal(chestState.state.chests.vault_01.unlocked, true);

  a.send({ type: 'WORLD_ACTION', action: 'TOGGLE_DOOR', doorId: 'crypt_gate' });
  const doorState = await b.nextOfType('WORLD_STATE');
  assert.equal(doorState.state.doors.crypt_gate.open, true);

  a.sock.destroy();
  b.sock.destroy();
  server.closeAllConnections?.();
  server.close();
});
