import 'dart:convert';
import 'dart:math' as math;
import 'fluonder_coordinates.dart';

/// Geometry types supported by the GeoJSON / TopoJSON vector parser.
enum GeoGeometryType {
  polygon,
  multiPolygon,
  lineString,
  multiLineString,
  point,
}

/// Precomputed unit sphere Cartesian normal vector for zero-trigonometry vector rendering.
class SphericalUnitVector {
  final double x; // cos(lat) * sin(lon)
  final double y; // sin(lat)
  final double z; // cos(lat) * cos(lon)

  const SphericalUnitVector(this.x, this.y, this.z);

  factory SphericalUnitVector.fromGeodetic(FluonderGeodetic g) {
    final latRad = g.latitude * (math.pi / 180.0);
    final lonRad = g.longitude * (math.pi / 180.0);
    final cosLat = math.cos(latRad);
    return SphericalUnitVector(
      cosLat * math.sin(lonRad),
      math.sin(latRad),
      cosLat * math.cos(lonRad),
    );
  }
}

/// A parsed 2D polygon with exterior ring and optional interior hole rings.
class GeoPolygon {
  /// Exterior boundary coordinates [longitude, latitude].
  final List<FluonderGeodetic> exteriorRing;

  /// Interior hole rings (if any).
  final List<List<FluonderGeodetic>> holes;

  /// Precomputed unit sphere normal vectors for exterior ring.
  final List<SphericalUnitVector> unitVectors;

  /// Normalized bounding center on the unit sphere for O(1) occlusion culling.
  final SphericalUnitVector boundingCenter;

  /// Angular radius in radians from boundingCenter encompassing all exterior vertices.
  final double boundingAngularRadius;

  GeoPolygon({
    required this.exteriorRing,
    this.holes = const [],
    List<SphericalUnitVector>? unitVectors,
    SphericalUnitVector? boundingCenter,
    double? boundingAngularRadius,
  })  : unitVectors = unitVectors ?? _computeUnitVectors(exteriorRing),
        boundingCenter = boundingCenter ??
            _computeBoundingCenter(
                unitVectors ?? _computeUnitVectors(exteriorRing)),
        boundingAngularRadius = boundingAngularRadius ??
            _computeAngularRadius(
              boundingCenter ??
                  _computeBoundingCenter(
                      unitVectors ?? _computeUnitVectors(exteriorRing)),
              unitVectors ?? _computeUnitVectors(exteriorRing),
            );

  static List<SphericalUnitVector> _computeUnitVectors(
      List<FluonderGeodetic> ring) {
    final list = <SphericalUnitVector>[];
    for (var i = 0; i < ring.length; i++) {
      list.add(SphericalUnitVector.fromGeodetic(ring[i]));
    }
    return list;
  }

  static SphericalUnitVector _computeBoundingCenter(
      List<SphericalUnitVector> uvs) {
    if (uvs.isEmpty) return const SphericalUnitVector(0, 0, 1);
    double sx = 0.0, sy = 0.0, sz = 0.0;
    for (var i = 0; i < uvs.length; i++) {
      sx += uvs[i].x;
      sy += uvs[i].y;
      sz += uvs[i].z;
    }
    final len = math.sqrt(sx * sx + sy * sy + sz * sz);
    if (len < 1e-6) return uvs.first;
    return SphericalUnitVector(sx / len, sy / len, sz / len);
  }

  static double _computeAngularRadius(
      SphericalUnitVector center, List<SphericalUnitVector> uvs) {
    if (uvs.isEmpty) return 0.0;
    double maxAngle = 0.0;
    for (var i = 0; i < uvs.length; i++) {
      final dot = (center.x * uvs[i].x +
              center.y * uvs[i].y +
              center.z * uvs[i].z)
          .clamp(-1.0, 1.0);
      final angle = math.acos(dot);
      if (angle > maxAngle) maxAngle = angle;
    }
    return maxAngle;
  }

  /// Total number of vertices in this polygon (exterior + holes).
  int get vertexCount {
    var count = exteriorRing.length;
    for (final hole in holes) {
      count += hole.length;
    }
    return count;
  }
}

/// A parsed geographic vector feature with metadata properties and geometries.
class GeoVectorFeature {
  final String id;
  final String name;
  final GeoGeometryType geometryType;
  final List<GeoPolygon> polygons;
  final Map<String, dynamic> properties;

