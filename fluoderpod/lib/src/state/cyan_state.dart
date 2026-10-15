import 'dart:async';
import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../ffi/cyan_native_bindings.dart';
import '../entity/shared_entity.dart';
import '../network/cyan_identity.dart';
import '../network/cyan_node_client.dart';
import '../network/cyan_transport.dart';

class FluoderSignal<T> {
  T _value;
  final List<void Function(T)> _listeners = [];

  FluoderSignal(this._value);

  T get value => _value;

  set value(T newValue) {
    if (_value != newValue) {
      _value = newValue;
      for (final listener in List.of(_listeners)) {
        listener(_value);
      }
    }
  }

  void addListener(void Function(T) listener) => _listeners.add(listener);
  void removeListener(void Function(T) listener) => _listeners.remove(listener);
}

class FluoderStore {
  final Map<String, dynamic> state = {};
  final List<VoidCallback> _listeners = [];

  void set(String key, dynamic value) {
    state[key] = value;
    notify();
  }

  dynamic get(String key) => state[key];

  void addListener(VoidCallback listener) => _listeners.add(listener);
  void removeListener(VoidCallback listener) => _listeners.remove(listener);

  void notify() {
    for (final listener in List.of(_listeners)) {
      listener();
    }
  }
}

class FluoderScope extends InheritedWidget {
  final FluoderStore? store;
  const FluoderScope({super.key, this.store, required super.child});

  @override
  bool updateShouldNotify(covariant FluoderScope oldWidget) =>
      store != oldWidget.store;
}

/// A live peer node seen on the Cyan mesh via `MESH_HEARTBEAT`.
class CyanPeer {
  final String did;
  final String nodeId;

  /// Location snapped to a coarse grid (never the exact home address).
  final double latitude;
  final double longitude;
  final CyanNodeCapabilities capabilities;
  final DateTime lastSeen;

  const CyanPeer({
    required this.did,
    required this.nodeId,
    required this.latitude,
    required this.longitude,
    required this.capabilities,
    required this.lastSeen,
  });
}

/// Connection status for the Cyan decentralized mesh. All values come from
/// the live node connection; nothing is pre-populated.
class CyanNetworkState {
  final bool isConnected;
  final String nodeUrl;
  final String selectedNodeId;
  final int averageLatencyMs;
  final bool isSyncing;
  final double syncProgress;
  final Map<String, CyanPeer> peers;
  final String? lastError;

  const CyanNetworkState({
    this.isConnected = false,
    this.nodeUrl = '',
    this.selectedNodeId = '',
    this.averageLatencyMs = 0,
    this.isSyncing = false,
    this.syncProgress = 0.0,
    this.peers = const {},
    this.lastError,
  });

  /// Node IDs of currently live peers.
  List<String> get activeNodes =>
      peers.values.map((p) => p.nodeId).toList(growable: false);

  CyanNetworkState copyWith({
    bool? isConnected,
    String? nodeUrl,
    String? selectedNodeId,
    int? averageLatencyMs,
    bool? isSyncing,
    double? syncProgress,
    Map<String, CyanPeer>? peers,
    String? lastError,
    bool clearError = false,
  }) {
    return CyanNetworkState(
      isConnected: isConnected ?? this.isConnected,
      nodeUrl: nodeUrl ?? this.nodeUrl,
      selectedNodeId: selectedNodeId ?? this.selectedNodeId,
      averageLatencyMs: averageLatencyMs ?? this.averageLatencyMs,
      isSyncing: isSyncing ?? this.isSyncing,
      syncProgress: syncProgress ?? this.syncProgress,
      peers: peers ?? this.peers,
      lastError: clearError ? null : (lastError ?? this.lastError),
    );
  }
}

/// Hardware telemetry tracking XR, Android Auto, and Game Controller devices.
class CyanHardwareTelemetry {
  final bool isFallbackMode;
  final bool isXrActive;
  final double xrBattery;
  final bool isCarConnected;
  final CyanControllerState controllerState;

