import 'dart:async';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

class MockCyanTransport implements CyanTransport {
  final _messages = StreamController<Map<String, dynamic>>.broadcast();
  final _connection = StreamController<bool>.broadcast();
  bool _connected = false;
  final List<Map<String, dynamic>> sentMessages = [];

  @override
  Stream<Map<String, dynamic>> get messages => _messages.stream;

  @override
  Stream<bool> get connectionChanges => _connection.stream;

  @override
  bool get isConnected => _connected;

  @override
  Future<void> connect() async {
    _connected = true;
    _connection.add(true);
  }

  @override
  void send(Map<String, dynamic> message) {
    if (!_connected) throw StateError('Cyan transport is not connected');
    sentMessages.add(message);
  }

  void simulateIncomingMessage(Map<String, dynamic> msg) {
    _messages.add(msg);
  }

  void simulateDrop() {
    _connected = false;
    _connection.add(false);
  }

  @override
  Future<void> close() async {
    _connected = false;
    await _messages.close();
    await _connection.close();
  }
}

void main() {
  group('CyanTransport Tool Tests', () {
    test('kDefaultCyanNodeUrl default endpoint is ws://localhost:8080/ws', () {
      expect(kDefaultCyanNodeUrl, equals('ws://localhost:8080/ws'));
    });

    test('WebSocketCyanTransport configures nodeUri with sessionToken query param', () {
      final transport = WebSocketCyanTransport(
        nodeUri: Uri.parse('ws://localhost:8080/ws'),
        sessionToken: 'auth_token_123',
      );

      expect(transport.uri.scheme, equals('ws'));
      expect(transport.uri.host, equals('localhost'));
      expect(transport.uri.port, equals(8080));
      expect(transport.uri.queryParameters['token'], equals('auth_token_123'));
      expect(transport.isConnected, isFalse);
    });

    test('WebSocketCyanTransport throws StateError when calling send while disconnected', () {
      final transport = WebSocketCyanTransport(
        nodeUri: Uri.parse('ws://localhost:8080/ws'),
        sessionToken: 'token_abc',
      );

      expect(
        () => transport.send({'action': 'ping'}),
        throwsA(isA<StateError>().having(
          (e) => e.message,
          'message',
          contains('not connected'),
        )),
      );
    });

    test('WebSocketCyanTransport close cleans up resources gracefully', () async {
      final transport = WebSocketCyanTransport(
        nodeUri: Uri.parse('ws://localhost:8080/ws'),
        sessionToken: 'token_abc',
      );

      await expectLater(transport.close(), completes);
      expect(transport.isConnected, isFalse);
    });

    test('MockCyanTransport lifecycle, sending, and stream reception', () async {
      final transport = MockCyanTransport();
      expect(transport.isConnected, isFalse);

      final connectionEvents = <bool>[];
      final sub = transport.connectionChanges.listen(connectionEvents.add);

      await transport.connect();
      expect(transport.isConnected, isTrue);

      transport.send({'type': 'COMMAND', 'cmd': 'reposition'});
      expect(transport.sentMessages.length, equals(1));
      expect(transport.sentMessages.first['cmd'], equals('reposition'));

      final receivedMessages = <Map<String, dynamic>>[];
      final msgSub = transport.messages.listen(receivedMessages.add);

      transport.simulateIncomingMessage({'event': 'TICK', 'tick': 100});
      await Future.delayed(Duration.zero);
      expect(receivedMessages.length, equals(1));
      expect(receivedMessages.first['tick'], equals(100));

      transport.simulateDrop();
      await Future.delayed(Duration.zero);
      expect(transport.isConnected, isFalse);
      expect(connectionEvents, equals([true, false]));

      await sub.cancel();
      await msgSub.cancel();
      await transport.close();
    });
  });
}
