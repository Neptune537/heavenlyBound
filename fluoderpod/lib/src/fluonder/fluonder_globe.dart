import 'package:flutter/material.dart';
import '../entity/shared_entity.dart';
import 'fluonder_coordinates.dart';
import 'fluonder_engine.dart';
import 'geojson_parser.dart';
import 'natural_earth_data.dart';
import 'fluonder_vector_map.dart';

/// Interactive Fluonder Globe & Viewport widget.
/// Serves as the canonical foundation for all planetary, map, and globe views.
class FluonderGlobe extends StatefulWidget {
  final List<FluonderGeodetic> nodes;
  final List<EntityPacket> entities;
  final double initialRadius;
  final ValueChanged<FluonderGeodetic>? onNodeSelected;
  final Widget? overlayChild;

  /// Whether to render the high-res Celestia-Punk vector map.
  final bool showVectorMap;

  /// Custom vector dataset (defaults to simplified Natural Earth 110m).
  final GeoVectorDataset? vectorDataset;

  /// Visual styling for the Celestia-Punk vector map.
  final CelestiaPunkMapStyle? mapStyle;

  const FluonderGlobe({
    super.key,
    this.nodes = const [],
    this.entities = const [],
    this.initialRadius = 140.0,
    this.onNodeSelected,
    this.overlayChild,
    this.showVectorMap = true,
    this.vectorDataset,
    this.mapStyle,
  });

  @override
  State<FluonderGlobe> createState() => _FluonderGlobeState();
}

