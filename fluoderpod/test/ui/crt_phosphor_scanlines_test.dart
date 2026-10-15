import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('CrtPhosphorScanlines UI Tool Tests', () {
    testWidgets('renders child widget with procedural phosphor scanline overlay', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: CrtPhosphorScanlines(
              scanlineSpacing: 4.0,
              scanlineOpacity: 0.2,
              phosphorColor: const Color(0xFF00FF00),
              animateScanRoll: false,
              child: const Text('TACTICAL RADAR TARGET'),
            ),
          ),
        ),
      );

      expect(find.text('TACTICAL RADAR TARGET'), findsOneWidget);
      expect(find.byType(CustomPaint), findsWidgets);
    });

    testWidgets('toggles scan roll animation dynamically on widget update', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: CrtPhosphorScanlines(
              animateScanRoll: false,
              child: const SizedBox(width: 100, height: 100),
            ),
          ),
        ),
      );

      await tester.pump();

      // Update widget with animateScanRoll = true
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: CrtPhosphorScanlines(
              animateScanRoll: true,
              child: const SizedBox(width: 100, height: 100),
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));
      expect(find.byType(CrtPhosphorScanlines), findsOneWidget);
    });

    testWidgets('TacticalTelemetryTag renders online status dot and latency', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: TacticalTelemetryTag(
              label: 'SIG-ALPHA',
              subLabel: 'SECTOR-7',
              latencyMs: 14,
              isOnline: true,
            ),
          ),
        ),
      );

      expect(find.text('SIG-ALPHA'), findsOneWidget);
      expect(find.text('SECTOR-7'), findsOneWidget);
    });

    testWidgets('TacticalTelemetryTag renders offline red alert status and latency fallback', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: TacticalTelemetryTag(
              label: 'RELAY-OMEGA',
              latencyMs: 999,
              isOnline: false,
            ),
          ),
        ),
      );

      expect(find.text('RELAY-OMEGA'), findsOneWidget);
      expect(find.text('999ms'), findsOneWidget);
    });
  });
}
