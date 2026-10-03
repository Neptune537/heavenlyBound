import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:game_ui/fluoropod/swapchain_interop.dart';
import 'package:game_ui/fluoropod/telemetry_stream.dart';
import 'package:game_ui/fluoropod/gc_firewall.dart';
import 'package:game_ui/fluoropod/input_marshaler.dart';
import 'package:game_ui/fluoropod/reactive_state.dart';

import 'package:game_ui/fluorescent/battle_visor.dart';
import 'package:game_ui/fluorescent/dynamic_reticle.dart';
import 'package:game_ui/fluorescent/holographic_radar.dart';
import 'package:game_ui/fluorescent/game_profiler.dart';
import 'package:game_ui/fluorescent/narrative_deck.dart';
import 'package:game_ui/fluorescent/accessibility_system.dart';

void main() {
  group('Fluoropod Bridge & State Tests', () {
    test('GPU timeline semaphore tracking', () {
      final tracker = TimelineSemaphoreTracker();
      expect(tracker.hasNewFrame, isFalse);

      tracker.notifyGpuSignaled(1);
      expect(tracker.hasNewFrame, isTrue);
      expect(tracker.currentTimelineValue, 1);

      tracker.markPresented();
      expect(tracker.hasNewFrame, isFalse);
    });

    test('Zero-copy ByteData telemetry parsing', () {
      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);
      byteData.setFloat32(0, 95.0, Endian.little); // Health
      byteData.setFloat32(4, 80.0, Endian.little); // Shield
      byteData.setFloat32(8, 420.0, Endian.little); // Cores
      byteData.setFloat32(12, 850.0, Endian.little); // Alloy
      byteData.setFloat32(16, 68.0, Endian.little); // Grid
      byteData.setFloat32(20, 0.45, Endian.little); // Time
      byteData.setUint32(24, 1001, Endian.little); // FrameId
      byteData.setUint32(28, 7, Endian.little); // RadarBlips
      byteData.setUint32(32, 0, Endian.little); // aiSnapshotCount
      byteData.setFloat32(36, 120.0, Endian.little); // cameraAltitude

      final packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.health, 95.0);
      expect(packet.shield, 80.0);
      expect(packet.energyCores, 420.0);
      expect(packet.frameId, 1001);
      expect(packet.radarBlipCount, 7);
      expect(packet.aiSnapshotCount, 0);
      expect(packet.cameraAltitude, 120.0);
    });

    test('Input packet bitmask marshaling', () {
      final input = InputPacketDart();
      expect(input.isPressed(InputBitmasks.forward), isFalse);

      input.setButton(InputBitmasks.forward, true);
      input.setButton(InputBitmasks.jump, true);
      expect(input.isPressed(InputBitmasks.forward), isTrue);
      expect(input.isPressed(InputBitmasks.jump), isTrue);
      expect(input.isPressed(InputBitmasks.backward), isFalse);

      input.setButton(InputBitmasks.forward, false);
      expect(input.isPressed(InputBitmasks.forward), isFalse);
    });

    test('GC Firewall SanitizedUiSnapshot isolation', () {
      final snap = SanitizedUiSnapshotDart.defaultSanctum();
      expect(snap.playerHealth, 100.0);
      expect(snap.aetherCores, 500.0);
    });

    test('FluoriteStateHub reactive state updates', () {
      final hub = FluoriteStateHub();
      expect(hub.stormActive, isTrue);

      hub.toggleStorm();
      expect(hub.stormActive, isFalse);

      final initialCores = hub.snapshot.aetherCores;
      hub.spendCores(100.0);
      expect(hub.snapshot.aetherCores, initialCores - 100.0);
    });
  });

  group('Fluorescent UI Component Tests', () {
    testWidgets('Battle visor renders night vision mode', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: BattleVisorOverlay(visionMode: VisorVisionMode.nightVision),
          ),
        ),
      );
      expect(find.byType(BattleVisorOverlay), findsOneWidget);
    });

    testWidgets('Dynamic reticle renders target lock-on', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: DynamicReticle(isTargetLocked: true, ballisticLeadOffset: 0.5),
          ),
        ),
      );
      expect(find.text('LOCK'), findsOneWidget);
    });

    testWidgets('Holographic radar renders with blips', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: HolographicRadar(
              enemyBlips: [Offset(0.2, 0.4)],
              friendlyBlips: [Offset(-0.3, -0.1)],
              sweepAngle: 1.5,
            ),
          ),
        ),
      );
      expect(find.byType(HolographicRadar), findsOneWidget);
    });

    testWidgets('Game profiler HUD displays metrics', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: GameProfilerHud(
              fps: 60.0,
              frameTimeMs: 16.6,
              vramUsageMb: 2048,
              drawCalls: 120,
              onShaderReload: () {},
            ),
          ),
        ),
      );
      expect(find.text('60.0'), findsOneWidget);
      expect(find.text('16.6ms'), findsOneWidget);
      expect(find.text('2048MB'), findsOneWidget);
    });

    testWidgets('Narrative deck panel displays directives and logs', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: NarrativeDeckPanel(
              activeDirective: 'Secure Aether Crystal Extractor',
              codexLogs: ['Telemetry link verified', 'Ion storm approaching'],
            ),
          ),
        ),
      );
      expect(find.text('MISSION DIRECTIVE'), findsOneWidget);
      expect(find.text('Secure Aether Crystal Extractor'), findsOneWidget);
      expect(find.text('• Telemetry link verified'), findsOneWidget);
    });

    testWidgets('Accessibility config updates subtitle presenter', (tester) async {
      final config = AccessibilityConfig();
      config.showSubtitle('COMMANDER', 'Initiate emergency orbital drop.');

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SubtitlePresenter(config: config),
          ),
        ),
      );
      expect(find.byType(SubtitlePresenter), findsOneWidget);
      expect(
        find.byWidgetPredicate(
          (w) => w is RichText && w.text.toPlainText().contains('COMMANDER: Initiate emergency orbital drop.'),
        ),
        findsOneWidget,
      );
    });
  });
}
