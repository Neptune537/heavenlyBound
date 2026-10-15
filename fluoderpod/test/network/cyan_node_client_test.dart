import 'dart:convert';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:fluoderpod/fluoderpod.dart';

class MockHttpClient extends http.BaseClient {
  final Future<http.Response> Function(http.BaseRequest request) handler;
  MockHttpClient(this.handler);

  @override
  Future<http.StreamedResponse> send(http.BaseRequest request) async {
    final response = await handler(request);
    return http.StreamedResponse(
      Stream.value(response.bodyBytes),
      response.statusCode,
      headers: response.headers,
    );
  }
}

void main() {
  group('CyanNodeClient Tool Tests', () {
    test('CyanNodeCapabilities serialization and defaults', () {
      const defaultCaps = CyanNodeCapabilities();
      expect(defaultCaps.stun, isTrue);
      expect(defaultCaps.turn, isTrue);
      expect(defaultCaps.gpuMemoryGb, equals(0));
      expect(defaultCaps.heliumMesh, isFalse);
      expect(defaultCaps.arch, equals('unknown'));

      final json = {
        'stun': true,
        'turn': false,
        'gpuMemoryGb': 16.0,
        'heliumMesh': true,
        'arch': 'aarch64',
      };
      final caps = CyanNodeCapabilities.fromJson(json);
      expect(caps.stun, isTrue);
      expect(caps.turn, isFalse);
      expect(caps.gpuMemoryGb, equals(16.0));
      expect(caps.heliumMesh, isTrue);
      expect(caps.arch, equals('aarch64'));

      expect(caps.toJson(), equals(json));
    });

    test('CyanIceServer serialization', () {
      const serverWithoutAuth = CyanIceServer(urls: ['stun:node.local:3478']);
      expect(serverWithoutAuth.toJson(), equals({'urls': ['stun:node.local:3478']}));

      const serverWithAuth = CyanIceServer(
        urls: ['turn:node.local:3478?transport=udp'],
        username: 'user_1',
        credential: 'password_123',
      );
      expect(
        serverWithAuth.toJson(),
        equals({
          'urls': ['turn:node.local:3478?transport=udp'],
          'username': 'user_1',
          'credential': 'password_123',
        }),
      );
    });

    test('CyanNodeClient.fromWsUrl derives appropriate HTTP/HTTPS scheme and port', () {
      final client1 = CyanNodeClient.fromWsUrl(Uri.parse('ws://localhost:8080/ws'));
      expect(client1.baseUrl.toString(), equals('http://localhost:8080'));

      final client2 = CyanNodeClient.fromWsUrl(Uri.parse('wss://mesh.cyan.network/ws'));
      expect(client2.baseUrl.toString(), equals('https://mesh.cyan.network'));
    });

    test('authenticateWithGoogle posts id_token and returns session_token', () async {
      final mock = MockHttpClient((request) async {
        expect(request.url.path, equals('/auth/google'));
        expect(request.method, equals('POST'));

        return http.Response(
          jsonEncode({'session_token': 'session_token_xyz_99'}),
          200,
          headers: {'content-type': 'application/json'},
        );
      });

      final client = CyanNodeClient(Uri.parse('http://node.local:8080'), client: mock);
      final token = await client.authenticateWithGoogle('google_id_token_abc');
      expect(token, equals('session_token_xyz_99'));
    });

    test('registerDid posts DID and public key payload', () async {
      bool didCalled = false;
      final mock = MockHttpClient((request) async {
        expect(request.url.path, equals('/did/register'));
        expect(request.method, equals('POST'));

        final body = (request as http.Request).body;
        final decoded = jsonDecode(body) as Map<String, dynamic>;
        expect(decoded['did'], equals('did:nexus:0123456789abcdef'));
        expect(decoded['public_key_hex'], equals('0123456789abcdef'));
        expect(decoded['alias'], equals('KnightCommander'));
        didCalled = true;

        return http.Response(jsonEncode({'status': 'ok'}), 200);
      });

      final client = CyanNodeClient(Uri.parse('http://node.local:8080'), client: mock);
      await client.registerDid(
        did: 'did:nexus:0123456789abcdef',
        publicKeyHex: '0123456789abcdef',
        alias: 'KnightCommander',
      );
      expect(didCalled, isTrue);
    });

    test('fetchIceServers parses STUN and TURN server entries', () async {
      final mock = MockHttpClient((request) async {
        expect(request.url.path, equals('/turn/credentials'));
        expect(request.url.queryParameters['token'], equals('test_session'));

        return http.Response(
          jsonEncode({
            'uris': [
              'stun:node.local:3478',
              'turn:node.local:3478?transport=udp',
              'turn:node.local:3478?transport=tcp'
            ],
            'username': 'turn_usr',
            'password': 'turn_pwd',
          }),
          200,
        );
      });

      final client = CyanNodeClient(Uri.parse('http://node.local:8080'), client: mock);
      final iceServers = await client.fetchIceServers('test_session');

      expect(iceServers.length, equals(2));
      expect(iceServers[0].urls, contains('stun:node.local:3478'));
      expect(iceServers[0].username, isNull);

      expect(iceServers[1].urls, contains('turn:node.local:3478?transport=udp'));
      expect(iceServers[1].username, equals('turn_usr'));
      expect(iceServers[1].credential, equals('turn_pwd'));
    });

    test('throws CyanNodeException on HTTP error status', () async {
      final mock = MockHttpClient((request) async {
        return http.Response('Unauthorized session token', 401);
      });

      final client = CyanNodeClient(Uri.parse('http://node.local:8080'), client: mock);
      expect(
        () async => await client.fetchIceServers('invalid_token'),
        throwsA(isA<CyanNodeException>().having(
          (e) => e.statusCode,
          'statusCode',
          equals(401),
        )),
      );
    });
  });
}
