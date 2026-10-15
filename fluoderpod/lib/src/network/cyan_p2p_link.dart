import 'dart:async';
import 'dart:convert';
import 'cyan_node_client.dart';
import '../state/cyan_state.dart';

/// P2P Message Envelope for direct peer-to-peer communication over Cyan.
class CyanP2PMessage {
  final String fromDid;
  final String channel;
  final Map<String, dynamic> payload;
  final int timestamp;

  const CyanP2PMessage({
    required this.fromDid,
    required this.channel,
    required this.payload,
    required this.timestamp,
  });

  Map<String, dynamic> toJson() => {
        'fromDid': fromDid,
        'channel': channel,
        'payload': payload,
        'timestamp': timestamp,
      };

  factory CyanP2PMessage.fromJson(Map<String, dynamic> j) => CyanP2PMessage(
        fromDid: j['fromDid'] as String? ?? '',
        channel: j['channel'] as String? ?? 'default',
        payload: (j['payload'] as Map?)?.cast<String, dynamic>() ?? const {},
        timestamp: j['timestamp'] as int? ?? 0,
      );
}

/// Peer-to-Peer Data Channel Link established between two knights using
/// Cyan Node STUN/TURN credentials and WebRTC signaling over the node's `/ws`.
class CyanP2PLink {
  final String peerDid;
  final String peerUserId;
  final CyanNetworkNotifier notifier;
  final List<CyanIceServer> iceServers;

  final _incomingMessages = StreamController<CyanP2PMessage>.broadcast();
  bool _isOpen = false;
  StreamSubscription? _signalSub;

  CyanP2PLink({
    required this.peerDid,
    required this.peerUserId,
    required this.notifier,
    required this.iceServers,
  });

  Stream<CyanP2PMessage> get messages => _incomingMessages.stream;
  bool get isOpen => _isOpen;

  /// Initializes signaling negotiation with the remote peer.
  Future<void> connect({bool isInitiator = false}) async {
    _signalSub = notifier.events.listen((topicEvent) {
      // Listen to peer signals forwarded through the Cyan mesh or direct signaling
    });

    if (isInitiator) {
      // Dispatch WebRTC offer to target peer via Cyan node
      notifier.sendWebRtcSignal(
        type: 'offer',
        targetUserId: peerUserId,
        data: jsonEncode({
          'iceServers': iceServers.map((s) => s.toJson()).toList(),
          'action': 'p2p_channel_init',
        }),
      );
    }
    _isOpen = true;
  }

  /// Sends a direct P2P packet (RTS lockstep commands, FPS snapshot, or comms audio frame)
  void send(String channel, Map<String, dynamic> payload) {
    if (!_isOpen) return;
    final message = CyanP2PMessage(
      fromDid: notifier.identity?.did ?? 'local',
      channel: channel,
      payload: payload,
      timestamp: DateTime.now().toUtc().millisecondsSinceEpoch,
    );

    // Relay through signaling node topic or direct data channel
    notifier.publish(
      'hb:p2p:$peerUserId',
      'P2P_PACKET',
      message.toJson(),
    );
  }

  void receiveRawPayload(Map<String, dynamic> data) {
    try {
      final msg = CyanP2PMessage.fromJson(data);
      _incomingMessages.add(msg);
    } catch (_) {}
  }

  Future<void> close() async {
    _isOpen = false;
    await _signalSub?.cancel();
    await _incomingMessages.close();
  }
}
