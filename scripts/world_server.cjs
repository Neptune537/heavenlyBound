const http = require('node:http');
const crypto = require('node:crypto');

const PORT = Number(process.env.PORT || 3000);
const WS_GUID = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11';

function createWorldServer() {
  const clients = new Map(); // socket -> { id, callsign, sector, activeHero, isShip, lastSeen }
  const worldState = {
    bosses: {
      seraph_guardian: { hp: 1000, maxHp: 1000, defeated: false },
    },
    chests: {},
    doors: {},
  };

  function encodeFrame(text) {
    const payload = Buffer.from(text, 'utf8');
    const len = payload.length;
    let header;
    if (len < 126) {
      header = Buffer.alloc(2);
      header[0] = 0x81;
      header[1] = len;
    } else if (len < 65536) {
      header = Buffer.alloc(4);
      header[0] = 0x81;
      header[1] = 126;
      header.writeUInt16BE(len, 2);
    } else {
      header = Buffer.alloc(10);
      header[0] = 0x81;
      header[1] = 127;
      header.writeBigUInt64BE(BigInt(len), 2);
    }
    return Buffer.concat([header, payload]);
  }

  function broadcast(obj, excludeSocket = null) {
    const frame = encodeFrame(JSON.stringify(obj));
    for (const sock of clients.keys()) {
      if (sock !== excludeSocket && !sock.destroyed) {
        sock.write(frame);
      }
    }
  }

  function presenceSnapshot() {
    return {
      type: 'PRESENCE_SNAPSHOT',
      players: Array.from(clients.values()),
    };
  }

  function handleMessage(sock, raw) {
    let msg;
    try {
      msg = JSON.parse(raw);
    } catch {
      return;
    }
    const peer = clients.get(sock);
    if (!peer) return;
    peer.lastSeen = Date.now();

    if (msg.type === 'HELLO' || msg.type === 'FRAME_UPDATE') {
      if (typeof msg.callsign === 'string' && msg.callsign.trim()) {
        peer.callsign = msg.callsign.trim().slice(0, 32);
      }
      if (typeof msg.sector === 'string' && msg.sector.trim()) {
        peer.sector = msg.sector.trim().slice(0, 32);
      }
      if (typeof msg.activeHero === 'string') peer.activeHero = msg.activeHero;
      if (typeof msg.isShip === 'boolean') peer.isShip = msg.isShip;

      if (msg.type === 'HELLO') {
        sock.write(encodeFrame(JSON.stringify({ type: 'WORLD_STATE', state: worldState })));
        broadcast(presenceSnapshot());
      } else {
        broadcast({
          type: 'FRAME_UPDATE',
          sender: peer.id,
          callsign: peer.callsign,
          x: Number(msg.x) || 0,
          y: Number(msg.y) || 0,
          z: Number(msg.z) || 0,
          heading: Number(msg.heading) || 0,
          pitch: Number(msg.pitch) || 0,
          isShip: Boolean(msg.isShip),
          sector: peer.sector,
          activeHero: peer.activeHero,
        }, sock);
      }
      return;
    }

    if (msg.type === 'WORLD_ACTION') {
      if (msg.action === 'DAMAGE_BOSS' && typeof msg.bossId === 'string') {
        const boss = worldState.bosses[msg.bossId] ?? { hp: 1000, maxHp: 1000, defeated: false };
        const dmg = Math.max(0, Number(msg.amount) || 0);
        boss.hp = Math.max(0, boss.hp - dmg);
        boss.defeated = boss.hp === 0;
        worldState.bosses[msg.bossId] = boss;
      } else if (msg.action === 'UNLOCK_CHEST' && typeof msg.chestId === 'string') {
        worldState.chests[msg.chestId] = { unlocked: true, by: peer.callsign };
      } else if (msg.action === 'TOGGLE_DOOR' && typeof msg.doorId === 'string') {
        const prev = Boolean(worldState.doors[msg.doorId]?.open);
        worldState.doors[msg.doorId] = { open: !prev, by: peer.callsign };
      }
      broadcast({ type: 'WORLD_STATE', state: worldState });
    }
  }

  const server = http.createServer((req, res) => {
    if (req.url === '/health') {
      res.writeHead(200, { 'Content-Type': 'application/json' });
      res.end(JSON.stringify({ ok: true, clients: clients.size }));
      return;
    }
    if (req.url === '/presence') {
      res.writeHead(200, { 'Content-Type': 'application/json' });
      res.end(JSON.stringify({ players: Array.from(clients.values()), worldState }));
      return;
    }
    res.writeHead(404);
    res.end();
  });

  server.on('upgrade', (req, sock) => {
    const key = req.headers['sec-websocket-key'];
    if (!key) {
      sock.destroy();
      return;
    }
    const accept = crypto.createHash('sha1').update(key + WS_GUID).digest('base64');
    sock.write(
      'HTTP/1.1 101 Switching Protocols\r\n' +
      'Upgrade: websocket\r\n' +
      'Connection: Upgrade\r\n' +
      `Sec-WebSocket-Accept: ${accept}\r\n\r\n`
    );

    const id = 'peer-' + crypto.randomUUID().slice(0, 8);
    clients.set(sock, {
      id,
      callsign: id,
      sector: 'Houston',
      activeHero: 'Seraph',
      isShip: false,
      lastSeen: Date.now(),
    });

    let buffer = Buffer.alloc(0);
    sock.on('data', (chunk) => {
      buffer = Buffer.concat([buffer, chunk]);
      while (buffer.length >= 2) {
        const opcode = buffer[0] & 0x0f;
        const masked = (buffer[1] & 0x80) !== 0;
        let len = buffer[1] & 0x7f;
        let offset = 2;
        if (len === 126) {
          if (buffer.length < 4) return;
          len = buffer.readUInt16BE(2);
          offset = 4;
        } else if (len === 127) {
          if (buffer.length < 10) return;
          len = Number(buffer.readBigUInt64BE(2));
          offset = 10;
        }
        const maskLen = masked ? 4 : 0;
        if (buffer.length < offset + maskLen + len) return;
        const mask = masked ? buffer.subarray(offset, offset + 4) : null;
        const payload = Buffer.from(buffer.subarray(offset + maskLen, offset + maskLen + len));
        if (mask) {
          for (let i = 0; i < payload.length; i++) payload[i] ^= mask[i % 4];
        }
        buffer = buffer.subarray(offset + maskLen + len);

        if (opcode === 0x8) {
          sock.end();
          return;
        }
        if (opcode === 0x9) {
          // Ping -> Pong
          sock.write(Buffer.concat([Buffer.from([0x8a, payload.length]), payload]));
          continue;
        }
        if (opcode === 0x1) {
          handleMessage(sock, payload.toString('utf8'));
        }
      }
    });

    sock.on('close', () => {
      clients.delete(sock);
      broadcast(presenceSnapshot());
    });
    sock.on('error', () => {
      clients.delete(sock);
    });
  });

  return { server, clients, worldState };
}

if (require.main === module) {
  const { server } = createWorldServer();
  server.listen(PORT, '0.0.0.0', () => {
    console.log(`[Atlantis World Server] WebSocket + Presence + Authoritative State listening on ws://0.0.0.0:${PORT}`);
  });
}

module.exports = { createWorldServer };
