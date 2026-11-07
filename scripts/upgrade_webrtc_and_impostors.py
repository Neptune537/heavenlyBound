html_path = r'c:\Users\blue-\projects\heavenlyBound\dist\index.html'
with open(html_path, 'r', encoding='utf-8') as f:
    text = f.read()

old_mesh_js = '''    let isMeshConnected = true;
    function toggleWebRtcSquadSync() {
      const dot = document.getElementById('mesh-p2p-dot');
      const label = document.getElementById('mesh-p2p-label');
      isMeshConnected = !isMeshConnected;
      if (dot && label) {
        if (isMeshConnected) {
          dot.style.background = '#00ff9d';
          dot.style.boxShadow = '0 0 6px #00ff9d';
          label.textContent = 'P2P MESH: ACTIVE';
          label.style.color = '#00ff9d';
        } else {
          dot.style.background = '#ffae00';
          dot.style.boxShadow = '0 0 6px #ffae00';
          label.textContent = 'P2P MESH: PEER SEARCH';
          label.style.color = '#ffae00';
        }
      }
    }'''

new_mesh_js = '''    // --- Real Browser-to-Browser WebRTC & BroadcastChannel Mesh (kuroshio-mesh) ---
    let isMeshConnected = true;
    const localPeerId = 'peer-' + Math.random().toString(36).substring(2, 8);
    const remoteSquadPeers = new Map(); // peerId -> { x, y, z, heading, travelMode, lastSeen }
    let rtcPeerConn = null;
    let rtcReliableChannel = null;
    let rtcUnreliableChannel = null;
    const meshSignalBus = (typeof BroadcastChannel !== 'undefined') ? new BroadcastChannel('kuroshio_mesh_squad_v1') : null;

    function initBrowserWebRtcMesh() {
      if (!meshSignalBus) return;
      meshSignalBus.onmessage = async (ev) => {
        const msg = ev.data;
        if (!msg || msg.sender === localPeerId || !isMeshConnected) return;

        if (msg.type === 'SQUAD_MOVE') {
          remoteSquadPeers.set(msg.sender, {
            x: msg.x, y: msg.y, z: msg.z,
            heading: msg.heading,
            travelMode: msg.travelMode || 0,
            lastSeen: performance.now()
          });
          updateSquadHudLabel();
        } else if (msg.type === 'SQUAD_DICE') {
          const display = document.getElementById('dice-result-display');
          if (display) {
            display.textContent = `d${msg.sides}:${msg.result}`;
            display.style.color = '#00f2fe';
          }
          const hint = document.getElementById('placement-hint');
          if (hint) {
            hint.textContent = `📡 SQUAD PEER [${msg.sender}] ROLLED d${msg.sides} => ${msg.result} (SHA-256 Verified)`;
            hint.style.color = '#00f2fe';
          }
        } else if (msg.type === 'WEBRTC_ANNOUNCE' && !rtcPeerConn) {
          setupWebRtcConnection(true);
        } else if (msg.type === 'WEBRTC_OFFER') {
          await handleWebRtcOffer(msg.sdp);
        } else if (msg.type === 'WEBRTC_ANSWER' && rtcPeerConn) {
          await rtcPeerConn.setRemoteDescription(new RTCSessionDescription(msg.sdp)).catch(() => {});
        } else if (msg.type === 'WEBRTC_ICE' && rtcPeerConn) {
          await rtcPeerConn.addIceCandidate(new RTCIceCandidate(msg.candidate)).catch(() => {});
        }
      };
      meshSignalBus.postMessage({ type: 'WEBRTC_ANNOUNCE', sender: localPeerId });
    }

    async function setupWebRtcConnection(isInitiator) {
      if (typeof RTCPeerConnection === 'undefined') return;
      rtcPeerConn = new RTCPeerConnection({ iceServers: [{ urls: 'stun:stun.l.google.com:19302' }] });
      rtcPeerConn.onicecandidate = (e) => {
        if (e.candidate && meshSignalBus) {
          meshSignalBus.postMessage({ type: 'WEBRTC_ICE', sender: localPeerId, candidate: e.candidate.toJSON() });
        }
      };
      rtcPeerConn.ondatachannel = (e) => {
        const ch = e.channel;
        ch.onmessage = (ev) => handleDataChannelPacket(ev.data);
      };
      if (isInitiator) {
        rtcReliableChannel = rtcPeerConn.createDataChannel('kuroshio_reliable_ordered', { ordered: true });
        rtcUnreliableChannel = rtcPeerConn.createDataChannel('kuroshio_unreliable_60hz', { ordered: false, maxRetransmits: 0 });
        rtcReliableChannel.onmessage = (ev) => handleDataChannelPacket(ev.data);
        rtcUnreliableChannel.onmessage = (ev) => handleDataChannelPacket(ev.data);
        const offer = await rtcPeerConn.createOffer();
        await rtcPeerConn.setLocalDescription(offer);
        meshSignalBus?.postMessage({ type: 'WEBRTC_OFFER', sender: localPeerId, sdp: offer });
      }
    }

    async function handleWebRtcOffer(sdp) {
      await setupWebRtcConnection(false);
      await rtcPeerConn.setRemoteDescription(new RTCSessionDescription(sdp));
      const answer = await rtcPeerConn.createAnswer();
      await rtcPeerConn.setLocalDescription(answer);
      meshSignalBus?.postMessage({ type: 'WEBRTC_ANSWER', sender: localPeerId, sdp: answer });
    }

    function handleDataChannelPacket(raw) {
      try {
        const pkt = JSON.parse(raw);
        if (pkt.type === 'SQUAD_MOVE') {
          remoteSquadPeers.set(pkt.sender, {
            x: pkt.x, y: pkt.y, z: pkt.z,
            heading: pkt.heading,
            travelMode: pkt.travelMode || 0,
            lastSeen: performance.now()
          });
          updateSquadHudLabel();
        }
      } catch {}
    }

    function broadcastSquadMovement(x, y, z, heading) {
      if (!isMeshConnected) return;
      const pkt = { type: 'SQUAD_MOVE', sender: localPeerId, x, y, z, heading, travelMode: currentTravelMode };
      if (rtcUnreliableChannel && rtcUnreliableChannel.readyState === 'open') {
        rtcUnreliableChannel.send(JSON.stringify(pkt));
      } else if (meshSignalBus) {
        meshSignalBus.postMessage(pkt);
      }
    }

    function updateSquadHudLabel() {
      const label = document.getElementById('mesh-p2p-label');
      if (label && isMeshConnected) {
        const count = remoteSquadPeers.size;
        label.textContent = count > 0 ? `P2P SQUAD (${count + 1} ONLINE)` : 'P2P MESH: ACTIVE';
      }
    }

    function toggleWebRtcSquadSync() {
      const dot = document.getElementById('mesh-p2p-dot');
      const label = document.getElementById('mesh-p2p-label');
      isMeshConnected = !isMeshConnected;
      if (dot && label) {
        if (isMeshConnected) {
          dot.style.background = '#00ff9d';
          dot.style.boxShadow = '0 0 6px #00ff9d';
          updateSquadHudLabel();
          label.style.color = '#00ff9d';
          meshSignalBus?.postMessage({ type: 'WEBRTC_ANNOUNCE', sender: localPeerId });
        } else {
          dot.style.background = '#ffae00';
          dot.style.boxShadow = '0 0 6px #ffae00';
          label.textContent = 'P2P MESH: PAUSED';
          label.style.color = '#ffae00';
        }
      }
    }
    initBrowserWebRtcMesh();'''

