import 'dart:math' as math;
import '../fluonder/natural_earth_data.dart';

/// Shared, deterministic world rules for HeavenlyBound. Every client computes
/// the same results from the same signed events, so all three views (radar,
/// command, FPS) and all players stay in sync.

const double kEarthRadiusKm = 6371.0088;

/// Cyan event types for the persistent world.
abstract final class KnightEvents {
  static const castleFounded = 'CASTLE_FOUNDED';
  static const knightSpawned = 'KNIGHT_SPAWNED';
  static const knightFell = 'KNIGHT_FELL';
  static const unitMove = 'UNIT_MOVE';
  static const territoryClaimed = 'TERRITORY_CLAIMED';
}

class GeoPoint {
  final double lat;
  final double lon;
  const GeoPoint(this.lat, this.lon);

  Map<String, dynamic> toJson() => {'lat': lat, 'lon': lon};
  factory GeoPoint.fromJson(Map<String, dynamic> j) =>
      GeoPoint((j['lat'] as num).toDouble(), (j['lon'] as num).toDouble());

  @override
  String toString() => 'GeoPoint($lat, $lon)';
}

double _rad(double d) => d * math.pi / 180.0;
double _deg(double r) => r * 180.0 / math.pi;

/// Great-circle distance (haversine), km.
double greatCircleKm(GeoPoint a, GeoPoint b) {
  final dLat = _rad(b.lat - a.lat);
  final dLon = _rad(b.lon - a.lon);
  final h = math.pow(math.sin(dLat / 2), 2) +
      math.cos(_rad(a.lat)) * math.cos(_rad(b.lat)) * math.pow(math.sin(dLon / 2), 2);
  return 2 * kEarthRadiusKm * math.asin(math.min(1.0, math.sqrt(h)));
}

/// Point a fraction [f] (0..1) along the great circle from [a] to [b].
GeoPoint interpolateGreatCircle(GeoPoint a, GeoPoint b, double f) {
  final d = greatCircleKm(a, b) / kEarthRadiusKm;
  if (d < 1e-9) return a;
  final la1 = _rad(a.lat), lo1 = _rad(a.lon), la2 = _rad(b.lat), lo2 = _rad(b.lon);
  final s = math.sin(d);
  final p = math.sin((1 - f) * d) / s;
  final q = math.sin(f * d) / s;
  final x = p * math.cos(la1) * math.cos(lo1) + q * math.cos(la2) * math.cos(lo2);
  final y = p * math.cos(la1) * math.sin(lo1) + q * math.cos(la2) * math.sin(lo2);
  final z = p * math.sin(la1) + q * math.sin(la2);
  return GeoPoint(_deg(math.atan2(z, math.sqrt(x * x + y * y))), _deg(math.atan2(y, x)));
}

/// Terrain a travel mode can cross.
enum TravelMedium { land, sea, air }

/// Real-world-speed travel modes. Crossing oceans needs a boat (and surviving
/// sea creatures) or flight.
enum TravelMode {
  foot(5, TravelMedium.land, 0),
  walker(40, TravelMedium.land, 0),
  convoy(25, TravelMedium.land, 0),
  boat(35, TravelMedium.sea, 0.12),
  skyBarge(250, TravelMedium.air, 0.02),
  wings(900, TravelMedium.air, 0.04);

  final double speedKmh;
  final TravelMedium medium;

  /// Chance per 1000 km of a hostile-creature encounter en route.
  final double hazardPer1000Km;

  const TravelMode(this.speedKmh, this.medium, this.hazardPer1000Km);
}

/// Answers whether a point is land or sea (backed by Natural Earth data in
/// fluonder). Used to reject land routes across oceans and vice versa.
abstract interface class TerrainProbe {
  bool isLand(GeoPoint p);
}

/// Standard spherical/planar point-in-polygon ray-casting probe evaluating
/// against the canonical Natural Earth 110m land polygons.
class NaturalEarthTerrainProbe implements TerrainProbe {
  final List<List<List<double>>> _landPolygons;

  NaturalEarthTerrainProbe()
      : _landPolygons = _extractPolygons(NaturalEarth110mData.rawGeoJson);

  static List<List<List<double>>> _extractPolygons(Map<String, dynamic> geoJson) {
    final polys = <List<List<double>>>[];
    final features = (geoJson['features'] as List?) ?? const [];
    for (final f in features) {
      if (f is! Map) continue;
      final geom = f['geometry'];
      if (geom is! Map) continue;
      final type = geom['type'] as String?;
      final coords = geom['coordinates'];
      if (type == 'Polygon' && coords is List && coords.isNotEmpty) {
        final ring = (coords[0] as List?)?.map((pt) {
          if (pt is List && pt.length >= 2) {
            return [(pt[0] as num).toDouble(), (pt[1] as num).toDouble()];
          }
          return [0.0, 0.0];
        }).toList();
        if (ring != null && ring.length >= 3) {
          polys.add(ring);
        }
      }
    }
    return polys;
  }

