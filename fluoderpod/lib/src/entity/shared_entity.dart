import 'dart:typed_data';

/// Entity categories understood by the Fluoderpod GPU ingest path.
/// Matches `fluoderpod_render` wire contract.
enum FluoderpodEntityType {
  task(1),
  player(2),
  guildHub(3),
  trap(4),
  aircraft(5);

  const FluoderpodEntityType(this.code);
  final int code;

  static FluoderpodEntityType fromCode(int code) {
    switch (code) {
      case 1:
        return FluoderpodEntityType.task;
      case 2:
        return FluoderpodEntityType.player;
      case 3:
        return FluoderpodEntityType.guildHub;
      case 4:
        return FluoderpodEntityType.trap;
      case 5:
        return FluoderpodEntityType.aircraft;
      default:
        return FluoderpodEntityType.task;
    }
  }
}

/// A single world entity packed into 64 bytes for GPU buffer ingestion.
///
/// Layout conforms byte-for-byte to `ENTITY_PACKET_CONTRACT.md` (64 bytes LE):
/// * 0..7:   float64 x (longitude / world X)
/// * 8..15:  float64 y (latitude / world Y)
/// * 16..23: float64 z (altitude / elevation / world Z)
/// * 24..27: uint32 type
/// * 28..31: uint32 status
/// * 32..35: uint32 faction
/// * 36..43: uint64 bounty/telemetry (micro-units, 1e6)
/// * 44..63: 20-byte truncated id hash
class EntityPacket {
  final String id;
  final double x;
  final double y;
  final double z;
  final FluoderpodEntityType type;
  final int status;
  final int faction;
  final int bountyMicro;
  final String? callsign;

  const EntityPacket({
    required this.id,
    required this.x,
    required this.y,
    this.z = 0.0,
    required this.type,
    this.status = 0,
    this.faction = 0,
    this.bountyMicro = 0,
    this.callsign,
  });

  /// Factory constructing an aircraft entity from OpenSky flight telemetry.
  factory EntityPacket.fromFlight({
    required String icao24,
    required double latitude,
    required double longitude,
    double altitudeMeters = 0.0,
    double velocityMps = 0.0,
    String? callsign,
  }) {
    return EntityPacket(
      id: 'flight-$icao24',
      x: longitude,
      y: latitude,
      z: altitudeMeters,
      type: FluoderpodEntityType.aircraft,
      status: 1, // Active flight
      faction: 0,
      bountyMicro: (velocityMps * 1e6).toInt(),
      callsign: callsign ?? icao24,
    );
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'x': x,
        'y': y,
        'z': z,
        'type': type.name,
        'status': status,
        'faction': faction,
        'bountyMicro': bountyMicro,
        if (callsign != null) 'callsign': callsign,
      };

  factory EntityPacket.fromJson(Map<String, dynamic> json) => EntityPacket(
        id: json['id'] as String,
        x: (json['x'] as num).toDouble(),
        y: (json['y'] as num).toDouble(),
        z: (json['z'] as num?)?.toDouble() ?? 0.0,
        type: FluoderpodEntityType.values.firstWhere(
          (t) => t.name == json['type'],
          orElse: () => FluoderpodEntityType.task,
        ),
        status: (json['status'] as num?)?.toInt() ?? 0,
        faction: (json['faction'] as num?)?.toInt() ?? 0,
        bountyMicro: (json['bountyMicro'] as num?)?.toInt() ?? 0,
        callsign: json['callsign'] as String?,
      );
}

/// Packs [EntityPacket]s into a flat little-endian byte buffer.
class EntityPacketEncoder {
  EntityPacketEncoder._();

  static const int packetSize = 64;
  static const int idHashLength = 20;

  static Uint8List encodeBatch(List<EntityPacket> entities) {
    final buffer = Uint8List(entities.length * packetSize);
    final data = ByteData.sublistView(buffer);
    for (var i = 0; i < entities.length; i++) {
      _write(data, buffer, i * packetSize, entities[i]);
    }
    return buffer;
  }

  static void _write(
    ByteData data,
    Uint8List buffer,
    int offset,
    EntityPacket e,
  ) {
    data.setFloat64(offset + 0, e.x, Endian.little);
    data.setFloat64(offset + 8, e.y, Endian.little);
    data.setFloat64(offset + 16, e.z, Endian.little);
    data.setUint32(offset + 24, e.type.code, Endian.little);
    data.setUint32(offset + 28, e.status, Endian.little);
    data.setUint32(offset + 32, e.faction, Endian.little);

    // Written as two uint32 halves for portable Web/VM compatibility
    final bounty = e.bountyMicro < 0 ? 0 : e.bountyMicro;
    data.setUint32(offset + 36, bounty % 0x100000000, Endian.little);
    data.setUint32(offset + 40, bounty ~/ 0x100000000, Endian.little);

    _writeIdHash(buffer, offset + 44, e.id);
  }

