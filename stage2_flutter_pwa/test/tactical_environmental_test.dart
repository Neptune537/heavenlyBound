import 'package:flutter_test/flutter_test.dart';
import 'package:seraphim_stage2_pwa/game/mmo_world_state.dart';

void main() {
  group('Tactical C&C Environmental & Vehicle Integration Tests', () {
    test('World initializes with genuine C&C trees, water pools, and crawlers', () {
      final world = MmoWorldState();

      final trees = world.entities.where((e) => e.entityType == EntityType.environmentalTree).toList();
      final waterTiles = world.entities.where((e) => e.entityType == EntityType.waterTileDecal).toList();
      final crawlers = world.entities.where((e) => e.entityType == EntityType.forwardCrawler).toList();
      final armyUnits = world.entities.where((e) => e.entityType == EntityType.armyUnit).toList();

      expect(trees.length, greaterThanOrEqualTo(10), reason: 'Should have dense foliage clusters');
      expect(waterTiles.length, greaterThanOrEqualTo(3), reason: 'Should have natural water basins & aquifers');
      expect(crawlers.length, greaterThanOrEqualTo(1), reason: 'Should have active GDI construction crawler');
      expect(armyUnits.length, greaterThanOrEqualTo(3), reason: 'Should have siege tanks and mechs deployed');

      final crawler = crawlers.first;
      expect(crawler.hp, equals(8500));
      expect(crawler.name, contains('GDI Mobile Defense Crawler'));
    });

    test('Selected army units receive movement orders and maintain tactical formations', () {
      final world = MmoWorldState();
      final tank = world.entities.firstWhere((e) => e.id == 'UNIT-TANK-01');
      final mech = world.entities.firstWhere((e) => e.id == 'UNIT-MECH-01');

      world.selectedUnitIds.add(tank.id);
      world.selectedUnitIds.add(mech.id);

      world.orderSelectedUnits(100.0, 200.0);

      expect(tank.targetX, equals(100.0));
      expect(tank.targetY, equals(200.0));
      // Second unit offsets in formation
      expect(mech.targetX, isNot(equals(100.0)));
    });

    test('Spawn new C&C unit adds active combat entity', () {
      final world = MmoWorldState();
      final initialCount = world.entities.length;

      world.spawnArmyUnitAt('tank', 50.0, 50.0);
      expect(world.entities.length, equals(initialCount + 1));

      final newTank = world.entities.last;
      expect(newTank.entityType, equals(EntityType.armyUnit));
      expect(newTank.x, equals(50.0));
      expect(newTank.y, equals(50.0));
      expect(newTank.hp, equals(1800));
    });
  });
}
