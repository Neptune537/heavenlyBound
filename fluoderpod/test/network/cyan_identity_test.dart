import 'dart:convert';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('CyanIdentity Tool Tests', () {
    test('generate creates valid identity with did:nexus DID', () async {
      final identity = await CyanIdentity.generate();
      expect(identity.publicKeyHex.length, equals(64));
      expect(identity.did, startsWith('did:nexus:'));
      expect(identity.did, endsWith(identity.publicKeyHex));

      final seed = await identity.extractSeed();
      expect(seed.length, equals(32));
    });

    test('fromSeed reconstructs the exact same identity deterministically', () async {
      final seed = List<int>.generate(32, (i) => i * 7 % 256);
      final id1 = await CyanIdentity.fromSeed(seed);
      final id2 = await CyanIdentity.fromSeed(seed);

      expect(id1.publicKeyHex, equals(id2.publicKeyHex));
      expect(id1.did, equals(id2.did));

      final extractedSeed = await id1.extractSeed();
      expect(extractedSeed, equals(seed));
    });

    test('signHex produces 64-byte hex-encoded Ed25519 signature', () async {
      final identity = await CyanIdentity.generate();
      final msg = utf8.encode('Fluoridian Protocol Mesh Packet');
      final sigHex = await identity.signHex(msg);

      expect(sigHex.length, equals(128)); // 64 bytes = 128 hex chars
    });

    test('canonicalJson produces deterministically sorted JSON strings', () {
      final unorderedMap = {
        'zeta': 1,
        'alpha': 2,
        'nested': {
          'omega': true,
          'beta': false,
        },
      };

      final canonical = canonicalJson(unorderedMap);
      expect(canonical, equals('{"alpha":2,"nested":{"beta":false,"omega":true},"zeta":1}'));
    });

    test('CyanNetworkEvent sign and JSON round-trip', () async {
      final identity = await CyanIdentity.generate();
      final payload = {
        'unitId': 'knight_007',
        'health': 100,
        'status': 'patrol',
      };

      final event = await CyanNetworkEvent.sign(identity, 'UNIT_UPDATE', payload);
      expect(event.did, equals(identity.did));
      expect(event.eventType, equals('UNIT_UPDATE'));
      expect(event.payload, equals(payload));
      expect(event.signature.length, equals(128));
      expect(event.createdAt, greaterThan(0));

      final json = event.toJson();
      final deserialized = CyanNetworkEvent.fromJson(json);

      expect(deserialized.id, equals(event.id));
      expect(deserialized.did, equals(event.did));
      expect(deserialized.eventType, equals(event.eventType));
      expect(deserialized.signature, equals(event.signature));
      expect(deserialized.payload['unitId'], equals('knight_007'));
    });

    test('hexEncode and randomHex utility functions', () {
      final hex = hexEncode([0, 15, 16, 255]);
      expect(hex, equals('000f10ff'));

      final randHex1 = randomHex(8);
      final randHex2 = randomHex(8);
      expect(randHex1.length, equals(16));
      expect(randHex2.length, equals(16));
      expect(randHex1, isNot(equals(randHex2)));
    });
  });
}
