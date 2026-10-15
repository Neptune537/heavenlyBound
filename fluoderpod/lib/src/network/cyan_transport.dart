import 'dart:async';
import 'dart:convert';

import 'package:web_socket_channel/web_socket_channel.dart';

/// Default local signaling node (the Raspberry Pi / dev PC).
const String kDefaultCyanNodeUrl = 'ws://localhost:8080/ws';

/// A bidirectional JSON message pipe to a Cyan node.
abstract class CyanTransport {
  Stream<Map<String, dynamic>> get messages;

  /// Emits `true` when connected, `false` when the link drops.
  Stream<bool> get connectionChanges;

  bool get isConnected;

  Future<void> connect();

  void send(Map<String, dynamic> message);

  Future<void> close();
}

/// WebSocket transport to the signaling node's `/ws?token=` endpoint.
/// Reconnects with exponential backoff until [close] is called.
class WebSocketCyanTransport implements CyanTransport {
  final Uri uri;
  final Duration maxBackoff;

  WebSocketChannel? _channel;
  StreamSubscription? _sub;
  final _messages = StreamController<Map<String, dynamic>>.broadcast();
  final _connection = StreamController<bool>.broadcast();
  bool _connected = false;
  bool _closed = false;
  Duration _backoff = const Duration(seconds: 1);
  Timer? _retry;

  WebSocketCyanTransport({
    required Uri nodeUri,
    required String sessionToken,
    this.maxBackoff = const Duration(seconds: 30),
  }) : uri = nodeUri.replace(queryParameters: {
          ...nodeUri.queryParameters,
          'token': sessionToken,
        });

  @override
  Stream<Map<String, dynamic>> get messages => _messages.stream;

  @override
  Stream<bool> get connectionChanges => _connection.stream;

  @override
  bool get isConnected => _connected;

  @override
  Future<void> connect() async {
    _closed = false;
    final channel = WebSocketChannel.connect(uri);
    _channel = channel;
    try {
      await channel.ready;
    } catch (e) {
      _setConnected(false);
      _scheduleReconnect();
      rethrow;
    }
    _backoff = const Duration(seconds: 1);
    _setConnected(true);
    _sub = channel.stream.listen(
      (raw) {
        if (raw is! String) return;
        try {
          final decoded = jsonDecode(raw);
          if (decoded is Map<String, dynamic>) _messages.add(decoded);
        } catch (_) {
          // Non-JSON frames (e.g. node "Echo:" replies) are ignored.
        }
      },
      onDone: _onDrop,
      onError: (_) => _onDrop(),
      cancelOnError: true,
    );
  }

  void _onDrop() {
    _sub?.cancel();
    _sub = null;
    _channel = null;
    _setConnected(false);
    _scheduleReconnect();
  }

  void _scheduleReconnect() {
    if (_closed || _retry != null) return;
    _retry = Timer(_backoff, () async {
      _retry = null;
      try {
        await connect();
      } catch (_) {/* next attempt already scheduled */}
    });
    final next = _backoff * 2;
    _backoff = next > maxBackoff ? maxBackoff : next;
  }

  void _setConnected(bool value) {
    if (_connected == value) return;
    _connected = value;
    if (!_connection.isClosed) _connection.add(value);
  }

  @override
  void send(Map<String, dynamic> message) {
    final ch = _channel;
    if (ch == null || !_connected) {
      throw StateError('Cyan transport is not connected');
    }
    ch.sink.add(jsonEncode(message));
  }

  @override
  Future<void> close() async {
    _closed = true;
    _retry?.cancel();
    _retry = null;
    await _sub?.cancel();
    await _channel?.sink.close();
    _channel = null;
    _setConnected(false);
    await _messages.close();
    await _connection.close();
  }
}