  const GeoVectorFeature({
    required this.id,
    required this.name,
    required this.geometryType,
    required this.polygons,
    this.properties = const {},
  });

  /// Total vertices across all polygons in this feature.
  int get totalVertices =>
      polygons.fold(0, (sum, p) => sum + p.vertexCount);
}

/// Collection of GeoVectorFeatures parsed from standard GeoJSON or TopoJSON.
class GeoVectorDataset {
  final String name;
  final List<GeoVectorFeature> features;

  const GeoVectorDataset({
    required this.name,
    required this.features,
  });

  /// Total vertex count across the entire dataset.
  int get totalVertices =>
      features.fold(0, (sum, f) => sum + f.totalVertices);

  /// Total polygon count.
  int get totalPolygons =>
      features.fold(0, (sum, f) => sum + f.polygons.length);

  /// Parses a GeoJSON FeatureCollection string or Map.
  factory GeoVectorDataset.fromGeoJson(dynamic input, {String name = 'GeoJSON Dataset'}) {
    final Map<String, dynamic> map = input is String
        ? json.decode(input) as Map<String, dynamic>
        : input as Map<String, dynamic>;

    final featuresList = <GeoVectorFeature>[];
    final rawFeatures = map['features'] as List<dynamic>? ?? [];

    for (var i = 0; i < rawFeatures.length; i++) {
      final f = rawFeatures[i] as Map<String, dynamic>;
      final props = (f['properties'] as Map<String, dynamic>?) ?? {};
      final featureId = f['id']?.toString() ?? props['name']?.toString() ?? 'feature_$i';
      final featureName = props['name']?.toString() ?? props['featurecla']?.toString() ?? featureId;

      final geom = f['geometry'] as Map<String, dynamic>?;
      if (geom == null) continue;

      final typeStr = geom['type'] as String? ?? '';
      final rawCoords = geom['coordinates'] as List<dynamic>? ?? [];

      if (typeStr == 'Polygon') {
        final polygon = _parsePolygonCoords(rawCoords);
        if (polygon != null) {
          featuresList.add(GeoVectorFeature(
            id: featureId,
            name: featureName,
            geometryType: GeoGeometryType.polygon,
            polygons: [polygon],
            properties: props,
          ));
        }
      } else if (typeStr == 'MultiPolygon') {
        final polygons = <GeoPolygon>[];
        for (final pCoords in rawCoords) {
          final poly = _parsePolygonCoords(pCoords as List<dynamic>);
          if (poly != null) {
            polygons.add(poly);
          }
        }
        if (polygons.isNotEmpty) {
          featuresList.add(GeoVectorFeature(
            id: featureId,
            name: featureName,
            geometryType: GeoGeometryType.multiPolygon,
            polygons: polygons,
            properties: props,
          ));
        }
      }
    }

    return GeoVectorDataset(
      name: name,
      features: featuresList,
    );
  }