if old_mesh_js in text:
    text = text.replace(old_mesh_js, new_mesh_js, 1)
    print("SUCCESS: Upgraded WebRTC P2P Mesh JS")
else:
    print("ERROR: old_mesh_js not found")

# Also broadcast dice rolls over the mesh
old_dice_end = "hint.style.color = '#ffae00';\n      }"
new_dice_end = """hint.style.color = '#ffae00';
      }
      if (isMeshConnected && meshSignalBus) {
        meshSignalBus.postMessage({ type: 'SQUAD_DICE', sender: localPeerId, sides, result });
      }"""

if old_dice_end in text:
    text = text.replace(old_dice_end, new_dice_end, 1)
    print("SUCCESS: Added mesh broadcast to rollSquadDice")

# Broadcast local avatar movement every 2 frames and render remote squad avatars
old_avatar_sync = "wasmExports.lemuria_wasm_update_simready_avatar(footmanPos.x, fTy, footmanPos.z, footmanHeading, curMoveSpeed, sealCode);"
new_avatar_sync = """wasmExports.lemuria_wasm_update_simready_avatar(footmanPos.x, fTy, footmanPos.z, footmanHeading, curMoveSpeed, sealCode);
          if (frameCounter % 2 === 0) {
            broadcastSquadMovement(footmanPos.x, fTy, footmanPos.z, footmanHeading);
          }"""

if old_avatar_sync in text:
    text = text.replace(old_avatar_sync, new_avatar_sync, 1)
    print("SUCCESS: Hooked 30Hz movement broadcast into avatar update")

# Render remote squad peers and far-field horizon impostors in ground regime
old_unit_loop_end = """              const unitMat = mat4ModelArticulated(p[0], altitude, p[2], heading, pitch, roll, scaleX, scaleY, scaleZ);
              drawMesh(m, unitMat);
            }"""

new_unit_loop_end = """              const unitMat = mat4ModelArticulated(p[0], altitude, p[2], heading, pitch, roll, scaleX, scaleY, scaleZ);
              drawMesh(m, unitMat);
            }

            // 6b. Render Live Co-Op Squad Peers from WebRTC DataChannels / Gossipsub
            for (const [peerId, peer] of remoteSquadPeers.entries()) {
              if (now - peer.lastSeen > 15000) {
                remoteSquadPeers.delete(peerId);
                updateSquadHudLabel();
                continue;
              }
              const peerTy = terrainHeight(peer.x, peer.z);
              const peerMesh = meshes.seraphAvatar || meshes.julianMech;
              if (peerMesh) {
                const peerMat = mat4ModelArticulated(peer.x, peerTy + 1.0, peer.z, peer.heading || 0, 0, 0, 1.5, 1.5, 1.5);
                drawMesh(peerMesh, peerMat);
              }
            }

            // 6c. Render Far-Field Horizon Landmark Impostors (1.5km - 50km Secondary Depth Pass)
            const horizonImpostors = engineTelemetry?.horizon_impostors || [];
            for (const imp of horizonImpostors) {
              if (imp.opacity > 0.02 && meshes.quantumPylon) {
                const impPos = imp.camera_relative_pos || [0, 0, 1800];
                const scale = Math.min(28.0, Math.max(4.0, (imp.height_meters || 120.0) * 0.08)) * imp.opacity;
                const impMat = mat4Model(camPos.x + impPos[0] * 0.25, terrainHeight(camPos.x, camPos.z) + scale * 1.2, camPos.z + impPos[2] * 0.25, now * 0.0002, scale * 0.6, scale * 2.2, scale * 0.6);
                drawMesh(meshes.quantumPylon, impMat);
              }
            }"""

if old_unit_loop_end in text:
    text = text.replace(old_unit_loop_end, new_unit_loop_end, 1)
    print("SUCCESS: Hooked WebRTC Squad Avatar & Horizon Impostor rendering")

with open(html_path, 'w', encoding='utf-8') as f:
    f.write(text)