  @override
  bool isLand(GeoPoint p) {
    final x = p.lon;
    final y = p.lat;
    for (final ring in _landPolygons) {
      if (_pointInPolygon(x, y, ring)) {
        return true;
      }
    }
    return false;
  }

  /// Ray-casting algorithm on 2D geodetic coordinates (lon/lat).
  static bool _pointInPolygon(double x, double y, List<List<double>> ring) {
    bool inside = false;
    final n = ring.length;
    for (int i = 0, j = n - 1; i < n; j = i++) {
      final xi = ring[i][0], yi = ring[i][1];
      final xj = ring[j][0], yj = ring[j][1];
      final intersect = ((yi > y) != (yj > y)) &&
          (x < (xj - xi) * (y - yi) / (yj - yi + 1e-12) + xi);
      if (intersect) {
        inside = !inside;
      }
    }
    return inside;
  }
}

/// A move stored as (origin, destination, departure, mode). Position at any
/// moment is a pure function of time, so it costs no bandwidth to keep in sync
/// and cannot be sped up by a client.
class Movement {
  final String unitId;
  final GeoPoint origin;
  final GeoPoint destination;
  final DateTime departUtc;
  final TravelMode mode;

  const Movement({
    required this.unitId,
    required this.origin,
    required this.destination,
    required this.departUtc,
    required this.mode,
  });

  double get distanceKm => greatCircleKm(origin, destination);

  Duration get duration =>
      Duration(milliseconds: (distanceKm / mode.speedKmh * 3600000).round());

  DateTime get arrivalUtc => departUtc.add(duration);

  double progressAt(DateTime nowUtc) {
    final total = duration.inMilliseconds;
    if (total <= 0) return 1.0;
    return (nowUtc.difference(departUtc).inMilliseconds / total).clamp(0.0, 1.0);
  }

  GeoPoint positionAt(DateTime nowUtc) =>
      interpolateGreatCircle(origin, destination, progressAt(nowUtc));

  bool hasArrived(DateTime nowUtc) => !nowUtc.isBefore(arrivalUtc);

  /// Checks the route never crosses terrain this mode can't handle.
  /// Samples every ~[stepKm] km.
  bool isRouteValid(TerrainProbe terrain, {double stepKm = 25}) {
    if (mode.medium == TravelMedium.air) return true;
    final steps = math.max(1, (distanceKm / stepKm).ceil());
    for (var i = 0; i <= steps; i++) {
      final land = terrain.isLand(interpolateGreatCircle(origin, destination, i / steps));
      if (mode.medium == TravelMedium.land && !land) return false;
      // Boats may start/end at the shore.
      if (mode.medium == TravelMedium.sea && land && i != 0 && i != steps) return false;
    }
    return true;
  }

  Map<String, dynamic> toPayload() => {
        'unitId': unitId,
        'origin': origin.toJson(),
        'destination': destination.toJson(),
        'departUtc': departUtc.toUtc().millisecondsSinceEpoch,
        'durationMs': duration.inMilliseconds,
        'mode': mode.name,
      };

  factory Movement.fromPayload(Map<String, dynamic> p) => Movement(
        unitId: p['unitId'] as String,
        origin: GeoPoint.fromJson((p['origin'] as Map).cast<String, dynamic>()),
        destination: GeoPoint.fromJson((p['destination'] as Map).cast<String, dynamic>()),
        departUtc: DateTime.fromMillisecondsSinceEpoch(p['departUtc'] as int, isUtc: true),
        mode: TravelMode.values.byName(p['mode'] as String),
      );
}

enum FortressKind {
  /// Fortress bound to a Cyan node (a home Pi, a company server, ...). Cannot
  /// be relocated. Many knights may use the same node fortress as their start.
  nodeFortress,

  /// Territory established in person somewhere else.
  outpost,
}

class Fortress {
  final String id;
  final FortressKind kind;
  final GeoPoint location;

  /// DID of the Cyan node this fortress is bound to (node fortresses only).
  final String? nodeDid;

  /// DID of the knight who established it (outposts only).
  final String? founderDid;
  double integrity;

  Fortress({
    required this.id,
    required this.kind,
    required this.location,
    this.nodeDid,
    this.founderDid,
    this.integrity = 1.0,
  });

  bool get isDestroyed => integrity <= 0;
}

/// One knight life. A knight starts exactly once per life; only death allows
/// choosing a new start.
class KnightLife {
  final String did;
  final int lifeNumber;
  final String startFortressId;
  final DateTime spawnedUtc;
  final bool isAlive;

