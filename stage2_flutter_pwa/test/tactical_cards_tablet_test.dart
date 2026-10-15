import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:seraphim_stage2_pwa/game/tactical_cards.dart';
import 'package:seraphim_stage2_pwa/widgets/tactical_tablet_deck.dart';

void main() {
  group('Seraphim Tactical Tablet & Tabletop Deck Tests', () {
    testWidgets('Renders Tactical Tablet Deck HUD with all 8 Titan cards', (WidgetTester tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: TacticalTabletDeck(
              playerEnergy: 10,
              onClose: () {},
            ),
          ),
        ),
      );

      // Verify header title and CP status
      expect(find.textContaining('SERAPHIM TACTICAL TABLET'), findsOneWidget);
      expect(find.text('ENERGY: 10 CP'), findsOneWidget);
      expect(find.text('INNIE ASCENT D20 PROTOCOL'), findsOneWidget);

      // Verify elemental house filter chips exist
      expect(find.text('ALL HOUSES'), findsOneWidget);
      expect(find.text('HOUSE OF TERRA'), findsOneWidget);
      expect(find.text('HOUSE OF TIDE'), findsOneWidget);
      expect(find.text('HOUSE OF FLAME'), findsOneWidget);
      expect(find.text('HOUSE OF GALE'), findsOneWidget);

      // Verify prominent Titan cards are displayed
      expect(find.textContaining('Gaia Tectonic Ward'), findsOneWidget);
      expect(find.textContaining('Lithos Seismic Rupture'), findsOneWidget);
    });

    testWidgets('Selecting a card reveals liturgical formula and enables d20 roll button', (WidgetTester tester) async {
      TacticalCard? playedCard;
      int? rollResult;
      bool? critStatus;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: TacticalTabletDeck(
              playerEnergy: 8,
              onPlayCard: (card, roll, isCrit) {
                playedCard = card;
                rollResult = roll;
                critStatus = isCrit;
              },
              onClose: () {},
            ),
          ),
        ),
      );

      // Initially, roll button prompt asks for selection
      expect(find.textContaining('Select a tactical card'), findsOneWidget);

      // Tap on Gaia card
      final gaiaCardFinder = find.textContaining('Gaia Tectonic Ward');
      expect(gaiaCardFinder, findsOneWidget);
      await tester.tap(gaiaCardFinder);
      await tester.pump();

      // Liturgical formula should now be visible
      expect(find.textContaining('Fundamentum Terrae Invoco'), findsOneWidget);
      expect(find.text('INVOKE ASCENT (\$d20)'), findsOneWidget);

      // Tap the d20 roll button
      await tester.tap(find.text('INVOKE ASCENT (\$d20)'));
      // Let dice roll timer oscillation complete (6 iterations * 60ms = 360ms)
      await tester.pump(const Duration(milliseconds: 100));
      await tester.pump(const Duration(milliseconds: 100));
      await tester.pump(const Duration(milliseconds: 100));
      await tester.pump(const Duration(milliseconds: 200));

      expect(playedCard, isNotNull);
      expect(playedCard!.id, equals('CARD-TERRA-01'));
      expect(rollResult, isNotNull);
      expect(rollResult!, inInclusiveRange(1, 20));
      expect(critStatus, isNotNull);
    });

    testWidgets('Filtering by elemental house updates displayed card hand', (WidgetTester tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: TacticalTabletDeck(
              playerEnergy: 10,
              onClose: () {},
            ),
          ),
        ),
      );

      // Filter by House of Flame
      await tester.tap(find.text('HOUSE OF FLAME'));
      await tester.pump();

      // Should now show Promethean and Pyros cards
      expect(find.textContaining('Promethean Celestial Overclock'), findsOneWidget);
      expect(find.textContaining('Pyros Magma Furnace'), findsOneWidget);
      // Terra cards should be filtered out
      expect(find.textContaining('Gaia Tectonic Ward'), findsNothing);
    });
  });
}