  const CyanHardwareTelemetry({
    this.isFallbackMode = false,
    this.isXrActive = true,
    this.xrBattery = 0.95,
    this.isCarConnected = true,
    this.controllerState = const CyanControllerState(isConnected: true),
  });

  CyanHardwareTelemetry copyWith({
    bool? isFallbackMode,
    bool? isXrActive,
    double? xrBattery,
    bool? isCarConnected,
    CyanControllerState? controllerState,
  }) {
    return CyanHardwareTelemetry(
      isFallbackMode: isFallbackMode ?? this.isFallbackMode,
      isXrActive: isXrActive ?? this.isXrActive,
      xrBattery: xrBattery ?? this.xrBattery,
      isCarConnected: isCarConnected ?? this.isCarConnected,
      controllerState: controllerState ?? this.controllerState,
    );
  }
}

/// A topic event received from the Cyan mesh.
class CyanTopicEvent {
  final String topic;
  final CyanNetworkEvent event;
  const CyanTopicEvent(this.topic, this.event);
}

/// Well-known Cyan topics used by HeavenlyBound.
abstract final class CyanTopics {
  static const mesh = 'cyan:mesh';
  static const radar = 'hb:radar:global';
  static String lobby(String id) => 'hb:lobby:$id';
  static String comms(String order) => 'hb:comms:$order';
  static String region(String cell) => 'hb:region:$cell';
}

/// Riverpod 3.x Notifier driving a real connection to a Cyan node.
class CyanNetworkNotifier extends Notifier<CyanNetworkState> {
  static const heartbeatInterval = Duration(seconds: 10);
  static const peerTimeout = Duration(seconds: 35);

  CyanTransport? _transport;
  CyanIdentity? _identity;
  CyanNodeAnnouncement? _announcement;
  StreamSubscription? _msgSub;
  StreamSubscription? _connSub;
  Timer? _heartbeat;
  final Set<String> _topics = {};
  final Map<String, DateTime> _pendingPublishes = {};
  final _events = StreamController<CyanTopicEvent>.broadcast();

  @override
  CyanNetworkState build() {
    ref.onDispose(() {
      _teardown();
      _events.close();
    });
    return const CyanNetworkState();
  }

  /// Verified events from all subscribed topics.
  Stream<CyanTopicEvent> get events => _events.stream;

  CyanIdentity? get identity => _identity;

  /// Connects to a node. [sessionToken] comes from
  /// [CyanNodeClient.authenticateWithGoogle]. If [announce] is given this
  /// client also advertises itself as a mesh node via `MESH_HEARTBEAT`.
  Future<void> connect({
    required String sessionToken,
    required CyanIdentity identity,
    Uri? nodeUri,
    CyanNodeAnnouncement? announce,
    CyanTransport? transport,
  }) async {
    await _teardown();
    final uri = nodeUri ?? Uri.parse(kDefaultCyanNodeUrl);
    _identity = identity;
    _announcement = announce;
    final t = transport ??
        WebSocketCyanTransport(nodeUri: uri, sessionToken: sessionToken);
    _transport = t;
    state = state.copyWith(
      nodeUrl: uri.toString(),
      selectedNodeId: announce?.nodeId ?? uri.host,
      isSyncing: true,
      syncProgress: 0.0,
      clearError: true,
    );

    _msgSub = t.messages.listen(handleGossipEvent);
    _connSub = t.connectionChanges.listen((up) {
      if (!ref.mounted) return;
      setConnected(up);
      if (up) _onLinkUp();
    });

    try {
      await t.connect();
      if (t.isConnected) {
        setConnected(true);
        _onLinkUp();
      }
    } catch (e) {
      state = state.copyWith(lastError: '$e', isSyncing: false);
    }
  }

