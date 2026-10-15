import 'dart:async';
import 'dart:convert';
import 'package:flutter/foundation.dart';
import 'package:web_socket_channel/web_socket_channel.dart';
import '../../data/local/encrypted_sqlite_db.dart';
import '../../data/models/seraphim_schema.dart';
import '../constants/app_constants.dart';
import '../security/auth_service.dart';

enum WsConnectionStatus { connecting, connected, disconnected, offlineFallback }

class WebSocketClient {
  final AuthService _authService;
  final EncryptedSqliteDb _localDb;
  final String _wsUrl;

  WebSocketChannel? _channel;
  Timer? _heartbeatTimer;
  Timer? _reconnectTimer;
  bool _isDisposed = false;

  final StreamController<WsConnectionStatus> _statusController =
      StreamController<WsConnectionStatus>.broadcast();
  Stream<WsConnectionStatus> get statusStream => _statusController.stream;

  final StreamController<Map<String, dynamic>> _messageController =
      StreamController<Map<String, dynamic>>.broadcast();
  Stream<Map<String, dynamic>> get messageStream => _messageController.stream;

  WsConnectionStatus _currentStatus = WsConnectionStatus.disconnected;
  WsConnectionStatus get currentStatus => _currentStatus;

  WebSocketClient({
    required AuthService authService,
    required EncryptedSqliteDb localDb,
    String? wsUrl,
  })  : _authService = authService,
        _localDb = localDb,
        _wsUrl = wsUrl ?? AppConstants.defaultWsEndpoint;

  int _reconnectAttempts = 0;
  bool _isConnecting = false;

  void connect() async {
    if (_isDisposed || _isConnecting) return;
    _isConnecting = true;

    _updateStatus(WsConnectionStatus.connecting);
    _heartbeatTimer?.cancel();
    _reconnectTimer?.cancel();

    try {
      final token = await _authService.getBearerToken();
      var targetUri = Uri.parse(_wsUrl);
      if (kIsWeb) {
        // Over HTTPS on web, insecure ws:// connections are blocked as Mixed Content.
        // Auto-upgrade ws:// to wss:// when running over HTTPS or targeting port 443.
        if (targetUri.scheme == 'ws' && (Uri.base.scheme == 'https' || targetUri.port == 443)) {
          targetUri = targetUri.replace(scheme: 'wss');
        }
      }

      final uri = targetUri.replace(queryParameters: {
        if (token != null) 'token': token,
        'client': 'flutter-pwa-v2',
      });

      // Internal infrastructure domain (.internal) is unroutable on public web clients.
      // Gracefully switch to offline fallback without logging repeated browser socket errors.
      if (uri.host.endsWith('.internal')) {
        _isConnecting = false;
        _updateStatus(WsConnectionStatus.offlineFallback);
        debugPrint('[WebSocket] Local offline mesh active (internal domain: ${uri.host}).');
        return;
      }

      final channel = WebSocketChannel.connect(uri);
      _channel = channel;

      // Handle ready future to prevent unhandled promise rejections on web
      channel.ready.then((_) {
        _reconnectAttempts = 0;
        _isConnecting = false;
        _updateStatus(WsConnectionStatus.connected);
        _startHeartbeat();
        _flushOfflineMutationQueue();
      }).catchError((error) {
        debugPrint('[WebSocket] Connection failed (offline mode): $error');
        _handleDisconnect();
      });

      // Listen for incoming server frames
      channel.stream.listen(
        (dynamic message) {
          _handleIncomingMessage(message);
        },
        onDone: () {
          _handleDisconnect();
        },
        onError: (error) {
          debugPrint('[WebSocket] Stream error: $error');
          _handleDisconnect();
        },
        cancelOnError: true,
      );
    } catch (e) {
      debugPrint('[WebSocket] Connection failed: $e');
      _handleDisconnect();
    }
  }

  void _handleIncomingMessage(dynamic message) {
    try {
      final rawStr = message is String ? message : utf8.decode(message as List<int>);
      final Map<String, dynamic> data = jsonDecode(rawStr) as Map<String, dynamic>;

      if (data['type'] == 'pong') {
        // Heartbeat acknowledged
        return;
      }

      _messageController.add(data);
    } catch (e) {
      debugPrint('[WebSocket] Failed to parse frame: $e');
    }
  }

  void _startHeartbeat() {
    _heartbeatTimer?.cancel();
    _heartbeatTimer = Timer.periodic(AppConstants.wsHeartbeatInterval, (timer) {
      if (_currentStatus == WsConnectionStatus.connected) {
        sendRaw(jsonEncode({'type': 'ping', 'timestamp': DateTime.now().toUtc().toIso8601String()}));
      }
    });
  }

  /// Sends a tactical action to the server or falls back to local encrypted SQLite
  Future<void> dispatchAction(SeraphimPayload payload) async {
    final channel = _channel;
    if (_currentStatus == WsConnectionStatus.connected && channel != null) {
      try {
        channel.sink.add(payload.toRawJson());
        return;
      } catch (e) {
        debugPrint('[WebSocket] Sink add failed, switching to local cache: $e');
      }
    }

    // Offline Resilience Fallback: Cache into Encrypted SQLite
    debugPrint('[WebSocket] Dispatching via Encrypted SQLite offline fallback.');
    await _localDb.enqueueOfflineMutation(payload);
    _updateStatus(WsConnectionStatus.offlineFallback);
  }

  /// Sends raw payload
  void sendRaw(String jsonString) {
    try {
      _channel?.sink.add(jsonString);
    } catch (_) {}
  }

  void _handleDisconnect() {
    _isConnecting = false;
    _heartbeatTimer?.cancel();
    _updateStatus(WsConnectionStatus.offlineFallback);

    if (!_isDisposed) {
      // Avoid queueing multiple simultaneous reconnect timers
      if (_reconnectTimer?.isActive ?? false) return;

      _reconnectAttempts++;
      // Back off progressively (3s, 15s, 60s) to prevent spamming
      final backoff = _reconnectAttempts > 3
          ? const Duration(seconds: 60)
          : (_reconnectAttempts > 1 ? const Duration(seconds: 15) : AppConstants.wsReconnectBackoff);

      _reconnectTimer?.cancel();
      _reconnectTimer = Timer(backoff, () {
        connect();
      });
    }
  }

  /// Replays queued offline mutations upon re-establishing connection
  Future<void> _flushOfflineMutationQueue() async {
    try {
      final pending = await _localDb.getPendingMutations();
      for (final mutation in pending) {
        final int id = mutation['id'] as int;
        final String rawPayload = mutation['action_payload'] as String;

        _channel?.sink.add(rawPayload);
        await _localDb.markMutationResolved(id);
      }
      if (pending.isNotEmpty) {
        debugPrint('[WebSocket] Flushed ${pending.length} offline actions to server.');
      }
    } catch (e) {
      debugPrint('[WebSocket] Error flushing offline mutations: $e');
    }
  }

  void _updateStatus(WsConnectionStatus status) {
    _currentStatus = status;
    _statusController.add(status);
  }

  void disconnect() {
    _isDisposed = true;
    _heartbeatTimer?.cancel();
    _reconnectTimer?.cancel();
    _channel?.sink.close();
    _channel = null;
    _updateStatus(WsConnectionStatus.disconnected);
  }
}
