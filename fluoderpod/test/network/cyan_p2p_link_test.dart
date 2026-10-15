import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('CyanP2PLink Tool Tests', () {
    test('CyanP2PMessage serialization and deserialization', () {
      final msg = CyanP2PMessage(
        fromDid: 'did:nexus:peer123',
        channel: 'tactical_chat',
        payload: {'text': 'Rendezvous at waypoint Alpha'},
        timestamp: 1690000000000,
      );

      final json = msg.toJson();
      expect(json['fromDid'], equals('did:nexus:peer123'));
      expect(json['channel'], equals('tactical_chat'));
      expect(json['payload']['text'], equals('Rendezvous at waypoint Alpha'));
      expect(json['timestamp'], equals(1690000000000));

      final deserialized = CyanP2PMessage.fromJson(json);
      expect(deserialized.fromDid, equals(msg.fromDid));
      expect(deserialized.channel, equals(msg.channel));
      expect(deserialized.payload, equals(msg.payload));
      expect(deserialized.timestamp, equals(msg.timestamp));
    });

    test('CyanP2PLink initiator connects and dispatches offer', () async {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final notifier = container.read(cyanNetworkProvider.notifier);
      final link = CyanP2PLink(
        peerDid: 'did:nexus:target_knight',
        peerUserId: 'knight_99',
        notifier: notifier,
        iceServers: const [
          CyanIceServer(urls: ['stun:turn.cyan.network:3478']),
        ],
      );

      expect(link.isOpen, isFalse);

      await link.connect(isInitiator: true);
      expect(link.isOpen, isTrue);

      await link.close();
      expect(link.isOpen, isFalse);
    });

    test('CyanP2PLink non-initiator connects without sending offer', () async {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final notifier = container.read(cyanNetworkProvider.notifier);
      final link = CyanP2PLink(
        peerDid: 'did:nexus:target_knight',
        peerUserId: 'knight_99',
        notifier: notifier,
        iceServers: const [],
      );

      await link.connect(isInitiator: false);
      expect(link.isOpen, isTrue);

      await link.close();
      expect(link.isOpen, isFalse);
    });

    test('CyanP2PLink send and receiveRawPayload streaming', () async {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final notifier = container.read(cyanNetworkProvider.notifier);
      final link = CyanP2PLink(
        peerDid: 'did:nexus:target_knight',
        peerUserId: 'knight_99',
        notifier: notifier,
        iceServers: const [],
      );

      await link.connect();

      final received = <CyanP2PMessage>[];
      final sub = link.messages.listen(received.add);

      // Sending before close
      link.send('audio_stream', {'pcm_chunk': [1, 2, 3]});

      // Emulate remote peer transmitting a packet
      link.receiveRawPayload({
        'fromDid': 'did:nexus:target_knight',
        'channel': 'audio_stream',
        'payload': {'pcm_chunk': [4, 5, 6]},
        'timestamp': 1700000000,
      });

      await Future.delayed(Duration.zero);
      expect(received.length, equals(1));
      expect(received.first.channel, equals('audio_stream'));
      expect(received.first.fromDid, equals('did:nexus:target_knight'));

      await sub.cancel();
      await link.close();
    });
  });
}