  void _onLinkUp() {
    // (Re)subscribe after every reconnect.
    for (final topic in {CyanTopics.mesh, ..._topics}) {
      _sendRaw({'action': 'subscribe', 'topic': topic});
    }
    _heartbeat?.cancel();
    _heartbeat = Timer.periodic(heartbeatInterval, (_) => _tick());
    _tick();
  }

  Future<void> _tick() async {
    _expirePeers();
    final a = _announcement;
    if (a == null) return;
    await publish(CyanTopics.mesh, 'MESH_HEARTBEAT', a.toPayload());
  }

  void subscribe(String topic) {
    if (_topics.add(topic) && (_transport?.isConnected ?? false)) {
      _sendRaw({'action': 'subscribe', 'topic': topic});
    }
  }

  void unsubscribe(String topic) {
    if (_topics.remove(topic) && (_transport?.isConnected ?? false)) {
      _sendRaw({'action': 'unsubscribe', 'topic': topic});
    }
  }

  /// Signs and publishes an event. Latency is measured from the node's ack.
  Future<CyanNetworkEvent?> publish(
    String topic,
    String eventType,
    Map<String, dynamic> payload,
  ) async {
    final id = _identity;
    if (id == null || !(_transport?.isConnected ?? false)) return null;
    final event = await CyanNetworkEvent.sign(id, eventType, payload);
    _pendingPublishes[event.id] = DateTime.now();
    _sendRaw({'action': 'publish', 'topic': topic, 'event': event.toJson()});
    return event;
  }

  /// Sends a WebRTC signaling message (offer / answer / ice) to a peer via
  /// the node.
  void sendWebRtcSignal({
    required String type,
    required String targetUserId,
    required String data,
  }) {
    _sendRaw({'type': type, 'target_user_id': targetUserId, 'data': data});
  }

  void _sendRaw(Map<String, dynamic> msg) {
    try {
      _transport?.send(msg);
    } catch (e) {
      if (ref.mounted) state = state.copyWith(lastError: '$e');
    }
  }

  Future<void> disconnect() async {
    await _teardown();
    if (ref.mounted) state = const CyanNetworkState();
  }

  Future<void> _teardown() async {
    _heartbeat?.cancel();
    _heartbeat = null;
    await _msgSub?.cancel();
    await _connSub?.cancel();
    _msgSub = null;
    _connSub = null;
    final t = _transport;
    _transport = null;
    _pendingPublishes.clear();
    await t?.close();
  }

  void setConnected(bool connected) {
    state = state.copyWith(
      isConnected: connected,
      isSyncing: connected ? false : state.isSyncing,
      syncProgress: connected ? 1.0 : state.syncProgress,
    );
  }

  void selectNode(String nodeId) {
    state = state.copyWith(selectedNodeId: nodeId);
  }

  void updateLatency(int latencyMs) {
    state = state.copyWith(averageLatencyMs: latencyMs);
  }

  void setSyncing(bool syncing, [double progress = 0.0]) {
    state = state.copyWith(isSyncing: syncing, syncProgress: progress);
  }

  /// Handles a raw wire message from the node (`ack`, `event`, `error`).
  void handleGossipEvent(Map<String, dynamic> msg) {
    if (!ref.mounted) return;
    switch (msg['type']) {
      case 'ack':
        final sent = _pendingPublishes.remove(msg['id']);
        if (msg['action'] == 'publish' && sent != null) {
          final sample = DateTime.now().difference(sent).inMilliseconds;
          final prev = state.averageLatencyMs;
          // Exponential moving average.
          updateLatency(prev == 0 ? sample : ((prev * 3 + sample) / 4).round());
        }
      case 'event':
        final raw = msg['event'];
        if (raw is! Map) return;
        final event = CyanNetworkEvent.fromJson(raw.cast<String, dynamic>());
        final topic = msg['topic'] as String? ?? '';
        if (event.eventType == 'MESH_HEARTBEAT') _upsertPeer(event);
        _events.add(CyanTopicEvent(topic, event));
      case 'error':
        _pendingPublishes.remove(msg['id']);
        state = state.copyWith(lastError: msg['message'] as String?);
    }
  }

