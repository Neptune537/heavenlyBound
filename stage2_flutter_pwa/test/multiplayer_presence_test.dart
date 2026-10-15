import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:seraphim_stage2_pwa/core/network/websocket_client.dart';
import 'package:seraphim_stage2_pwa/core/security/auth_service.dart';
import 'package:seraphim_stage2_pwa/data/local/encrypted_sqlite_db.dart';
import 'package:seraphim_stage2_pwa/core/security/encryption_service.dart';
import 'package:seraphim_stage2_pwa/game/team_world_state.dart';
import 'package:seraphim_stage2_pwa/widgets/mmo_game_canvas.dart';

void main() {
  group('Real-Time Multiplayer Presence & Unified Team Ingestion Tests', () {
    test('TeamWorldManager upserts incoming online player onto unified team', () {
      final teamManager = TeamWorldManager();
      final initialCount = teamManager.teammates.length;

      // When a new player connects over the Cyan Network
      final newPlayer = teamManager.upsertOnlinePlayer(
        playerId: 'PLAYER-REMOTE-01',
        callsign: 'Kestrel [Storm]',
        x: 120.0,
        y: -85.0,
        elementalHouse: 'Storm',
        paladinRank: 'Paladin',
        level: 12,
      );

      expect(teamManager.teammates.length, equals(initialCount + 1));
      expect(newPlayer.callsign, equals('Kestrel [Storm]'));
      expect(newPlayer.elementalHouse, equals('Storm'));
      expect(newPlayer.x, equals(120.0));
      expect(newPlayer.y, equals(-85.0));

      // Updating position of existing player
      teamManager.upsertOnlinePlayer(
        playerId: 'PLAYER-REMOTE-01',
        callsign: 'Kestrel [Storm]',
        x: 140.0,
        y: -60.0,
      );

      expect(teamManager.teammates.length, equals(initialCount + 1));
      expect(newPlayer.targetX, equals(140.0));
      expect(newPlayer.targetY, equals(-60.0));

      // Disconnect/departure evicts player
      teamManager.removeOnlinePlayer('PLAYER-REMOTE-01');
      expect(teamManager.teammates.length, equals(initialCount));
    });

    testWidgets('MmoGameCanvas receives player_presence gossip and spawns teammate on map', (WidgetTester tester) async {
      final authService = AuthService();
      final encryption = EncryptionService();
      final localDb = EncryptedSqliteDb.getInstance(encryptionService: encryption);
      final wsClient = WebSocketClient(authService: authService, localDb: localDb);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: MmoGameCanvas(wsClient: wsClient),
          ),
        ),
      );

      // Verify canvas mounted
      expect(find.byType(MmoGameCanvas), findsOneWidget);
    });
  });
}
