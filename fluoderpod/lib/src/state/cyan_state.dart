import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../ffi/cyan_native_bindings.dart';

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
  final bool isXrActive;
  final double xrBattery;
  final bool isCarConnected;
  final CyanControllerState controllerState;

  const CyanHardwareTelemetry({
    this.isXrActive = true,
    this.xrBattery = 0.95,
    this.isCarConnected = true,
    this.controllerState = const CyanControllerState(isConnected: true),
  });

  CyanHardwareTelemetry copyWith({
    bool? isXrActive,
    double? xrBattery,
    bool? isCarConnected,
    CyanControllerState? controllerState,
  }) {
    return CyanHardwareTelemetry(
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
