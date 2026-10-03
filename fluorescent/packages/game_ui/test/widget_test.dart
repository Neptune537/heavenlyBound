import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:game_ui/fluorescent/battle_visor.dart';
import 'package:game_ui/fluorescent/dynamic_reticle.dart';
import 'package:game_ui/fluorescent/game_profiler.dart';
import 'package:game_ui/fluorescent/holographic_radar.dart';
import 'package:game_ui/main.dart';

void main() {
  testWidgets('C&C Sanctum screen loads with Fluorescent HUD components', (WidgetTester tester) async {
    tester.view.physicalSize = const Size(1920, 1080);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(() {
      tester.view.resetPhysicalSize();
      tester.view.resetDevicePixelRatio();
    });

    await tester.pumpWidget(const CommandAndConquerApp(initialMode: PerspectiveMode.firstPersonVisor));
    expect(find.text('SANCTUM OUTPOST'), findsOneWidget);
    expect(find.byType(GameProfilerHud), findsOneWidget);
    expect(find.byType(BattleVisorOverlay), findsOneWidget);
    expect(find.byType(DynamicReticle), findsOneWidget);
    expect(find.byType(HolographicRadar), findsOneWidget);
  });

  testWidgets('Tactical controls toggle target lock and visor mode', (WidgetTester tester) async {
    tester.view.physicalSize = const Size(1920, 1080);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(() {
      tester.view.resetPhysicalSize();
      tester.view.resetDevicePixelRatio();
    });

    await tester.pumpWidget(const CommandAndConquerApp(initialMode: PerspectiveMode.firstPersonVisor));

    // Check initial state
    expect(find.text('TARGET LOCK (T)'), findsOneWidget);
    expect(find.text('VISOR: STANDARD (N)'), findsOneWidget);

    // Tap Target Lock button
    await tester.tap(find.text('TARGET LOCK (T)'));
    await tester.pump();
    expect(find.text('LOCK ENGAGED (T)'), findsOneWidget);

    // Tap Visor Mode button to switch to NIGHT VISION
    await tester.tap(find.text('VISOR: STANDARD (N)'));
    await tester.pump();
    expect(find.text('VISOR: NIGHTVISION (N)'), findsOneWidget);

    // Tap Intel Codex button to open mission directives
    await tester.tap(find.text('INTEL CODEX (I)'));
    await tester.pump();
    expect(find.text('MISSION DIRECTIVE'), findsOneWidget);
  });
}