class _FluonderGlobeState extends State<FluonderGlobe>
    with SingleTickerProviderStateMixin {
  late final AnimationController _pulseController;
  late final FluonderEngine _engine;
  late final FluonderVectorRenderer _vectorRenderer;
  double _radius = 140.0;

  @override
  void initState() {
    super.initState();
    _radius = widget.initialRadius;
    _engine = FluonderEngine(
      initialCamera: const FluonderCameraState(
        centerLatitude: 25.0,
        centerLongitude: 0.0,
        pitchAngle: 0.35,
        yawAngle: 0.0,
      ),
    );

    _vectorRenderer = FluonderVectorRenderer(
      dataset: widget.vectorDataset ?? NaturalEarth110mData.dataset,
      style: widget.mapStyle ?? const CelestiaPunkMapStyle(),
    );

    _pulseController = AnimationController(
      vsync: this,
      duration: const Duration(seconds: 3),
    )..repeat();
  }

  @override
  void dispose() {
    _pulseController.dispose();
    super.dispose();
  }

  void _handleScaleUpdate(ScaleUpdateDetails details) {
    setState(() {
      if (details.scale != 1.0) {
        _radius = (widget.initialRadius * details.scale).clamp(80.0, 400.0);
        final alt = (Wgs84.a * (140.0 / _radius)).clamp(1000.0, 15000000.0);
        _engine.camera = _engine.camera.copyWith(altitudeMeters: alt);
      }
      if (details.focalPointDelta != Offset.zero) {
        final newYaw = _engine.camera.yawAngle + (details.focalPointDelta.dx * 0.008);
        final newPitch = (_engine.camera.pitchAngle - (details.focalPointDelta.dy * 0.008))
            .clamp(-1.2, 1.2);
        _engine.camera = _engine.camera.copyWith(
          yawAngle: newYaw,
          pitchAngle: newPitch,
        );
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onScaleUpdate: _handleScaleUpdate,
      child: AnimatedBuilder(
        animation: _pulseController,
        builder: (context, _) {
          return Stack(
            alignment: Alignment.center,
            children: [
              CustomPaint(
                size: Size(_radius * 2.4, _radius * 2.4),
                painter: _FluonderGlobePainter(
                  engine: _engine,
                  radius: _radius,
                  nodes: widget.nodes,
                  entities: widget.entities,
                  pulsePhase: _pulseController.value,
                  showVectorMap: widget.showVectorMap,
                  vectorRenderer: _vectorRenderer,
                ),
              ),
              if (widget.overlayChild != null) widget.overlayChild!,
            ],
          );
        },
      ),
    );
  }
}

class _FluonderGlobePainter extends CustomPainter {
  final FluonderEngine engine;
  final double radius;
  final List<FluonderGeodetic> nodes;
  final List<EntityPacket> entities;
  final double pulsePhase;
  final bool showVectorMap;
  final FluonderVectorRenderer vectorRenderer;

  _FluonderGlobePainter({
    required this.engine,
    required this.radius,
    required this.nodes,
    required this.entities,
    required this.pulsePhase,
    required this.showVectorMap,
    required this.vectorRenderer,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width * 0.5, size.height * 0.5);

    // 1. Atmosphere halo glow
    final atmospherePaint = Paint()
      ..shader = RadialGradient(
        colors: [
          const Color(0x3300FFFF),
          const Color(0x1100FFFF),
          Colors.transparent,
        ],
        stops: const [0.85, 0.95, 1.0],
      ).createShader(Rect.fromCircle(center: center, radius: radius * 1.25));
    canvas.drawCircle(center, radius * 1.25, atmospherePaint);

    // 2. Base Planetary Sphere with Day/Night Terminator
    final subsolar = engine.subsolarPoint;
    final sunScreenPos = engine.projectToViewport(subsolar, radius);

    final sunOffset = sunScreenPos != null
        ? Offset(center.dx + sunScreenPos.x, center.dy + sunScreenPos.y)
        : Offset(center.dx - radius * 0.8, center.dy - radius * 0.8);

    final dayNightPaint = Paint()
      ..shader = RadialGradient(
        center: Alignment(
          (sunOffset.dx - center.dx) / radius,
          (sunOffset.dy - center.dy) / radius,
        ),
        radius: 1.15,
        colors: [
          const Color(0xFF0F2B48), // Sunlit hemisphere
          const Color(0xFF081829), // Twilight terminator
          const Color(0xFF020712), // Deep night shadow
        ],
        stops: const [0.0, 0.55, 1.0],
      ).createShader(Rect.fromCircle(center: center, radius: radius));

    canvas.drawCircle(center, radius, dayNightPaint);

    // 3. Coordinate Grids (Equator, Prime Meridian, Parallels)
    final gridPaint = Paint()
      ..color = const Color(0x1F00FFFF)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;

    for (var lat = -60.0; lat <= 60.0; lat += 30.0) {
      final path = Path();
      bool first = true;
      for (var lon = -180.0; lon <= 180.0; lon += 10.0) {
        final pt = engine.projectToViewport(
          FluonderGeodetic(latitude: lat, longitude: lon),
          radius,
        );
        if (pt != null) {
          final screenPt = Offset(center.dx + pt.x, center.dy + pt.y);
          if (first) {
            path.moveTo(screenPt.dx, screenPt.dy);
            first = false;
          } else {
            path.lineTo(screenPt.dx, screenPt.dy);
          }
        } else {
          first = true;
        }
      }
      canvas.drawPath(path, gridPaint);
    }

    // 4. High-Res GeoJSON / TopoJSON Vector Map (Celestia-Punk Hologram)
    if (showVectorMap) {
      vectorRenderer.render(
        canvas: canvas,
        center: center,
        radius: radius,
        engine: engine,
        pulsePhase: pulsePhase,
      );
    }

    // 5. Render Nodes & Pulsing Signal Rings
    for (final node in nodes) {
      final pt = engine.projectToViewport(node, radius);
      if (pt == null) continue;

      final nodePos = Offset(center.dx + pt.x, center.dy + pt.y);

      // Pulse ring
      final ringPaint = Paint()
        ..color = Colors.cyanAccent.withValues(alpha: 1.0 - pulsePhase)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5;
      canvas.drawCircle(nodePos, 4.0 + (pulsePhase * 10.0), ringPaint);

      // Core anchor dot
      final corePaint = Paint()
        ..color = Colors.cyanAccent
        ..style = PaintingStyle.fill;
      canvas.drawCircle(nodePos, 3.5, corePaint);
    }

    // 6. Render Ingested Flight / Entity Tracks
    final flightPaint = Paint()
      ..color = Colors.amberAccent
      ..style = PaintingStyle.fill;

    for (final entity in entities) {
      if (entity.type == FluoderpodEntityType.aircraft) {
        final geodetic = FluonderGeodetic(
          latitude: entity.y,
          longitude: entity.x,
          altitudeMeters: entity.z,
        );
        final pt = engine.projectToViewport(geodetic, radius);
        if (pt == null) continue;

        final pos = Offset(center.dx + pt.x, center.dy + pt.y);
        canvas.drawCircle(pos, 2.5, flightPaint);
      }
    }
  }

  @override
  bool shouldRepaint(covariant _FluonderGlobePainter oldDelegate) => true;
}
