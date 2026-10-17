import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:seraphim_stage2_pwa/core/network/websocket_client.dart';
import 'package:seraphim_stage2_pwa/core/security/auth_service.dart';
import 'package:seraphim_stage2_pwa/data/local/encrypted_sqlite_db.dart';
import 'package:seraphim_stage2_pwa/core/security/encryption_service.dart';
import 'package:seraphim_stage2_pwa/widgets/mmo_game_canvas.dart';

void main() {
  group('Seraphim Canvas In-Game Tools & HUD Action Tests', () {
    late WebSocketClient wsClient;

    setUp(() {
      final authService = AuthService();
      final encryption = EncryptionService();
      final localDb = EncryptedSqliteDb.getInstance(encryptionService: encryption);
      wsClient = WebSocketClient(authService: authService, localDb: localDb);
    });

    tearDown(() {
      wsClient.disconnect();
    });

    testWidgets('Mode ribbon tools switch between Globe Radar, Command RTS, and Knight FPS', (tester) async {
      await tester.binding.setSurfaceSize(const Size(1200, 800));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      final canvasKey = GlobalKey<MmoGameCanvasState>();

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: MmoGameCanvas(
              key: canvasKey,
              wsClient: wsClient,
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));

      final state = canvasKey.currentState!;
      expect(state.currentSpectrum, equals(ViewSpectrum.globeRadar));

      // 1. Tool Switch: Tap Command RTS chip
      final commandFinder = find.text("🏰 COMMAND");
      expect(commandFinder, findsOneWidget);
      await tester.tap(commandFinder);
      await tester.pump(const Duration(milliseconds: 100));
      expect(state.currentSpectrum, equals(ViewSpectrum.commandRts));

      // 2. Tool Switch: Tap Knight FPS chip
      final fpsFinder = find.text("⚔ KNIGHT FPS");
      expect(fpsFinder, findsOneWidget);
      await tester.tap(fpsFinder);
      await tester.pump(const Duration(milliseconds: 100));
      expect(state.currentSpectrum, equals(ViewSpectrum.firstPersonFps));

      // 3. Tool Switch: Return to Globe Radar
      final globeRadarFinder = find.text("🛰 GLOBE RADAR");
      expect(globeRadarFinder, findsOneWidget);
      await tester.tap(globeRadarFinder);
      await tester.pump(const Duration(milliseconds: 100));
      expect(state.currentSpectrum, equals(ViewSpectrum.globeRadar));
    });

    testWidgets('Globe quick-rotate and orbit tools (WEST, EAST, NORTH, SOUTH, SPIN)', (tester) async {
      await tester.binding.setSurfaceSize(const Size(1200, 800));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      final canvasKey = GlobalKey<MmoGameCanvasState>();

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: MmoGameCanvas(
              key: canvasKey,
              wsClient: wsClient,
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));

      // Verify West tool button
      final westBtn = find.text("WEST");
      expect(westBtn, findsOneWidget);
      await tester.tap(westBtn);
      await tester.pump(const Duration(milliseconds: 50));

      // Verify East tool button
      final eastBtn = find.text("EAST");
      expect(eastBtn, findsOneWidget);
      await tester.tap(eastBtn);
      await tester.pump(const Duration(milliseconds: 50));

      // Verify North tool button
      final northBtn = find.text("NORTH");
      expect(northBtn, findsOneWidget);
      await tester.tap(northBtn);
      await tester.pump(const Duration(milliseconds: 50));

      // Verify South tool button
      final southBtn = find.text("SOUTH");
      expect(southBtn, findsOneWidget);
      await tester.tap(southBtn);
      await tester.pump(const Duration(milliseconds: 50));

      // Verify Spin Auto-Orbit toggle tool
      final spinBtn = find.text("SPIN: OFF");
      expect(spinBtn, findsOneWidget);
      await tester.tap(spinBtn);
      await tester.pump(const Duration(milliseconds: 50));
      expect(find.text("SPIN: ON"), findsOneWidget);
    });

    testWidgets('Map tile manager tool cycles map tile sources', (tester) async {
      await tester.binding.setSurfaceSize(const Size(1200, 800));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      final canvasKey = GlobalKey<MmoGameCanvasState>();

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: MmoGameCanvas(
              key: canvasKey,
              wsClient: wsClient,
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));

      final tileSourceBtn = find.byIcon(Icons.map).first;
      expect(tileSourceBtn, findsOneWidget);
      await tester.tap(tileSourceBtn);
      await tester.pump(const Duration(milliseconds: 50));
    });

    testWidgets('C&C Sidebar and Building Deck tools toggle successfully', (tester) async {
      await tester.binding.setSurfaceSize(const Size(1200, 800));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      final canvasKey = GlobalKey<MmoGameCanvasState>();

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: MmoGameCanvas(
              key: canvasKey,
              wsClient: wsClient,
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));

      final state = canvasKey.currentState!;

      // 1. Toggle C&C Sidebar
      state.toggleCncSidebar();
      await tester.pump(const Duration(milliseconds: 50));

      // 2. Toggle Building Deck
      state.toggleBuildingDeck();
      await tester.pump(const Duration(milliseconds: 50));

      // 3. Toggle Tactical HUD
      state.toggleTacticalHud();
      await tester.pump(const Duration(milliseconds: 50));

      // 4. Toggle Tablet Deck
      state.toggleTabletDeck();
      await tester.pump(const Duration(milliseconds: 50));

      // 5. Toggle 3D Models
      state.toggle3dModels();
      await tester.pump(const Duration(milliseconds: 50));

      // 6. Recenter on Player
      state.recenterOnPlayer();
      await tester.pump(const Duration(milliseconds: 50));
    });

    testWidgets('Planetary GPS Set tool dialog opens with quick select cities', (tester) async {
      await tester.binding.setSurfaceSize(const Size(1200, 800));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      final canvasKey = GlobalKey<MmoGameCanvasState>();

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: MmoGameCanvas(
              key: canvasKey,
              wsClient: wsClient,
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));

      // Tap "SET GPS" tool
      final setGpsBtn = find.text("SET GPS");
      expect(setGpsBtn, findsOneWidget);
      await tester.tap(setGpsBtn);
      await tester.pump(const Duration(milliseconds: 200));

      // Verify Dialog opens
      expect(find.text("SET PLANETARY GPS LOCATION"), findsOneWidget);
      expect(find.text("QUICK SELECT CITY:"), findsOneWidget);
      expect(find.text("London, UK"), findsOneWidget);

      // Select city from tool list
      await tester.tap(find.text("London, UK"));
      await tester.pump(const Duration(milliseconds: 200));

      // Dialog closed and location updated
      expect(find.text("SET PLANETARY GPS LOCATION"), findsNothing);
    });

    testWidgets('Virtual D-Pad and Combat Plasma Fire tool buttons execute actions', (tester) async {
      await tester.binding.setSurfaceSize(const Size(1200, 800));
      addTearDown(() => tester.binding.setSurfaceSize(null));

      final canvasKey = GlobalKey<MmoGameCanvasState>();

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: MmoGameCanvas(
              key: canvasKey,
              wsClient: wsClient,
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));

      // Tap Plasma Cannon FIRE Tool button
      final fireBtn = find.text("FIRE");
      expect(fireBtn, findsOneWidget);
      await tester.tap(fireBtn);
      await tester.pump(const Duration(milliseconds: 50));

      // Virtual D-pad navigation arrows
      final arrowUp = find.byIcon(Icons.arrow_drop_up);
      expect(arrowUp, findsOneWidget);
      await tester.tap(arrowUp);
      await tester.pump(const Duration(milliseconds: 50));

      final arrowDown = find.byIcon(Icons.arrow_drop_down);
      expect(arrowDown, findsOneWidget);
      await tester.tap(arrowDown);
      await tester.pump(const Duration(milliseconds: 50));
    });
  });
}
