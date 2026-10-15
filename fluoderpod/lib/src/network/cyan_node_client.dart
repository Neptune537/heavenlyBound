import 'dart:convert';

import 'package:http/http.dart' as http;

/// What a node offers to the mesh. Every node is a signaling + STUN/TURN
/// relay; some also bring GPU memory or a Helium LoRa radio.
class CyanNodeCapabilities {
  final bool stun;
  final bool turn;
  final double gpuMemoryGb;
  final bool heliumMesh;
  final String arch;

  const CyanNodeCapabilities({
    this.stun = true,
    this.turn = true,
    this.gpuMemoryGb = 0,
    this.heliumMesh = false,
    this.arch = 'unknown',
  });

  factory CyanNodeCapabilities.fromJson(Map<String, dynamic> j) =>
      CyanNodeCapabilities(
        stun: j['stun'] as bool? ?? false,
        turn: j['turn'] as bool? ?? false,
        gpuMemoryGb: (j['gpuMemoryGb'] as num?)?.toDouble() ?? 0,
        heliumMesh: j['heliumMesh'] as bool? ?? false,
        arch: j['arch'] as String? ?? 'unknown',
      );

  Map<String, dynamic> toJson() => {
        'stun': stun,
        'turn': turn,
        'gpuMemoryGb': gpuMemoryGb,
        'heliumMesh': heliumMesh,
        'arch': arch,
      };
}

/// A WebRTC ICE server entry (STUN or TURN) served by a Cyan node.
class CyanIceServer {
  final List<String> urls;
  final String? username;
  final String? credential;

  const CyanIceServer({required this.urls, this.username, this.credential});

  Map<String, dynamic> toJson() => {
        'urls': urls,
        if (username != null) 'username': username,
        if (credential != null) 'credential': credential,
      };
}

/// HTTP client for a single Cyan node's REST endpoints.
class CyanNodeClient {
  /// e.g. `http://localhost:8080` or `https://node.example.com`.
  final Uri baseUrl;
  final http.Client _http;

  CyanNodeClient(this.baseUrl, {http.Client? client})
      : _http = client ?? http.Client();

  /// Derives the REST base URL from a `ws(s)://host/ws` URL.
  factory CyanNodeClient.fromWsUrl(Uri wsUrl, {http.Client? client}) =>
      CyanNodeClient(
        Uri(
          scheme: wsUrl.scheme == 'wss' ? 'https' : 'http',
          host: wsUrl.host,
          port: wsUrl.hasPort ? wsUrl.port : null,
        ),
        client: client,
      );

  /// Exchanges a Google ID token for a node session token (valid 1 hour).
  Future<String> authenticateWithGoogle(String googleIdToken) async {
    final res = await _http.post(
      baseUrl.resolve('/auth/google'),
      headers: {'content-type': 'application/json'},
      body: jsonEncode({'id_token': googleIdToken}),
    );
    _check(res);
    return (jsonDecode(res.body) as Map<String, dynamic>)['session_token']
        as String;
  }

  Future<void> registerDid({
    required String did,
    required String publicKeyHex,
    String? alias,
  }) async {
    final res = await _http.post(
      baseUrl.resolve('/did/register'),
      headers: {'content-type': 'application/json'},
      body: jsonEncode({
        'did': did,
        'public_key_hex': publicKeyHex,
        if (alias != null) 'alias': alias,
      }),
    );
    _check(res);
  }

  /// STUN + short-lived TURN credentials from this node.
  Future<List<CyanIceServer>> fetchIceServers(String sessionToken) async {
    final res = await _http.get(baseUrl
        .resolve('/turn/credentials')
        .replace(queryParameters: {'token': sessionToken}));
    _check(res);
    final j = jsonDecode(res.body) as Map<String, dynamic>;
    final uris = (j['uris'] as List).cast<String>();
    final stun = uris.where((u) => u.startsWith('stun:')).toList();
    final turn = uris.where((u) => u.startsWith('turn')).toList();
    return [
      if (stun.isNotEmpty) CyanIceServer(urls: stun),
      if (turn.isNotEmpty)
        CyanIceServer(
          urls: turn,
          username: j['username'] as String?,
          credential: j['password'] as String?,
        ),
    ];
  }

  void _check(http.Response res) {
    if (res.statusCode < 200 || res.statusCode >= 300) {
      throw CyanNodeException(res.statusCode, res.body);
    }
  }

  void close() => _http.close();
}

class CyanNodeException implements Exception {
  final int statusCode;
  final String body;
  CyanNodeException(this.statusCode, this.body);
  @override
  String toString() => 'CyanNodeException($statusCode): $body';
}
