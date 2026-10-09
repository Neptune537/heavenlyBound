import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:fluoderpod/fluoderpod.dart';
import 'dart:math' as math;

import '../../game/mmo_world_state.dart';
import '../../game/team_world_state.dart';
import 'fluoderpod_bridge.dart';

// Constants from MmoGameCanvas
const double baseLon = -9.2 * math.pi / 180.0;
const double baseLat = 37.0 * math.pi / 180.0;
const double coordScale = 0.0016;

double worldToLonDeg(double wx) => (baseLon + wx * coordScale) * 180.0 / math.pi;
double worldToLatDeg(double wy) => (baseLat + wy * coordScale) * 180.0 / math.pi;

/// Maps a [TeamMember] (Player) to a GPU entity packet.
EntityPacket teamMemberToPacket(TeamMember tm) {
  return EntityPacket(
    id: 'user_${tm.id}',
    x: worldToLonDeg(tm.x),
    y: worldToLatDeg(tm.y),
    type: FluoderpodEntityType.player,
    status: tm.currentTask.index,
    bountyMicro: (tm.level * 1000000).round(),
  );
}

/// Maps a [ForwardOperatingBase] (Guild Hub) to a GPU entity packet.
EntityPacket fobToPacket(ForwardOperatingBase fob) {
  return EntityPacket(
    id: 'hub_${fob.id}',
    x: fob.lonDeg,
    y: fob.latDeg,
    type: FluoderpodEntityType.guildHub,
    status: fob.isDeployed ? 1 : 0,
    bountyMicro: fob.integrity.round(),
  );
}

/// Maps a [WorldEntity] to a GPU entity packet.
EntityPacket worldEntityToPacket(WorldEntity e) {
  return EntityPacket(
    id: 'entity_${e.id}',
    x: worldToLonDeg(e.x),
    y: worldToLatDeg(e.y),
    type: FluoderpodEntityType.task,
    status: e.isHostile ? 1 : 0,
    bountyMicro: e.hp,
  );
}

/// Streams MMO world entities and team nodes into the GPU scene.
final fluoderpodEntityStreamProvider = Provider<int>((ref) {
  
  
  // Actually, heavenlyBound doesn't use Riverpod for the game loop.
  // We'll call ingest.ingestEntities() directly from the game loop.
  return 0;
});
