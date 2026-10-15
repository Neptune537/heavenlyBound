import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('TacticalNodeMarker Tool Tests', () {
    testWidgets('TacticalNodeMarker renders beacon, labels, and handles user tap', (tester) async {
      bool tapped = false;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: TacticalNodeMarker(
                label: 'Tokyo Gateway',
                subLabel: 'TYO-01',
                latencyMs: 18,
                isHomebase: true,
                isSelected: true,
                pulsePhase: 0.5,
                onTap: () {
                  tapped = true;
                },
              ),
            ),
          ),
        ),
      );

      expect(find.text('Tokyo Gateway'), findsOneWidget);
      expect(find.text('TYO-01'), findsOneWidget);

      await tester.tap(find.text('Tokyo Gateway'));
      expect(tapped, isTrue);
    });

    testWidgets('TacticalNodeMarker renders offline and unselected states correctly', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: Center(
              child: TacticalNodeMarker(
                label: 'Berlin Relay',
                latencyMs: 145,
                isOnline: false,
                isSelected: false,
                isHomebase: false,
              ),
            ),
          ),
        ),
      );

      expect(find.text('Berlin Relay'), findsOneWidget);
      expect(find.text('145ms'), findsOneWidget);
      expect(find.byType(CustomPaint), findsWidgets);
    });
  });
}