  /// Deterministic 20-byte FNV-1a derived fingerprint of [id].
  static void _writeIdHash(Uint8List out, int offset, String id) {
    var h = 0x811c9dc5;
    for (var i = 0; i < idHashLength; i++) {
      for (final c in id.codeUnits) {
        h ^= c;
        h = (h * 0x01000193) & 0xFFFFFFFF;
      }
      h ^= i;
      h = (h * 0x01000193) & 0xFFFFFFFF;
      out[offset + i] = h & 0xFF;
    }
  }
}

/// Unpacks flat little-endian byte buffers into [EntityPacket]s.
class EntityPacketDecoder {
  EntityPacketDecoder._();

  static const int packetSize = 64;

  static List<EntityPacket> decodeBatch(Uint8List buffer) {
    if (buffer.length % packetSize != 0) {
      throw ArgumentError(
        'Invalid buffer length ${buffer.length}: must be a multiple of $packetSize bytes',
      );
    }

    final count = buffer.length ~/ packetSize;
    final entities = <EntityPacket>[];
    final data = ByteData.sublistView(buffer);

    for (var i = 0; i < count; i++) {
      final o = i * packetSize;
      final x = data.getFloat64(o + 0, Endian.little);
      final y = data.getFloat64(o + 8, Endian.little);
      final z = data.getFloat64(o + 16, Endian.little);
      final typeCode = data.getUint32(o + 24, Endian.little);
      final status = data.getUint32(o + 28, Endian.little);
      final faction = data.getUint32(o + 32, Endian.little);

      final bountyLow = data.getUint32(o + 36, Endian.little);
      final bountyHigh = data.getUint32(o + 40, Endian.little);
      final bountyMicro = bountyLow + (bountyHigh * 0x100000000);

      // Extract hex string from id hash
      final idBytes = buffer.sublist(o + 44, o + 64);
      final idHex = idBytes.map((b) => b.toRadixString(16).padLeft(2, '0')).join();

      entities.add(EntityPacket(
        id: 'entity-$idHex',
        x: x,
        y: y,
        z: z,
        type: FluoderpodEntityType.fromCode(typeCode),
        status: status,
        faction: faction,
        bountyMicro: bountyMicro,
      ));
    }

    return entities;
  }
}

/// High-level Entity Ingest API for Cyan Network applications.
class EntityIngestApi {
  final List<EntityPacket> _entities = [];
  final List<void Function(List<EntityPacket>)> _listeners = [];

  void addListener(void Function(List<EntityPacket>) listener) {
    _listeners.add(listener);
  }

  void removeListener(void Function(List<EntityPacket>) listener) {
    _listeners.remove(listener);
  }

  void ingest(EntityPacket entity) {
    _entities.removeWhere((e) => e.id == entity.id);
    _entities.add(entity);
    _notify();
  }

  void ingestBatch(List<EntityPacket> newEntities) {
    for (final entity in newEntities) {
      _entities.removeWhere((e) => e.id == entity.id);
      _entities.add(entity);
    }
    _notify();
  }

  /// Ingest raw bytes received from network or IPC.
  void ingestRawBytes(Uint8List bytes) {
    final decoded = EntityPacketDecoder.decodeBatch(bytes);
    ingestBatch(decoded);
  }

  /// Encodes all current entities into flat 64-byte little-endian bytes.
  Uint8List encodeAll() {
    return EntityPacketEncoder.encodeBatch(_entities);
  }

  List<EntityPacket> getAll() => List.unmodifiable(_entities);

  List<EntityPacket> getByType(FluoderpodEntityType type) =>
      _entities.where((e) => e.type == type).toList();

  void clear() {
    _entities.clear();
    _notify();
  }

  void _notify() {
    final copy = List<EntityPacket>.unmodifiable(_entities);
    for (final listener in _listeners) {
      listener(copy);
    }
  }

  void syncToFluoderStore(dynamic store) {
    store.state['entities'] = getAll();
  }
}

/// A zero-allocation contiguous native buffer for streaming 64-byte entity batches
/// directly into GPU staging buffers or FFI pipelines.
class NativeEntityRingBuffer {
  final int capacity;
  late final Uint8List _buffer;
  late final ByteData _data;
  int _count = 0;

  NativeEntityRingBuffer({this.capacity = 10000}) {
    _buffer = Uint8List(capacity * EntityPacketEncoder.packetSize);
    _data = ByteData.sublistView(_buffer);
  }

