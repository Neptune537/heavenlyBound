import 'dart:async';
import 'dart:typed_data';

class AiEntitySnapshotDart {
  final int id;
  final int entityType;
  final double x;
  final double y;
  final double z;
  final double health;

  const AiEntitySnapshotDart({
    required this.id,
    required this.entityType,
    required this.x,
    required this.y,
    required this.z,
    required this.health,
  });

  factory AiEntitySnapshotDart.fromByteData(ByteData data, int offset) {
    return AiEntitySnapshotDart(
      id: data.getUint32(offset, Endian.little),
      entityType: data.getUint32(offset + 4, Endian.little),
      x: data.getFloat32(offset + 8, Endian.little),
      y: data.getFloat32(offset + 12, Endian.little),
      z: data.getFloat32(offset + 16, Endian.little),
      health: data.getFloat32(offset + 20, Endian.little),
    );
  }
}

class TelemetryPacketDart {
  final double health;
  final double shield;
  final double energyCores;
  final double naniteAlloy;
  final double powerGridLoad;
  final double timeOfDay;
  final int frameId;
  final int radarBlipCount;
  final double cameraAltitude;
  final int aiSnapshotCount;
  final List<AiEntitySnapshotDart> aiSnapshots;

  const TelemetryPacketDart({
    required this.health,
    required this.shield,
    required this.energyCores,
    required this.naniteAlloy,
    required this.powerGridLoad,
    required this.timeOfDay,
    required this.frameId,
    required this.radarBlipCount,
    required this.cameraAltitude,
    required this.aiSnapshotCount,
    required this.aiSnapshots,
  });

  /// Zero-allocation deserializer parsing binary SPSC ring packet
  factory TelemetryPacketDart.fromByteData(ByteData data, int offset) {
    final aiSnapshotCount = data.getUint32(offset + 32, Endian.little);
    final aiSnapshots = <AiEntitySnapshotDart>[];
    
    // Each AiEntitySnapshot is 24 bytes.
    int currentOffset = offset + 40;
    for (int i = 0; i < 16; i++) {
      if (i < aiSnapshotCount) {
        aiSnapshots.add(AiEntitySnapshotDart.fromByteData(data, currentOffset));
      }
      currentOffset += 24;
    }

    return TelemetryPacketDart(
      health: data.getFloat32(offset, Endian.little),
      shield: data.getFloat32(offset + 4, Endian.little),
      energyCores: data.getFloat32(offset + 8, Endian.little),
      naniteAlloy: data.getFloat32(offset + 12, Endian.little),
      powerGridLoad: data.getFloat32(offset + 16, Endian.little),
      timeOfDay: data.getFloat32(offset + 20, Endian.little),
      frameId: data.getUint32(offset + 24, Endian.little),
      radarBlipCount: data.getUint32(offset + 28, Endian.little),
      cameraAltitude: data.getFloat32(offset + 36, Endian.little),
      aiSnapshotCount: aiSnapshotCount,
      aiSnapshots: aiSnapshots,
    );
  }
}

class TelemetryStreamService {
  final _controller = StreamController<TelemetryPacketDart>.broadcast();
  Stream<TelemetryPacketDart> get stream => _controller.stream;

  void ingestPacket(TelemetryPacketDart packet) {
    if (!_controller.isClosed) {
      _controller.add(packet);
    }
  }

  void dispose() {
    _controller.close();
  }
}
