import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('CyanNativeBindings Tests', () {
    setUp(() {
      CyanNativeBindings.resetInstance();
    });

    test('verifies fallback / mock bindings when native library is loaded', () {
      final bindings = CyanNativeBindings(mockFallback: true);
      expect(bindings, isNotNull);

      // XR Subsystem
      expect(bindings.initOpenXR(), isTrue);
      expect(bindings.startPassthrough(), isTrue);
      expect(bindings.startHandTracking(), isTrue);
      expect(bindings.initSpatialAudio(), isTrue);
      expect(bindings.isXrSessionRunning(), isTrue);
      expect(bindings.getXrBatteryLevel(), greaterThan(0.0));
      expect(bindings.shutdownOpenXR(), isTrue);

      // Android Auto Subsystem
      expect(bindings.initAndroidAuto(), isTrue);
      expect(bindings.isCarScreenConnected(), isTrue);
      expect(bindings.sendCarNavigationEvent(1), isTrue);
      expect(bindings.sendCarNavigationEvent(-1), isFalse);
      expect(bindings.shutdownAndroidAuto(), isTrue);

      // Game Controller Subsystem
      expect(bindings.initGameController(), isTrue);
      expect(bindings.readControllerInput(), isTrue);
      expect(bindings.triggerHapticFeedback(), isTrue);

      final ctrl = bindings.getControllerState(controllerId: 0);
      expect(ctrl, isNotNull);
      expect(ctrl!.isConnected, isTrue);
      expect(ctrl.batteryPercentage, equals(1.0));
      expect(ctrl.toString(), contains('CyanControllerState'));
      expect(bindings.shutdownGameController(), isTrue);
    });
  });

  group('Riverpod State & Providers Tests', () {
    test('cyanNetworkProvider initial state and mutations', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final initialState = container.read(cyanNetworkProvider);
      expect(initialState.isConnected, isTrue);
      expect(initialState.selectedNodeId, equals('node-eu-central'));
      expect(initialState.averageLatencyMs, equals(24));
      expect(initialState.isSyncing, isFalse);

      final notifier = container.read(cyanNetworkProvider.notifier);
      notifier.selectNode('node-ap-east');
      expect(container.read(cyanNetworkProvider).selectedNodeId, equals('node-ap-east'));

      notifier.updateLatency(35);
      expect(container.read(cyanNetworkProvider).averageLatencyMs, equals(35));

      notifier.setSyncing(true, 0.75);
      expect(container.read(cyanNetworkProvider).isSyncing, isTrue);
      expect(container.read(cyanNetworkProvider).syncProgress, equals(0.75));

      notifier.setConnected(false);
      expect(container.read(cyanNetworkProvider).isConnected, isFalse);
    });

    test('cyanHardwareProvider telemetry queries and actions', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final hardware = container.read(cyanHardwareProvider);
      expect(hardware.isXrActive, isTrue);
      expect(hardware.isCarConnected, isTrue);
      expect(hardware.xrBattery, greaterThan(0.0));

      final notifier = container.read(cyanHardwareProvider.notifier);
      expect(notifier.triggerHapticFeedback(), isTrue);
      expect(notifier.sendCarNavStep(2), isTrue);

      notifier.refreshTelemetry();
      expect(container.read(cyanHardwareProvider).isXrActive, isTrue);
    });
  });

  group('Cyan UI Widgets Tests', () {
    testWidgets('CyanGlobeOverview renders and triggers node selection', (tester) async {
      CyanNode? selected;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: SizedBox(
                width: 300,
                height: 300,
                child: CyanGlobeOverview(
                  onNodeSelected: (node) {
                    selected = node;
                  },
                ),
              ),
            ),
          ),
        ),
      );

      expect(find.text('CYAN NETWORK'), findsOneWidget);
      expect(find.byIcon(Icons.public), findsOneWidget);

      // Pan to trigger rotation and pump a frame (avoid pumpAndSettle due to repeating pulse)
      await tester.drag(find.text('CYAN NETWORK'), const Offset(50, 0));
      await tester.pump(const Duration(milliseconds: 100));

      // Tap on one of the node circles if present
      final iconFinder = find.byIcon(Icons.circle);
      if (iconFinder.evaluate().isNotEmpty) {
        await tester.tap(iconFinder.first);
        await tester.pump(const Duration(milliseconds: 100));
        expect(selected, isNotNull);
      }
    });

    testWidgets('FluoritePopupMenu renders items and callbacks', (tester) async {
      bool navTapped = false;
      bool hudTapped = false;
      bool exitTapped = false;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: FluoritePopupMenu(
              onNavigate: () => navTapped = true,
              onToggleHud: () => hudTapped = true,
              onExit: () => exitTapped = true,
            ),
          ),
        ),
      );

      expect(find.text('FLUORITE MENU'), findsOneWidget);
      expect(find.text('Navigate Network'), findsOneWidget);
      expect(find.text('Toggle Tactical HUD'), findsOneWidget);
      expect(find.text('Return to Overview'), findsOneWidget);

      await tester.tap(find.text('Navigate Network'));
      expect(navTapped, isTrue);

      await tester.tap(find.text('Toggle Tactical HUD'));
      expect(hudTapped, isTrue);

      await tester.tap(find.text('Return to Overview'));
      expect(exitTapped, isTrue);
    });

    testWidgets('CyanTacticalHud renders reticle and telemetry metrics', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: CyanTacticalHud(
              latencyMs: 15,
              batteryLevel: 0.88,
              activeNodeName: "Tokyo Gateway",
              child: SizedBox(width: 400, height: 400),
            ),
          ),
        ),
      );

      expect(find.text('Tokyo Gateway • 15ms'), findsOneWidget);
      expect(find.text('XR'), findsOneWidget);
      expect(find.text('AUTO'), findsOneWidget);
      expect(find.text('88%'), findsOneWidget);
    });

    testWidgets('CyanDashboard switches between Overview, Immersive, and Tactical modes',
        (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: CyanDashboard(
            globeWidget: Text('Globe View'),
            immersiveAppWidget: Text('Immersive View'),
          ),
        ),
      );

      // Initial overview
      expect(find.text('Globe View'), findsOneWidget);
      expect(find.text('Overview'), findsOneWidget);
      expect(find.text('Immersive'), findsOneWidget);
      expect(find.text('Tactical'), findsOneWidget);

      // Switch to Immersive
      await tester.tap(find.text('Immersive'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.text('Immersive View'), findsOneWidget);

      // Switch to Tactical
      await tester.tap(find.text('Tactical'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.text('Immersive View'), findsOneWidget);
      // Tactical mode displays the Tactical HUD
      expect(find.text('XR'), findsOneWidget);

      // Switch back to Overview
      await tester.tap(find.text('Overview'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.text('Globe View'), findsOneWidget);
    });
  });
}