  /// Parses a TopoJSON dataset (with transform and arcs decompression).
  factory GeoVectorDataset.fromTopoJson(dynamic input, {String name = 'TopoJSON Dataset'}) {
    final Map<String, dynamic> map = input is String
        ? json.decode(input) as Map<String, dynamic>
        : input as Map<String, dynamic>;

    final transform = map['transform'] as Map<String, dynamic>?;
    final scale = (transform?['scale'] as List<dynamic>?)?.map((e) => (e as num).toDouble()).toList();
    final translate = (transform?['translate'] as List<dynamic>?)?.map((e) => (e as num).toDouble()).toList();

    final rawArcs = (map['arcs'] as List<dynamic>?) ?? [];
    final decompressedArcs = <List<FluonderGeodetic>>[];

    for (final arc in rawArcs) {
      final points = <FluonderGeodetic>[];
      var currentX = 0.0;
      var currentY = 0.0;

      for (final pt in arc as List<dynamic>) {
        final coord = pt as List<dynamic>;
        final dx = (coord[0] as num).toDouble();
        final dy = (coord[1] as num).toDouble();

        if (scale != null && translate != null) {
          currentX += dx;
          currentY += dy;
          final lon = currentX * scale[0] + translate[0];
          final lat = currentY * scale[1] + translate[1];
          points.add(FluonderGeodetic(latitude: lat, longitude: lon));
        } else {
          points.add(FluonderGeodetic(latitude: dy, longitude: dx));
        }
      }
      decompressedArcs.add(points);
    }

    final featuresList = <GeoVectorFeature>[];
    final objects = map['objects'] as Map<String, dynamic>? ?? {};

    for (final entry in objects.entries) {
      final obj = entry.value as Map<String, dynamic>;
      final objType = obj['type'] as String?;
      final geometries = objType == 'GeometryCollection'
          ? (obj['geometries'] as List<dynamic>? ?? [])
          : [obj];

      for (var i = 0; i < geometries.length; i++) {
        final geom = geometries[i] as Map<String, dynamic>;
        final gType = geom['type'] as String? ?? '';
        final props = (geom['properties'] as Map<String, dynamic>?) ?? {};
        final id = geom['id']?.toString() ?? '${entry.key}_$i';

        if (gType == 'Polygon') {
          final arcIndices = geom['arcs'] as List<dynamic>? ?? [];
          final poly = _buildPolygonFromArcs(arcIndices, decompressedArcs);
          if (poly != null) {
            featuresList.add(GeoVectorFeature(
              id: id,
              name: props['name']?.toString() ?? id,
              geometryType: GeoGeometryType.polygon,
              polygons: [poly],
              properties: props,
            ));
          }
        } else if (gType == 'MultiPolygon') {
          final multiArcIndices = geom['arcs'] as List<dynamic>? ?? [];
          final polygons = <GeoPolygon>[];
          for (final arcList in multiArcIndices) {
            final poly = _buildPolygonFromArcs(arcList as List<dynamic>, decompressedArcs);
            if (poly != null) {
              polygons.add(poly);
            }
          }
          if (polygons.isNotEmpty) {
            featuresList.add(GeoVectorFeature(
              id: id,
              name: props['name']?.toString() ?? id,
              geometryType: GeoGeometryType.multiPolygon,
              polygons: polygons,
              properties: props,
            ));
          }
        }
      }
    }

    return GeoVectorDataset(
      name: name,
      features: featuresList,
    );
  }

  static GeoPolygon? _parsePolygonCoords(List<dynamic> rings) {
    if (rings.isEmpty) return null;

    final exterior = _parseRing(rings[0] as List<dynamic>);
    if (exterior.isEmpty) return null;

    final holes = <List<FluonderGeodetic>>[];
    for (var i = 1; i < rings.length; i++) {
      final hole = _parseRing(rings[i] as List<dynamic>);
      if (hole.isNotEmpty) {
        holes.add(hole);
      }
    }

    return GeoPolygon(exteriorRing: exterior, holes: holes);
  }

  static List<FluonderGeodetic> _parseRing(List<dynamic> coords) {
    final list = <FluonderGeodetic>[];
    for (final c in coords) {
      if (c is List && c.length >= 2) {
        final lon = (c[0] as num).toDouble();
        final lat = (c[1] as num).toDouble();
        list.add(FluonderGeodetic(latitude: lat, longitude: lon));
      }
    }
    return list;
  }

  static GeoPolygon? _buildPolygonFromArcs(
    List<dynamic> arcRings,
    List<List<FluonderGeodetic>> decompressedArcs,
  ) {
    if (arcRings.isEmpty) return null;

    List<FluonderGeodetic> reconstructRing(List<dynamic> arcRefs) {
      final ring = <FluonderGeodetic>[];
      for (final ref in arcRefs) {
        final arcIdx = (ref as num).toInt();
        if (arcIdx >= 0 && arcIdx < decompressedArcs.length) {
          ring.addAll(decompressedArcs[arcIdx]);
        } else {
          final revIdx = ~arcIdx;
          if (revIdx >= 0 && revIdx < decompressedArcs.length) {
            ring.addAll(decompressedArcs[revIdx].reversed);
          }
        }
      }
      return ring;
    }

    final exterior = reconstructRing(arcRings[0] as List<dynamic>);
    if (exterior.isEmpty) return null;

    final holes = <List<FluonderGeodetic>>[];
    for (var i = 1; i < arcRings.length; i++) {
      final hole = reconstructRing(arcRings[i] as List<dynamic>);
      if (hole.isNotEmpty) {
        holes.add(hole);
      }
    }

    return GeoPolygon(exteriorRing: exterior, holes: holes);
  }
}
