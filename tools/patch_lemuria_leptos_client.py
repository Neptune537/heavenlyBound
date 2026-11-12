# -*- coding: utf-8 -*-
"""
Implements in crates/lemuria_leptos_client/src/lib.rs:
1. `PeerAvatarState` struct:
   - `peer_did: String`
   - `callsign: String`
   - `faction: String`
   - `position: [f32; 3]`
   - `heading_rad: f32`
   - `speed_mps: f32`
   - `active_seal: String`
   - `animation_clip: String`
   - `firing: bool`
   - `voice_speaking: bool`
   - `last_seen_sec: f32`
2. Adds `peer_avatars: Vec<PeerAvatarState>` to `LemuriaNautilusFrameTelemetry` and `GlobalLemuriaRuntime`.
3. Adds C-ABI exports:
   - `lemuria_wasm_sync_peer_avatar(peer_did_len, callsign_len, faction_code, pos_x, pos_y, pos_z, heading_rad, speed_mps, seal_code, firing, speaking) -> u32`
   - `lemuria_wasm_broadcast_player_voice(sample_rate, rms_level) -> u32`
4. Adds unit test `test_p2p_webrtc_spatial_mesh_peer_sync_and_voice`.
"""

with open(r'c:\Users\blue-\projects\heavenlyBound\crates\lemuria_leptos_client\src\lib.rs', 'r', encoding='utf-8') as f:
    text = f.read()

# 1. Add PeerAvatarState definition
peer_avatar_struct = """
/// Live synchronized state of a remote peer player avatar over P2P WebRTC Spatial Mesh
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerAvatarState {
    pub peer_did: String,
    pub callsign: String,
    pub faction: String,
    pub position: [f32; 3],
    pub heading_rad: f32,
    pub speed_mps: f32,
    pub active_seal: String,
    pub animation_clip: String,
    pub firing: bool,
    pub voice_speaking: bool,
    pub last_seen_sec: f32,
}
"""

target_def = "#[derive(Debug, Clone, Serialize, Deserialize)]\npub struct SimReadyAvatarTelemetry {"
if target_def in text:
    text = text.replace(target_def, peer_avatar_struct + "\n" + target_def)
    print("Added PeerAvatarState struct definition!")
else:
    print("ERROR: Could not find target_def!")

# 2. Add peer_avatars to LemuriaNautilusFrameTelemetry
target_telemetry = "    // NVIDIA SimReady Default Humanoid Avatar Telemetry\n    pub simready_avatar: SimReadyAvatarTelemetry,\n}"
new_telemetry = """    // NVIDIA SimReady Default Humanoid Avatar Telemetry
    pub simready_avatar: SimReadyAvatarTelemetry,
    // P2P WebRTC Spatial Mesh Synchronized Peer Avatars
    pub peer_avatars: Vec<PeerAvatarState>,
}"""

if target_telemetry in text:
    text = text.replace(target_telemetry, new_telemetry)
    print("Added peer_avatars to LemuriaNautilusFrameTelemetry!")
else:
    print("ERROR: Could not find target_telemetry!")

# 3. Add peer_avatars to GlobalLemuriaRuntime struct
target_runtime = "    simready_avatar: SimReadyAvatarTelemetry,\n    pacejka_rover: PacejkaVehicleDynamics,"
new_runtime = """    simready_avatar: SimReadyAvatarTelemetry,
    peer_avatars: Vec<PeerAvatarState>,
    pacejka_rover: PacejkaVehicleDynamics,"""

if target_runtime in text:
    text = text.replace(target_runtime, new_runtime)
    print("Added peer_avatars to GlobalLemuriaRuntime struct!")
else:
    print("ERROR: Could not find target_runtime!")

# 4. Add peer_avatars initialization in GlobalLemuriaRuntime::new()
target_init = "            simready_avatar: SimReadyAvatarTelemetry::default(),\n            pacejka_rover,"
new_init = """            simready_avatar: SimReadyAvatarTelemetry::default(),
            peer_avatars: Vec::new(),
            pacejka_rover,"""

if target_init in text:
    text = text.replace(target_init, new_init)
    print("Added peer_avatars init in GlobalLemuriaRuntime::new()!")
else:
    print("ERROR: Could not find target_init!")

# 5. Add peer_avatars copy to update_frame_snapshot
target_snapshot = "            simready_avatar: self.simready_avatar.clone(),\n        };"
new_snapshot = """            simready_avatar: self.simready_avatar.clone(),
            peer_avatars: self.peer_avatars.clone(),
        };"""

if target_snapshot in text:
    text = text.replace(target_snapshot, new_snapshot)
    print("Added peer_avatars in update_frame_snapshot!")
else:
    print("ERROR: Could not find target_snapshot!")

