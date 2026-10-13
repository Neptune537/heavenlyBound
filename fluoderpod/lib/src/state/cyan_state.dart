import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../ffi/cyan_native_bindings.dart';
import '../entity/shared_entity.dart';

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

/// Network status for the Cyan decentralized mesh.
class CyanNetworkState {
  final bool isConnected;
  final String selectedNodeId;
  final int averageLatencyMs;
  final bool isSyncing;
  final double syncProgress;
  final List<String> activeNodes;

  const CyanNetworkState({
    this.isConnected = true,
    this.selectedNodeId = 'node-eu-central',
    this.averageLatencyMs = 24,
    this.isSyncing = false,
    this.syncProgress = 1.0,
    this.activeNodes = const [
      'node-us-east',
      'node-eu-central',
      'node-ap-east',
      'node-ap-se',
      'node-sa-east',
    ],
  });

  CyanNetworkState copyWith({
    bool? isConnected,
    String? selectedNodeId,
    int? averageLatencyMs,
    bool? isSyncing,
    double? syncProgress,
    List<String>? activeNodes,
  }) {
    return CyanNetworkState(
      isConnected: isConnected ?? this.isConnected,
      selectedNodeId: selectedNodeId ?? this.selectedNodeId,
      averageLatencyMs: averageLatencyMs ?? this.averageLatencyMs,
      isSyncing: isSyncing ?? this.isSyncing,
      syncProgress: syncProgress ?? this.syncProgress,
      activeNodes: activeNodes ?? this.activeNodes,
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

/// Riverpod 3.x Notifier for Cyan Network state.
class CyanNetworkNotifier extends Notifier<CyanNetworkState> {
  @override
  CyanNetworkState build() {
    return const CyanNetworkState();
  }

  void setConnected(bool connected) {
    state = state.copyWith(isConnected: connected);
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

  void handleGossipEvent(Map<String, dynamic> event) {
    if (event['type'] == 'ping') {
      final lat = event['latencyMs'] as int? ?? state.averageLatencyMs;
      updateLatency(lat);
    } else if (event['type'] == 'sync') {
      final prog = (event['progress'] as num?)?.toDouble() ?? 1.0;
      setSyncing(prog < 1.0, prog);
    }
  }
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
