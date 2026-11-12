# -*- coding: utf-8 -*-
"""
Implements:
1. P2P WebRTC Spatial Mesh topic in atlantis_protocol:
   - `topics::MESH_SPATIAL: &str = "gyre:mesh:spatial"`
   - `KuroshioEventPayload::PeerSpatialSync`
   - `KuroshioEventPayload::SpatialVoiceChatter`
2. Updates `is_valid_gyre_topic` to accept `topics::MESH_SPATIAL` and `gyre:mesh:*`.
3. Adds comprehensive unit test to atlantis_protocol.
"""

with open(r'c:\Users\blue-\projects\heavenlyBound\third_party\atlantis_protocol\src\lib.rs', 'r', encoding='utf-8') as f:
    text = f.read()

# 1. Add payload variant to KuroshioEventPayload
payload_target = """    /// Theater audio stream & spatial Opus/PCM frame routed over the Siren Frequency Channel (`siren:frequency:*`).
    SirenFrequencyFrame {
        channel: String,
        opus_pcm_bytes: Vec<u8>,
        sample_rate_hz: u32,
    },"""

new_payload_variants = """    /// Theater audio stream & spatial Opus/PCM frame routed over the Siren Frequency Channel (`siren:frequency:*`).
    SirenFrequencyFrame {
        channel: String,
        opus_pcm_bytes: Vec<u8>,
        sample_rate_hz: u32,
    },
    /// Peer-to-Peer WebRTC spatial telemetry frame for live avatar positions, heading, and combat actions.
    PeerSpatialSync {
        peer_did: String,
        callsign: String,
        faction: String,
        position: [f32; 3],
        heading_rad: f32,
        speed_mps: f32,
        active_seal: String,
        animation_clip: String,
        firing: bool,
    },
    /// Spatial Voice Chatter audio stream frame over WebRTC/WebTransport.
    SpatialVoiceChatter {
        speaker_did: String,
        speaker_callsign: String,
        position: [f32; 3],
        opus_frame: Vec<u8>,
        sample_rate: u32,
    },"""

if payload_target in text:
    text = text.replace(payload_target, new_payload_variants)
    print("Added PeerSpatialSync and SpatialVoiceChatter to KuroshioEventPayload!")
else:
    print("ERROR: Could not find payload_target!")

# 2. Add topic constants
topic_target = '    pub const SIREN_DEEP_GYRE_SYNTH: &str = "siren:frequency:deep-gyre";'
new_topics = """    pub const SIREN_DEEP_GYRE_SYNTH: &str = "siren:frequency:deep-gyre";
    pub const MESH_SPATIAL: &str = "gyre:mesh:spatial";
    pub const MESH_SPATIAL_PREFIX: &str = "gyre:mesh:";"""

if topic_target in text:
    text = text.replace(topic_target, new_topics)
    print("Added MESH_SPATIAL topics!")
else:
    print("ERROR: Could not find topic_target!")

# 3. Update is_valid_gyre_topic
validate_target = """            topics::TELEMETRY_GLOBAL
                | topics::SONAR_TACTICAL
                | topics::JOBS_DELIVERY
                | topics::JOBS_DJ
                | topics::JOBS_AUTO_REPAIR"""

new_validate = """            topics::TELEMETRY_GLOBAL
                | topics::SONAR_TACTICAL
                | topics::JOBS_DELIVERY
                | topics::JOBS_DJ
                | topics::JOBS_AUTO_REPAIR
                | topics::MESH_SPATIAL"""

if validate_target in text:
    text = text.replace(validate_target, new_validate)
    print("Updated topic match in is_valid_gyre_topic!")
else:
    print("ERROR: Could not find validate_target!")

prefix_target = """            || (topic.starts_with(topics::SIREN_FREQUENCY_PREFIX)
                && topic.len() > topics::SIREN_FREQUENCY_PREFIX.len())"""

new_prefix = """            || (topic.starts_with(topics::SIREN_FREQUENCY_PREFIX)
                && topic.len() > topics::SIREN_FREQUENCY_PREFIX.len())
            || (topic.starts_with(topics::MESH_SPATIAL_PREFIX)
                && topic.len() > topics::MESH_SPATIAL_PREFIX.len())"""

if prefix_target in text:
    text = text.replace(prefix_target, new_prefix)
    print("Updated prefix match in is_valid_gyre_topic!")
else:
    print("ERROR: Could not find prefix_target!")

# 4. Add test to atlantis_protocol
test_target = "    #[test]\n    fn test_pubsub_topic_frames_and_validation() {"
new_test = """    #[test]
    fn test_p2p_webrtc_spatial_mesh_packets() {
        let peer_identity = PearlEnclaveIdentity::from_label("webrtc-peer-alpha-01");
        let sync_payload = KuroshioEventPayload::PeerSpatialSync {
            peer_did: peer_identity.did().to_string(),
            callsign: "STORM-CMDR-01".to_string(),
            faction: "HouseStorm".to_string(),
            position: [-42.0, 1.8, -330.0],
            heading_rad: 1.57,
            speed_mps: 5.4,
            active_seal: "Water".to_string(),
            animation_clip: "Walk".to_string(),
            firing: true,
        };
        let envelope = peer_identity
            .sign_event("club-kuroshio-gyre", sync_payload, 1_700_000_123)
            .unwrap();
        assert!(envelope.verify_signature());

        let frame = PubSubTopicFrame::Publish {
            topic: topics::MESH_SPATIAL.to_string(),
            envelope,
        };
        assert!(frame.validate());
    }

    #[test]
    fn test_pubsub_topic_frames_and_validation() {"""

if test_target in text:
    text = text.replace(test_target, new_test)
    print("Added test_p2p_webrtc_spatial_mesh_packets to atlantis_protocol!")
else:
    print("ERROR: Could not find test_target!")

with open(r'c:\Users\blue-\projects\heavenlyBound\third_party\atlantis_protocol\src\lib.rs', 'w', encoding='utf-8') as f:
    f.write(text)

print("Updated third_party/atlantis_protocol/src/lib.rs successfully!")