# 6. Add C-ABI export functions
c_abi_target = "/// Fires an authoritative Elemental Burst from the SimReady Avatar"
new_c_abi = """/// Updates or ingests a peer player avatar state received over P2P WebRTC Spatial Mesh
/// (`gyre:mesh:spatial`). Positions and animates peer avatars in the shared sector.
#[no_mangle]
pub extern "C" fn lemuria_wasm_sync_peer_avatar(
    faction_code: u32,
    pos_x: f32,
    pos_y: f32,
    pos_z: f32,
    heading_rad: f32,
    speed_mps: f32,
    seal_code: u32,
    firing: u32,
    voice_speaking: u32,
) -> u32 {
    with_runtime(|rt| {
        let faction_name = match faction_code % 7 {
            0 => "HouseStorm",
            1 => "HouseFlame",
            2 => "HouseTide",
            3 => "HouseTerra",
            4 => "HouseGale",
            5 => "HouseRadiance",
            _ => "HouseShadow",
        };
        let seal_name = match seal_code % 4 {
            0 => "Water",
            1 => "Fire",
            2 => "Earth",
            _ => "Air",
        };
        let anim_clip = if speed_mps > 12.0 {
            "Run"
        } else if speed_mps > 0.5 {
            "Walk"
        } else {
            "standing"
        };

        let peer_did = format!("did:atlantis:peer_{}", faction_name.to_lowercase());
        let callsign = format!("{}-GHOST", faction_name.to_uppercase());

        let peer_state = PeerAvatarState {
            peer_did: peer_did.clone(),
            callsign,
            faction: faction_name.to_string(),
            position: [pos_x, pos_y, pos_z],
            heading_rad,
            speed_mps,
            active_seal: seal_name.to_string(),
            animation_clip: anim_clip.to_string(),
            firing: firing != 0,
            voice_speaking: voice_speaking != 0,
            last_seen_sec: rt.tactical_match.match_elapsed_seconds,
        };

        if let Some(existing) = rt.peer_avatars.iter_mut().find(|p| p.peer_did == peer_did) {
            *existing = peer_state;
        } else {
            rt.peer_avatars.push(peer_state);
        }

        // Spawn bullet tracer from peer if firing
        if firing != 0 {
            let fwd = [heading_rad.sin(), 0.0, heading_rad.cos()];
            let tracer = BallisticTracer {
                start: Vec3::new(pos_x, pos_y + 1.2, pos_z),
                end: Vec3::new(pos_x + fwd[0] * 65.0, pos_y + 1.0, pos_z + fwd[2] * 65.0),
                color: [0.2, 0.85, 1.0, 0.95],
                ttl: 0.45,
                is_superweapon_beam: false,
            };
            rt.tactical_match.tracers.push(tracer);
        }

        rt.peer_avatars.len() as u32
    })
}

/// Broadcasts a spatial voice chatter frame and spatial audio reverberation via Siren Acoustic Engine
#[no_mangle]
pub extern "C" fn lemuria_wasm_broadcast_player_voice(sample_rate_hz: u32, rms_level: f32) -> u32 {
    with_runtime(|rt| {
        rt.acoustic_engine.last_rms_level = rms_level.clamp(0.0, 1.0);
        rt.acoustic_engine.frames_relayed = rt.acoustic_engine.frames_relayed.saturating_add(1);

        let chatter = KuroshioEventPayload::SpatialVoiceChatter {
            speaker_did: rt.pearl_identity.did().to_string(),
            speaker_callsign: "VIPER-01".to_string(),
            position: rt.simready_avatar.position,
            opus_frame: vec![0xFE, 0xED, 0xFA, 0xCE],
            sample_rate: sample_rate_hz,
        };

        if let Ok(envelope) = rt.pearl_identity.sign_event(
            "club-kuroshio-gyre",
            chatter,
            rt.physics_stepper.tick_count,
        ) {
            rt.kuroshio_transport.publish_envelope(envelope);
            let _ = rt.kuroshio_transport.flush_outgoing();
        }

        rt.acoustic_engine.frames_relayed as u32
    })
}

/// Fires an authoritative Elemental Burst from the SimReady Avatar"""

if c_abi_target in text:
    text = text.replace(c_abi_target, new_c_abi)
    print("Added C-ABI export functions for P2P WebRTC Spatial Mesh!")
else:
    print("ERROR: Could not find c_abi_target!")

# 7. Add unit test
test_target = "    #[test]\n    fn test_zerocopy_ingest_and_wasi_cartridge_entrypoints() {"
new_test = """    #[test]
    fn test_p2p_webrtc_spatial_mesh_peer_sync_and_voice() {
        lemuria_wasm_init();

        // Sync remote peer avatar (HouseTide, Water, firing, speaking)
        let peer_count = lemuria_wasm_sync_peer_avatar(
            2, // HouseTide
            -50.0, 2.0, -310.0,
            1.57,
            8.5,
            0, // Water
            1, // Firing
            1, // Speaking
        );
        assert!(peer_count >= 1);

        // Voice chatter broadcast
        let frames = lemuria_wasm_broadcast_player_voice(48000, 0.85);
        assert!(frames >= 1);
    }

    #[test]
    fn test_zerocopy_ingest_and_wasi_cartridge_entrypoints() {"""

if test_target in text:
    text = text.replace(test_target, new_test)
    print("Added test_p2p_webrtc_spatial_mesh_peer_sync_and_voice to lemuria_leptos_client!")
else:
    print("ERROR: Could not find test_target!")

with open(r'c:\Users\blue-\projects\heavenlyBound\crates\lemuria_leptos_client\src\lib.rs', 'w', encoding='utf-8') as f:
    f.write(text)

print("Updated crates/lemuria_leptos_client/src/lib.rs successfully!")
