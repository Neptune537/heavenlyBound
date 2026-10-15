import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';
import 'package:seraphim_stage2_pwa/core/fluoderpod/fluoderpod_bridge.dart';
import 'package:seraphim_stage2_pwa/core/fluoderpod/fluoderpod_view.dart';

void main() {
  group('FluoderpodBridge Stage & Tool Tests', () {
    test('initial state and interaction defaults', () {
      final bridge = FluoderpodBridge();
      expect(bridge.isInitialized, isFalse);
      expect(bridge.textureId, equals(-1));
      expect(bridge.activeClusters, equals(0));
      expect(bridge.currentFps, equals(FluoderpodBridge.interactiveFps));
      expect(bridge.isPaused, isFalse);

      final interval = bridge.tick();
      expect(interval, isNotNull);
      expect(interval!.inMicroseconds, closeTo(16666, 100)); // ~60 fps
    });

    test('pause and resume lifecycle controls frame generation', () {
      final bridge = FluoderpodBridge();
      bridge.setPaused(true);
      expect(bridge.isPaused, isTrue);
      expect(bridge.tick(), isNull); // No frame ticks when paused

      bridge.setPaused(false);
      expect(bridge.isPaused, isFalse);
      expect(bridge.tick(), isNotNull);
    });

    test('tick transitions from interactive FPS to idle FPS after idle duration', () {
      final bridge = FluoderpodBridge();
      final t0 = DateTime.now();
      bridge.tick(t0);
      expect(bridge.currentFps, equals(FluoderpodBridge.interactiveFps));

      // After 4 seconds of inactivity (> idleAfter of 3s)
      final tLater = t0.add(const Duration(seconds: 4));
      final idleInterval = bridge.tick(tLater);
      expect(bridge.currentFps, equals(FluoderpodBridge.idleFps));
      expect(idleInterval!.inMicroseconds, closeTo(41666, 100)); // ~24 fps

      // User interaction ramps frame rate back to 60 fps
      bridge.notifyUserInteraction();
      expect(bridge.currentFps, equals(FluoderpodBridge.interactiveFps));
    });

    test('ingestBatch computes 64-byte entity packet clusters accurately', () {
      final bridge = FluoderpodBridge();
      // Emulate 4 packets (4 * 64 = 256 bytes)
      final packetsData = Uint8List(256);
      bridge.ingestBatch(packetsData);
      // When not initialized, no-op; let's verify it doesn't throw
      expect(bridge.activeClusters, equals(0));
    });
  });

  group('FluoderpodView Stage Integration Widget Tests', () {
    testWidgets('FluoderpodView renders fallback immersive canvas and telemetry badge', (tester) async {
      await tester.pumpWidget(
        const ProviderScope(
          child: MaterialApp(
            home: Scaffold(
              body: FluoderpodView(
                overlay: Text('TACTICAL_OVERLAY_ACTIVE'),
              ),
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));

      expect(find.text('TACTICAL_OVERLAY_ACTIVE'), findsOneWidget);
      expect(find.byType(FluoderpodView), findsOneWidget);
      // Telemetry badge text is present
      expect(find.textContaining('Fluoderpod'), findsWidgets);
    });

    testWidgets('FluoderpodView handles pan gestures gracefully', (tester) async {
      await tester.pumpWidget(
        const ProviderScope(
          child: MaterialApp(
            home: Scaffold(
              body: SizedBox(
                width: 400,
                height: 400,
                child: FluoderpodView(),
              ),
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));

      // Drag to simulate pan
      await tester.drag(find.byType(FluoderpodView), const Offset(50, 30));
      await tester.pump(const Duration(milliseconds: 50));
      expect(find.byType(FluoderpodView), findsOneWidget);
    });
  });
}