  void _upsertPeer(CyanNetworkEvent e) {
    final p = e.payload;
    final lat = (p['lat'] as num?)?.toDouble();
    final lon = (p['lon'] as num?)?.toDouble();
    if (lat == null || lon == null) return;
    final peer = CyanPeer(
      did: e.did,
      nodeId: p['nodeId'] as String? ?? e.did,
      latitude: lat,
      longitude: lon,
      capabilities: CyanNodeCapabilities.fromJson(
          (p['capabilities'] as Map?)?.cast<String, dynamic>() ?? const {}),
      lastSeen: DateTime.now(),
    );
    state = state.copyWith(peers: {...state.peers, e.did: peer});
  }

  void _expirePeers() {
    final cutoff = DateTime.now().subtract(peerTimeout);
    final live = {
      for (final entry in state.peers.entries)
        if (entry.value.lastSeen.isAfter(cutoff)) entry.key: entry.value,
    };
    if (live.length != state.peers.length) {
      state = state.copyWith(peers: live);
    }
  }
}

/// How a node advertises itself on the mesh.
class CyanNodeAnnouncement {
  final String nodeId;
  final double latitude;
  final double longitude;
  final CyanNodeCapabilities capabilities;

  /// [latitude]/[longitude] are snapped to a ~[gridKm] grid before being
  /// broadcast so a home node never reveals an exact address.
  CyanNodeAnnouncement({
    required this.nodeId,
    required double latitude,
    required double longitude,
    this.capabilities = const CyanNodeCapabilities(),
    double gridKm = 10,
  })  : latitude = _snap(latitude, gridKm / 111.0),
        longitude = _snap(longitude, gridKm / 111.0);

  static double _snap(double v, double step) =>
      double.parse(((v / step).round() * step).toStringAsFixed(4));

  Map<String, dynamic> toPayload() => {
        'nodeId': nodeId,
        'lat': latitude,
        'lon': longitude,
        'capabilities': capabilities.toJson(),
      };
}

/// Riverpod 3.x Notifier for Native Hardware telemetry.
class CyanHardwareNotifier extends Notifier<CyanHardwareTelemetry> {
  @override
  CyanHardwareTelemetry build() {
    final bindings = ref.watch(cyanNativeBindingsProvider);
    final xrRunning = bindings.isXrSessionRunning();
    final xrBat = bindings.getXrBatteryLevel();
    final carConnected = bindings.isCarScreenConnected();
    final ctrlState = bindings.getControllerState(controllerId: 0) ??
        const CyanControllerState(isConnected: false);

    return CyanHardwareTelemetry(
      isFallbackMode: bindings.isFallbackMode,
      isXrActive: xrRunning,
      xrBattery: xrBat,
      isCarConnected: carConnected,
      controllerState: ctrlState,
    );
  }

  void refreshTelemetry() {
    final bindings = ref.read(cyanNativeBindingsProvider);
    final xrRunning = bindings.isXrSessionRunning();
    final xrBat = bindings.getXrBatteryLevel();
    final carConnected = bindings.isCarScreenConnected();
    final ctrlState = bindings.getControllerState(controllerId: 0) ??
        const CyanControllerState(isConnected: false);

    state = CyanHardwareTelemetry(
      isFallbackMode: bindings.isFallbackMode,
      isXrActive: xrRunning,
      xrBattery: xrBat,
      isCarConnected: carConnected,
      controllerState: ctrlState,
    );
  }

  bool triggerHapticFeedback() {
    return ref.read(cyanNativeBindingsProvider).triggerHapticFeedback();
  }

  bool sendCarNavStep(int step) {
    return ref.read(cyanNativeBindingsProvider).sendCarNavigationEvent(step);
  }
}

/// Telemetry state tracking entities, OpenSky flights, geofence zones, and rendering FPS.
class CyanTelemetryState {
  final List<EntityPacket> activeEntities;
  final List<String> activeGeofenceZones;
  final int targetFps;
  final bool isNativeAvailable;