  /// Underlying raw little-endian byte buffer.
  Uint8List get rawBuffer => _buffer;

  /// Sublist view of the active valid bytes.
  Uint8List get activeBytes => Uint8List.sublistView(
        _buffer,
        0,
        _count * EntityPacketEncoder.packetSize,
      );

  int get count => _count;

  /// Pushes an entity directly into contiguous native memory at [index], avoiding CPU GC churn.
  void setEntity(int index, EntityPacket e) {
    if (index >= capacity) {
      throw RangeError('Index $index exceeds ring buffer capacity $capacity');
    }
    EntityPacketEncoder._write(
      _data,
      _buffer,
      index * EntityPacketEncoder.packetSize,
      e,
    );
    if (index >= _count) {
      _count = index + 1;
    }
  }

  /// Appends a batch of entities sequentially into the ring buffer.
  void pushBatch(List<EntityPacket> entities) {
    for (var i = 0; i < entities.length; i++) {
      if (_count >= capacity) {
        _count = 0; // Wrap-around ring buffer behavior
      }
      setEntity(_count, entities[i]);
    }
  }

  /// Resets the ring buffer write head.
  void reset() {
    _count = 0;
  }
}

/// A 2D/Spatial bounding box in geodetic degrees.
class GeodeticBoundingBox {
  final double minLon;
  final double maxLon;
  final double minLat;
  final double maxLat;

  const GeodeticBoundingBox({
    required this.minLon,
    required this.maxLon,
    required this.minLat,
    required this.maxLat,
  });

  bool contains(double lon, double lat) {
    return lon >= minLon && lon <= maxLon && lat >= minLat && lat <= maxLat;
  }

  bool intersects(GeodeticBoundingBox other) {
    return !(other.minLon > maxLon ||
        other.maxLon < minLon ||
        other.minLat > maxLat ||
        other.maxLat < minLat);
  }
}

/// High-performance Spatial Quadtree index for viewport culling before GPU packing.
class ViewportQuadTree {
  static const int maxNodeCapacity = 16;
  static const int maxDepth = 8;

  final GeodeticBoundingBox bounds;
  final int depth;
  final List<EntityPacket> _elements = [];
  List<ViewportQuadTree>? _children;

  ViewportQuadTree(this.bounds, [this.depth = 0]);

  bool insert(EntityPacket entity) {
    if (!bounds.contains(entity.x, entity.y)) {
      return false;
    }

    final children = _children;
    if (children != null) {
      for (final child in children) {
        if (child.insert(entity)) return true;
      }
      return false;
    }

    _elements.add(entity);

    if (_elements.length > maxNodeCapacity && depth < maxDepth) {
      _subdivide();
    }

    return true;
  }

  void _subdivide() {
    final midLon = (bounds.minLon + bounds.maxLon) * 0.5;
    final midLat = (bounds.minLat + bounds.maxLat) * 0.5;

    final newChildren = [
      ViewportQuadTree(
        GeodeticBoundingBox(
          minLon: bounds.minLon,
          maxLon: midLon,
          minLat: midLat,
          maxLat: bounds.maxLat,
        ),
        depth + 1,
      ),
      ViewportQuadTree(
        GeodeticBoundingBox(
          minLon: midLon,
          maxLon: bounds.maxLon,
          minLat: midLat,
          maxLat: bounds.maxLat,
        ),
        depth + 1,
      ),
      ViewportQuadTree(
        GeodeticBoundingBox(
          minLon: bounds.minLon,
          maxLon: midLon,
          minLat: bounds.minLat,
          maxLat: midLat,
        ),
        depth + 1,
      ),
      ViewportQuadTree(
        GeodeticBoundingBox(
          minLon: midLon,
          maxLon: bounds.maxLon,
          minLat: bounds.minLat,
          maxLat: midLat,
        ),
        depth + 1,
      ),
    ];
    _children = newChildren;

    for (final e in _elements) {
      for (final child in newChildren) {
        if (child.insert(e)) break;
      }
    }
    _elements.clear();
  }

  /// Queries all entities inside the given viewport bounding box.
  List<EntityPacket> query(GeodeticBoundingBox viewport) {
    final results = <EntityPacket>[];
    _queryRecursive(viewport, results);
    return results;
  }

  void _queryRecursive(GeodeticBoundingBox viewport, List<EntityPacket> out) {
    if (!bounds.intersects(viewport)) return;

    for (final e in _elements) {
      if (viewport.contains(e.x, e.y)) {
        out.add(e);
      }
    }

    final children = _children;
    if (children != null) {
      for (final child in children) {
        child._queryRecursive(viewport, out);
      }
    }
  }

  void clear() {
    _elements.clear();
    _children = null;
  }
}