  const KnightLife({
    required this.did,
    required this.lifeNumber,
    required this.startFortressId,
    required this.spawnedUtc,
    this.isAlive = true,
  });

  KnightLife fallen() => KnightLife(
        did: did,
        lifeNumber: lifeNumber,
        startFortressId: startFortressId,
        spawnedUtc: spawnedUtc,
        isAlive: false,
      );
}

class WorldRuleViolation implements Exception {
  final String message;
  WorldRuleViolation(this.message);
  @override
  String toString() => 'WorldRuleViolation: $message';
}

/// Applies the world rules. Fed by verified Cyan events; identical on every
/// client.
class KnightWorld {
  final Map<String, Fortress> fortresses = {};
  final Map<String, KnightLife> lives = {};
  final Map<String, Movement> movements = {};

  /// Maximum distance (km) from a point at which a knight may claim it.
  static const double claimRadiusKm = 2.0;

  /// One fortress per node; registering again keeps the original location.
  Fortress foundNodeFortress({required String nodeDid, required GeoPoint location}) {
    final existing = fortresses.values
        .where((f) => f.kind == FortressKind.nodeFortress && f.nodeDid == nodeDid);
    if (existing.isNotEmpty) return existing.first;
    final f = Fortress(
      id: 'fort_$nodeDid',
      kind: FortressKind.nodeFortress,
      location: location,
      nodeDid: nodeDid,
    );
    fortresses[f.id] = f;
    return f;
  }

  /// Spawns a knight. Allowed only for a brand-new knight or after death.
  KnightLife spawn(String did, String fortressId, DateTime nowUtc) {
    final current = lives[did];
    if (current != null && current.isAlive) {
      throw WorldRuleViolation('Knight is alive; a new start requires death.');
    }
    final fort = fortresses[fortressId];
    if (fort == null || fort.isDestroyed) {
      throw WorldRuleViolation('Start fortress unavailable.');
    }
    final life = KnightLife(
      did: did,
      lifeNumber: (current?.lifeNumber ?? 0) + 1,
      startFortressId: fortressId,
      spawnedUtc: nowUtc,
    );
    lives[did] = life;
    movements.remove(did);
    return life;
  }

  void knightFell(String did) {
    final life = lives[did];
    if (life != null) lives[did] = life.fallen();
    movements.remove(did);
  }

  /// Current position of a knight or unit, derived from time.
  GeoPoint? positionOf(String unitId, DateTime nowUtc) {
    final m = movements[unitId];
    if (m != null) return m.positionAt(nowUtc);
    final life = lives[unitId];
    return life == null ? null : fortresses[life.startFortressId]?.location;
  }

  /// Starts a move from the unit's current position.
  Movement move(
    String unitId,
    GeoPoint destination,
    TravelMode mode,
    DateTime nowUtc, {
    TerrainProbe? terrain,
  }) {
    final from = positionOf(unitId, nowUtc);
    if (from == null) throw WorldRuleViolation('Unknown unit $unitId.');
    final m = Movement(
      unitId: unitId,
      origin: from,
      destination: destination,
      departUtc: nowUtc,
      mode: mode,
    );
    if (terrain != null && !m.isRouteValid(terrain)) {
      throw WorldRuleViolation('${mode.name} cannot cross that terrain.');
    }
    movements[unitId] = m;
    return m;
  }

  /// Establishes an outpost. The knight must physically be there.
  Fortress claimTerritory(String did, GeoPoint at, DateTime nowUtc) {
    final pos = positionOf(did, nowUtc);
    if (pos == null || !(lives[did]?.isAlive ?? false)) {
      throw WorldRuleViolation('Only a living knight can claim territory.');
    }
    if (greatCircleKm(pos, at) > claimRadiusKm) {
      throw WorldRuleViolation('Travel there first to claim it.');
    }
    final f = Fortress(
      id: 'outpost_${did.hashCode.toRadixString(16)}_${nowUtc.millisecondsSinceEpoch}',
      kind: FortressKind.outpost,
      location: at,
      founderDid: did,
    );
    fortresses[f.id] = f;
    return f;
  }

  /// Knights (or units) within [radiusKm] of a fortress right now — the only
  /// ones who can defend it.
  List<String> defendersNear(String fortressId, DateTime nowUtc, {double radiusKm = 25}) {
    final f = fortresses[fortressId];
    if (f == null) return const [];
    final ids = {...lives.keys, ...movements.keys};
    return [
      for (final id in ids)
        if (positionOf(id, nowUtc) case final p? when greatCircleKm(p, f.location) <= radiusKm) id,
    ];
  }
}