  const CyanTelemetryState({
    this.activeEntities = const [],
    this.activeGeofenceZones = const [],
    this.targetFps = 60,
    this.isNativeAvailable = false,
  });

  int get flightCount => activeEntities
      .where((e) => e.type == FluoderpodEntityType.aircraft)
      .length;

  CyanTelemetryState copyWith({
    List<EntityPacket>? activeEntities,
    List<String>? activeGeofenceZones,
    int? targetFps,
    bool? isNativeAvailable,
  }) {
    return CyanTelemetryState(
      activeEntities: activeEntities ?? this.activeEntities,
      activeGeofenceZones: activeGeofenceZones ?? this.activeGeofenceZones,
      targetFps: targetFps ?? this.targetFps,
      isNativeAvailable: isNativeAvailable ?? this.isNativeAvailable,
    );
  }
}

/// Riverpod 3.x Notifier for World Telemetry, Flights, and Geofencing.
class CyanTelemetryNotifier extends Notifier<CyanTelemetryState> {
  @override
  CyanTelemetryState build() {
    return const CyanTelemetryState();
  }

  void ingestEntities(List<EntityPacket> newEntities) {
    final updated = List<EntityPacket>.from(state.activeEntities);
    for (final entity in newEntities) {
      updated.removeWhere((e) => e.id == entity.id);
      updated.add(entity);
    }
    state = state.copyWith(activeEntities: updated);
  }

  void ingestFlight({
    required String icao24,
    required double latitude,
    required double longitude,
    double altitudeMeters = 0.0,
    double velocityMps = 0.0,
    String? callsign,
  }) {
    final flightEntity = EntityPacket.fromFlight(
      icao24: icao24,
      latitude: latitude,
      longitude: longitude,
      altitudeMeters: altitudeMeters,
      velocityMps: velocityMps,
      callsign: callsign,
    );
    ingestEntities([flightEntity]);
  }

  void setGeofenceZones(List<String> zones) {
    state = state.copyWith(activeGeofenceZones: zones);
  }

  void setTargetFps(int fps) {
    state = state.copyWith(targetFps: fps);
  }

  void setNativeAvailable(bool available) {
    state = state.copyWith(isNativeAvailable: available);
  }

  void clearEntities() {
    state = state.copyWith(activeEntities: const []);
  }
}

/// Riverpod 3.x Providers
final cyanNativeBindingsProvider = Provider<CyanNativeBindings>((ref) {
  return CyanNativeBindings();
});

final cyanNetworkProvider =
    NotifierProvider<CyanNetworkNotifier, CyanNetworkState>(
  CyanNetworkNotifier.new,
);

final cyanHardwareProvider =
    NotifierProvider<CyanHardwareNotifier, CyanHardwareTelemetry>(
  CyanHardwareNotifier.new,
);

final cyanTelemetryProvider =
    NotifierProvider<CyanTelemetryNotifier, CyanTelemetryState>(
  CyanTelemetryNotifier.new,
);

/// Granular Riverpod Selectors (avoids unnecessary rebuilds of static UI components)
final cyanConnectionStatusProvider = Provider<bool>((ref) {
  return ref.watch(cyanNetworkProvider.select((s) => s.isConnected));
});

final cyanSelectedNodeProvider = Provider<String>((ref) {
  return ref.watch(cyanNetworkProvider.select((s) => s.selectedNodeId));
});

final cyanLatencyProvider = Provider<int>((ref) {
  return ref.watch(cyanNetworkProvider.select((s) => s.averageLatencyMs));
});

final cyanActiveNodesProvider = Provider<List<String>>((ref) {
  return ref.watch(cyanNetworkProvider.select((s) => s.activeNodes));
});

final cyanFlightCountProvider = Provider<int>((ref) {
  return ref.watch(cyanTelemetryProvider.select((s) => s.flightCount));
});
