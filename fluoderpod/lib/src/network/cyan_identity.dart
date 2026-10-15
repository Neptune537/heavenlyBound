import 'dart:collection';
import 'dart:convert';
import 'dart:math';

import 'package:cryptography/cryptography.dart';

/// Ed25519 identity for a knight / node on the Cyan network.
///
/// The DID is `did:nexus:<64 hex public key>`, which the signaling node can
/// resolve without any registry lookup.
class CyanIdentity {
  static final Ed25519 _algo = Ed25519();

  final SimpleKeyPair _keyPair;
  final String publicKeyHex;

  CyanIdentity._(this._keyPair, this.publicKeyHex);

  String get did => 'did:nexus:$publicKeyHex';

  static Future<CyanIdentity> generate() async =>
      _from(await _algo.newKeyPair());

  /// Restores an identity from a persisted 32-byte seed.
  static Future<CyanIdentity> fromSeed(List<int> seed) async =>
      _from(await _algo.newKeyPairFromSeed(seed));

  static Future<CyanIdentity> _from(SimpleKeyPair kp) async {
    final pub = await kp.extractPublicKey();
    return CyanIdentity._(kp, hexEncode(pub.bytes));
  }

  /// The 32-byte seed; persist this in secure storage to keep the identity.
  Future<List<int>> extractSeed() => _keyPair.extractPrivateKeyBytes();

  Future<String> signHex(List<int> message) async {
    final sig = await _algo.sign(message, keyPair: _keyPair);
    return hexEncode(sig.bytes);
  }
}

/// Signed envelope exchanged over the Cyan gossip mesh
/// (see `signaling_node/EVENT_SCHEMAS.md`).
class CyanNetworkEvent {
  final String id;
  final String did;
  final String eventType;
  final Map<String, dynamic> payload;
  final String signature;
  final int createdAt;

  const CyanNetworkEvent({
    required this.id,
    required this.did,
    required this.eventType,
    required this.payload,
    required this.signature,
    required this.createdAt,
  });

  /// Creates an envelope signed over the canonical (sorted-key) payload JSON,
  /// which is the first form the node's verifier accepts.
  static Future<CyanNetworkEvent> sign(
    CyanIdentity identity,
    String eventType,
    Map<String, dynamic> payload,
  ) async {
    final bytes = utf8.encode(canonicalJson(payload));
    return CyanNetworkEvent(
      id: 'evt_${randomHex(16)}',
      did: identity.did,
      eventType: eventType,
      payload: payload,
      signature: await identity.signHex(bytes),
      createdAt: DateTime.now().toUtc().millisecondsSinceEpoch ~/ 1000,
    );
  }

  factory CyanNetworkEvent.fromJson(Map<String, dynamic> json) {
    final created = json['createdAt'] ?? json['created_at'];
    return CyanNetworkEvent(
      id: json['id'] as String? ?? '',
      did: json['did'] as String? ?? '',
      eventType: (json['eventType'] ?? json['event_type']) as String? ?? '',
      payload: (json['payload'] as Map?)?.cast<String, dynamic>() ?? const {},
      signature: json['signature'] as String? ?? '',
      createdAt: created is int ? created : int.tryParse('$created') ?? 0,
    );
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'did': did,
        'eventType': eventType,
        'payload': payload,
        'signature': signature,
        'createdAt': createdAt,
      };
}

/// JSON with lexicographically sorted object keys (matches the node's
/// `canonicalize_json_value` + `serde_json::to_vec`).
String canonicalJson(Object? value) => jsonEncode(_canonicalize(value));

Object? _canonicalize(Object? v) {
  if (v is Map) {
    final keys = v.keys.map((k) => k.toString()).toList()..sort();
    return LinkedHashMap<String, Object?>.fromIterable(
      keys,
      value: (k) => _canonicalize(v[k]),
    );
  }
  if (v is List) return v.map(_canonicalize).toList();
  return v;
}

String hexEncode(List<int> bytes) =>
    bytes.map((b) => b.toRadixString(16).padLeft(2, '0')).join();

final Random _rng = Random.secure();

String randomHex(int byteCount) =>
    hexEncode(List<int>.generate(byteCount, (_) => _rng.nextInt(256)));
