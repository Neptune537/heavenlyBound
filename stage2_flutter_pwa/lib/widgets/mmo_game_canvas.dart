import 'dart:async';
import 'dart:convert';
import 'dart:math' as math;
import 'dart:ui' as ui;
import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:http/http.dart' as http;
import 'package:fluoderpod/fluoderpod.dart' hide Provider;
import '../core/constants/app_constants.dart';
import '../core/network/websocket_client.dart';
import '../game/martial_combat_engine.dart';
import '../game/mmo_world_state.dart';
import '../game/team_world_state.dart';
import '../game/continuous_idle_engine.dart';
import '../game/astronomy_engine.dart';
import '../game/orbital_satellite_manager.dart';
import '../game/map_tile_manager.dart';
import '../game/vector_3d_mesh.dart';
import '../game/glb_mesh_parser.dart';
import 'continuous_building_deck.dart';
import 'tactical_tablet_deck.dart';
import 'fluoridian_vector_globe.dart';

/// The three views over ONE shared, persistent world state.
///
/// Switching views only moves the camera; the knight, armies and castles are
/// never reset. A knight only gets a new start after dying.
enum ViewSpectrum {
  globeRadar,     // Default: planetary radar / Knight Command (deep space → region)
  commandRts,     // C&C-style army & fortress command (region → street scale)
  firstPersonFps, // First-person knight ground combat
}

/// Camera distance range allowed in each view.
extension ViewSpectrumCamera on ViewSpectrum {
  double get minDistance => switch (this) {
        ViewSpectrum.globeRadar => 32.0,
        ViewSpectrum.commandRts => 4.0,
        ViewSpectrum.firstPersonFps => 1.8,
      };
  double get maxDistance => switch (this) {
        ViewSpectrum.globeRadar => 1500.0,
        ViewSpectrum.commandRts => 220.0,
        ViewSpectrum.firstPersonFps => 4.0,
      };
  double get defaultDistance => switch (this) {
        ViewSpectrum.globeRadar => 180.0,
        ViewSpectrum.commandRts => 24.0,
        ViewSpectrum.firstPersonFps => 2.2,
      };
}

class Projectile {
  double x;
  double y;
  double vx;
  double vy;
  double life;
  Color color;

  Projectile({
    required this.x,
    required this.y,
    required this.vx,
    required this.vy,
    this.life = 1.0,
    required this.color,
  });
}

class Explosion {
  double x;
  double y;
  double radius;
  double maxRadius;
  double life;
  Color color;

  Explosion({
    required this.x,
    required this.y,
    this.radius = 4.0,
    required this.maxRadius,
    this.life = 1.0,
    required this.color,
  });
}

/// Seraphim Unbound Unified AAA Earth Globe & First-Person Combat Engine
/// Seamlessly zooms from 1:1 Scale Earth Globe with Oceans -> Coastal Tactical RTS -> First-Person Shooter (FPS) View.
/// Directly loads and renders 3D models from the assets folder:
/// - assets/models/monsters/mecha0.glb (12-foot Titan Mecha Boss)
/// - assets/models/weapons/cyberpunk_katana.glb (First-Person Katana Blade)
/// - assets/models/cyberpunk_city.glb (Citadel Base Architecture)
class MmoGameCanvas extends StatefulWidget {
  final WebSocketClient? wsClient;

  const MmoGameCanvas({super.key, this.wsClient});

  @override
  State<MmoGameCanvas> createState() => MmoGameCanvasState();
}

class MmoGameCanvasState extends State<MmoGameCanvas> with SingleTickerProviderStateMixin {
  late AnimationController _ticker;
  late MartialCombatEngine _combat;
  late MmoWorldState _world;
  late TeamWorldManager _teamWorld;
  late ContinuousIdleEngine _idleEngine;
  final OrbitalSatelliteManager _orbitalSatellites = OrbitalSatelliteManager();
  final MapTileManager _tileManager = MapTileManager();
  final KnightWorld _knightWorld = KnightWorld();
  final NaturalEarthTerrainProbe _terrainProbe = NaturalEarthTerrainProbe();
  Movement? _activeKnightMovement;

  // 3D Asset Models from assets folder
  Mesh3D? _mecha0BossMesh;
  Mesh3D? _mecha1Mesh;
  Mesh3D? _mecha5Mesh;
  Mesh3D? _katanaMesh;
  Mesh3D? _cityMesh;
  Mesh3D? _hovercarMesh;
  Mesh3D? _turretMesh;
  Mesh3D? _pylonMesh;
  Mesh3D? _sentinelMesh;
  bool _assetsLoaded = false;
  bool _enable3dModels = false;

  // Unified View Spectrum & Zoom Distance (Space to Real Street Scale)
  static const double globeTransitionDistance = 32.0;
  ViewSpectrum _activeView = ViewSpectrum.globeRadar;
  double _cameraDistance = 180.0;
  double _baseDistanceOnScaleStart = 180.0;
  bool _showCncSidebar = false;
  bool _showBuildingDeck = false;
  bool _showTacticalHud = false;
  bool _showTabletDeck = false;
  bool _autoOrbitGlobe = false;
  final CyanNativeBindings _cyanBindings = CyanNativeBindings();
  StreamSubscription<Map<String, dynamic>>? _wsSub;
  double _broadcastTimer = 0.0;

  // Movable Floating Tab & HUD Position Offsets (Touch & Hold to Move)
  Offset _topRibbonOffset = const Offset(12, 14);
  Offset _orbitBarOffset = const Offset(14, 64);
  Offset _zoomBarOffset = const Offset(16, 100);
  Offset _dpadOffset = const Offset(24, 24);
  Offset _fireButtonOffset = const Offset(28, 28);
  Offset _cncSidebarOffset = const Offset(12, 60);

  // Interactive Construction Placement Mode
  StructureType? _pendingStructureType;
  String? _pendingStructureName;
  int _pendingStructureCost = 0;
  String? _pendingUnitType;
  String? _pendingUnitName;
  int _pendingUnitCost = 0;

  void _selectStructureForPlacement(String name, StructureType type, int cost) {
    if (_idleEngine.cyanEnergy < cost) return;
    setState(() {
      _pendingStructureType = type;
      _pendingStructureName = name;
      _pendingStructureCost = cost;
      _pendingUnitType = null;
      _pendingUnitName = null;
      _showCncSidebar = false;
    });
  }

  void _selectUnitForPlacement(String name, String typeName, int cost) {
    if (_idleEngine.cyanEnergy < cost) return;
    setState(() {
      _pendingUnitType = typeName;
      _pendingUnitName = name;
      _pendingUnitCost = cost;
      _pendingStructureType = null;
      _pendingStructureName = null;
      _showCncSidebar = false;
    });
  }

  void _cancelPlacementMode() {
    setState(() {
      _pendingStructureType = null;
      _pendingStructureName = null;
      _pendingUnitType = null;
      _pendingUnitName = null;
    });
  }

  void toggleCncSidebar() => setState(() => _showCncSidebar = !_showCncSidebar);
  void toggleBuildingDeck() => setState(() => _showBuildingDeck = !_showBuildingDeck);
  void toggleTacticalHud() => setState(() => _showTacticalHud = !_showTacticalHud);
  void toggleTabletDeck() => setState(() => _showTabletDeck = !_showTabletDeck);
  void toggle3dModels() => setState(() => _enable3dModels = !_enable3dModels);
  void recenterOnPlayer() => setState(() => _centerCameraOnPlayer());
  void cycleMapTiles() => setState(() => _tileManager.cycleTileSource());

  void _movePlayer(double dx, double dy) {
    setState(() {
      if (currentSpectrum == ViewSpectrum.firstPersonFps) {
        if (dy != 0) {
          _world.playerX += math.cos(_world.playerFacing) * (-dy * 0.7);
          _world.playerY += math.sin(_world.playerFacing) * (-dy * 0.7);
        }
        if (dx != 0) {
          _world.playerFacing -= dx * 0.015;
        }
      } else {
        _world.playerX += dx;
        _world.playerY += dy;
      }
      _centerCameraOnPlayer();
    });
  }

  // Planetary Anchor: Dynamic Real-World GPS Location (Default: Mediterranean Coast)
  static double baseLon = -9.2 * math.pi / 180.0;
  static double baseLat = 37.0 * math.pi / 180.0;
  double _baseLon = -9.2 * math.pi / 180.0;
  double _baseLat = 37.0 * math.pi / 180.0;
  String _gpsLocationLabel = "SYNCING REAL-TIME GPS...";
  static const double coordScale = 0.0016; // Radians per world unit

  double worldToLon(double wx) => _baseLon + wx * coordScale;
  double worldToLat(double wy) => (_baseLat + wy * coordScale).clamp(-math.pi * 0.485, math.pi * 0.485);

  Future<void> _fetchRealGpsLocation() async {
    // Only use secure HTTPS endpoints to prevent Mixed Content blocking on PWA web clients
    final endpoints = [
      'https://ipapi.co/json/',
      'https://freeipapi.com/api/json',
      'https://ipinfo.io/json',
    ];

    for (final url in endpoints) {
      try {
        final response = await http.get(Uri.parse(url)).timeout(const Duration(seconds: 3));
        if (response.statusCode == 200) {
          final data = jsonDecode(response.body);
          double? lat;
          double? lon;
          String city = 'Local Sector';
          String country = 'Earth';

          if (data.containsKey('lat') && data.containsKey('lon')) {
            lat = (data['lat'] as num?)?.toDouble();
            lon = (data['lon'] as num?)?.toDouble();
            city = data['city'] ?? city;
            country = data['country'] ?? country;
          } else if (data.containsKey('latitude') && data.containsKey('longitude')) {
            lat = (data['latitude'] as num?)?.toDouble();
            lon = (data['longitude'] as num?)?.toDouble();
            city = data['cityName'] ?? data['city'] ?? city;
            country = data['countryName'] ?? data['country_name'] ?? country;
          } else if (data.containsKey('loc')) {
            final parts = (data['loc'] as String).split(',');
            if (parts.length == 2) {
              lat = double.tryParse(parts[0]);
              lon = double.tryParse(parts[1]);
              city = data['city'] ?? city;
              country = data['country'] ?? country;
            }
          }

          if (lat != null && lon != null && mounted) {
            setManualGpsLocation(lat, lon, "$city, $country");
            return;
          }
        }
      } catch (_) {}
    }
  }

  void setManualGpsLocation(double lat, double lon, String locationName) {
    final latRad = lat * math.pi / 180.0;
    final lonRad = lon * math.pi / 180.0;
    if (!mounted) return;
    setState(() {
      _baseLat = latRad;
      _baseLon = lonRad;
      baseLat = latRad;
      baseLon = lonRad;
      _globeYaw = lonRad;
      _globePitch = latRad;
      _targetYaw = lonRad;
      _targetPitch = latRad;
      _world.playerX = 0.0;
      _world.playerY = 0.0;
      _gpsLocationLabel = "★ GPS LOCK: $locationName (${lat.toStringAsFixed(2)}°, ${lon.toStringAsFixed(2)}°) ★";
      _centerCameraOnPlayer();
    });
    _tileManager.preloadTacticalRegion(lat, lon);
    _fetchLiveFlights();
    _fetchLiveWeather();
  }

  void _showLocationPickerDialog() {
    final latController = TextEditingController();
    final lonController = TextEditingController();

    final cities = [
      {'name': 'New York, USA', 'lat': 40.7128, 'lon': -74.0060},
      {'name': 'Los Angeles, USA', 'lat': 34.0522, 'lon': -118.2437},
      {'name': 'Chicago, USA', 'lat': 41.8781, 'lon': -87.6298},
      {'name': 'Miami, USA', 'lat': 25.7617, 'lon': -80.1918},
      {'name': 'London, UK', 'lat': 51.5074, 'lon': -0.1278},
      {'name': 'Paris, France', 'lat': 48.8566, 'lon': 2.3522},
      {'name': 'Frankfurt, Germany', 'lat': 50.1109, 'lon': 8.6821},
      {'name': 'Tokyo, Japan', 'lat': 35.6762, 'lon': 139.6503},
      {'name': 'Sydney, Australia', 'lat': -33.8688, 'lon': 151.2093},
    ];

    showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: const Color(0xFF0A1424),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(16),
          side: const BorderSide(color: AppConstants.cyanNeon),
        ),
        title: const Row(
          children: [
            Icon(Icons.my_location, color: AppConstants.cyanNeon, size: 20),
            SizedBox(width: 8),
            Text(
              "SET PLANETARY GPS LOCATION",
              style: TextStyle(color: Colors.white, fontSize: 13, fontWeight: FontWeight.bold),
            ),
          ],
        ),
        content: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              const Text("QUICK SELECT CITY:", style: TextStyle(color: AppConstants.cyanNeon, fontSize: 10, fontWeight: FontWeight.bold)),
              const SizedBox(height: 8),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: cities.map((c) {
                  return InkWell(
                    onTap: () {
                      Navigator.pop(ctx);
                      setManualGpsLocation(c['lat'] as double, c['lon'] as double, c['name'] as String);
                    },
                    borderRadius: BorderRadius.circular(6),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                      decoration: BoxDecoration(
                        color: AppConstants.cyanNeon.withValues(alpha: 0.15),
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.5)),
                      ),
                      child: Text(
                        c['name'] as String,
                        style: const TextStyle(color: Colors.white, fontSize: 10, fontWeight: FontWeight.bold),
                      ),
                    ),
                  );
                }).toList(),
              ),
              const SizedBox(height: 16),
              const Divider(color: Colors.white24),
              const SizedBox(height: 8),
              const Text("CUSTOM LATITUDE / LONGITUDE:", style: TextStyle(color: AppConstants.amberGold, fontSize: 10, fontWeight: FontWeight.bold)),
              const SizedBox(height: 8),
              TextField(
                controller: latController,
                style: const TextStyle(color: Colors.white, fontSize: 12),
                keyboardType: const TextInputType.numberWithOptions(decimal: true, signed: true),
                decoration: const InputDecoration(
                  labelText: "Latitude (e.g. 40.71)",
                  labelStyle: TextStyle(color: Colors.white54, fontSize: 11),
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.white24)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppConstants.cyanNeon)),
                ),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: lonController,
                style: const TextStyle(color: Colors.white, fontSize: 12),
                keyboardType: const TextInputType.numberWithOptions(decimal: true, signed: true),
                decoration: const InputDecoration(
                  labelText: "Longitude (e.g. -74.00)",
                  labelStyle: TextStyle(color: Colors.white54, fontSize: 11),
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.white24)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppConstants.cyanNeon)),
                ),
              ),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: const Text("CANCEL", style: TextStyle(color: Colors.white54)),
          ),
          ElevatedButton(
            style: ElevatedButton.styleFrom(backgroundColor: AppConstants.cyanNeon),
            onPressed: () {
              final lat = double.tryParse(latController.text);
              final lon = double.tryParse(lonController.text);
              if (lat != null && lon != null) {
                Navigator.pop(ctx);
                setManualGpsLocation(lat, lon, "Custom Sector");
              }
            },
            child: const Text("LOCK GPS", style: TextStyle(color: Colors.black, fontWeight: FontWeight.bold)),
          ),
        ],
      ),
    );
  }

  List<WorldEntity> _liveFlights = [];

  void _populateSectorFlights(double playerLat, double playerLon) {
    if (_liveFlights.isNotEmpty) return;
    final rng = math.Random(playerLat.toInt() ^ (playerLon.toInt() * 31));
    final simulated = <WorldEntity>[];
    final callsigns = ['AAL304', 'DLH452', 'AFR006', 'BAW117', 'UAE201', 'KLM642', 'SIA321', 'QFA012', 'ANA808', 'IBE625'];
    for (int i = 0; i < callsigns.length; i++) {
      final cs = callsigns[i];
      final dLat = (rng.nextDouble() - 0.5) * 16.0;
      final dLon = (rng.nextDouble() - 0.5) * 22.0;
      final fLat = (playerLat + dLat).clamp(-85.0, 85.0);
      final fLon = (playerLon + dLon).clamp(-179.0, 179.0);
      final wx = (fLon * math.pi / 180.0 - _baseLon) / coordScale;
      final wy = (fLat * math.pi / 180.0 - _baseLat) / coordScale;

      simulated.add(WorldEntity(
        id: 'FLIGHT-$cs',
        name: '✈ $cs',
        entityType: EntityType.cyberCompanion,
        role: 'COMMERCIAL_FLIGHT',
        x: wx,
        y: wy,
        hp: 100,
        maxHp: 100,
        damage: 0,
        attackRange: 0,
        speed: 250,
      ));
    }
    if (mounted) {
      setState(() {
        _liveFlights = simulated;
      });
      debugPrint('[Flight Radar] Sector air traffic telemetry online: ${simulated.length} aircraft locked');
    }
  }

  Future<void> _fetchLiveFlights() async {
    final playerLat = _baseLat * 180.0 / math.pi;
    final playerLon = _baseLon * 180.0 / math.pi;

    final minLat = (playerLat - 15.0).clamp(-89.0, 89.0);
    final maxLat = (playerLat + 15.0).clamp(-89.0, 89.0);
    final minLon = (playerLon - 20.0).clamp(-179.0, 179.0);
    final maxLon = (playerLon + 20.0).clamp(-179.0, 179.0);

    final rawUrl = 'https://opensky-network.org/api/states/all?lamin=$minLat&lamax=$maxLat&lomin=$minLon&lomax=$maxLon';

    try {
      // In web browsers, OpenSky lacks CORS headers; proxy or fall back gracefully
      final url = kIsWeb ? 'https://api.allorigins.win/raw?url=${Uri.encodeComponent(rawUrl)}' : rawUrl;
      final response = await http.get(Uri.parse(url)).timeout(const Duration(seconds: 4));

      if (response.statusCode == 200) {
        final data = jsonDecode(response.body);
        final List<dynamic>? states = data['states'] as List<dynamic>?;
        if (states != null) {
          final newFlights = <WorldEntity>[];
          for (final s in states.take(24)) {
            if (s is List && s.length >= 10) {
              final icao = s[0] as String? ?? 'AERO';
              final cs = (s[1] as String? ?? 'FLIGHT').trim();
              final lon = (s[5] as num?)?.toDouble();
              final lat = (s[6] as num?)?.toDouble();

              if (lat != null && lon != null) {
                final wx = (lon * math.pi / 180.0 - _baseLon) / coordScale;
                final wy = (lat * math.pi / 180.0 - _baseLat) / coordScale;

                newFlights.add(WorldEntity(
                  id: 'FLIGHT-$icao',
                  name: cs.isNotEmpty ? '✈ $cs' : '✈ $icao',
                  entityType: EntityType.cyberCompanion,
                  role: 'COMMERCIAL_FLIGHT',
                  x: wx,
                  y: wy,
                  hp: 100,
                  maxHp: 100,
                  damage: 0,
                  attackRange: 0,
                  speed: 250,
                ));
              }
            }
          }

          if (mounted && newFlights.isNotEmpty) {
            setState(() {
              _liveFlights = newFlights;
            });
            debugPrint('[Flight Radar] Loaded ${newFlights.length} active live commercial flights');
            return;
          }
        }
      }
    } catch (e) {
      debugPrint('[Flight Radar] OpenSky API deferred: $e');
    }

    // Always ensure sector has active tactical flight tracks if live API is blocked by CORS/offline
    _populateSectorFlights(playerLat, playerLon);
  }

  double _liveCloudCoverage = 0.35;
  int _liveWeatherCode = 0;
  double _liveTemperature = 22.0;
  double _liveWindSpeed = 12.0;

  Future<void> _fetchLiveWeather() async {
    try {
      final playerLat = _baseLat * 180.0 / math.pi;
      final playerLon = _baseLon * 180.0 / math.pi;

      final url = 'https://api.open-meteo.com/v1/forecast?latitude=${playerLat.toStringAsFixed(4)}&longitude=${playerLon.toStringAsFixed(4)}&current_weather=true';
      final response = await http.get(Uri.parse(url)).timeout(const Duration(seconds: 4));

      if (response.statusCode == 200) {
        final data = jsonDecode(response.body);
        final currentWeather = data['current_weather'] as Map<String, dynamic>?;
        if (currentWeather != null && mounted) {
          final temp = (currentWeather['temperature'] as num?)?.toDouble() ?? 20.0;
          final wind = (currentWeather['windspeed'] as num?)?.toDouble() ?? 10.0;
          final code = (currentWeather['weathercode'] as num?)?.toInt() ?? 0;

          double cloudFrac = 0.25;
          if (code >= 1 && code <= 3) cloudFrac = 0.50;
          if (code >= 51 && code <= 67) cloudFrac = 0.78;
          if (code >= 71) cloudFrac = 0.92;

          setState(() {
            _liveTemperature = temp;
            _liveWindSpeed = wind;
            _liveWeatherCode = code;
            _liveCloudCoverage = cloudFrac;
          });
          debugPrint('[Live Weather API] Temp: $temp°C, Wind: $wind km/h, Code: $code, Cloud: ${(cloudFrac * 100).toInt()}%');
        }
      }
    } catch (e) {
      debugPrint('[Live Weather API] Weather request deferred: $e');
    }
  }

  // Planetary Orbit Angles
  double _globeYaw = baseLon;
  double _globePitch = baseLat;
  double _targetYaw = baseLon;
  double _targetPitch = baseLat;

  // First-Person Shooter Camera Pitch
  double _fpsPitch = 0.0;

  // Weapon Animation Timers
  double _slashAnim = 0.0;
  double _muzzleFlashAnim = 0.0;
  double _walkBobTimer = 0.0;

  bool _isDragging = false;

  // Selection Box in Tactical RTS
  Offset? _selectionStart;
  Offset? _selectionCurrent;

  // Weapons & Effects
  final List<Projectile> _projectiles = [];
  final List<Explosion> _explosions = [];
  double _cannonCooldown = 0.0;

  final FocusNode _focusNode = FocusNode();
  final Set<LogicalKeyboardKey> _pressedKeys = {};
  double _lastTimestamp = 0;

  ViewSpectrum get currentSpectrum => _activeView;

  /// Clamps a requested zoom to the active view's camera range.
  double _clampZoom(double distance) =>
      distance.clamp(_activeView.minDistance, _activeView.maxDistance).toDouble();

  /// Switches the camera to another view of the same world. Player position,
  /// armies and castles are untouched.
  void setViewSpectrum(ViewSpectrum mode) {
    setState(() {
      _activeView = mode;
      _cameraDistance = mode.defaultDistance;
      _centerCameraOnPlayer();
    });
  }

  void _onTileLoaded() {
    if (!mounted) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) setState(() {});
    });
  }

  @override
  void initState() {
    super.initState();
    _combat = MartialCombatEngine();
    _world = MmoWorldState();
    _teamWorld = TeamWorldManager();
    _idleEngine = ContinuousIdleEngine();

    _globeYaw = worldToLon(_world.playerX);
    _globePitch = worldToLat(_world.playerY);
    _targetYaw = _globeYaw;
    _targetPitch = _globePitch;

    _ticker = AnimationController(vsync: this, duration: const Duration(seconds: 1))
      ..addListener(_gameLoop)
      ..repeat();

    // Fluonder Map Tile Streamer: Preload orbital and home tactical tiles
    _tileManager.preloadOrbitalTiles();
    _tileManager.preloadTacticalRegion(37.0, -9.2);
    _tileManager.addListener(_onTileLoaded);

    // Sync real-time GPS location & live commercial flights
    _fetchRealGpsLocation();
    _fetchLiveFlights();

    _focusNode.addListener(() {
      if (!_focusNode.hasFocus) {
        _pressedKeys.clear();
      }
    });

    // Asynchronously load production 3D models from assets folder (.glb)
    _loadAsset3dModels();

    // Listen to real-time Cyan Network gossip stream
    _initNetworkListeners();
  }

  void _initNetworkListeners() {
    final ws = widget.wsClient;
    if (ws != null) {
      _wsSub = ws.messageStream.listen((data) {
        _handleNetworkGossipMessage(data);
      });
    }
  }

  void _handleNetworkGossipMessage(Map<String, dynamic> data) {
    try {
      final type = data['type'] as String? ?? data['action'] as String? ?? '';
      
      // 1. Automatic Player Presence: Live players connecting anywhere in the world
      if (type == 'player_presence' || type == 'MESH_HEARTBEAT' || type == 'peer_joined') {
        final payload = data['payload'] as Map<String, dynamic>? ?? data;
        final playerId = payload['playerId'] as String? ?? payload['nodeId'] as String? ?? payload['did'] as String?;
        final callsign = payload['callsign'] as String? ?? payload['alias'] as String? ?? 'Seraph Operative';
        final house = payload['elementalHouse'] as String? ?? 'Radiance';
        final rank = payload['paladinRank'] as String? ?? 'Knight';
        final level = (payload['level'] as num?)?.toInt() ?? 1;

        double? px = (payload['x'] as num?)?.toDouble();
        double? py = (payload['y'] as num?)?.toDouble();

        // If coordinates provided in lat/lon, convert to planar world coords
        if (px == null && payload.containsKey('lat') && payload.containsKey('lon')) {
          final latDeg = (payload['lat'] as num).toDouble();
          final lonDeg = (payload['lon'] as num).toDouble();
          px = (lonDeg * math.pi / 180.0 - _baseLon) / coordScale;
          py = (latDeg * math.pi / 180.0 - _baseLat) / coordScale;
        }

        if (playerId != null && px != null && py != null && mounted) {
          setState(() {
            // All online players join the unified planetary vanguard team
            _teamWorld.upsertOnlinePlayer(
              playerId: playerId,
              callsign: callsign,
              x: px!,
              y: py!,
              elementalHouse: house,
              paladinRank: rank,
              level: level,
            );
          });
        }
      } else if (type == 'player_left' || type == 'peer_dropped') {
        final playerId = data['playerId'] as String? ?? data['nodeId'] as String?;
        if (playerId != null && mounted) {
          setState(() {
            _teamWorld.removeOnlinePlayer(playerId);
          });
        }
      }

      // 2. Telemetry: Live OpenSky flights pushed through Cyan Network gossip
      else if (type == 'flight_radar_update' || type == 'telemetry/flight_radar') {
        final flightsList = data['flights'] as List<dynamic>?;
        if (flightsList != null && mounted) {
          final newFlights = <WorldEntity>[];
          for (final f in flightsList) {
            if (f is Map<String, dynamic>) {
              final icao = f['icao'] as String? ?? 'FLIGHT';
              final callsign = f['callsign'] as String? ?? icao;
              final lat = (f['lat'] as num?)?.toDouble();
              final lon = (f['lon'] as num?)?.toDouble();
              if (lat != null && lon != null) {
                final wx = (lon * math.pi / 180.0 - _baseLon) / coordScale;
                final wy = (lat * math.pi / 180.0 - _baseLat) / coordScale;
                newFlights.add(WorldEntity(
                  id: 'FLIGHT-$icao',
                  name: '✈ $callsign',
                  entityType: EntityType.cyberCompanion,
                  role: 'COMMERCIAL_FLIGHT',
                  x: wx,
                  y: wy,
                  hp: 100,
                  maxHp: 100,
                  damage: 0,
                  attackRange: 0,
                  speed: 250,
                ));
              }
            }
          }
          if (newFlights.isNotEmpty) {
            setState(() {
              _liveFlights = newFlights;
            });
          }
        }
      }

      // 3. Telemetry: Atmospheric Weather updates from Cyan Network
      else if (type == 'weather_radar_update' || type == 'telemetry/weather') {
        if (mounted) {
          setState(() {
            if (data.containsKey('temp')) _liveTemperature = (data['temp'] as num).toDouble();
            if (data.containsKey('wind')) _liveWindSpeed = (data['wind'] as num).toDouble();
            if (data.containsKey('code')) _liveWeatherCode = (data['code'] as num).toInt();
            if (data.containsKey('cloud')) _liveCloudCoverage = (data['cloud'] as num).toDouble();
          });
        }
      }
    } catch (e) {
      debugPrint('[CyanGossip] Error processing gossip frame: $e');
    }
  }

  void _handleGlobeClick(Offset clickPos, Size size) {
    final center = Offset(size.width / 2, size.height / 2);
    final planetR = (math.min(size.width, size.height) * 0.45) * (260.0 / _cameraDistance);

    final dx = clickPos.dx - center.dx;
    final dy = -(clickPos.dy - center.dy);
    final distSq = dx * dx + dy * dy;

    if (distSq <= planetR * planetR) {
      final z = math.sqrt(planetR * planetR - distSq);

      // Un-rotate by camera pitch
      final cosP = math.cos(-_globePitch);
      final sinP = math.sin(-_globePitch);
      final yOrig = dy * cosP - z * sinP;
      final zOrig = dy * sinP + z * cosP;

      // Latitude and Longitude in radians
      final lat = math.asin((yOrig / planetR).clamp(-1.0, 1.0));
      final dLon = math.atan2(dx, zOrig);
      final lon = _globeYaw + dLon;

      final latDeg = lat * 180.0 / math.pi;
      final lonDeg = ((lon * 180.0 / math.pi + 180.0) % 360.0) - 180.0;

      final latPrefix = latDeg >= 0 ? '+' : '';
      final lonPrefix = lonDeg >= 0 ? '+' : '';

      // Deploy new Forward Operating Base at clicked planetary sector
      final newBase = _teamWorld.deployForwardBase(
        "Citadel Sector $latPrefix${latDeg.toStringAsFixed(1)}°, $lonPrefix${lonDeg.toStringAsFixed(1)}°",
        latDeg,
        lonDeg,
      );

      // Preload high-resolution tactical map tiles for newly deployed sector
      _tileManager.preloadTacticalRegion(latDeg, lonDeg);

      // Swoop camera smoothly down to tactical RTS at this location
      setState(() {
        _targetYaw = lon;
        _targetPitch = lat;
        _cameraDistance = 135.0;
        _world.playerX = (lon - baseLon) / coordScale;
        _world.playerY = (lat - baseLat) / coordScale;
      });

      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          backgroundColor: const Color(0xFF0A1428),
          behavior: SnackBarBehavior.floating,
          duration: const Duration(seconds: 3),
          content: Row(
            children: [
              const Icon(Icons.rocket_launch, color: AppConstants.cyanNeon, size: 18),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  "★ ORBITAL FORWARD BASE DEPLOYED: ${newBase.name} ★",
                  style: const TextStyle(color: AppConstants.cyanNeon, fontWeight: FontWeight.bold, fontSize: 11),
                ),
              ),
            ],
          ),
        ),
      );
    }
  }

  Future<void> _loadAsset3dModels() async {
    Future<Mesh3D?> safeLoad(
      String path, {
      String? name,
      Color? defaultColor,
      Color? emissiveColor,
      double scale = 1.0,
      int maxPolys = 1500,
    }) async {
      try {
        return await GlbMeshParser.loadGlbAsset(
          path,
          name: name,
          defaultColor: defaultColor ?? AppConstants.cyanNeon,
          emissiveColor: emissiveColor,
          scale: scale,
          maxPolys: maxPolys,
        );
      } catch (e) {
        debugPrint('[3D Model] Asset fallback for $path: $e');
        return null;
      }
    }

    final boss = await safeLoad(
      'assets/models/monsters/mecha0.glb',
      name: 'TitanMecha0',
      defaultColor: const Color(0xFF1E2229),
      emissiveColor: const Color(0xFFFF1E38),
      maxPolys: 1500,
    );

    final assault = await safeLoad(
      'assets/models/monsters/mecha1.glb',
      name: 'AssaultMecha1',
      defaultColor: AppConstants.emeraldNeon,
      emissiveColor: AppConstants.cyanNeon,
      maxPolys: 1200,
    );

    final mecha5 = await safeLoad(
      'assets/models/monsters/mecha5.glb',
      name: 'SentinelMecha5',
      defaultColor: AppConstants.magentaNeon,
      emissiveColor: AppConstants.amberGold,
      maxPolys: 1200,
    );

    final katana = await safeLoad(
      'assets/models/weapons/cyberpunk_katana.glb',
      name: 'CyberpunkKatana',
      defaultColor: Colors.white,
      emissiveColor: AppConstants.cyanNeon,
      maxPolys: 600,
    );

    final city = await safeLoad(
      'assets/models/citadel_london.glb',
      name: 'CitadelLondon',
      defaultColor: const Color(0xFF142E40),
      emissiveColor: AppConstants.cyanNeon,
      maxPolys: 1500,
    ) ?? await safeLoad(
      'assets/models/cyberpunk_city.glb',
      name: 'CyberpunkCity',
      defaultColor: const Color(0xFF142E40),
      emissiveColor: AppConstants.cyanNeon,
      maxPolys: 1500,
    );

    final hovercar = await safeLoad(
      'assets/models/hovercar.glb',
      name: 'HovercarPatrol',
      defaultColor: const Color(0xFF162534),
      emissiveColor: AppConstants.cyanNeon,
      maxPolys: 1000,
    );

    final turret = await safeLoad(
      'assets/models/defense_turret.glb',
      name: 'DefenseTurret',
      defaultColor: const Color(0xFF222830),
      emissiveColor: AppConstants.amberGold,
      maxPolys: 1200,
    );

    final pylon = await safeLoad(
      'assets/models/quantum_pylon.glb',
      name: 'QuantumPylon',
      defaultColor: const Color(0xFF0F384A),
      emissiveColor: AppConstants.cyanNeon,
      maxPolys: 1000,
    );

    final sentinel = await safeLoad(
      'assets/models/sentinel_robot.glb',
      name: 'SentinelCombat',
      defaultColor: const Color(0xFF183244),
      emissiveColor: AppConstants.emeraldNeon,
      maxPolys: 1500,
    );

    if (mounted) {
      setState(() {
        _mecha0BossMesh = boss;
        _mecha1Mesh = assault;
        _mecha5Mesh = mecha5;
        _katanaMesh = katana;
        _cityMesh = city;
        _hovercarMesh = hovercar;
        _turretMesh = turret;
        _pylonMesh = pylon;
        _sentinelMesh = sentinel;
        _assetsLoaded = true;
      });
      debugPrint('[3D Assets] Fleet initialized: boss=${boss != null}, city=${city != null}, car=${hovercar != null}, turret=${turret != null}, pylon=${pylon != null}, sentinel=${sentinel != null}');
    }
  }

  void _gameLoop() {
    final now = DateTime.now().millisecondsSinceEpoch / 1000.0;
    final dt = _lastTimestamp == 0 ? 0.016 : (now - _lastTimestamp).clamp(0.001, 0.05);
    _lastTimestamp = now;

    // 1. Process Movement Input (WASD / Arrows)
    final hw = HardwareKeyboard.instance;
    bool isDown(LogicalKeyboardKey key) =>
        hw.isLogicalKeyPressed(key) || _pressedKeys.contains(key);

    double inputX = 0;
    double inputY = 0;

    final speed = _combat.isDashing ? 210.0 : 95.0;
    _orbitalSatellites.update(dt);

    if (currentSpectrum == ViewSpectrum.firstPersonFps) {
      if (isDown(LogicalKeyboardKey.keyW)) inputY += 1;
      if (isDown(LogicalKeyboardKey.keyS)) inputY -= 1;
      if (isDown(LogicalKeyboardKey.keyA)) inputX -= 1;
      if (isDown(LogicalKeyboardKey.keyD)) inputX += 1;

      if (isDown(LogicalKeyboardKey.arrowUp)) inputY += 1;
      if (isDown(LogicalKeyboardKey.arrowDown)) inputY -= 1;
      if (isDown(LogicalKeyboardKey.arrowLeft)) {
        _world.playerFacing += dt * 2.2;
      }
      if (isDown(LogicalKeyboardKey.arrowRight)) {
        _world.playerFacing -= dt * 2.2;
      }

      // True First-Person FPS Movement:
      // W moves forward along facing angle, S moves backward, A/D strafes perpendicularly
      if (inputX != 0 || inputY != 0) {
        final fwdX = math.cos(_world.playerFacing);
        final fwdY = math.sin(_world.playerFacing);
        // Correct right vector perpendicular to forward (facing South when looking East):
        final rightX = math.sin(_world.playerFacing);
        final rightY = -math.cos(_world.playerFacing);

        final moveX = fwdX * inputY + rightX * inputX;
        final moveY = fwdY * inputY + rightY * inputX;
        final len = math.sqrt(moveX * moveX + moveY * moveY);

        if (len > 0.001) {
          // Do NOT mutate playerFacing during FPS movement — facing is controlled by look/aim!
          _world.movePlayer(moveX / len, moveY / len, speed * dt, updateFacing: false);
          _walkBobTimer += dt * 9.0;
          _centerCameraOnPlayer(); // Keeps globe synchronized even during FPS
        }
      }
    } else if (currentSpectrum == ViewSpectrum.commandRts) {
      // In Command RTS mode:
      // If a knight movement transit is active, synchronize player coordinates deterministically from time
      final activeMove = _activeKnightMovement;
      if (activeMove != null) {
        final now = DateTime.now().toUtc();
        final currentPos = activeMove.positionAt(now);
        _world.playerX = (currentPos.lon * math.pi / 180.0 - _baseLon) / coordScale;
        _world.playerY = (currentPos.lat * math.pi / 180.0 - _baseLat) / coordScale;
        if (activeMove.hasArrived(now)) {
          _activeKnightMovement = null;
        }
      }

      // WASD / Arrows pans the strategic tactical camera without teleporting the unit
      if (isDown(LogicalKeyboardKey.keyW) || isDown(LogicalKeyboardKey.arrowUp)) inputY += 1;
      if (isDown(LogicalKeyboardKey.keyS) || isDown(LogicalKeyboardKey.arrowDown)) inputY -= 1;
      if (isDown(LogicalKeyboardKey.keyA) || isDown(LogicalKeyboardKey.arrowLeft)) inputX -= 1;
      if (isDown(LogicalKeyboardKey.keyD) || isDown(LogicalKeyboardKey.arrowRight)) inputX += 1;

      if (inputX != 0 || inputY != 0) {
        final len = math.sqrt(inputX * inputX + inputY * inputY);
        final panSpeed = speed * dt * 1.5;
        _targetYaw += (inputX / len) * panSpeed * coordScale;
        _targetPitch = (_targetPitch + (inputY / len) * panSpeed * coordScale).clamp(-math.pi * 0.485, math.pi * 0.485);
      }
    } else {
      // Globe Radar Mode: Arrow keys / WASD smoothly rotate the planetary globe
      if (isDown(LogicalKeyboardKey.keyA) || isDown(LogicalKeyboardKey.arrowLeft)) _targetYaw -= dt * 0.8;
      if (isDown(LogicalKeyboardKey.keyD) || isDown(LogicalKeyboardKey.arrowRight)) _targetYaw += dt * 0.8;
      if (isDown(LogicalKeyboardKey.keyW) || isDown(LogicalKeyboardKey.arrowUp)) _targetPitch = (_targetPitch + dt * 0.8).clamp(-math.pi * 0.485, math.pi * 0.485);
      if (isDown(LogicalKeyboardKey.keyS) || isDown(LogicalKeyboardKey.arrowDown)) _targetPitch = (_targetPitch - dt * 0.8).clamp(-math.pi * 0.485, math.pi * 0.485);
    }

    // 2. Earth Globe Rotation Interpolation
    if (_autoOrbitGlobe && currentSpectrum == ViewSpectrum.globeRadar && !_isDragging) {
      _targetYaw += dt * 0.035;
    }
    _globeYaw += (_targetYaw - _globeYaw) * 0.16;
    _globePitch += (_targetPitch - _globePitch) * 0.16;

    // 3. Update Weapon Animation Timers
    if (_slashAnim > 0) _slashAnim = math.max(0.0, _slashAnim - dt * 3.8);
    if (_muzzleFlashAnim > 0) _muzzleFlashAnim = math.max(0.0, _muzzleFlashAnim - dt * 4.5);

    // 4. Update Simulation (World AI, C&C Units, Companions, 12-ft Boss, Team)
    _world.updateSimulation(dt);
    _teamWorld.updateSimulation(dt);
    _idleEngine.tick(dt, _teamWorld);

    // 5. Combat Qi Regen
    _combat.regenerateQi(dt);
    _combat.updateDamageNumbers(dt);

    // 6. Update Projectiles & Explosions
    if (_cannonCooldown > 0) _cannonCooldown -= dt;
    for (int i = _projectiles.length - 1; i >= 0; i--) {
      final p = _projectiles[i];
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      p.life -= dt * 1.9;

      // Check hit against roaming hostiles or 12-ft Boss
      for (final e in _world.entities) {
        if (e.isHostile && !e.isDead) {
          final dist = math.sqrt(math.pow(e.x - p.x, 2) + math.pow(e.y - p.y, 2));
          final hitRadius = (e.entityType == EntityType.robotBoss) ? 55.0 : 28.0;
          if (dist < hitRadius) {
            final isCrit = math.Random().nextDouble() < 0.22;
            final dmg = isCrit ? 125 : 65;
            e.hp -= dmg;
            _combat.spawnDamageText(e.x, e.y - 30, dmg, isCrit);
            _explosions.add(Explosion(x: p.x, y: p.y, maxRadius: (e.entityType == EntityType.robotBoss) ? 52.0 : 32.0, color: AppConstants.amberGold));
            p.life = 0;
            break;
          }
        }
      }

      if (p.life <= 0) _projectiles.removeAt(i);
    }

    // 7. Periodic Outbound Player Motion Broadcast to Cyan Gossip Relay (~10 Hz)
    _broadcastTimer += dt;
    if (_broadcastTimer >= 0.10) {
      _broadcastTimer = 0.0;
      final ws = widget.wsClient;
      if (ws != null && ws.currentStatus == WsConnectionStatus.connected) {
        final currentLon = worldToLon(_world.playerX) * 180.0 / math.pi;
        final currentLat = worldToLat(_world.playerY) * 180.0 / math.pi;
        ws.sendRaw(jsonEncode({
          'type': 'player_presence',
          'playerId': 'PLAYER-JULES-LOCAL',
          'callsign': 'Julian Vance [Lead]',
          'x': _world.playerX,
          'y': _world.playerY,
          'lat': currentLat,
          'lon': currentLon,
          'elementalHouse': 'Radiance',
          'paladinRank': 'Ascendant',
          'level': 65,
        }));
      }
    }

    setState(() {});
  }

  @override
  void dispose() {
    _wsSub?.cancel();
    _ticker.dispose();
    _focusNode.dispose();
    _combat.dispose();
    _tileManager.removeListener(_onTileLoaded);
    super.dispose();
  }

  void _firePrimaryWeapon() {
    if (_cannonCooldown > 0) return;
    _cannonCooldown = 0.32;
    _muzzleFlashAnim = 1.0;
    _cyanBindings.triggerHapticFeedback();

    double angle = _world.playerFacing;
    if (currentSpectrum != ViewSpectrum.firstPersonFps) {
      final target = _world.bossRobot?.isDead == false ? _world.bossRobot : _world.getClosestHostile();
      if (target != null) {
        angle = math.atan2(target.y - _world.playerY, target.x - _world.playerX);
      }
    }

    const speed = 480.0;
    _projectiles.add(
      Projectile(
        x: _world.playerX,
        y: _world.playerY,
        vx: math.cos(angle) * speed,
        vy: math.sin(angle) * speed,
        color: AppConstants.cyanNeon,
      ),
    );
  }

  /// Keep the planetary globe camera locked 1:1 on the player's exact coordinates
  void _centerCameraOnPlayer() {
    _targetYaw = worldToLon(_world.playerX);
    _targetPitch = worldToLat(_world.playerY);
  }

  bool get _isNearHomeBase {
    final home = _teamWorld.homeNode;
    if (!home.isDeployed) return false;
    final dist = math.sqrt(math.pow(_world.playerX - home.x, 2) + math.pow(_world.playerY - home.y, 2));
    return dist < 140.0;
  }

  void _relocateHomeBaseToPlayer() {
    // The home castle is bound to the knight's Cyan node and is never
    // relocated. New ground is gained by establishing territory in person.
    if (_teamWorld.homeNode.isDeployed) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Your castle is bound to your Cyan node. Travel there to establish territory instead.'),
        ),
      );
      return;
    }
    setState(() {
      _teamWorld.deployHomeNodeAt(
        _world.playerX,
        _world.playerY,
        "Cyan Sanctuary Citadel",
      );
      _cameraDistance = _clampZoom(140.0);
      _centerCameraOnPlayer();
    });
  }

  /// Focuses the camera on the home castle. Does NOT teleport the knight:
  /// getting home takes real-world travel time.
  void _rallyToHomeBase() {
    if (!_teamWorld.homeNode.isDeployed) return;
    setState(() {
      _targetYaw = worldToLon(_teamWorld.homeNode.x);
      _targetPitch = worldToLat(_teamWorld.homeNode.y);
      _cameraDistance = _clampZoom(140.0);
    });
  }

  void _toggleFpsView() {
    setViewSpectrum(currentSpectrum == ViewSpectrum.firstPersonFps
        ? ViewSpectrum.commandRts
        : ViewSpectrum.firstPersonFps);
  }

  void _handleKeyEvent(KeyEvent event) {
    if (event is KeyDownEvent || event is KeyRepeatEvent) {
      _pressedKeys.add(event.logicalKey);
    }
    if (event is KeyDownEvent) {
      if (event.logicalKey == LogicalKeyboardKey.space) {
        _firePrimaryWeapon();
      } else if (event.logicalKey == LogicalKeyboardKey.keyF) {
        _toggleFpsView();
      } else if (event.logicalKey == LogicalKeyboardKey.keyE) {
        _rallyToHomeBase();
      } else if (event.logicalKey == LogicalKeyboardKey.keyB) {
        setState(() => _showBuildingDeck = !_showBuildingDeck);
      } else if (event.logicalKey == LogicalKeyboardKey.keyT) {
        setState(() => _showTabletDeck = !_showTabletDeck);
      } else if (event.logicalKey == LogicalKeyboardKey.tab) {
        setState(() => _showCncSidebar = !_showCncSidebar);
      } else if (event.logicalKey == LogicalKeyboardKey.keyV) {
        setState(() => _showTacticalHud = !_showTacticalHud);
      } else if (event.logicalKey == LogicalKeyboardKey.keyM) {
        setState(() => _enable3dModels = !_enable3dModels);
      } else if (event.logicalKey == LogicalKeyboardKey.digit1) {
        _triggerDragonPalm();
      } else if (event.logicalKey == LogicalKeyboardKey.digit2) {
        _triggerGaleSweep();
      } else if (event.logicalKey == LogicalKeyboardKey.digit3) {
        _triggerChiBurst();
      }
    } else if (event is KeyUpEvent) {
      _pressedKeys.remove(event.logicalKey);
    }
  }

  void _triggerDragonPalm() {
    _slashAnim = 1.0;
    _cyanBindings.triggerHapticFeedback();
    _combat.executeDragonPalm((dmg, isCrit) {
      final target = _world.bossRobot?.isDead == false ? _world.bossRobot : _world.getClosestHostile();
      if (target != null) {
        target.hp -= dmg;
        _combat.spawnDamageText(target.x, target.y - 30, dmg, isCrit);
      }
    });
  }

  void _triggerGaleSweep() {
    _slashAnim = 1.0;
    _cyanBindings.triggerHapticFeedback();
    _combat.executeGaleSweep((dmg, isCrit) {
      final target = _world.bossRobot?.isDead == false ? _world.bossRobot : _world.getClosestHostile();
      if (target != null) {
        target.hp -= dmg;
        _combat.spawnDamageText(target.x, target.y - 30, dmg, isCrit);
      }
    });
  }

  void _triggerChiBurst() {
    _slashAnim = 1.0;
    _cyanBindings.triggerHapticFeedback();
    _combat.executeChiBurst((dmg, isCrit) {
      final target = _world.bossRobot?.isDead == false ? _world.bossRobot : _world.getClosestHostile();
      if (target != null) {
        target.hp -= dmg;
        _combat.spawnDamageText(target.x, target.y - 30, dmg, isCrit);
      }
    });
  }

  TelemetrySnapshot _buildTelemetrySnapshot() {
    final blips = <RadarBlipData>[];
    final boss = _world.bossRobot;
    if (boss != null && !boss.isDead) {
      blips.add(RadarBlipData(
        entityId: boss.id.hashCode,
        relativeX: boss.x - _world.playerX,
        relativeZ: boss.y - _world.playerY,
        altitudeOffset: 0.0,
        isHostile: true,
        blipType: 1,
      ));
    }
    for (final tm in _teamWorld.teammates) {
      blips.add(RadarBlipData(
        entityId: tm.callsign.hashCode,
        relativeX: tm.x - _world.playerX,
        relativeZ: tm.y - _world.playerY,
        altitudeOffset: 0.0,
        isHostile: false,
        blipType: 2,
      ));
    }
    for (final e in _world.entities.take(16)) {
      if (e.isDead || e.entityType == EntityType.robotBoss) continue;
      blips.add(RadarBlipData(
        entityId: e.id.hashCode,
        relativeX: e.x - _world.playerX,
        relativeZ: e.y - _world.playerY,
        altitudeOffset: 0.0,
        isHostile: e.isHostile,
        blipType: 0,
      ));
    }

    return TelemetrySnapshot(
      frameIndex: DateTime.now().millisecondsSinceEpoch ~/ 16,
      timestampUs: DateTime.now().microsecondsSinceEpoch,
      playerHealth: _combat.currentHp.toDouble(),
      playerMaxHealth: _combat.maxHp.toDouble(),
      playerShield: _combat.currentQi,
      playerMaxShield: _combat.maxQi,
      playerEnergy: _combat.currentQi,
      playerMaxEnergy: _combat.maxQi,
      heatLevel: (_cannonCooldown > 0 ? 50 : 0),
      radarBlips: blips,
    );
  }

  SanitizedUiSnapshot _buildUiSnapshot() {
    final headingDeg = (_world.playerFacing * 180.0 / math.pi) % 360.0;
    final boss = _world.bossRobot;
    final hasLock = boss != null && !boss.isDead;
    double distToTarget = 0.0;
    if (hasLock) {
      distToTarget = math.sqrt(
        math.pow(boss.x - _world.playerX, 2) + math.pow(boss.y - _world.playerY, 2),
      );
    }

    return SanitizedUiSnapshot(
      compassHeadingDegrees: headingDeg < 0 ? headingDeg + 360.0 : headingDeg,
      speedKmh: _combat.isDashing ? 210.0 : 95.0,
      altitudeMeters: _cameraDistance,
      currentAmmo: _combat.currentQi.toInt(),
      reserveAmmo: _combat.maxQi.toInt(),
      weaponHeatPercentage: (_cannonCooldown / 0.32).clamp(0.0, 1.0),
      targetLocked: hasLock,
      targetLeadX: hasLock ? ((boss.x - _world.playerX) * 0.005).clamp(-0.4, 0.4) : 0.0,
      targetLeadY: hasLock ? ((boss.y - _world.playerY) * 0.005).clamp(-0.4, 0.4) : 0.0,
      activeQuestDistance: distToTarget,
    );
  }

  @override
  Widget build(BuildContext context) {
    final boss = _world.bossRobot;
    final spectrum = currentSpectrum;

    return KeyboardListener(
      focusNode: _focusNode,
      autofocus: true,
      onKeyEvent: _handleKeyEvent,
      child: Listener(
        // Seamless Mouse Wheel Zoom:
        // Scroll UP (scrollDelta.dy < 0) = Zoom IN (decrease _cameraDistance)
        // Scroll DOWN (scrollDelta.dy > 0) = Zoom OUT (increase _cameraDistance)
        onPointerSignal: (pointerSignal) {
          if (pointerSignal is PointerScrollEvent) {
            setState(() {
              // Smooth exponential scroll zoom:
              // Scrolling up (negative dy) zooms IN (smaller cameraDistance down to 1.8m eye level)
              // Scrolling down (positive dy) zooms OUT (larger cameraDistance up to 1500m deep space)
              final scrollFactor = pointerSignal.scrollDelta.dy > 0 ? 1.10 : (1.0 / 1.10);
              _cameraDistance = _clampZoom(_cameraDistance * scrollFactor);
            });
          }
        },
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTapDown: (_) {
            if (!_focusNode.hasFocus) {
              _focusNode.requestFocus();
            }
          },
          onScaleStart: (details) {
            if (!_focusNode.hasFocus) {
              _focusNode.requestFocus();
            }
            _isDragging = true;
            _baseDistanceOnScaleStart = _cameraDistance;
            // Two fingers for box selecting units in Command RTS mode
            if (spectrum == ViewSpectrum.commandRts && details.pointerCount >= 2) {
              _selectionStart = details.localFocalPoint;
              _selectionCurrent = details.localFocalPoint;
            } else {
              _selectionStart = null;
              _selectionCurrent = null;
            }
          },
          onScaleUpdate: (details) {
            if (!_isDragging) return;
            final delta = details.focalPointDelta;

            setState(() {
              // In Command RTS mode with two fingers, perform two-finger box selection
              if (spectrum == ViewSpectrum.commandRts && details.pointerCount >= 2) {
                _selectionStart ??= details.localFocalPoint;
                _selectionCurrent = details.localFocalPoint;
                // If fingers move significantly, selection box stretches across points
              } else if (details.scale != 1.0 && details.pointerCount >= 2) {
                // Responsive pinch zoom when not selecting or in other modes
                _cameraDistance = _clampZoom(_baseDistanceOnScaleStart / details.scale);
              }

              // 2. Pan / Drag (Supports seamless one-finger globe rotation and navigation)
              if (delta != Offset.zero) {
                if (spectrum == ViewSpectrum.firstPersonFps) {
                  // Dragging right = turn right (+), dragging left = turn left (-)
                  _world.playerFacing += delta.dx * 0.0045;
                  _fpsPitch = (_fpsPitch - delta.dy * 0.0045).clamp(-0.65, 0.65);
                } else if (spectrum == ViewSpectrum.globeRadar) {
                  // Direct 1-finger planetary globe manipulation:
                  // Dragging right pulls the globe surface rightward (-targetYaw)
                  // Dragging down pulls the northern surface downward (+targetPitch)
                  final globeSens = 0.0055 * (_cameraDistance / 180.0).clamp(0.4, 2.5);
                  _targetYaw -= delta.dx * globeSens;
                  _targetPitch = (_targetPitch + delta.dy * globeSens).clamp(-math.pi * 0.485, math.pi * 0.485);
                  _globeYaw = _targetYaw;
                  _globePitch = _targetPitch;
                } else {
                  // Command RTS view:
                  // When two fingers are down, we are in two-finger box selection mode
                  if (_selectionStart != null && details.pointerCount >= 2) {
                    _selectionCurrent = details.localFocalPoint;
                  } else if (details.pointerCount == 1) {
                    // One finger in Command RTS:
                    // If camera distance is in orbital or regional overview (> 35.0), allow one-finger globe rotation as well
                    if (_cameraDistance >= 35.0) {
                      final globeSens = 0.0055 * (_cameraDistance / 180.0).clamp(0.4, 2.5);
                      _targetYaw -= delta.dx * globeSens;
                      _targetPitch = (_targetPitch + delta.dy * globeSens).clamp(-math.pi * 0.485, math.pi * 0.485);
                      _globeYaw = _targetYaw;
                      _globePitch = _targetPitch;
                    } else {
                      // Street/tactical ground scale RTS pan
                      final zoom = (260.0 / _cameraDistance.clamp(1.8, 1500.0)) * 1.6;
                      _world.playerX -= delta.dx / zoom;
                      _world.playerY += delta.dy / zoom;
                      _centerCameraOnPlayer();
                    }
                  }
                }
              }
            });
          },
          onScaleEnd: (_) {
            _isDragging = false;
            final start = _selectionStart;
            final current = _selectionCurrent;
            if (start != null && current != null) {
              final size = MediaQuery.of(context).size;
              // Check if box has meaningful size (at least 8px drag)
              final dx = (current.dx - start.dx).abs();
              final dy = (current.dy - start.dy).abs();
              if (dx > 8 || dy > 8) {
                final selectRect = Rect.fromPoints(start, current);
                setState(() {
                  _world.selectedUnitIds.clear();
                  for (final u in _world.entities) {
                    if (u.entityType == EntityType.armyUnit) {
                      final uPos = _screenPosForWorld(u.x, u.y, size);
                      final inside = selectRect.contains(uPos);
                      u.isSelected = inside;
                      if (inside) {
                        _world.selectedUnitIds.add(u.id);
                      }
                    }
                  }
                });
              }
              setState(() {
                _selectionStart = null;
                _selectionCurrent = null;
              });
            }
          },
          onTapUp: (details) {
            final pStructure = _pendingStructureType;
            final pUnit = _pendingUnitType;
            if (pStructure != null || pUnit != null) {
              final clickTarget = _screenToWorld(details.localPosition, MediaQuery.of(context).size);
              if (clickTarget != null) {
                setState(() {
                  if (pStructure != null) {
                    _idleEngine.cyanEnergy -= _pendingStructureCost;
                    _idleEngine.purchaseStructure(pStructure, _teamWorld, clickTarget.dx, clickTarget.dy);
                    _pendingStructureType = null;
                    _pendingStructureName = null;
                  } else if (pUnit != null) {
                    _idleEngine.cyanEnergy -= _pendingUnitCost;
                    _world.spawnArmyUnitAt(pUnit, clickTarget.dx, clickTarget.dy);
                    _pendingUnitType = null;
                    _pendingUnitName = null;
                  }
                });
              }
              return;
            }
            if (currentSpectrum == ViewSpectrum.globeRadar) {
              _handleGlobeClick(details.localPosition, MediaQuery.of(context).size);
            }
          },
          onSecondaryTapDown: (details) {
            // Right Click / Tap: Issue Move / Attack order with real-time transit & terrain verification
            final clickTarget = _screenToWorld(details.localPosition, MediaQuery.of(context).size);
            if (clickTarget != null) {
              final targetLonDeg = worldToLon(clickTarget.dx) * 180.0 / math.pi;
              final targetLatDeg = worldToLat(clickTarget.dy) * 180.0 / math.pi;
              final targetGeo = GeoPoint(targetLatDeg, targetLonDeg);

              setState(() {
                if (_world.selectedUnitIds.isNotEmpty) {
                  _world.orderSelectedUnits(clickTarget.dx, clickTarget.dy);
                } else if (currentSpectrum == ViewSpectrum.commandRts) {
                  // Direct command transit for Julian / Knight Commander
                  final currentLonDeg = worldToLon(_world.playerX) * 180.0 / math.pi;
                  final currentLatDeg = worldToLat(_world.playerY) * 180.0 / math.pi;
                  final currentGeo = GeoPoint(currentLatDeg, currentLonDeg);

                  final move = Movement(
                    unitId: 'commander_jules',
                    origin: currentGeo,
                    destination: targetGeo,
                    departUtc: DateTime.now().toUtc(),
                    mode: TravelMode.walker,
                  );

                  if (move.isRouteValid(_terrainProbe)) {
                    _activeKnightMovement = move;
                    _knightWorld.movements['commander_jules'] = move;
                    ScaffoldMessenger.of(context).showSnackBar(
                      SnackBar(
                        backgroundColor: const Color(0xFF06152B),
                        duration: const Duration(seconds: 2),
                        content: Text(
                          "★ MARCH ORDER CONFIRMED: ${move.distanceKm.toStringAsFixed(1)} km | ETA: ${move.duration.inMinutes} min [${move.mode.name.toUpperCase()}]",
                          style: const TextStyle(color: AppConstants.cyanNeon, fontSize: 11, fontWeight: FontWeight.bold),
                        ),
                      ),
                    );
                  } else {
                    ScaffoldMessenger.of(context).showSnackBar(
                      const SnackBar(
                        backgroundColor: Color(0xFF2B0A06),
                        duration: Duration(seconds: 3),
                        content: Text(
                          "⚠ TERRAIN BLOCKED: Land walkers cannot traverse open ocean! Deploy a boat or sky-barge.",
                          style: TextStyle(color: AppConstants.magentaNeon, fontSize: 11, fontWeight: FontWeight.bold),
                        ),
                      ),
                    );
                  }
                }
              });
            }
          },
          child: Container(
            color: const Color(0xFF030712), // Deep cosmic void
            child: _showTacticalHud
                ? CyanTacticalHud(
                    child: _buildViewportStack(context, spectrum, boss),
                  )
                : _buildViewportStack(context, spectrum, boss),
          ),
        ),
      ),
    );
  }

  Widget _buildViewportStack(BuildContext context, ViewSpectrum spectrum, WorldEntity? boss) {
    return Stack(
      children: [
        // 0. Fluoridian High-Resolution Vector Tile Globe (Directly integrated into main viewport)
        if (spectrum != ViewSpectrum.firstPersonFps)
          Positioned.fill(
            child: IgnorePointer(
              child: FluoridianVectorGlobe(
                initialLat: _baseLat * 180.0 / math.pi,
                initialLon: _baseLon * 180.0 / math.pi,
                initialZoom: (_cameraDistance > 220) ? 2.5 : 8.0,
              ),
            ),
          ),

        // 1. Primary Full-Fidelity Custom Render Viewport
        Positioned.fill(
          child: CustomPaint(
            painter: _SeraphimWorldPainter(
              spectrum: spectrum,
              cameraDistance: _cameraDistance,
              yaw: _globeYaw,
              pitch: _globePitch,
              fpsPitch: _fpsPitch,
              slashAnim: _slashAnim,
              muzzleFlashAnim: _muzzleFlashAnim,
              walkBobTimer: _walkBobTimer,
              world: _world,
              teamWorld: _teamWorld,
              combat: _combat,
              projectiles: _projectiles,
              explosions: _explosions,
              orbitalSatellites: _orbitalSatellites,
              tileManager: _tileManager,
              baseLat: _baseLat,
              baseLon: _baseLon,
              liveFlights: _liveFlights,
              mecha0BossMesh: _enable3dModels ? _mecha0BossMesh : null,
              mecha1Mesh: _enable3dModels ? _mecha1Mesh : null,
              mecha5Mesh: _enable3dModels ? _mecha5Mesh : null,
              katanaMesh: _enable3dModels ? _katanaMesh : null,
              cityMesh: _enable3dModels ? _cityMesh : null,
              hovercarMesh: _enable3dModels ? _hovercarMesh : null,
              turretMesh: _enable3dModels ? _turretMesh : null,
              pylonMesh: _enable3dModels ? _pylonMesh : null,
              sentinelMesh: _enable3dModels ? _sentinelMesh : null,
              selectionStart: _selectionStart,
              selectionCurrent: _selectionCurrent,
            ),
          ),
        ),

        // 1.2. 2D CRT Phosphor Scanlines Overlay (Retaining fluoderpod strictly for 2D UI)
        const Positioned.fill(
          child: IgnorePointer(
            child: CrtPhosphorScanlines(
              scanlineSpacing: 3.5,
              scanlineOpacity: 0.12,
              phosphorColor: AppConstants.cyanNeon,
            ),
          ),
        ),

        // 1.5. Fluorite Native Procedural Tactical HUD & Battle Visor Overlay
        if (_showTacticalHud)
          Positioned.fill(
            child: IgnorePointer(
              child: TacticalHudOverlay(
                telemetry: _buildTelemetrySnapshot(),
                uiState: _buildUiSnapshot(),
                filterMode: spectrum == ViewSpectrum.firstPersonFps
                    ? VisorFilterMode.normal
                    : VisorFilterMode.tacticalArOverlay,
              ),
            ),
          ),

        // 2. 12-Foot Boss Robot Health Bar
        if (boss != null && !boss.isDead)
          Positioned(
            top: 14,
            left: 60,
            right: 60,
            child: Center(
              child: Container(
                constraints: const BoxConstraints(maxWidth: 580),
                padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.85),
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: Colors.redAccent, width: 1.5),
                  boxShadow: [
                    BoxShadow(color: Colors.redAccent.withValues(alpha: 0.3), blurRadius: 10),
                  ],
                ),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Expanded(
                          child: Row(
                            children: [
                              const Icon(Icons.warning, color: Colors.redAccent, size: 16),
                              const SizedBox(width: 6),
                              Expanded(
                                child: Text(
                                  boss.name,
                                  overflow: TextOverflow.ellipsis,
                                  style: const TextStyle(color: Colors.redAccent, fontSize: 11, fontWeight: FontWeight.w900, letterSpacing: 1.1),
                                ),
                              ),
                            ],
                          ),
                        ),
                        const SizedBox(width: 8),
                        Text(
                          "${boss.hp} / ${boss.maxHp} HP",
                          style: const TextStyle(color: Colors.white, fontSize: 10, fontWeight: FontWeight.bold),
                        ),
                      ],
                    ),
                    const SizedBox(height: 5),
                    LinearProgressIndicator(
                      value: (boss.hp / boss.maxHp).clamp(0.0, 1.0),
                      backgroundColor: Colors.white12,
                      valueColor: const AlwaysStoppedAnimation<Color>(Colors.redAccent),
                      minHeight: 6,
                    ),
                  ],
                ),
              ),
            ),
          ),

        // 3. Top Mode & Altitude Spectrum Ribbon (Movable when touched & held)
        Positioned(
          top: _topRibbonOffset.dy,
          left: _topRibbonOffset.dx,
          child: GestureDetector(
            onPanUpdate: (details) {
              setState(() {
                _topRibbonOffset += details.delta;
              });
            },
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
              decoration: BoxDecoration(
                color: Colors.black.withValues(alpha: 0.85),
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.5)),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  _buildModeChip("🛰 GLOBE RADAR", ViewSpectrum.globeRadar),
                  const SizedBox(width: 6),
                  _buildModeChip("🏰 COMMAND", ViewSpectrum.commandRts),
                  const SizedBox(width: 6),
                  _buildModeChip("⚔ KNIGHT FPS", ViewSpectrum.firstPersonFps),
                  if (_assetsLoaded) ...[
                    const SizedBox(width: 8),
                    InkWell(
                      onTap: () => setState(() => _enable3dModels = !_enable3dModels),
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                        decoration: BoxDecoration(
                          color: _enable3dModels
                              ? AppConstants.emeraldNeon.withValues(alpha: 0.22)
                              : Colors.white10,
                          borderRadius: BorderRadius.circular(4),
                          border: Border.all(
                            color: _enable3dModels ? AppConstants.emeraldNeon : Colors.white24,
                            width: 0.8,
                          ),
                        ),
                        child: Text(
                          _enable3dModels
                              ? "★ 3D GLB: 60FPS [M]"
                              : "⚡ 3D VECTOR [M]",
                          style: TextStyle(
                            color: _enable3dModels ? AppConstants.emeraldNeon : Colors.white70,
                            fontSize: 8,
                            fontWeight: FontWeight.w900,
                          ),
                        ),
                      ),
                    ),
                  ],
                  const SizedBox(width: 8),
                  Material(
                    color: Colors.transparent,
                    child: InkWell(
                      borderRadius: BorderRadius.circular(4),
                      onTap: () {
                        setState(() {
                          _tileManager.cycleTileSource();
                        });
                      },
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                        decoration: BoxDecoration(
                          color: _tileManager.tileStreamingEnabled
                              ? AppConstants.cyanNeon.withValues(alpha: 0.28)
                              : Colors.white10,
                          borderRadius: BorderRadius.circular(4),
                          border: Border.all(
                            color: _tileManager.tileStreamingEnabled ? AppConstants.cyanNeon : Colors.white24,
                            width: 1.0,
                          ),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Icon(
                              Icons.map,
                              color: _tileManager.tileStreamingEnabled ? AppConstants.cyanNeon : Colors.white38,
                              size: 13,
                            ),
                            const SizedBox(width: 5),
                            Text(
                              "TILES: ${_tileManager.activeSource.name.toUpperCase()} [${_tileManager.cachedTileCount}]",
                              style: TextStyle(
                                color: _tileManager.tileStreamingEnabled ? Colors.white : Colors.white70,
                                fontSize: 9,
                                fontWeight: FontWeight.w900,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    decoration: BoxDecoration(
                      color: Colors.black45,
                      borderRadius: BorderRadius.circular(4),
                      border: Border.all(color: Colors.white12, width: 0.8),
                    ),
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        const Icon(Icons.location_on, color: AppConstants.amberGold, size: 10),
                        const SizedBox(width: 3),
                        Text(
                          "${_liveTemperature.toStringAsFixed(0)}°C 💨 ${_liveWindSpeed.toStringAsFixed(0)}km/h | ☁ ${(_liveCloudCoverage * 100).toInt()}% W:$_liveWeatherCode | ${_gpsLocationLabel.split(':').last.replaceAll('★', '').trim()}",
                          style: const TextStyle(color: Colors.white70, fontSize: 8, fontWeight: FontWeight.bold),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),

        // 4. Orbit View Quick-Rotate Control Bar (Movable when touched & held)
        if (spectrum == ViewSpectrum.globeRadar)
          Positioned(
            top: _orbitBarOffset.dy,
            right: _orbitBarOffset.dx,
            child: GestureDetector(
              onPanUpdate: (details) {
                setState(() {
                  _orbitBarOffset += Offset(-details.delta.dx, details.delta.dy);
                });
              },
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.85),
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.4)),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    _buildGlobeToolBtn(Icons.add_location_alt, "SET GPS", _showLocationPickerDialog),
                    _buildGlobeToolBtn(Icons.my_location, "RESET TO BASE", _centerCameraOnPlayer),
                    _buildGlobeToolBtn(Icons.map, "TILES: ${_tileManager.activeSource.name.toUpperCase()}", () => setState(() => _tileManager.cycleTileSource())),
                    _buildGlobeToolBtn(Icons.rotate_left, "WEST", () => setState(() => _targetYaw -= 0.6)),
                    _buildGlobeToolBtn(Icons.rotate_right, "EAST", () => setState(() => _targetYaw += 0.6)),
                    _buildGlobeToolBtn(Icons.arrow_upward, "NORTH", () => setState(() => _targetPitch = (_targetPitch + 0.4).clamp(-math.pi * 0.485, math.pi * 0.485))),
                    _buildGlobeToolBtn(Icons.arrow_downward, "SOUTH", () => setState(() => _targetPitch = (_targetPitch - 0.4).clamp(-math.pi * 0.485, math.pi * 0.485))),
                    const SizedBox(width: 6),
                    InkWell(
                      onTap: () => setState(() => _autoOrbitGlobe = !_autoOrbitGlobe),
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
                        decoration: BoxDecoration(
                          color: _autoOrbitGlobe ? AppConstants.cyanNeon.withValues(alpha: 0.25) : Colors.white10,
                          borderRadius: BorderRadius.circular(4),
                          border: Border.all(color: _autoOrbitGlobe ? AppConstants.cyanNeon : Colors.white24),
                        ),
                        child: Text(
                          _autoOrbitGlobe ? "SPIN: ON" : "SPIN: OFF",
                          style: TextStyle(color: _autoOrbitGlobe ? AppConstants.cyanNeon : Colors.white70, fontSize: 9, fontWeight: FontWeight.bold),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),

        // 5. Seamless Zoom Altitude Slider (Movable when touched & held)
        Positioned(
          right: _zoomBarOffset.dx,
          top: _zoomBarOffset.dy,
          bottom: 120,
          child: GestureDetector(
            onPanUpdate: (details) {
              setState(() {
                _zoomBarOffset += Offset(-details.delta.dx, details.delta.dy);
              });
            },
            child: Container(
              padding: const EdgeInsets.symmetric(vertical: 8, horizontal: 4),
              decoration: BoxDecoration(
                color: Colors.black.withValues(alpha: 0.82),
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.4)),
              ),
              child: Column(
                children: [
                  const Icon(Icons.zoom_in, color: AppConstants.cyanNeon, size: 16),
                  const RotatedBox(
                    quarterTurns: -1,
                    child: Text("ZOOM IN", style: TextStyle(color: AppConstants.cyanNeon, fontSize: 8, fontWeight: FontWeight.bold)),
                  ),
                  Expanded(
                    child: RotatedBox(
                      quarterTurns: -1,
                      child: Slider(
                        value: _getSliderValue(),
                        min: 0.0,
                        max: 1.0,
                        activeColor: AppConstants.cyanNeon,
                        inactiveColor: Colors.white24,
                        onChanged: _onSliderChanged,
                      ),
                    ),
                  ),
                  const RotatedBox(
                    quarterTurns: -1,
                    child: Text("GLOBE", style: TextStyle(color: AppConstants.amberGold, fontSize: 8, fontWeight: FontWeight.bold)),
                  ),
                  InkWell(
                    onTap: _toggleFpsView,
                    child: Icon(
                      spectrum == ViewSpectrum.firstPersonFps ? Icons.videocam : Icons.public,
                      color: AppConstants.amberGold,
                      size: 16,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),

        // 6. C&C Tactical Army & Citadel Command Bar (Movable when touched & held)
        if (_showCncSidebar && spectrum == ViewSpectrum.commandRts)
          Positioned(
            right: _cncSidebarOffset.dx,
            top: _cncSidebarOffset.dy,
            bottom: 16,
            width: 210,
            child: GestureDetector(
              onPanUpdate: (details) {
                setState(() {
                  _cncSidebarOffset += Offset(-details.delta.dx, details.delta.dy);
                });
              },
              child: Container(
                padding: const EdgeInsets.all(10),
                decoration: BoxDecoration(
                  gradient: LinearGradient(
                    begin: Alignment.topCenter,
                    end: Alignment.bottomCenter,
                    colors: [
                      const Color(0xFF091824).withValues(alpha: 0.95),
                      Colors.black.withValues(alpha: 0.95),
                    ],
                  ),
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.6), width: 1.5),
                  boxShadow: [
                    BoxShadow(color: AppConstants.cyanNeon.withValues(alpha: 0.2), blurRadius: 12),
                  ],
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        const Row(
                          children: [
                            Icon(Icons.shield, color: AppConstants.cyanNeon, size: 16),
                            SizedBox(width: 6),
                            Text(
                              "C&C COMMAND BAR",
                              style: TextStyle(color: AppConstants.cyanNeon, fontSize: 10, fontWeight: FontWeight.w900, letterSpacing: 1.0),
                            ),
                          ],
                        ),
                        InkWell(
                          onTap: () => setState(() => _showCncSidebar = false),
                          child: const Icon(Icons.close, color: Colors.white54, size: 16),
                        ),
                      ],
                    ),
                    const Divider(color: Colors.white24, height: 16),

                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text("ENERGY: ${_idleEngine.cyanEnergy.toInt()}", style: const TextStyle(color: AppConstants.cyanNeon, fontSize: 9, fontWeight: FontWeight.bold)),
                        Text("DARKSTEEL: ${_idleEngine.darksteelAlloy.toInt()}", style: const TextStyle(color: AppConstants.amberGold, fontSize: 9, fontWeight: FontWeight.bold)),
                      ],
                    ),
                    const SizedBox(height: 10),

                    const Text("BUILD STRIKE ARMY:", style: TextStyle(color: Colors.white70, fontSize: 9, fontWeight: FontWeight.bold)),
                    const SizedBox(height: 6),
                    _buildCncButton("Cyan Siege Tank", "tank", 140, Icons.directions_car),
                    _buildCncButton("Titan Mech Walker", "mech", 220, Icons.smart_toy),
                    _buildCncButton("Cyberbike Scout", "bike", 75, Icons.two_wheeler),
                    _buildCncButton("Ore Harvester", "harvester", 110, Icons.local_shipping),

                    const SizedBox(height: 10),
                    const Text("EXPAND HOME CITADEL:", style: TextStyle(color: Colors.white70, fontSize: 9, fontWeight: FontWeight.bold)),
                    const SizedBox(height: 6),
                    _buildStructureButton("Energy Pylon", StructureType.quantumEnergyPylon, 90),
                    _buildStructureButton("Extraction Rig", StructureType.darksteelExtractionRig, 150),
                    _buildStructureButton("Magitech Foundry", StructureType.automatedMagitechFoundry, 300),
                    _buildStructureButton("Rail Turret", StructureType.sentinelRailTurret, 180),

                    const Spacer(),
                    Row(
                      children: [
                        Expanded(
                          child: ElevatedButton.icon(
                            style: ElevatedButton.styleFrom(
                              backgroundColor: AppConstants.cyanNeon.withValues(alpha: 0.25),
                              side: const BorderSide(color: AppConstants.cyanNeon),
                              padding: const EdgeInsets.symmetric(vertical: 8),
                            ),
                            icon: const Icon(Icons.home_work, color: AppConstants.cyanNeon, size: 14),
                            label: Text(
                              _isNearHomeBase ? "AT BASE [E]" : "RALLY BASE [E]",
                              style: const TextStyle(color: Colors.white, fontSize: 8, fontWeight: FontWeight.bold),
                            ),
                            onPressed: _rallyToHomeBase,
                          ),
                        ),
                        const SizedBox(width: 4),
                        Expanded(
                          child: ElevatedButton.icon(
                            style: ElevatedButton.styleFrom(
                              backgroundColor: AppConstants.amberGold.withValues(alpha: 0.25),
                              side: const BorderSide(color: AppConstants.amberGold),
                              padding: const EdgeInsets.symmetric(vertical: 8),
                            ),
                            icon: const Icon(Icons.flag, color: AppConstants.amberGold, size: 14),
                            label: const Text(
                              "DEPLOY HERE",
                              style: TextStyle(color: Colors.white, fontSize: 8, fontWeight: FontWeight.bold),
                            ),
                            onPressed: _relocateHomeBaseToPlayer,
                          ),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ),
          ),

        // 7. Virtual D-Pad Avatar Movement Controls (Movable when touched & held)
        _buildVirtualDPad(),

        // 8. Glowing Plasma Cannon FIRE Button (Movable when touched & held)
        Positioned(
          bottom: _fireButtonOffset.dy,
          right: _fireButtonOffset.dx,
          child: GestureDetector(
            onPanUpdate: (details) {
              setState(() {
                _fireButtonOffset += Offset(-details.delta.dx, -details.delta.dy);
              });
            },
            child: InkWell(
              onTap: _firePrimaryWeapon,
              borderRadius: BorderRadius.circular(36),
              child: Container(
                width: 72,
                height: 72,
                decoration: BoxDecoration(
                  color: Colors.redAccent.withValues(alpha: 0.25),
                  shape: BoxShape.circle,
                  border: Border.all(color: Colors.redAccent, width: 2.5),
                  boxShadow: [
                    BoxShadow(
                      color: Colors.redAccent.withValues(alpha: 0.45),
                      blurRadius: 14,
                    ),
                  ],
                ),
                child: const Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Icon(Icons.local_fire_department, color: Colors.redAccent, size: 28),
                    Text(
                      "FIRE",
                      style: TextStyle(
                        color: Colors.white,
                        fontSize: 9,
                        fontWeight: FontWeight.w900,
                        letterSpacing: 1.0,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),

        // 9. Interactive Construction Placement Banner (When selecting location)
        if (_pendingStructureType != null || _pendingUnitType != null)
          Positioned(
            top: 70,
            left: 20,
            right: 20,
            child: Center(
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.90),
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(color: AppConstants.cyanNeon, width: 2.0),
                  boxShadow: [
                    BoxShadow(color: AppConstants.cyanNeon.withValues(alpha: 0.5), blurRadius: 14),
                  ],
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    const Icon(Icons.my_location, color: AppConstants.cyanNeon, size: 20),
                    const SizedBox(width: 10),
                    Text(
                      "TAP BATTLEFIELD TO PLACE ${_pendingStructureName ?? _pendingUnitName}",
                      style: const TextStyle(color: Colors.white, fontWeight: FontWeight.w900, fontSize: 11, letterSpacing: 1.0),
                    ),
                    const SizedBox(width: 14),
                    InkWell(
                      onTap: _cancelPlacementMode,
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                        decoration: BoxDecoration(
                          color: Colors.redAccent.withValues(alpha: 0.3),
                          borderRadius: BorderRadius.circular(4),
                          border: Border.all(color: Colors.redAccent),
                        ),
                        child: const Text("CANCEL", style: TextStyle(color: Colors.redAccent, fontSize: 10, fontWeight: FontWeight.bold)),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),

        // 10. Toggle C&C Sidebar & HUD Visor (when closed)
        if (!_showCncSidebar && spectrum == ViewSpectrum.commandRts)
          Positioned(
            right: 16,
            top: 16,
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                ElevatedButton.icon(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: Colors.black.withValues(alpha: 0.8),
                    side: const BorderSide(color: AppConstants.cyanNeon),
                  ),
                  icon: const Icon(Icons.view_sidebar, color: AppConstants.cyanNeon, size: 16),
                  label: const Text("C&C BAR [TAB]", style: TextStyle(color: Colors.white, fontSize: 10, fontWeight: FontWeight.bold)),
                  onPressed: () => setState(() => _showCncSidebar = true),
                ),
                const SizedBox(width: 8),
                ElevatedButton.icon(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: Colors.black.withValues(alpha: 0.8),
                    side: BorderSide(color: _showTacticalHud ? AppConstants.cyanNeon : Colors.white30),
                  ),
                  icon: Icon(Icons.view_in_ar, color: _showTacticalHud ? AppConstants.cyanNeon : Colors.white54, size: 16),
                  label: Text("FLUORITE HUD [V]: ${_showTacticalHud ? 'ON' : 'OFF'}", style: TextStyle(color: _showTacticalHud ? AppConstants.cyanNeon : Colors.white70, fontSize: 10, fontWeight: FontWeight.bold)),
                  onPressed: () => setState(() => _showTacticalHud = !_showTacticalHud),
                ),
                const SizedBox(width: 8),
                ElevatedButton.icon(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: Colors.black.withValues(alpha: 0.8),
                    side: BorderSide(color: _showTabletDeck ? AppConstants.cyanNeon : Colors.white30),
                  ),
                  icon: Icon(Icons.tablet_mac, color: _showTabletDeck ? AppConstants.cyanNeon : Colors.white54, size: 16),
                  label: Text("TABLET [T]: ${_showTabletDeck ? 'ON' : 'OFF'}", style: TextStyle(color: _showTabletDeck ? AppConstants.cyanNeon : Colors.white70, fontSize: 10, fontWeight: FontWeight.bold)),
                  onPressed: () => setState(() => _showTabletDeck = !_showTabletDeck),
                ),
              ],
            ),
          ),

        // 11. Continuous Building Overlay Deck
        if (_showBuildingDeck)
          Positioned(
            left: 10,
            right: 10,
            bottom: 12,
            child: ContinuousBuildingDeck(
              worldManager: _teamWorld,
              idleEngine: _idleEngine,
              playerX: _world.playerX,
              playerY: _world.playerY,
              onRallyToHomeNode: () {
                setState(() {
                  _world.playerX = _teamWorld.homeNode.x;
                  _world.playerY = _teamWorld.homeNode.y;
                  _showBuildingDeck = false;
                  _centerCameraOnPlayer();
                });
              },
              onClose: () => setState(() => _showBuildingDeck = false),
            ),
          ),

        // 12. Seraphim Tactical Tablet & Tabletop Deck Overlay
        if (_showTabletDeck)
          Positioned(
            left: 10,
            right: 10,
            bottom: 12,
            child: TacticalTabletDeck(
              playerEnergy: _idleEngine.cyanEnergy.clamp(0, 100).toInt(),
              onPlayCard: (card, roll, isCrit) {
                // If boss present, apply card damage/effects
                if (boss != null && !boss.isDead) {
                  final damageMultiplier = isCrit ? 2.5 : (roll >= 12 ? 1.0 : 0.4);
                  final netDamage = (card.damage * damageMultiplier).toInt();
                  if (netDamage > 0) {
                    setState(() {
                      boss.hp = (boss.hp - netDamage).clamp(0, boss.maxHp);
                      _combat.spawnDamageText(boss.x, boss.y - 30, netDamage, isCrit);
                    });
                  }
                }
              },
              onClose: () => setState(() => _showTabletDeck = false),
            ),
          ),
      ],
    );
  }

  Widget _buildVirtualDPad() {
    return Positioned(
      bottom: _dpadOffset.dy,
      left: _dpadOffset.dx,
      child: GestureDetector(
        onPanUpdate: (details) {
          setState(() {
            _dpadOffset += Offset(details.delta.dx, -details.delta.dy);
          });
        },
        child: Container(
          width: 120,
          height: 120,
          decoration: BoxDecoration(
            color: Colors.black.withValues(alpha: 0.65),
            shape: BoxShape.circle,
            border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.5), width: 1.5),
            boxShadow: [
              BoxShadow(color: AppConstants.cyanNeon.withValues(alpha: 0.2), blurRadius: 10),
            ],
          ),
          child: Stack(
            children: [
              Align(
                alignment: Alignment.topCenter,
                child: IconButton(
                  icon: const Icon(Icons.arrow_drop_up, color: AppConstants.cyanNeon, size: 30),
                  padding: EdgeInsets.zero,
                  constraints: const BoxConstraints(),
                  onPressed: () => _movePlayer(0, -14.0),
                ),
              ),
              Align(
                alignment: Alignment.bottomCenter,
                child: IconButton(
                  icon: const Icon(Icons.arrow_drop_down, color: AppConstants.cyanNeon, size: 30),
                  padding: EdgeInsets.zero,
                  constraints: const BoxConstraints(),
                  onPressed: () => _movePlayer(0, 14.0),
                ),
              ),
              Align(
                alignment: Alignment.centerLeft,
                child: IconButton(
                  icon: const Icon(Icons.arrow_left, color: AppConstants.cyanNeon, size: 30),
                  padding: EdgeInsets.zero,
                  constraints: const BoxConstraints(),
                  onPressed: () => _movePlayer(-14.0, 0),
                ),
              ),
              Align(
                alignment: Alignment.centerRight,
                child: IconButton(
                  icon: const Icon(Icons.arrow_right, color: AppConstants.cyanNeon, size: 30),
                  padding: EdgeInsets.zero,
                  constraints: const BoxConstraints(),
                  onPressed: () => _movePlayer(14.0, 0),
                ),
              ),
              Align(
                alignment: Alignment.center,
                child: Container(
                  width: 20,
                  height: 20,
                  decoration: BoxDecoration(
                    color: AppConstants.cyanNeon.withValues(alpha: 0.8),
                    shape: BoxShape.circle,
                    border: Border.all(color: Colors.white, width: 1.5),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildGlobeToolBtn(IconData icon, String label, VoidCallback onTap) {
    return Padding(
      padding: const EdgeInsets.only(right: 4),
      child: InkWell(
        onTap: onTap,
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
          decoration: BoxDecoration(
            color: Colors.white.withValues(alpha: 0.08),
            borderRadius: BorderRadius.circular(4),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(icon, size: 12, color: AppConstants.cyanNeon),
              const SizedBox(width: 3),
              Text(label, style: const TextStyle(color: Colors.white, fontSize: 8, fontWeight: FontWeight.bold)),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildCncButton(String name, String typeName, int cost, IconData icon) {
    final canAfford = _idleEngine.cyanEnergy >= cost;
    final isSelected = _pendingUnitType == typeName;
    return Padding(
      padding: const EdgeInsets.only(bottom: 5),
      child: InkWell(
        onTap: canAfford ? () => _selectUnitForPlacement(name, typeName, cost) : null,
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
          decoration: BoxDecoration(
            color: isSelected
                ? AppConstants.cyanNeon.withValues(alpha: 0.45)
                : canAfford
                    ? AppConstants.cyanNeon.withValues(alpha: 0.15)
                    : Colors.white.withValues(alpha: 0.04),
            borderRadius: BorderRadius.circular(6),
            border: Border.all(color: canAfford ? AppConstants.cyanNeon.withValues(alpha: 0.6) : Colors.white12),
          ),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Row(
                children: [
                  Icon(icon, size: 14, color: canAfford ? AppConstants.cyanNeon : Colors.white38),
                  const SizedBox(width: 6),
                  Text(name, style: TextStyle(color: canAfford ? Colors.white : Colors.white38, fontSize: 9, fontWeight: FontWeight.bold)),
                ],
              ),
              Text("$cost ⚡", style: TextStyle(color: canAfford ? AppConstants.cyanNeon : Colors.white24, fontSize: 8, fontWeight: FontWeight.bold)),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildStructureButton(String name, StructureType type, int cost) {
    final canAfford = _idleEngine.cyanEnergy >= cost;
    final isSelected = _pendingStructureType == type;
    return Padding(
      padding: const EdgeInsets.only(bottom: 5),
      child: InkWell(
        onTap: canAfford ? () => _selectStructureForPlacement(name, type, cost) : null,
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
          decoration: BoxDecoration(
            color: isSelected
                ? AppConstants.amberGold.withValues(alpha: 0.45)
                : canAfford
                    ? AppConstants.amberGold.withValues(alpha: 0.15)
                    : Colors.white.withValues(alpha: 0.04),
            borderRadius: BorderRadius.circular(6),
            border: Border.all(color: canAfford ? AppConstants.amberGold.withValues(alpha: 0.6) : Colors.white12),
          ),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Row(
                children: [
                  const Icon(Icons.apartment, size: 14, color: AppConstants.amberGold),
                  const SizedBox(width: 6),
                  Text(name, style: TextStyle(color: canAfford ? Colors.white : Colors.white38, fontSize: 9, fontWeight: FontWeight.bold)),
                ],
              ),
              Text("$cost ⚡", style: TextStyle(color: canAfford ? AppConstants.amberGold : Colors.white24, fontSize: 8, fontWeight: FontWeight.bold)),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildModeChip(String label, ViewSpectrum mode) {
    final isSelected = currentSpectrum == mode;
    return InkWell(
      onTap: () => setViewSpectrum(mode),
      borderRadius: BorderRadius.circular(4),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
        decoration: BoxDecoration(
          color: isSelected ? AppConstants.cyanNeon.withValues(alpha: 0.35) : Colors.white10,
          borderRadius: BorderRadius.circular(4),
          border: Border.all(
            color: isSelected ? AppConstants.cyanNeon : Colors.white24,
            width: 1.0,
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            color: isSelected ? Colors.white : Colors.white70,
            fontSize: 9,
            fontWeight: FontWeight.bold,
          ),
        ),
      ),
    );
  }

  double _getSliderValue() {
    final logMin = math.log(1.8);
    final logMax = math.log(1500.0);
    final currentLog = math.log(_cameraDistance.clamp(1.8, 1500.0));
    return (1.0 - (currentLog - logMin) / (logMax - logMin)).clamp(0.0, 1.0);
  }

  void _onSliderChanged(double val) {
    final logMin = math.log(1.8);
    final logMax = math.log(1500.0);
    final targetLog = logMax - val * (logMax - logMin);
    setState(() {
      _cameraDistance = _clampZoom(math.exp(targetLog));
    });
  }

  Offset? _screenToWorld(Offset screenPos, Size size) {
    final center = Offset(size.width / 2, size.height / 2);
    if (_cameraDistance <= globeTransitionDistance) {
      final zoom = (260.0 / _cameraDistance.clamp(1.8, 1500.0)) * 1.6;
      final dx = (screenPos.dx - center.dx) / zoom;
      final dy = -(screenPos.dy - center.dy) / zoom;
      return Offset(_world.playerX + dx, _world.playerY + dy);
    }
    final dx = screenPos.dx - center.dx;
    final dy = -(screenPos.dy - center.dy);
    return Offset(_world.playerX + dx, _world.playerY + dy);
  }

  Offset _screenPosForWorld(double wx, double wy, Size size) {
    final center = Offset(size.width / 2, size.height / 2);
    final zoom = (260.0 / _cameraDistance.clamp(1.8, 1500.0)) * 1.6;
    final sx = center.dx + (wx - _world.playerX) * zoom;
    final sy = center.dy - (wy - _world.playerY) * zoom;
    return Offset(sx, sy);
  }
}

/// Seraphim Unified World Painter
class _SeraphimWorldPainter extends CustomPainter {
  final ViewSpectrum spectrum;
  final double cameraDistance;
  final double yaw;
  final double pitch;
  final double fpsPitch;
  final double slashAnim;
  final double muzzleFlashAnim;
  final double walkBobTimer;

  final MmoWorldState world;
  final TeamWorldManager teamWorld;
  final MartialCombatEngine combat;
  final List<Projectile> projectiles;
  final List<Explosion> explosions;
  final OrbitalSatelliteManager orbitalSatellites;
  final MapTileManager tileManager;

  final double baseLat;
  final double baseLon;
  final List<WorldEntity> liveFlights;

  final Mesh3D? mecha0BossMesh;
  final Mesh3D? mecha1Mesh;
  final Mesh3D? mecha5Mesh;
  final Mesh3D? katanaMesh;
  final Mesh3D? cityMesh;
  final Mesh3D? hovercarMesh;
  final Mesh3D? turretMesh;
  final Mesh3D? pylonMesh;
  final Mesh3D? sentinelMesh;

  final Offset? selectionStart;
  final Offset? selectionCurrent;

  _SeraphimWorldPainter({
    required this.spectrum,
    required this.cameraDistance,
    required this.yaw,
    required this.pitch,
    required this.fpsPitch,
    required this.slashAnim,
    required this.muzzleFlashAnim,
    required this.walkBobTimer,
    required this.world,
    required this.teamWorld,
    required this.combat,
    required this.projectiles,
    required this.explosions,
    required this.orbitalSatellites,
    required this.tileManager,
    required this.baseLat,
    required this.baseLon,
    required this.liveFlights,
    this.mecha0BossMesh,
    this.mecha1Mesh,
    this.mecha5Mesh,
    this.katanaMesh,
    this.cityMesh,
    this.hovercarMesh,
    this.turretMesh,
    this.pylonMesh,
    this.sentinelMesh,
    this.selectionStart,
    this.selectionCurrent,
  });

  @override
  void paint(Canvas canvas, Size size) {
    if (cameraDistance <= 2.8) {
      _paintFirstPersonFpsView(canvas, size);
      return;
    }

    final center = Offset(size.width / 2, size.height / 2);
    final planetR = (math.min(size.width, size.height) * 0.45) * (260.0 / cameraDistance.clamp(1.8, 1500.0));

    // =========================================================================
    // --- 5-STAGE CONTINUOUS ZERO-CUT SPACE-TO-FIRST-PERSON PIPELINE ---
    // =========================================================================
    if (cameraDistance >= 45.0) {
      // Stage 1: Deep Orbit / Space (D >= 45.0)
      _paintStarfield(canvas, size);
      _paintEarthGlobeWithOceans(canvas, center, planetR);
      _paintEntities(canvas, center, planetR, size, forceTactical: false);
      _paintCombatEffects(canvas, center, planetR, forceTactical: false);
    } else if (cameraDistance >= 28.0) {
      // Stage 2: Atmospheric Re-Entry Blending Zone (28.0 <= D < 45.0)
      final tAtmo = ((45.0 - cameraDistance) / (45.0 - 28.0)).clamp(0.0, 1.0);

      // Base: High Orbit Globe & Orbit Markers
      _paintStarfield(canvas, size);
      _paintEarthGlobeWithOceans(canvas, center, planetR);
      _paintEntities(canvas, center, planetR, size, forceTactical: false);

      // Overlay: High-Resolution Tactical Surface blending in smoothly
      canvas.saveLayer(Rect.fromLTWH(0, 0, size.width, size.height), Paint()..color = Colors.white.withValues(alpha: tAtmo));
      _paintTacticalCoastalTerrain(canvas, size, center);
      _paintEntities(canvas, center, planetR, size, forceTactical: true);
      _paintCombatEffects(canvas, center, planetR, forceTactical: true);
      canvas.restore();

      // Atmospheric Re-Entry Piercing Cloud & Shockwave Layer
      _paintAtmosphericCloudDiveLayer(canvas, size, center, tAtmo);
    } else if (cameraDistance >= 14.0) {
      // Stage 3: Full Overhead Tactical RTS Reconnaissance (14.0 <= D < 28.0)
      _paintTacticalCoastalTerrain(canvas, size, center);
      _paintEntities(canvas, center, planetR, size, forceTactical: true);
      _paintCombatEffects(canvas, center, planetR, forceTactical: true);
    } else {
      // Stage 4: Seamless Orbital Dive into Jules Vance's Eyes (2.8 < D < 14.0)
      final tFps = ((14.0 - cameraDistance) / (14.0 - 2.8)).clamp(0.0, 1.0);

      // Base: Tactical Surface & Entities
      _paintTacticalCoastalTerrain(canvas, size, center);
      _paintEntities(canvas, center, planetR, size, forceTactical: true);
      _paintCombatEffects(canvas, center, planetR, forceTactical: true);

      // Blended First-Person Ground Perspective dissolving in
      canvas.saveLayer(Rect.fromLTWH(0, 0, size.width, size.height), Paint()..color = Colors.white.withValues(alpha: tFps));
      _paintFirstPersonFpsView(canvas, size);
      canvas.restore();

      // Supersonic Orbital Dive Wind Streaks & Speed Lines
      _paintOrbitalDiveWindStreaks(canvas, size, tFps);
    }

    // 4. Tactical RTS Selection Box (when elevated above ground level)
    if (cameraDistance > 4.0 && selectionStart != null && selectionCurrent != null) {
      _paintSelectionBox(canvas);
    }
  }

  void _paintOrbitalDiveWindStreaks(Canvas canvas, Size size, double tFps) {
    final cx = size.width / 2;
    final cy = size.height / 2;
    final streakAlpha = (math.sin(tFps * math.pi) * 0.75).clamp(0.0, 0.85);
    if (streakAlpha < 0.05) return;

    final streakPaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: streakAlpha)
      ..strokeWidth = 1.6
      ..style = PaintingStyle.stroke;

    final whiteStreakPaint = Paint()
      ..color = Colors.white.withValues(alpha: streakAlpha * 0.85)
      ..strokeWidth = 1.0
      ..style = PaintingStyle.stroke;

    final now = DateTime.now().millisecondsSinceEpoch / 1000.0;

    // 28 Radial Supersonic Hyperspace / Dive Streaks
    for (int i = 0; i < 28; i++) {
      final angle = (i * (math.pi * 2 / 28)) + (i * 0.17);
      final speedOffset = ((now * 3.5 + i * 0.4) % 1.0);
      final rMin = 40.0 + speedOffset * 180.0;
      final rMax = rMin + 45.0 + tFps * 70.0;

      final cosA = math.cos(angle);
      final sinA = math.sin(angle);

      final p1 = Offset(cx + cosA * rMin, cy + sinA * rMin);
      final p2 = Offset(cx + cosA * rMax, cy + sinA * rMax);

      canvas.drawLine(p1, p2, (i % 2 == 0) ? streakPaint : whiteStreakPaint);
    }

    // High-altitude shockwave condensation rings expanding outward
    final shockR = ((now * 2.2) % 1.0) * (math.max(size.width, size.height) * 0.55);
    final shockPaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: (streakAlpha * 0.45 * (1.0 - shockR / (math.max(size.width, size.height) * 0.55))).clamp(0.0, 1.0))
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2.0;
    canvas.drawCircle(Offset(cx, cy), shockR, shockPaint);

    // Dynamic Altitude HUD indicator during dive
    final altText = "▼ ORBITAL DESCENT: ${(cameraDistance * 12.0).toInt()}M // HUD DIVE LOCK ▼";
    _drawLabel(canvas, Offset(cx, cy - 80), altText, AppConstants.cyanNeon.withValues(alpha: streakAlpha));
  }

  void _paintAtmosphericCloudDiveLayer(Canvas canvas, Size size, Offset center, double tAtmo) {
    final cx = center.dx;
    final cy = center.dy;
    final intensity = (math.sin(tAtmo * math.pi) * 0.7).clamp(0.0, 0.7);
    if (intensity < 0.05) return;

    final now = DateTime.now().millisecondsSinceEpoch / 1000.0;

    // 1. Rayleigh Atmospheric Blue Condensation Vapor Veil
    final veilPaint = Paint()
      ..shader = RadialGradient(
        center: Alignment.center,
        radius: 0.9,
        colors: [
          const Color(0x0000C8FF),
          const Color(0x3300C8FF).withValues(alpha: intensity * 0.4),
          const Color(0x660A447A).withValues(alpha: intensity * 0.6),
          Colors.transparent,
        ],
        stops: const [0.0, 0.4, 0.8, 1.0],
      ).createShader(Rect.fromLTWH(0, 0, size.width, size.height));
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), veilPaint);

    // 2. High-Altitude Atmospheric Cloud Piercing Bands
    final cloudPaint = Paint()
      ..color = Colors.white.withValues(alpha: intensity * 0.35)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 3.5
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 8);

    for (int i = 0; i < 8; i++) {
      final yOffset = cy - 140.0 + i * 40.0 + math.sin(now * 1.5 + i) * 12.0;
      final p1 = Offset(cx - size.width * 0.45, yOffset);
      final p2 = Offset(cx + size.width * 0.45, yOffset + math.cos(now * 1.2 + i) * 18.0);
      canvas.drawLine(p1, p2, cloudPaint);
    }

    // 3. Stratospheric Re-entry Telemetry Readout
    final reEntryText = "⚡ ATMOSPHERIC ENTRY // ALTITUDE: ${(cameraDistance * 100.0).toInt()}KM // THERMAL SHIELD ACTIVE ⚡";
    _drawLabel(canvas, Offset(cx, cy - 120), reEntryText, AppConstants.amberGold.withValues(alpha: intensity));
  }

  void _paintSelectionBox(Canvas canvas) {
    final start = selectionStart;
    final current = selectionCurrent;
    if (start == null || current == null) return;
    final rect = Rect.fromPoints(start, current);
    final boxPaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.18)
      ..style = PaintingStyle.fill;
    final borderPaint = Paint()
      ..color = AppConstants.cyanNeon
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.2;
    canvas.drawRect(rect, boxPaint);
    canvas.drawRect(rect, borderPaint);
  }



  void _paintStarfield(Canvas canvas, Size size) {
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), Paint()..color = const Color(0xFF020611));
    final starPaint = Paint()..color = Colors.white;
    for (int i = 0; i < 90; i++) {
      final x = ((i * 157.3) % size.width);
      final y = ((i * 241.7) % size.height);
      final radius = (i % 3 == 0) ? 1.5 : 0.8;
      starPaint.color = (i % 5 == 0)
          ? AppConstants.cyanNeon.withValues(alpha: 0.8)
          : Colors.white.withValues(alpha: 0.6);
      canvas.drawCircle(Offset(x, y), radius, starPaint);
    }
  }

  // =========================================================================
  // --- 1. 1:1 SCALE AAA EARTH GLOBE WITH SAPPHIRE OCEANS & CONTINENTS ---
  // =========================================================================
  void _paintEarthGlobeWithOceans(Canvas canvas, Offset center, double R) {
    // 0. Physical Astronomy: Real-time UTC Subsolar Point
    final sun = AstronomyEngine.getSubsolarPoint();

    // A. Rayleigh Atmospheric Corona Scattering (Outer orbital limb glow)
    _paintRayleighAtmosphericCorona(canvas, center, R);

    // B. Clip all planetary sphere geometry directly to the Earth disc
    canvas.save();
    canvas.clipPath(Path()..addOval(Rect.fromCircle(center: center, radius: R)));

    // Sapphire Oceanic Planetary Sphere with 3D Spherical Normal Lighting
    final oceanPaint = Paint()
      ..shader = const RadialGradient(
        center: Alignment(-0.35, -0.35),
        colors: [
          Color(0xFF165B94), // Shallows & sunlit oceanic surface
          Color(0xFF0C3660), // Deep oceanic waters
          Color(0xFF041930), // Abyssal ocean trench
          Color(0xFF020914), // Unilluminated planetary limb
        ],
        stops: [0.0, 0.55, 0.85, 1.0],
      ).createShader(Rect.fromCircle(center: center, radius: R));
    canvas.drawCircle(center, R, oceanPaint);

    // Specular Sunlight Glint tracking real-time Sun vector
    final sunGlintPt = _projectSpherical(sun.lat, sun.lon, center, R);
    if (sunGlintPt.z > 0) {
      final glintPaint = Paint()
        ..shader = RadialGradient(
          colors: [
            Colors.white.withValues(alpha: 0.75),
            const Color(0xFF7DE9FF).withValues(alpha: 0.35),
            Colors.transparent,
          ],
          stops: const [0.0, 0.45, 1.0],
        ).createShader(Rect.fromCircle(center: Offset(sunGlintPt.x, sunGlintPt.y), radius: R * 0.35));
      canvas.drawCircle(Offset(sunGlintPt.x, sunGlintPt.y), R * 0.35, glintPaint);
    }

    // High-Resolution Fluonder Vector Map (Celestia-Punk Hologram)
    FluonderVectorRenderer(
      dataset: NaturalEarth110mData.dataset,
      style: const CelestiaPunkMapStyle(
        coastlineColor: AppConstants.cyanNeon,
        coastlineGlowColor: Color(0x6600FFFF),
        coastlineWidth: 1.4,
        landFillColor: Color(0x1800E5FF),
      ),
    ).render(
      canvas: canvas,
      center: center,
      radius: R,
      engine: FluonderEngine(
        initialCamera: FluonderCameraState(
          yawAngle: -yaw,
          pitchAngle: pitch,
        ),
      ),
    );

    // Solar Terminator / Night Shadow Mask
    _paintSolarTerminatorShadow(canvas, center, R, sun.lat, sun.lon);

    // Night-Side Glowing City Light Webs
    _paintNightCityLights(canvas, center, R, sun.lat, sun.lon);

    // Live OpenSky Commercial Flights Radar Tracks
    _paintLiveFlights(canvas, center, R);

    // Celestial Spherical Grid Lines (Latitude & Longitude Graticule)
    final gridPaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.12)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 0.8;

    for (int lat = -60; lat <= 60; lat += 30) {
      final radLat = lat * math.pi / 180.0;
      final path = Path();
      bool first = true;
      for (int lon = -180; lon <= 180; lon += 10) {
        final radLon = lon * math.pi / 180.0;
        final pt = _projectSpherical(radLat, radLon, center, R);
        if (pt.z >= 0) {
          if (first) {
            path.moveTo(pt.x, pt.y);
            first = false;
          } else {
            path.lineTo(pt.x, pt.y);
          }
        } else {
          first = true;
        }
      }
      canvas.drawPath(path, gridPaint);
    }

    canvas.restore();

    // Crisp Glowing Planetary Limb
    canvas.drawCircle(
      center,
      R,
      Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: 0.5)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.4,
    );

    // C. Forward Operating Bases & Inter-Continental Trade Corridors
    _paintForwardBasesAndCorridors(canvas, center, R);

    // D. Live 3D Orbital Satellites (Starlink, SpaceX, Seraphim Defense Relays)
    _paintOrbitalSatellites(canvas, center, R);

    // E. High-Orbit Team Citadel Beacon & Player Seraphim Marker on Globe
    final home = teamWorld.homeNode;
    final homeX = home.isDeployed ? home.x : 0.0;
    final homeY = home.isDeployed ? home.y : 0.0;
    final homePt = _worldToSpherical(homeX, homeY, center, R);
    if (homePt.z >= 0) {
      const domeR = 26.0;
      canvas.drawCircle(Offset(homePt.x, homePt.y), domeR, Paint()..color = AppConstants.cyanNeon.withValues(alpha: 0.15));
      canvas.drawCircle(
        Offset(homePt.x, homePt.y),
        domeR,
        Paint()
          ..color = AppConstants.cyanNeon
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.6,
      );

      canvas.drawCircle(Offset(homePt.x, homePt.y), 7, Paint()..color = AppConstants.cyanNeon);
      canvas.drawCircle(Offset(homePt.x, homePt.y), 3.5, Paint()..color = Colors.white);

      final pulseR = 12.0 + (DateTime.now().millisecondsSinceEpoch % 1200) / 1200.0 * 18.0;
      canvas.drawCircle(
        Offset(homePt.x, homePt.y),
        pulseR,
        Paint()
          ..color = AppConstants.cyanNeon.withValues(alpha: 0.4)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.0,
      );

      _drawLabel(canvas, Offset(homePt.x, homePt.y - domeR - 8), "★ CITADEL BASE: ${home.name} ★", AppConstants.cyanNeon);
    }

    // Commander Jules Player Beacon on Globe
    final playerPt = _worldToSpherical(world.playerX, world.playerY, center, R);
    if (playerPt.z >= 0) {
      canvas.drawCircle(
        Offset(playerPt.x, playerPt.y),
        10,
        Paint()..color = AppConstants.cyanNeon.withValues(alpha: 0.45)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 6),
      );
      canvas.drawCircle(Offset(playerPt.x, playerPt.y), 5, Paint()..color = AppConstants.cyanNeon);
      canvas.drawCircle(Offset(playerPt.x, playerPt.y), 2.5, Paint()..color = Colors.white);
      _drawLabel(canvas, Offset(playerPt.x, playerPt.y - 14), "COMMANDER JULES", Colors.white);
    }

    // 12-Foot Titan Boss Colossus Hazard Beacon on Globe
    final boss = world.bossRobot;
    if (boss != null && !boss.isDead) {
      final bossPt = _worldToSpherical(boss.x, boss.y, center, R);
      if (bossPt.z >= 0) {
        canvas.drawCircle(Offset(bossPt.x, bossPt.y), 6, Paint()..color = Colors.redAccent);
        _drawLabel(canvas, Offset(bossPt.x, bossPt.y - 12), "⚠ TITAN BOSS", Colors.redAccent);
      }
    }

    // Cyan Global Mesh Network Nodes & Primordial Titan Encounter Bosses
    for (final node in CyanGlobeOverview.allNodesWithTitans) {
      final radLat = node.latitude * math.pi / 180.0;
      final radLon = node.longitude * math.pi / 180.0;
      final pt = _projectSpherical(radLat, radLon, center, R);
      if (pt.z >= 0) {
        if (node.isTitan) {
          // Primordial Elemental Titan Hazard Beacon guarding ancestral habitat
          Color titanColor = Colors.deepPurple;
          if (node.titanElement == 'Flame') {
            titanColor = const Color(0xFFFF5722);
          } else if (node.titanElement == 'Tide') {
            titanColor = const Color(0xFF00E5FF);
          } else if (node.titanElement == 'Terra') {
            titanColor = const Color(0xFFFFC107);
          } else if (node.titanElement == 'Gale') {
            titanColor = const Color(0xFFFFEE58);
          }

          // Pulsing danger rings around Titan habitat
          canvas.drawCircle(Offset(pt.x, pt.y), 5.5, Paint()..color = titanColor);
          canvas.drawCircle(
            Offset(pt.x, pt.y),
            11.0,
            Paint()
              ..color = titanColor.withValues(alpha: 0.45)
              ..style = PaintingStyle.stroke
              ..strokeWidth = 1.5,
          );
          canvas.drawCircle(
            Offset(pt.x, pt.y),
            16.0,
            Paint()
              ..color = Colors.redAccent.withValues(alpha: 0.25)
              ..style = PaintingStyle.stroke
              ..strokeWidth = 1.0,
          );
          _drawLabel(
            canvas,
            Offset(pt.x, pt.y - 14),
            "⚠ ${node.popCultureName ?? node.name} [HABITAT: ${node.habitatName?.split('&').first.trim() ?? 'LAIR'}]",
            titanColor,
          );
        } else {
          final nodeColor = node.isHomebase ? AppConstants.cyanNeon : AppConstants.emeraldNeon;
          canvas.drawCircle(Offset(pt.x, pt.y), 3.5, Paint()..color = nodeColor);
          canvas.drawCircle(
            Offset(pt.x, pt.y),
            6.5,
            Paint()
              ..color = nodeColor.withValues(alpha: 0.35)
              ..style = PaintingStyle.stroke
              ..strokeWidth = 1.0,
          );
          _drawLabel(canvas, Offset(pt.x, pt.y - 11), "${node.name} (${node.latencyMs}ms)", nodeColor);
        }
      }
    }
  }

  void _paintRayleighAtmosphericCorona(Canvas canvas, Offset center, double R) {
    final coronaPaint = Paint()
      ..shader = const RadialGradient(
        colors: [
          Color(0x0000C8FF),
          Color(0x2200D4FF),
          Color(0x8800E5FF),
          Color(0x330088FF),
          Colors.transparent,
        ],
        stops: [0.85, 0.94, 0.98, 1.0, 1.15],
      ).createShader(Rect.fromCircle(center: center, radius: R * 1.15));
    canvas.drawCircle(center, R * 1.15, coronaPaint);
  }

  void _paintSolarTerminatorShadow(Canvas canvas, Offset center, double R, double sunLat, double sunLon) {
    final oppPt = _projectSpherical(-sunLat, sunLon + math.pi, center, R);
    final oppAlignX = ((oppPt.x - center.dx) / R).clamp(-1.0, 1.0);
    final oppAlignY = ((oppPt.y - center.dy) / R).clamp(-1.0, 1.0);

    final nightPaint = Paint()
      ..shader = RadialGradient(
        center: Alignment(oppAlignX, oppAlignY),
        colors: [
          const Color(0xFF01060E).withValues(alpha: 0.70),
          const Color(0xFF030D1A).withValues(alpha: 0.45),
          Colors.transparent,
        ],
        stops: const [0.0, 0.65, 1.0],
      ).createShader(Rect.fromCircle(center: center, radius: R));
    canvas.drawCircle(center, R, nightPaint);
  }

  void _paintNightCityLights(Canvas canvas, Offset center, double R, double sunLat, double sunLon) {
    final glowPaint = Paint()..maskFilter = const MaskFilter.blur(BlurStyle.normal, 3);
    for (final city in AstronomyEngine.nightCities) {
      final intensity = AstronomyEngine.getSolarIntensity(city.latRad, city.lonRad, sunLat, sunLon);
      // Only illuminate if on night side of Earth
      if (intensity < 0.15) {
        final pt = _projectSpherical(city.latRad, city.lonRad, center, R);
        if (pt.z >= 0) {
          final nightAlpha = ((0.15 - intensity) / 0.35).clamp(0.25, 1.0);
          glowPaint.color = const Color(0xFFFFD166).withValues(alpha: 0.55 * nightAlpha);
          canvas.drawCircle(Offset(pt.x, pt.y), 4.5 * city.intensity, glowPaint);
          canvas.drawCircle(Offset(pt.x, pt.y), 1.8, Paint()..color = const Color(0xFFFFFBEB).withValues(alpha: nightAlpha));
        }
      }
    }
  }

  void _paintLiveFlights(Canvas canvas, Offset center, double R) {
    for (final flight in liveFlights) {
      final fPt = _worldToSphere(flight.x, flight.y, center, R * 1.02);
      if (fPt.z >= 0) {
        canvas.drawCircle(
          Offset(fPt.x, fPt.y),
          3.5,
          Paint()..color = AppConstants.amberGold,
        );
        canvas.drawCircle(
          Offset(fPt.x, fPt.y),
          7.0,
          Paint()
            ..color = AppConstants.amberGold.withValues(alpha: 0.35)
            ..style = PaintingStyle.stroke
            ..strokeWidth = 1.0,
        );
        _drawLabel(canvas, Offset(fPt.x, fPt.y - 12), flight.name, AppConstants.amberGold);
      }
    }
  }

  void _paintForwardBasesAndCorridors(Canvas canvas, Offset center, double R) {
    final bases = teamWorld.forwardBases;
    // 1. Great-Circle Parabolic Corridors connecting bases
    if (bases.length >= 2) {
      final corridorPaint = Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: 0.35)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.2;

      for (int i = 0; i < bases.length - 1; i++) {
        final b1 = bases[i];
        final b2 = bases[i + 1];
        final p1 = _projectSpherical(b1.latRad, b1.lonRad, center, R);
        final p2 = _projectSpherical(b2.latRad, b2.lonRad, center, R);

        if (p1.z >= -R * 0.2 || p2.z >= -R * 0.2) {
          final path = Path();
          bool started = false;
          const steps = 18;
          for (int s = 0; s <= steps; s++) {
            final t = s / steps;
            final lat = b1.latRad + (b2.latRad - b1.latRad) * t;
            final lon = b1.lonRad + (b2.lonRad - b1.lonRad) * t;
            final altArc = 4.0 * 0.08 * t * (1.0 - t);
            final pt = _projectSpherical(lat, lon, center, R * (1.0 + altArc));
            if (pt.z >= 0) {
              if (!started) {
                path.moveTo(pt.x, pt.y);
                started = true;
              } else {
                path.lineTo(pt.x, pt.y);
              }
            }
          }
          if (started) {
            canvas.drawPath(path, corridorPaint);
            // Animated drone pulse along corridor
            final droneT = (DateTime.now().millisecondsSinceEpoch % 2500) / 2500.0;
            final dLat = b1.latRad + (b2.latRad - b1.latRad) * droneT;
            final dLon = b1.lonRad + (b2.lonRad - b1.lonRad) * droneT;
            final dAlt = 4.0 * 0.08 * droneT * (1.0 - droneT);
            final dronePt = _projectSpherical(dLat, dLon, center, R * (1.0 + dAlt));
            if (dronePt.z >= 0) {
              canvas.drawCircle(Offset(dronePt.x, dronePt.y), 3.0, Paint()..color = const Color(0xFFF59E0B));
            }
          }
        }
      }
    }

    // 2. Base Markers
    for (final base in bases) {
      final bPt = _projectSpherical(base.latRad, base.lonRad, center, R);
      if (bPt.z >= 0) {
        const domeR = 24.0;
        canvas.drawCircle(Offset(bPt.x, bPt.y), domeR, Paint()..color = base.themeColor.withValues(alpha: 0.15));
        canvas.drawCircle(
          Offset(bPt.x, bPt.y),
          domeR,
          Paint()
            ..color = base.themeColor
            ..style = PaintingStyle.stroke
            ..strokeWidth = 1.4,
        );
        canvas.drawCircle(Offset(bPt.x, bPt.y), 6, Paint()..color = base.themeColor);
        canvas.drawCircle(Offset(bPt.x, bPt.y), 2.5, Paint()..color = Colors.white);
        _drawLabel(canvas, Offset(bPt.x, bPt.y - domeR - 8), "? ${base.name.toUpperCase()} ?", base.themeColor);
      }
    }
  }

  void _paintOrbitalSatellites(Canvas canvas, Offset center, double R) {
    for (final sat in orbitalSatellites.satellites) {
      final pos = sat.getPosition(R);
      // Rotate by camera yaw & pitch
      final cosY = math.cos(yaw);
      final sinY = math.sin(yaw);
      final x1 = pos.x * cosY - pos.z * sinY;
      final z1 = pos.x * sinY + pos.z * cosY;

      final cosP = math.cos(pitch);
      final sinP = math.sin(pitch);
      final y2 = pos.y * cosP - z1 * sinP;
      final z2 = pos.y * sinP + z1 * cosP;

      final sx = center.dx + x1;
      final sy = center.dy - y2;

      // Draw orbital ring
      final ringPaint = Paint()
        ..color = sat.glowColor.withValues(alpha: 0.12)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 0.8;
      canvas.drawCircle(center, R * sat.altitudeRatio, ringPaint);

      // Draw satellite icon if in front hemisphere
      if (z2 >= -R * 0.1) {
        final satAlpha = z2 >= 0 ? 1.0 : 0.45;
        // Glow halo
        canvas.drawCircle(
          Offset(sx, sy),
          6.0,
          Paint()..color = sat.glowColor.withValues(alpha: 0.35 * satAlpha)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4),
        );
        // Satellite core
        canvas.drawCircle(Offset(sx, sy), 3.0, Paint()..color = sat.glowColor.withValues(alpha: satAlpha));
        // Solar panel wings
        canvas.drawLine(Offset(sx - 7, sy), Offset(sx + 7, sy), Paint()..color = Colors.white.withValues(alpha: 0.8 * satAlpha)..strokeWidth = 1.2);

        // Defense beam conduit connecting satellite down to nearest base
        if (sat.type == SatelliteType.seraphimDefenseArchon && z2 > 0 && teamWorld.forwardBases.isNotEmpty) {
          final targetBase = teamWorld.forwardBases.first;
          final tbPt = _projectSpherical(targetBase.latRad, targetBase.lonRad, center, R);
          if (tbPt.z >= 0) {
            final beamPaint = Paint()
              ..color = sat.glowColor.withValues(alpha: 0.22)
              ..strokeWidth = 1.0;
            canvas.drawLine(Offset(sx, sy), Offset(tbPt.x, tbPt.y), beamPaint);
          }
        }

        _drawLabel(canvas, Offset(sx, sy - 10), sat.name, sat.glowColor.withValues(alpha: satAlpha));
      }
    }
  }

  // =========================================================================
  // --- 2. PROCEDURAL COASTAL TACTICAL BATTLEFIELD TERRAIN (70 < D <= 220) ---
  // =========================================================================
  void _paintTacticalCoastalTerrain(Canvas canvas, Size size, Offset center) {
    final zoom = (260.0 / cameraDistance) * 1.6;

    // 1. Atmospheric Deep Ground Canvas with Celestialpunk Radial Horizon
    final bgPaint = Paint()
      ..shader = const RadialGradient(
        center: Alignment.center,
        radius: 1.25,
        colors: [
          Color(0xFF07141E), // Deep cyber midnight
          Color(0xFF0B1B2C), // Terrestrial stratosphere
          Color(0xFF0E282E), // Emerald woodland horizon
          Color(0xFF060F14), // Deep outer abyss
        ],
        stops: [0.0, 0.45, 0.8, 1.0],
      ).createShader(Rect.fromLTWH(0, 0, size.width, size.height));
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), bgPaint);

    // 2. Real-World OpenStreetMap Tactical Map Tiles (when enabled)
    _paintTacticalMapTiles(canvas, size, center, zoom);

    // 3. Holographic Tactical Hex-Grid Matrix
    _paintTacticalHexGrid(canvas, size, center, zoom);

    // 4. Tactical Topography Elevation Isolines
    _paintTacticalTopography(canvas, size, center, zoom);

    // 5. Heavy Roadways & Active 3D Hovercar Maglev Patrols
    _paintRoadways(canvas, center, zoom);

    // 6. Quantum Power Conduits & Citadel Radar Reconnaissance Sweep
    final home = teamWorld.homeNode;
    if (home.isDeployed) {
      final hPt = _worldToPlanar(home.x, home.y, center);
      _paintEnergyConduits(canvas, Offset(hPt.x, hPt.y), center, zoom);
      _paintCitadelRadarSweep(canvas, Offset(hPt.x, hPt.y), zoom);
    }

    // 7. Fortified Citadel Base Foundation Pad & Real 3D City Architecture Spires
    _paintCitadelFoundation(canvas, center, zoom);

    // 8. Heavy Blast Calderas, Mining Veins & Geothermal Vents
    _paintImpactCraters(canvas, center, zoom);
    _paintCrystallineVeins(canvas, center, zoom);
    _paintSteamVents(canvas, center, zoom);
  }

  void _paintTacticalMapTiles(Canvas canvas, Size size, Offset center, double zoom) {
    if (!tileManager.tileStreamingEnabled) return;

    final playerLatDeg = (MmoGameCanvasState.baseLat + world.playerY * MmoGameCanvasState.coordScale) * 180.0 / math.pi;
    final playerLonDeg = (MmoGameCanvasState.baseLon + world.playerX * MmoGameCanvasState.coordScale) * 180.0 / math.pi;

    final z = cameraDistance > 160 ? 12 : 13;
    final centerTile = MapTileManager.latLonToTile(playerLatDeg, playerLonDeg, z);
    final n = 1 << z;

    const radius = 1;
    for (int dy = -radius; dy <= radius; dy++) {
      for (int dx = -radius; dx <= radius; dx++) {
        final tx = (centerTile.x + dx) % n;
        final ty = centerTile.y + dy;
        if (ty < 0 || ty >= n) continue;

        final coord = TileCoordinate(z, tx < 0 ? tx + n : tx, ty);
        final bounds = MapTileManager.tileToBounds(coord);

        final wx0 = (bounds.minLon * math.pi / 180.0 - MmoGameCanvasState.baseLon) / MmoGameCanvasState.coordScale;
        final wx1 = (bounds.maxLon * math.pi / 180.0 - MmoGameCanvasState.baseLon) / MmoGameCanvasState.coordScale;
        final wy0 = (bounds.minLat * math.pi / 180.0 - MmoGameCanvasState.baseLat) / MmoGameCanvasState.coordScale;
        final wy1 = (bounds.maxLat * math.pi / 180.0 - MmoGameCanvasState.baseLat) / MmoGameCanvasState.coordScale;

        final p00 = _worldToSphere(wx0, wy1, center, 0);
        final p10 = _worldToSphere(wx1, wy1, center, 0);
        final p11 = _worldToSphere(wx1, wy0, center, 0);
        final p01 = _worldToSphere(wx0, wy0, center, 0);

        final minX = math.min(math.min(p00.x, p10.x), math.min(p11.x, p01.x));
        final maxX = math.max(math.max(p00.x, p10.x), math.max(p11.x, p01.x));
        final minY = math.min(math.min(p00.y, p10.y), math.min(p11.y, p01.y));
        final maxY = math.max(math.max(p00.y, p10.y), math.max(p11.y, p01.y));
        if (maxX < -50 || minX > size.width + 50 || maxY < -50 || minY > size.height + 50) {
          continue;
        }

        final img = tileManager.getTile(coord);
        if (img != null) {
          final positions = Float32List.fromList([
            p00.x, p00.y,
            p10.x, p10.y,
            p11.x, p11.y,
            p00.x, p00.y,
            p11.x, p11.y,
            p01.x, p01.y,
          ]);
          final texCoords = Float32List.fromList([
            0.0, 0.0,
            img.width.toDouble(), 0.0,
            img.width.toDouble(), img.height.toDouble(),
            0.0, 0.0,
            img.width.toDouble(), img.height.toDouble(),
            0.0, img.height.toDouble(),
          ]);
          final vertices = ui.Vertices.raw(
            ui.VertexMode.triangles,
            positions,
            textureCoordinates: texCoords,
          );
          final tilePaint = Paint()
            ..shader = ui.ImageShader(img, ui.TileMode.clamp, ui.TileMode.clamp, Matrix4.identity().storage);
          canvas.drawVertices(vertices, BlendMode.srcOver, tilePaint);

          final quadPath = Path()
            ..moveTo(p00.x, p00.y)
            ..lineTo(p10.x, p10.y)
            ..lineTo(p11.x, p11.y)
            ..lineTo(p01.x, p01.y)
            ..close();
          canvas.drawPath(
            quadPath,
            Paint()
              ..color = AppConstants.cyanNeon.withValues(alpha: 0.12)
              ..style = PaintingStyle.stroke
              ..strokeWidth = 0.8,
          );
          _drawLabel(
            canvas,
            Offset(p00.x + 35, p00.y + 12),
            "TILE ${coord.z}/${coord.x}/${coord.y}",
            AppConstants.cyanNeon.withValues(alpha: 0.4),
          );
        } else {
          final quadPath = Path()
            ..moveTo(p00.x, p00.y)
            ..lineTo(p10.x, p10.y)
            ..lineTo(p11.x, p11.y)
            ..lineTo(p01.x, p01.y)
            ..close();
          canvas.drawPath(
            quadPath,
            Paint()
              ..color = const Color(0xFF091424).withValues(alpha: 0.75)
              ..style = PaintingStyle.fill,
          );
          canvas.drawPath(
            quadPath,
            Paint()
              ..color = AppConstants.cyanNeon.withValues(alpha: 0.22)
              ..style = PaintingStyle.stroke
              ..strokeWidth = 0.8,
          );
          _drawLabel(
            canvas,
            Offset((p00.x + p11.x) / 2, (p00.y + p11.y) / 2),
            "STREAMING TILE ${coord.key}...",
            AppConstants.cyanNeon.withValues(alpha: 0.4),
          );
        }
      }
    }
  }

  void _paintTacticalHexGrid(Canvas canvas, Size size, Offset center, double zoom) {
    final hexR = (46.0 * (zoom / 1.6)).clamp(26.0, 72.0);
    final hexW = math.sqrt(3) * hexR;
    final vertSpacing = 1.5 * hexR;
    final horizSpacing = hexW;

    final gridPaint = Paint()
      ..color = const Color(0xFF08202C).withValues(alpha: 0.55)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 0.8;

    final nodePaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.35)
      ..style = PaintingStyle.fill;

    final textStyle = const TextStyle(
      color: Color(0x3300E5FF),
      fontSize: 8,
      fontWeight: FontWeight.w600,
      fontFamily: 'monospace',
    );

    final cols = (size.width / horizSpacing).ceil() + 2;
    final rows = (size.height / vertSpacing).ceil() + 2;
    final offsetX = (center.dx % horizSpacing);
    final offsetY = (center.dy % vertSpacing);

    for (int r = -1; r <= rows; r++) {
      final cy = r * vertSpacing + offsetY;
      final xShift = (r % 2 == 0) ? 0.0 : horizSpacing * 0.5;

      for (int c = -1; c <= cols; c++) {
        final cx = c * horizSpacing + xShift + offsetX;
        if (cx < -hexR || cx > size.width + hexR || cy < -hexR || cy > size.height + hexR) continue;

        final path = Path();
        for (int i = 0; i < 6; i++) {
          final angle = (i * math.pi / 3.0) - (math.pi / 6.0);
          final px = cx + hexR * math.cos(angle);
          final py = cy + hexR * math.sin(angle);
          if (i == 0) {
            path.moveTo(px, py);
          } else {
            path.lineTo(px, py);
          }
        }
        path.close();
        canvas.drawPath(path, gridPaint);

        if ((r * 7 + c * 13) % 9 == 0) {
          canvas.drawCircle(Offset(cx, cy), 1.6, nodePaint);
        }

        if ((r * 5 + c * 11) % 19 == 0) {
          final tp = TextPainter(
            text: TextSpan(text: "SEC-${(c.abs() % 8) + 1}${(r.abs() % 8) + 1}", style: textStyle),
            textDirection: TextDirection.ltr,
          )..layout();
          tp.paint(canvas, Offset(cx - tp.width / 2, cy - tp.height / 2));
        }
      }
    }
  }

  void _paintTacticalTopography(Canvas canvas, Size size, Offset center, double zoom) {
    final topoPaint = Paint()
      ..color = const Color(0xFF0D323A).withValues(alpha: 0.38)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;

    final altTextStyle = const TextStyle(
      color: Color(0x4400E5FF),
      fontSize: 8,
      fontWeight: FontWeight.bold,
      fontFamily: 'monospace',
    );

    final contourOffsets = [-180.0, -90.0, 0.0, 90.0, 180.0, 270.0];
    final labels = [
      "ELEV: +120m SERAPHIM RIDGE",
      "ELEV: +85m OUTER REDOUBT",
      "ELEV: +40m MIDLAND PLATEAU",
      "ELEV: +15m COASTAL TERRACE",
      "ELEV: -05m TIDAL BASIN",
      "ELEV: -25m DEEP TRENCH"
    ];

    for (int k = 0; k < contourOffsets.length; k++) {
      final baseY = center.dy + contourOffsets[k] * zoom * 0.8;
      if (baseY < -50 || baseY > size.height + 50) continue;

      final path = Path();
      const step = 20.0;
      bool started = false;

      for (double x = 0; x <= size.width; x += step) {
        final wave = math.sin((x + center.dx) * 0.006 + k * 1.4) * (28.0 * zoom * 0.5) +
            math.cos((x + center.dx) * 0.012 + k) * (14.0 * zoom * 0.5);
        final y = baseY + wave;
        if (!started) {
          path.moveTo(x, y);
          started = true;
        } else {
          path.lineTo(x, y);
        }
      }
      canvas.drawPath(path, topoPaint);

      final labelX = (center.dx + k * 140.0) % (size.width - 150.0) + 30.0;
      final waveAtLabel = math.sin((labelX + center.dx) * 0.006 + k * 1.4) * (28.0 * zoom * 0.5);
      final labelY = baseY + waveAtLabel - 6.0;

      final tp = TextPainter(
        text: TextSpan(text: labels[k], style: altTextStyle),
        textDirection: TextDirection.ltr,
      )..layout();
      tp.paint(canvas, Offset(labelX, labelY));
    }
  }

  void _paintCitadelRadarSweep(Canvas canvas, Offset hPt, double zoom) {
    final radarR = (280.0 * zoom).clamp(160.0, 520.0);
    final now = DateTime.now().millisecondsSinceEpoch / 1000.0;
    final sweepAngle = (now * 1.2) % (2 * math.pi);

    final ringPaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.12)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 0.8;

    for (final fraction in [0.33, 0.66, 1.0]) {
      final r = radarR * fraction;
      canvas.drawCircle(hPt, r, ringPaint);
      _drawLabel(
        canvas,
        Offset(hPt.dx + r - 16, hPt.dy - 6),
        "${(fraction * 3.0).toStringAsFixed(1)}km",
        AppConstants.cyanNeon.withValues(alpha: 0.28),
      );
    }

    final sweepPath = Path();
    sweepPath.moveTo(hPt.dx, hPt.dy);
    const wedgeSegments = 16;
    const wedgeSpread = math.pi / 4.0;

    for (int i = 0; i <= wedgeSegments; i++) {
      final a = sweepAngle - wedgeSpread * (1.0 - i / wedgeSegments);
      final px = hPt.dx + radarR * math.cos(a);
      final py = hPt.dy + radarR * math.sin(a);
      sweepPath.lineTo(px, py);
    }
    sweepPath.close();

    final sweepShader = SweepGradient(
      center: Alignment.center,
      startAngle: sweepAngle - wedgeSpread,
      endAngle: sweepAngle,
      colors: [
        Colors.transparent,
        AppConstants.cyanNeon.withValues(alpha: 0.04),
        AppConstants.cyanNeon.withValues(alpha: 0.18),
      ],
      stops: const [0.0, 0.6, 1.0],
    ).createShader(Rect.fromCircle(center: hPt, radius: radarR));

    canvas.drawPath(sweepPath, Paint()..shader = sweepShader);

    final leadX = hPt.dx + radarR * math.cos(sweepAngle);
    final leadY = hPt.dy + radarR * math.sin(sweepAngle);
    canvas.drawLine(
      hPt,
      Offset(leadX, leadY),
      Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: 0.65)
        ..strokeWidth = 1.4,
    );
  }

  void _paintEnergyConduits(Canvas canvas, Offset hPt, Offset center, double zoom) {
    final now = DateTime.now().millisecondsSinceEpoch / 1000.0;

    for (int idx = 0; idx < teamWorld.structures.length; idx++) {
      final s = teamWorld.structures[idx];
      final sPt = _worldToSphere(s.x, s.y, center, 0);

      final conduitPath = Path()
        ..moveTo(hPt.dx, hPt.dy)
        ..lineTo(sPt.x, sPt.y);

      canvas.drawPath(
        conduitPath,
        Paint()
          ..color = const Color(0xFF071822)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 3.5,
      );

      final isPylon = (s.type == StructureType.quantumEnergyPylon);
      final conduitColor = isPylon ? AppConstants.cyanNeon : AppConstants.amberGold;
      canvas.drawPath(
        conduitPath,
        Paint()
          ..color = conduitColor.withValues(alpha: 0.45)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.2,
      );

      for (int p = 0; p < 2; p++) {
        final phase = ((now * 0.9 + idx * 0.4 + p * 0.5) % 1.0);
        final px = hPt.dx + (sPt.x - hPt.dx) * phase;
        final py = hPt.dy + (sPt.y - hPt.dy) * phase;

        canvas.drawCircle(
          Offset(px, py),
          3.0 * zoom.clamp(0.8, 1.4),
          Paint()..color = Colors.white,
        );
        canvas.drawCircle(
          Offset(px, py),
          6.0 * zoom.clamp(0.8, 1.4),
          Paint()
            ..color = conduitColor.withValues(alpha: 0.8)
            ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4),
        );
      }
    }
  }

  void _paintRoadways(Canvas canvas, Offset center, double zoom) {
    final home = teamWorld.homeNode;
    final routes = <List<Offset>>[
      [Offset(home.x, home.y), Offset(home.x + 40, home.y + 35), Offset(home.x + 80, home.y + 70)],
      [Offset(home.x, home.y), Offset(home.x - 45, home.y + 30), Offset(home.x - 90, home.y + 60)],
      [Offset(home.x, home.y), Offset(home.x, home.y - 45), Offset(home.x, home.y - 85)],
    ];

    final now = DateTime.now().millisecondsSinceEpoch / 1000.0;

    for (int routeIdx = 0; routeIdx < routes.length; routeIdx++) {
      final route = routes[routeIdx];
      final subPoints = <Offset>[];
      for (int i = 0; i < route.length - 1; i++) {
        final a = route[i];
        final b = route[i + 1];
        for (double t = 0.0; t <= 1.0; t += 0.125) {
          subPoints.add(Offset(a.dx + (b.dx - a.dx) * t, a.dy + (b.dy - a.dy) * t));
        }
      }

      final roadPath = Path();
      for (int i = 0; i < subPoints.length; i++) {
        final pt = _worldToSphere(subPoints[i].dx, subPoints[i].dy, center, 0);
        if (i == 0) {
          roadPath.moveTo(pt.x, pt.y);
        } else {
          roadPath.lineTo(pt.x, pt.y);
        }
      }

      // 1. Heavy fortified maglev roadway bed
      final roadBedPaint = Paint()
        ..color = const Color(0xFF081520)
        ..style = PaintingStyle.stroke
        ..strokeWidth = (18.0 * zoom).clamp(10.0, 36.0)
        ..strokeCap = StrokeCap.round
        ..strokeJoin = StrokeJoin.round;
      canvas.drawPath(roadPath, roadBedPaint);

      // 2. High-speed Maglev Guidance Rail
      final maglevRailPaint = Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: 0.35)
        ..style = PaintingStyle.stroke
        ..strokeWidth = (2.2 * zoom).clamp(1.0, 3.5);
      canvas.drawPath(roadPath, maglevRailPaint);

      // 3. Neon runway edge dashes
      final edgeDashPaint = Paint()
        ..color = AppConstants.amberGold.withValues(alpha: 0.28)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.0;
      canvas.drawPath(roadPath, edgeDashPaint);

      // 4. ACTIVE 3D HOVERCAR PATROL CONVOY ALONG ROUTE!
      const patrolSpeed = 0.12;
      final rawT = (now * patrolSpeed + routeIdx * 0.33) % 1.0;
      final pointCount = subPoints.length;
      final floatIndex = rawT * (pointCount - 1);
      final idx0 = floatIndex.floor().clamp(0, pointCount - 2);
      final idx1 = idx0 + 1;
      final localU = floatIndex - idx0;

      final carWorldX = subPoints[idx0].dx + (subPoints[idx1].dx - subPoints[idx0].dx) * localU;
      final carWorldY = subPoints[idx0].dy + (subPoints[idx1].dy - subPoints[idx0].dy) * localU;
      final headingAngle = math.atan2(
        subPoints[idx1].dy - subPoints[idx0].dy,
        subPoints[idx1].dx - subPoints[idx0].dx,
      );

      final carScreen = _worldToSphere(carWorldX, carWorldY, center, 0);

      // Engine thruster trail
      final trailLen = 22.0 * zoom;
      final tailX = carScreen.x - math.cos(headingAngle) * trailLen;
      final tailY = carScreen.y - math.sin(headingAngle) * trailLen;
      canvas.drawLine(
        Offset(carScreen.x, carScreen.y),
        Offset(tailX, tailY),
        Paint()
          ..color = AppConstants.cyanNeon.withValues(alpha: 0.75)
          ..strokeWidth = 3.5 * zoom
          ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4),
      );

      // Render 3D Hovercar model
      final hMesh = hovercarMesh;
      if (hMesh != null && hMesh.polygons.isNotEmpty) {
        _render3dModelWithSize(
          canvas,
          hMesh,
          carScreen.x,
          carScreen.y,
          (32.0 * zoom).clamp(18.0, 52.0),
          rotX: 0.35,
          rotY: -headingAngle + math.pi / 2.0,
        );
      } else {
        final carR = 8.0 * zoom;
        canvas.drawCircle(Offset(carScreen.x, carScreen.y), carR, Paint()..color = AppConstants.cyanNeon);
        canvas.drawCircle(Offset(carScreen.x, carScreen.y), carR * 0.5, Paint()..color = Colors.white);
      }

      // Headlight illumination cone
      final lightPath = Path();
      lightPath.moveTo(carScreen.x, carScreen.y);
      final beamReach = 28.0 * zoom;
      const beamSpread = 0.35;
      lightPath.lineTo(
        carScreen.x + math.cos(headingAngle - beamSpread) * beamReach,
        carScreen.y + math.sin(headingAngle - beamSpread) * beamReach,
      );
      lightPath.lineTo(
        carScreen.x + math.cos(headingAngle + beamSpread) * beamReach,
        carScreen.y + math.sin(headingAngle + beamSpread) * beamReach,
      );
      lightPath.close();

      canvas.drawPath(
        lightPath,
        Paint()
          ..color = Colors.white.withValues(alpha: 0.22)
          ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 3),
      );

      _drawLabel(
        canvas,
        Offset(carScreen.x, carScreen.y - 14 * zoom),
        "PATROL V-${routeIdx + 1}",
        AppConstants.cyanNeon.withValues(alpha: 0.75),
      );
    }
  }

  void _paintImpactCraters(Canvas canvas, Offset center, double zoom) {
    final cPt = _worldToSphere(140, -120, center, 0);
    final basinR = 34.0 * zoom;
    final basinPaint = Paint()
      ..shader = RadialGradient(
        colors: [
          const Color(0xFF9E2A00).withValues(alpha: 0.95),
          const Color(0xFF380C02).withValues(alpha: 0.85),
          const Color(0xFF0D0503).withValues(alpha: 0.95),
        ],
        stops: const [0.0, 0.55, 1.0],
      ).createShader(Rect.fromCircle(center: Offset(cPt.x, cPt.y), radius: basinR));
    canvas.drawOval(Rect.fromCenter(center: Offset(cPt.x, cPt.y), width: basinR * 2, height: basinR * 1.5), basinPaint);

    final rimPaint = Paint()
      ..color = const Color(0xFF22110C)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 4.5 * zoom;
    canvas.drawOval(Rect.fromCenter(center: Offset(cPt.x, cPt.y), width: basinR * 2, height: basinR * 1.5), rimPaint);

    _drawLabel(canvas, Offset(cPt.x, cPt.y - basinR * 0.85 - 10), "⚠ IMPACT CALDERA // TITAN MECHA ⚠", Colors.redAccent);
  }

  void _paintCrystallineVeins(Canvas canvas, Offset center, double zoom) {
    for (final vein in world.entities.where((e) => e.entityType == EntityType.miningVein)) {
      final vPt = _worldToSphere(vein.x, vein.y, center, 0);
      final radPaint = Paint()
        ..shader = RadialGradient(
          colors: [
            AppConstants.amberGold.withValues(alpha: 0.35),
            AppConstants.amberGold.withValues(alpha: 0.12),
            Colors.transparent,
          ],
          stops: const [0.0, 0.55, 1.0],
        ).createShader(Rect.fromCircle(center: Offset(vPt.x, vPt.y), radius: 36 * zoom));
      canvas.drawCircle(Offset(vPt.x, vPt.y), 36 * zoom, radPaint);

      final apex = Offset(vPt.x, vPt.y - 24 * zoom);
      final leftBase = Offset(vPt.x - 7 * zoom, vPt.y);
      final rightBase = Offset(vPt.x + 7 * zoom, vPt.y);

      final leftFacet = Path()..moveTo(apex.dx, apex.dy)..lineTo(leftBase.dx, leftBase.dy)..lineTo(vPt.x, vPt.y + 3 * zoom)..close();
      canvas.drawPath(leftFacet, Paint()..color = const Color(0xFFB57C00));

      final rightFacet = Path()..moveTo(apex.dx, apex.dy)..lineTo(vPt.x, vPt.y + 3 * zoom)..lineTo(rightBase.dx, rightBase.dy)..close();
      canvas.drawPath(rightFacet, Paint()..color = AppConstants.amberGold);
    }
  }

  void _paintSteamVents(Canvas canvas, Offset center, double zoom) {
    final ventLocations = [const Offset(-60, -50), const Offset(60, -70)];
    final time = DateTime.now().millisecondsSinceEpoch;

    for (final loc in ventLocations) {
      final vPt = _worldToSphere(loc.dx, loc.dy, center, 0);
      canvas.drawOval(
        Rect.fromCenter(center: Offset(vPt.x, vPt.y), width: 14 * zoom, height: 8 * zoom),
        Paint()..color = const Color(0xFF03070A),
      );

      for (int i = 0; i < 3; i++) {
        final phase = ((time + i * 650) % 2000) / 2000.0;
        final puffY = vPt.y - (phase * 35.0 * zoom);
        final puffR = (4.0 + phase * 14.0) * zoom;
        final puffAlpha = (1.0 - phase) * 0.28;
        final steamPaint = Paint()
          ..color = AppConstants.cyanNeon.withValues(alpha: puffAlpha)
          ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4);
        canvas.drawCircle(Offset(vPt.x + math.sin(phase * math.pi * 2) * 4 * zoom, puffY), puffR, steamPaint);
      }
    }
  }

  void _paintCitadelFoundation(Canvas canvas, Offset center, double zoom) {
    final home = teamWorld.homeNode;
    if (!home.isDeployed) return;

    final hPt = _worldToSphere(home.x, home.y, center, 0);
    final padRadius = (64.0 * zoom).clamp(38.0, 160.0);
    final now = DateTime.now().millisecondsSinceEpoch / 1000.0;

    // 1. Fortified Citadel Base Octagonal Slab
    final octPath = Path();
    for (int i = 0; i < 8; i++) {
      final angle = (i * math.pi / 4.0) + (math.pi / 8.0);
      final px = hPt.x + math.cos(angle) * padRadius;
      final py = hPt.y + math.sin(angle) * (padRadius * 0.88);
      if (i == 0) {
        octPath.moveTo(px, py);
      } else {
        octPath.lineTo(px, py);
      }
    }
    octPath.close();

    canvas.drawPath(octPath, Paint()..color = const Color(0xFF091620));
    canvas.drawPath(
      octPath,
      Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: 0.6)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0,
    );

    // Inner landing pad markings
    canvas.drawCircle(Offset(hPt.x, hPt.y), padRadius * 0.65, Paint()..color = const Color(0xFF0E2230));
    canvas.drawCircle(
      Offset(hPt.x, hPt.y),
      padRadius * 0.65,
      Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: 0.3)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.0,
    );

    // 2. Render Real 3D City Architecture Spires from assets folder!
    final cMesh = cityMesh;
    if (cMesh != null && cMesh.polygons.isNotEmpty) {
      _render3dModelWithSize(
        canvas,
        cMesh,
        hPt.x,
        hPt.y,
        (120.0 * zoom).clamp(70.0, 240.0),
        rotX: 0.42,
        rotY: (now * 0.12) % (2 * math.pi),
      );
    }

    // 3. Rotating Orbital Defense Shield Rings
    final ringRadius = padRadius * 1.15;
    final ringRot = (now * 0.4) % (2 * math.pi);
    for (int i = 0; i < 4; i++) {
      final ringAngle = ringRot + (i * math.pi / 2.0);
      final rx = hPt.x + ringRadius * math.cos(ringAngle);
      final ry = hPt.y + ringRadius * math.sin(ringAngle) * 0.88;
      canvas.drawCircle(Offset(rx, ry), 3.5 * zoom, Paint()..color = AppConstants.cyanNeon);
      canvas.drawCircle(Offset(rx, ry), 1.5 * zoom, Paint()..color = Colors.white);
    }

    // 4. Territorial Defense Quantum Shield Dome
    final domeRadius = padRadius * 1.12;
    canvas.drawCircle(
      Offset(hPt.x, hPt.y),
      domeRadius,
      Paint()..color = AppConstants.cyanNeon.withValues(alpha: 0.12 + 0.04 * math.sin(now * 2.5)),
    );
    canvas.drawCircle(
      Offset(hPt.x, hPt.y),
      domeRadius,
      Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: 0.8)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0,
    );

    // 5. Central Seraphim Quantum Spire Beacon (Sky Beam)
    final beamHeight = 120.0 * zoom;
    final beamPaint = Paint()
      ..shader = LinearGradient(
        begin: Alignment.bottomCenter,
        end: Alignment.topCenter,
        colors: [
          Colors.white,
          AppConstants.cyanNeon,
          AppConstants.cyanNeon.withValues(alpha: 0.0),
        ],
        stops: const [0.0, 0.35, 1.0],
      ).createShader(Rect.fromLTWH(hPt.x - 4, hPt.y - beamHeight, 8, beamHeight));
    canvas.drawRect(Rect.fromLTWH(hPt.x - 3 * zoom, hPt.y - beamHeight, 6 * zoom, beamHeight), beamPaint);

    canvas.drawCircle(Offset(hPt.x, hPt.y), 10 * zoom, Paint()..color = AppConstants.cyanNeon);
    canvas.drawCircle(Offset(hPt.x, hPt.y), 5 * zoom, Paint()..color = Colors.white);

    _drawLabel(canvas, Offset(hPt.x, hPt.y - domeRadius - 14), "★ CITADEL SANCTUARY // HOME BASE ★", AppConstants.cyanNeon);
  }

  void _paintEntities(Canvas canvas, Offset center, double R, Size size, {bool? forceTactical}) {
    final isTactical = forceTactical ?? (cameraDistance <= MmoGameCanvasState.globeTransitionDistance);

    final now = DateTime.now().millisecondsSinceEpoch / 1000.0;

    // 1. Citadel Structures (Foundries, Pylons, Turrets, Refineries)
    for (final s in teamWorld.structures) {
      final sPt = isTactical ? _worldToPlanar(s.x, s.y, center) : _worldToSpherical(s.x, s.y, center, R);
      if (sPt.z >= 0) {
        final isPylon = (s.type == StructureType.quantumEnergyPylon);
        final isTurret = (s.type == StructureType.sentinelRailTurret);
        final color = isPylon ? AppConstants.cyanNeon : AppConstants.amberGold;

        // Ground shadow
        canvas.drawOval(
          Rect.fromCenter(center: Offset(sPt.x, sPt.y + 10 * (isTactical ? 1.0 : 0.6)), width: 34, height: 14),
          Paint()..color = Colors.black.withValues(alpha: 0.55)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4),
        );

        final pMesh = pylonMesh;
        final tMesh = turretMesh;
        if (isPylon && pMesh != null && pMesh.polygons.isNotEmpty) {
          // 3D Quantum Energy Pylon
          final pylonSize = isTactical ? 42.0 : 24.0;
          _render3dModelWithSize(
            canvas,
            pMesh,
            sPt.x,
            sPt.y - 6,
            pylonSize,
            rotX: 0.35,
            rotY: (now * 0.9 + s.hashCode) % (2 * math.pi),
          );
          // Vertical sky beam
          final beamH = 65.0 * (isTactical ? 1.2 : 0.7);
          canvas.drawRect(
            Rect.fromLTWH(sPt.x - 1.5, sPt.y - 6 - beamH, 3, beamH),
            Paint()..color = AppConstants.cyanNeon.withValues(alpha: 0.75)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 3),
          );
          canvas.drawCircle(Offset(sPt.x, sPt.y - 6), 4.5, Paint()..color = Colors.white);
        } else if (isTurret && tMesh != null && tMesh.polygons.isNotEmpty) {
          // 3D Defense Turret with targeting laser
          final turretSize = isTactical ? 40.0 : 22.0;
          final turretAngle = (now * 0.35 + s.hashCode) % (2 * math.pi);
          _render3dModelWithSize(
            canvas,
            tMesh,
            sPt.x,
            sPt.y - 6,
            turretSize,
            rotX: 0.35,
            rotY: turretAngle,
          );
          // Targeting laser sight
          final laserLen = 75.0 * (isTactical ? 1.2 : 0.7);
          final lx = sPt.x + math.cos(turretAngle) * laserLen;
          final ly = sPt.y - 6 + math.sin(turretAngle) * (laserLen * 0.65);
          canvas.drawLine(
            Offset(sPt.x, sPt.y - 6),
            Offset(lx, ly),
            Paint()
              ..color = Colors.redAccent.withValues(alpha: 0.65)
              ..strokeWidth = 1.2,
          );
          canvas.drawCircle(Offset(lx, ly), 2.5, Paint()..color = Colors.redAccent);
        } else {
          // High-tech structure fallback
          const bSize = 20.0;
          canvas.drawRect(Rect.fromCenter(center: Offset(sPt.x, sPt.y), width: bSize + 4, height: bSize + 4), Paint()..color = const Color(0xFF0F2430));
          canvas.drawRect(Rect.fromCenter(center: Offset(sPt.x, sPt.y), width: bSize, height: bSize), Paint()..color = color);
          canvas.drawCircle(Offset(sPt.x, sPt.y - bSize / 2), 2.5, Paint()..color = Colors.white);
        }
        _drawLabel(canvas, Offset(sPt.x, sPt.y - 24), s.name.split(' ').first, color);
      }
    }

    // 2. Squad Companions (Kael, Vesper, Astral, Sentinel, Titan, Orion, Lyra)
    for (final tm in teamWorld.teammates) {
      final tmPt = isTactical ? _worldToPlanar(tm.x, tm.y, center) : _worldToSpherical(tm.x, tm.y, center, R);
      if (tmPt.z >= 0) {
        final companionMesh = sentinelMesh ?? mecha5Mesh ?? mecha1Mesh ?? mecha0BossMesh;
        final compSize = isTactical ? 38.0 : 22.0;

        // Ground shadow
        canvas.drawOval(
          Rect.fromCenter(center: Offset(tmPt.x, tmPt.y + 12), width: 28, height: 12),
          Paint()..color = Colors.black.withValues(alpha: 0.55)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 3),
        );

        // Elemental House aura ring
        final auraColor = (tm.callsign.contains('Kael') || tm.callsign.contains('Lyra'))
            ? AppConstants.cyanNeon
            : (tm.callsign.contains('Vesper') ? AppConstants.amberGold : AppConstants.emeraldNeon);
        canvas.drawCircle(
          Offset(tmPt.x, tmPt.y + 8),
          16.0 * (isTactical ? 1.0 : 0.65),
          Paint()..color = auraColor.withValues(alpha: 0.25)..style = PaintingStyle.stroke..strokeWidth = 1.5,
        );

        if (companionMesh != null && companionMesh.polygons.isNotEmpty) {
          _render3dModelWithSize(
            canvas,
            companionMesh,
            tmPt.x,
            tmPt.y - 4,
            compSize,
            rotX: 0.35,
            rotY: (now * 0.45 + tm.hashCode) % (2 * math.pi),
          );
        } else {
          canvas.drawCircle(Offset(tmPt.x, tmPt.y), 8, Paint()..color = auraColor);
          canvas.drawCircle(Offset(tmPt.x, tmPt.y), 4, Paint()..color = Colors.white);
        }
        _drawLabel(canvas, Offset(tmPt.x, tmPt.y - 22), tm.callsign.split(' ').first, auraColor);
      }
    }

    // 3. World Entities (12-Foot Boss Colossus, C&C Units, Cyber Companions)
    for (final e in world.entities) {
      if (e.isDead) continue;
      final ePt = isTactical ? _worldToPlanar(e.x, e.y, center) : _worldToSpherical(e.x, e.y, center, R);
      if (ePt.z >= 0) {
        if (e.entityType == EntityType.robotBoss) {
          // --- 12-FOOT GIANT ROBOT BOSS COLOSSUS (TITAN MECHA-0) ---
          final bScale = isTactical ? 1.3 : 0.7;
          final bw = 42.0 * bScale;
          final bh = 54.0 * bScale;

          // Shadow
          canvas.drawOval(
            Rect.fromCenter(center: Offset(ePt.x, ePt.y + bh * 0.45), width: bw * 1.5, height: 16 * bScale),
            Paint()..color = Colors.black.withValues(alpha: 0.75)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 6),
          );

          // Stomp shockwave ripples
          final stompPhase = ((now * 0.6) % 1.0);
          final shockR = (25.0 + stompPhase * 55.0) * bScale;
          final shockAlpha = (1.0 - stompPhase) * 0.45;
          canvas.drawOval(
            Rect.fromCenter(center: Offset(ePt.x, ePt.y + bh * 0.45), width: shockR * 2, height: shockR * 1.1),
            Paint()
              ..color = Colors.redAccent.withValues(alpha: shockAlpha)
              ..style = PaintingStyle.stroke
              ..strokeWidth = 2.0,
          );

          // Real 3D Titan Mecha Boss from assets/models/monsters/mecha0.glb!
          final bMesh = mecha0BossMesh;
          if (bMesh != null && bMesh.polygons.isNotEmpty) {
            _render3dModelWithSize(
              canvas,
              bMesh,
              ePt.x,
              ePt.y - 6 * bScale,
              68.0 * bScale,
              rotX: 0.35,
              rotY: (now * 0.35) % (2 * math.pi),
            );
          } else {
            final legPaint = Paint()..color = const Color(0xFF1E2229);
            final legH = 20.0 * bScale;
            canvas.drawRect(Rect.fromCenter(center: Offset(ePt.x - 12 * bScale, ePt.y + bh / 2 - legH / 2), width: 8 * bScale, height: legH), legPaint);
            canvas.drawRect(Rect.fromCenter(center: Offset(ePt.x + 12 * bScale, ePt.y + bh / 2 - legH / 2), width: 8 * bScale, height: legH), legPaint);
            canvas.drawRect(Rect.fromCenter(center: Offset(ePt.x, ePt.y - 2 * bScale), width: bw * 0.75, height: 22 * bScale), Paint()..color = const Color(0xFF12141A));
            canvas.drawCircle(Offset(ePt.x, ePt.y - 2 * bScale), 6 * bScale, Paint()..color = const Color(0xFFFF1E38)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4));
            canvas.drawCircle(Offset(ePt.x, ePt.y - 2 * bScale), 3 * bScale, Paint()..color = Colors.white);
          }

          // Optic scanner sweep beam
          final scanAngle = math.sin(now * 1.8) * 0.55 + math.pi / 2.0;
          final scanLen = 70.0 * bScale;
          final sx = ePt.x + math.cos(scanAngle) * scanLen;
          final sy = ePt.y + math.sin(scanAngle) * (scanLen * 0.7);
          canvas.drawLine(
            Offset(ePt.x, ePt.y - 12 * bScale),
            Offset(sx, sy),
            Paint()
              ..color = const Color(0xFFFF1E38).withValues(alpha: 0.7)
              ..strokeWidth = 1.5,
          );
          canvas.drawCircle(Offset(sx, sy), 3.0 * bScale, Paint()..color = const Color(0xFFFF1E38));

          _drawLabel(canvas, Offset(ePt.x, ePt.y - 44 * bScale), "⚠ TITAN MECHA-0 [12-FT COLOSSUS] ⚠", Colors.redAccent);
        } else if (e.entityType == EntityType.armyUnit) {
          final unitMesh = mecha1Mesh ?? sentinelMesh ?? mecha5Mesh ?? mecha0BossMesh;
          final unitSize = isTactical ? 32.0 : 18.0;
          if (unitMesh != null && unitMesh.polygons.isNotEmpty) {
            _render3dModelWithSize(
              canvas,
              unitMesh,
              ePt.x,
              ePt.y - 4,
              unitSize,
              rotX: 0.35,
              rotY: 0.6,
            );
          } else {
            final uColor = e.isSelected ? AppConstants.cyanNeon : const Color(0xFF1A3848);
            canvas.drawRect(Rect.fromCenter(center: Offset(ePt.x, ePt.y), width: 16, height: 10), Paint()..color = uColor);
          }
          if (e.isSelected) {
            canvas.drawCircle(
              Offset(ePt.x, ePt.y),
              16,
              Paint()..color = AppConstants.cyanNeon..style = PaintingStyle.stroke..strokeWidth = 1.4,
            );
          }
          _drawLabel(canvas, Offset(ePt.x, ePt.y - 18), e.name.split(' ').first, e.isSelected ? AppConstants.cyanNeon : Colors.white70);
        } else if (e.entityType == EntityType.cyberCompanion) {
          final compMesh = sentinelMesh ?? mecha5Mesh ?? mecha1Mesh;
          final compSize = isTactical ? 32.0 : 18.0;
          if (compMesh != null && compMesh.polygons.isNotEmpty) {
            _render3dModelWithSize(
              canvas,
              compMesh,
              ePt.x,
              ePt.y - 4,
              compSize,
              rotX: 0.35,
              rotY: 0.8,
            );
          } else {
            canvas.drawCircle(Offset(ePt.x, ePt.y), 8, Paint()..color = AppConstants.magentaNeon);
          }
          _drawLabel(canvas, Offset(ePt.x, ePt.y - 18), e.name.split(' ').first, AppConstants.magentaNeon);
        } else if (e.entityType == EntityType.environmentalTree) {
          // --- C&C Mutated Conifer / Redwood Tree Cluster ---
          final tScale = isTactical ? 1.0 : 0.6;
          // Trunk shadow
          canvas.drawOval(
            Rect.fromCenter(center: Offset(ePt.x, ePt.y + 4 * tScale), width: 14 * tScale, height: 6 * tScale),
            Paint()..color = Colors.black.withValues(alpha: 0.5),
          );
          // Dark trunk
          canvas.drawRect(
            Rect.fromCenter(center: Offset(ePt.x, ePt.y - 6 * tScale), width: 4 * tScale, height: 14 * tScale),
            Paint()..color = const Color(0xFF1B130E),
          );
          // Foliage tiers with Tiberium bioluminescent green edge
          for (int layer = 0; layer < 3; layer++) {
            final layerY = ePt.y - (10.0 + layer * 9.0) * tScale;
            final layerW = (18.0 - layer * 4.0) * tScale;
            final crownPath = Path()
              ..moveTo(ePt.x, layerY - 10 * tScale)
              ..lineTo(ePt.x - layerW, layerY + 2 * tScale)
              ..lineTo(ePt.x + layerW, layerY + 2 * tScale)
              ..close();
            canvas.drawPath(
              crownPath,
              Paint()..color = (layer == 2) ? const Color(0xFF1E5235) : const Color(0xFF123822),
            );
            canvas.drawPath(
              crownPath,
              Paint()
                ..color = AppConstants.emeraldNeon.withValues(alpha: 0.3)
                ..style = PaintingStyle.stroke
                ..strokeWidth = 0.8,
            );
          }
        } else if (e.entityType == EntityType.waterTileDecal) {
          // --- C&C Water Pool & Tidal Basin Tile ---
          final wRadius = isTactical ? 32.0 : 18.0;
          final waterPaint = Paint()
            ..shader = RadialGradient(
              colors: [
                const Color(0xFF00C8FF).withValues(alpha: 0.55),
                const Color(0xFF0A4E7A).withValues(alpha: 0.70),
                const Color(0xFF031B2D).withValues(alpha: 0.85),
                Colors.transparent,
              ],
              stops: const [0.0, 0.45, 0.85, 1.0],
            ).createShader(Rect.fromCircle(center: Offset(ePt.x, ePt.y), radius: wRadius));
          canvas.drawOval(
            Rect.fromCenter(center: Offset(ePt.x, ePt.y), width: wRadius * 2.2, height: wRadius * 1.3),
            waterPaint,
          );
          // Subtle shoreline ripple
          final rippleR = wRadius * (0.6 + (DateTime.now().millisecondsSinceEpoch % 1800) / 1800.0 * 0.4);
          canvas.drawOval(
            Rect.fromCenter(center: Offset(ePt.x, ePt.y), width: rippleR * 2.0, height: rippleR * 1.1),
            Paint()
              ..color = AppConstants.cyanNeon.withValues(alpha: 0.35)
              ..style = PaintingStyle.stroke
              ..strokeWidth = 0.9,
          );
          _drawLabel(canvas, Offset(ePt.x, ePt.y - wRadius * 0.7 - 6), e.name.split(' ').first, AppConstants.cyanNeon.withValues(alpha: 0.6));
        } else if (e.entityType == EntityType.forwardCrawler) {
          // --- C&C Mobile Construction Crawler Rig ---
          final cScale = isTactical ? 1.4 : 0.8;
          final cw = 44.0 * cScale;
          final ch = 26.0 * cScale;
          // Heavy Crawler Tread Track Shadow
          canvas.drawRect(
            Rect.fromCenter(center: Offset(ePt.x, ePt.y + 2), width: cw + 8, height: ch + 12),
            Paint()..color = Colors.black.withValues(alpha: 0.65)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4),
          );
          // Tread tracks left and right
          final treadPaint = Paint()..color = const Color(0xFF141A22);
          canvas.drawRRect(RRect.fromRectAndRadius(Rect.fromLTWH(ePt.x - cw / 2 - 4, ePt.y - ch / 2 - 4, 8, ch + 8), const Radius.circular(2)), treadPaint);
          canvas.drawRRect(RRect.fromRectAndRadius(Rect.fromLTWH(ePt.x + cw / 2 - 4, ePt.y - ch / 2 - 4, 8, ch + 8), const Radius.circular(2)), treadPaint);
          // Armored hull
          final hullPaint = Paint()..color = const Color(0xFF0F3042);
          canvas.drawRRect(RRect.fromRectAndRadius(Rect.fromCenter(center: Offset(ePt.x, ePt.y), width: cw, height: ch), const Radius.circular(4)), hullPaint);
          // GDI Gold command canopy & defense radar dish
          canvas.drawCircle(Offset(ePt.x, ePt.y), 6 * cScale, Paint()..color = AppConstants.amberGold);
          final dishAngle = (DateTime.now().millisecondsSinceEpoch / 700.0) % (2 * math.pi);
          canvas.drawLine(
            Offset(ePt.x, ePt.y),
            Offset(ePt.x + math.cos(dishAngle) * (14 * cScale), ePt.y + math.sin(dishAngle) * (14 * cScale)),
            Paint()..color = AppConstants.cyanNeon..strokeWidth = 2.0,
          );
          _drawLabel(canvas, Offset(ePt.x, ePt.y - ch / 2 - 12), "GDI CRAWLER RIG", AppConstants.amberGold);
        }
      }
    }

    // 4. Player Commander Julian "Jules" Vance with 6 Celestial Wings
    final pPt = isTactical ? _worldToPlanar(world.playerX, world.playerY, center) : _worldToSpherical(world.playerX, world.playerY, center, R);
    if (pPt.z >= 0) {
      canvas.drawCircle(
        Offset(pPt.x, pPt.y),
        18,
        Paint()..color = AppConstants.cyanNeon.withValues(alpha: 0.35)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 10),
      );

      // 6 Celestial Wings
      final wingFlap = math.sin(DateTime.now().millisecondsSinceEpoch / 220.0) * 0.25;
      final wingPaint = Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: 0.75)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.8;

      for (int i = 0; i < 3; i++) {
        final span = (18.0 + i * 7.0);
        final angle = (0.28 + i * 0.22) + wingFlap;
        for (double side in [-1.0, 1.0]) {
          final xTip = pPt.x + side * span * math.cos(angle);
          final yTip = pPt.y - span * math.sin(angle);
          canvas.drawLine(Offset(pPt.x, pPt.y), Offset(xTip, yTip), wingPaint);
        }
      }

      canvas.drawCircle(Offset(pPt.x, pPt.y), 8, Paint()..color = AppConstants.cyanNeon);
      canvas.drawCircle(Offset(pPt.x, pPt.y), 4, Paint()..color = Colors.white);

      // Katana Blade
      final bladeTip = Offset(
        pPt.x + math.cos(world.playerFacing) * 24,
        pPt.y - math.sin(world.playerFacing) * 24,
      );
      canvas.drawLine(Offset(pPt.x, pPt.y), bladeTip, Paint()..color = Colors.white..strokeWidth = 2.4);

      _drawLabel(canvas, Offset(pPt.x, pPt.y - 22), "COMMANDER JULES", AppConstants.cyanNeon);
    }
  }

  void _paintCombatEffects(Canvas canvas, Offset center, double R, {bool? forceTactical}) {
    final isTactical = forceTactical ?? (cameraDistance <= MmoGameCanvasState.globeTransitionDistance);
    for (final proj in projectiles) {
      final pPt = isTactical ? _worldToPlanar(proj.x, proj.y, center) : _worldToSpherical(proj.x, proj.y, center, R);
      if (pPt.z >= 0) {
        canvas.drawCircle(Offset(pPt.x, pPt.y), 5, Paint()..color = proj.color);
      }
    }

    for (final exp in explosions) {
      final ePt = isTactical ? _worldToPlanar(exp.x, exp.y, center) : _worldToSpherical(exp.x, exp.y, center, R);
      if (ePt.z >= 0) {
        canvas.drawCircle(
          Offset(ePt.x, ePt.y),
          exp.radius,
          Paint()
            ..color = exp.color.withValues(alpha: exp.life.clamp(0.0, 1.0))
            ..style = PaintingStyle.stroke
            ..strokeWidth = 2.5,
        );
      }
    }
  }

  // =========================================================================
  // --- 3. FIRST-PERSON SHOOTER (FPS) GROUND VIEW (DISTANCE <= 70) ---
  // =========================================================================
  void _paintFirstPersonFpsView(Canvas canvas, Size size) {
    final cx = size.width / 2;
    final cy = size.height / 2;
    final horizonY = cy + (fpsPitch * (size.height * 0.75));

    // A. Skybox Atmosphere & Oceanic Horizon
    final skyPaint = Paint()
      ..shader = const LinearGradient(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: [
          Color(0xFF020914), // Cosmic zenith
          Color(0xFF04182E), // Deep seraphim twilight
          Color(0xFF083354), // Oceanic atmosphere haze
          Color(0xFF0C4D78), // Golden sunset horizon line
        ],
        stops: [0.0, 0.45, 0.85, 1.0],
      ).createShader(Rect.fromLTWH(0, 0, size.width, horizonY));
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, horizonY), skyPaint);

    // Distant mountain silhouette along the horizon
    final mtnPath = Path()..moveTo(0, horizonY);
    for (double mx = 0; mx <= size.width; mx += 40) {
      final h = math.sin((mx + world.playerFacing * 200) * 0.02) * 18.0 +
          math.cos((mx + world.playerFacing * 200) * 0.05) * 8.0;
      mtnPath.lineTo(mx, horizonY - h.abs());
    }
    mtnPath.lineTo(size.width, horizonY);
    mtnPath.close();
    canvas.drawPath(mtnPath, Paint()..color = const Color(0xFF051624));

    // B. Oceanic Water Plane & Terrain Ground
    final groundPaint = Paint()
      ..shader = const LinearGradient(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: [
          Color(0xFF061B2B), // Distant oceanic shoreline
          Color(0xFF081C26), // Coastal plain rock
          Color(0xFF0A141A), // Immediate ground underfoot
        ],
      ).createShader(Rect.fromLTWH(0, horizonY, size.width, size.height - horizonY));
    canvas.drawRect(Rect.fromLTWH(0, horizonY, size.width, size.height - horizonY), groundPaint);

    // 3D Perspective Ground Grid & Coastline Waves
    final fovScale = size.height * 0.95;
    final gridPaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.12)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0;

    // Calculate grid offsets based on player position and facing direction
    final pX = world.playerX;
    final pY = world.playerY;
    final pFacing = world.playerFacing;
    final cosF = math.cos(pFacing);
    final sinF = math.sin(pFacing);

    final forwardPos = pX * cosF + pY * sinF;
    final sidePos = pX * sinF - pY * cosF;
    final gridSpacing = 18.0;
    
    final offsetFwd = forwardPos % gridSpacing;
    final offsetSide = sidePos % gridSpacing;

    // 1. Horizontal scrolling lines
    for (double fwd = 5.0; fwd < 200.0; fwd += gridSpacing) {
      double actualFwd = fwd - offsetFwd;
      if (actualFwd < 1.0) continue; // Don't draw behind the camera

      final sy = horizonY + (14.0 / actualFwd) * fovScale;
      if (sy >= horizonY && sy <= size.height) {
        canvas.drawLine(Offset(0, sy), Offset(size.width, sy), gridPaint);
      }
    }

    // 2. Perspective vertical lines converging at the horizon
    for (double side = -160.0; side <= 160.0; side += gridSpacing) {
      double actualSide = side - offsetSide;
      
      // Calculate intersection at the bottom of the screen
      final bottomY = size.height;
      final bottomDist = 14.0 / ((bottomY - horizonY) / fovScale);
      final bottomX = cx + (actualSide / bottomDist) * fovScale;

      // Calculate intersection at a far horizon line to create vanishing point effect
      final horizonDist = 180.0;
      final topY = horizonY + (14.0 / horizonDist) * fovScale;
      final topX = cx + (actualSide / horizonDist) * fovScale;

      canvas.drawLine(Offset(topX, topY), Offset(bottomX, bottomY), gridPaint);
    }

    // C. 3D Projected World Entities (12-Ft Boss Colossus with assets/models/monsters/mecha0.glb)
    _paintFps3dEntities(canvas, size, cx, horizonY, fovScale);

    // D. First-Person Foreground Weapons: Katana Blade (assets/models/weapons/cyberpunk_katana.glb) & Plasma Cannon
    _paintFpsForegroundWeapons(canvas, size);

    // E. FPS Cyberpunk HUD Reticle & Crosshair
    _paintFpsCrosshair(canvas, size, cx, cy);
  }

  void _paintFps3dEntities(Canvas canvas, Size size, double cx, double horizonY, double fovScale) {
    final pFacing = world.playerFacing;
    final cosF = math.cos(pFacing);
    final sinF = math.sin(pFacing);

    final renderList = <_FpsEntityItem>[];

    // 1. 12-Foot Giant Titan Mecha Boss
    final boss = world.bossRobot;
    if (boss != null && !boss.isDead) {
      final dx = boss.x - world.playerX;
      final dy = boss.y - world.playerY;
      final dFwd = dx * cosF + dy * sinF;
      final dRight = dx * sinF - dy * cosF;
      if (dFwd > 8.0) {
        renderList.add(_FpsEntityItem(dist: dFwd, right: dRight, entity: boss, isBoss: true));
      }
    }

    // 2. Squad Companions
    for (final tm in teamWorld.teammates) {
      final dx = tm.x - world.playerX;
      final dy = tm.y - world.playerY;
      final dFwd = dx * cosF + dy * sinF;
      final dRight = dx * sinF - dy * cosF;
      if (dFwd > 6.0) {
        renderList.add(_FpsEntityItem(dist: dFwd, right: dRight, name: tm.callsign, isCompanion: true));
      }
    }

    // 3. C&C Army Units
    for (final e in world.entities) {
      if (e.isDead || e.entityType == EntityType.robotBoss) continue;
      final dx = e.x - world.playerX;
      final dy = e.y - world.playerY;
      final dFwd = dx * cosF + dy * sinF;
      final dRight = dx * sinF - dy * cosF;
      if (dFwd > 6.0) {
        renderList.add(_FpsEntityItem(dist: dFwd, right: dRight, entity: e));
      }
    }

    renderList.sort((a, b) => b.dist.compareTo(a.dist));

    for (final item in renderList) {
      final screenX = cx + (item.right / item.dist) * fovScale;
      final groundY = horizonY + (14.0 / item.dist) * fovScale;
      final scale = (fovScale / item.dist);

      if (screenX < -200 || screenX > size.width + 200 || groundY < horizonY - 100) continue;

      if (item.isBoss) {
        // --- TOWERING 12-FOOT TITAN MECHA-0 BOSS IN 3D PERSPECTIVE ---
        final bw = 48.0 * scale;
        final bh = 85.0 * scale;
        final topY = groundY - bh;

        canvas.drawOval(
          Rect.fromCenter(center: Offset(screenX, groundY), width: bw * 1.5, height: 18 * scale),
          Paint()..color = Colors.redAccent.withValues(alpha: 0.35)..style = PaintingStyle.stroke..strokeWidth = 2.0,
        );

        // If real 3D model from assets/models/monsters/mecha0.glb is loaded, render its genuine 3D geometry!
        final bossMesh = mecha0BossMesh;
        if (bossMesh != null && bossMesh.polygons.isNotEmpty) {
          _render3dModel(
            canvas,
            bossMesh,
            screenX,
            groundY - bh * 0.45,
            1.65 * scale,
            rotY: pFacing + math.pi + math.sin(DateTime.now().millisecondsSinceEpoch / 1000.0) * 0.2,
          );
        } else {
          // Procedural fallback
          final legW = 12 * scale;
          final legH = 34 * scale;
          canvas.drawRect(Rect.fromLTWH(screenX - bw * 0.35, groundY - legH, legW, legH), Paint()..color = const Color(0xFF1E2229));
          canvas.drawRect(Rect.fromLTWH(screenX + bw * 0.35 - legW, groundY - legH, legW, legH), Paint()..color = const Color(0xFF1E2229));

          final torsoH = 36 * scale;
          canvas.drawRect(Rect.fromCenter(center: Offset(screenX, topY + bh * 0.45), width: bw * 0.85, height: torsoH), Paint()..color = const Color(0xFF14161C));

          canvas.drawCircle(
            Offset(screenX, topY + bh * 0.45),
            9 * scale,
            Paint()..color = const Color(0xFFFF1E38)..maskFilter = const MaskFilter.blur(BlurStyle.normal, 6),
          );
          canvas.drawCircle(Offset(screenX, topY + bh * 0.45), 4.5 * scale, Paint()..color = Colors.white);

          canvas.drawRect(Rect.fromLTWH(screenX - bw * 0.58, topY + 8 * scale, 16 * scale, 26 * scale), Paint()..color = const Color(0xFF262C38));
          canvas.drawRect(Rect.fromLTWH(screenX + bw * 0.58 - 16 * scale, topY + 8 * scale, 16 * scale, 26 * scale), Paint()..color = const Color(0xFF262C38));

          for (double ox in [-bw * 0.52, bw * 0.52 - 10 * scale]) {
            for (double oy in [12.0, 18.0, 24.0]) {
              canvas.drawCircle(Offset(screenX + ox + 5 * scale, topY + oy * scale), 2.2 * scale, Paint()..color = const Color(0xFFFF2222));
            }
          }

          canvas.drawRect(Rect.fromLTWH(screenX - bw * 0.5, topY + bh * 0.5, 8 * scale, 32 * scale), Paint()..color = const Color(0xFF384050));
          canvas.drawRect(Rect.fromLTWH(screenX + bw * 0.5 - 8 * scale, topY + bh * 0.5, 8 * scale, 32 * scale), Paint()..color = const Color(0xFF384050));

          canvas.drawRect(Rect.fromCenter(center: Offset(screenX, topY + 12 * scale), width: 18 * scale, height: 14 * scale), Paint()..color = const Color(0xFF1E2229));
          canvas.drawRect(Rect.fromCenter(center: Offset(screenX, topY + 12 * scale), width: 14 * scale, height: 4 * scale), Paint()..color = const Color(0xFFFF1E38));
        }

        final reticlePaint = Paint()
          ..color = Colors.redAccent
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.5;
        canvas.drawCircle(Offset(screenX, topY + bh * 0.45), 24 * scale, reticlePaint);

        _drawLabel(canvas, Offset(screenX, topY - 14 * scale), "⚠ 12-FT TITAN MECHA-0 [${item.dist.toInt()}m] ⚠", Colors.redAccent);
      } else if (item.isCompanion) {
        final companionMesh = mecha5Mesh ?? mecha1Mesh ?? mecha0BossMesh;
        if (companionMesh != null && companionMesh.polygons.isNotEmpty) {
          _render3dModel(
            canvas,
            companionMesh,
            screenX,
            groundY - 25.0 * scale,
            1.05 * scale,
            rotY: pFacing + math.pi,
          );
        } else {
          final cw = 14.0 * scale;
          final ch = 28.0 * scale;
          canvas.drawRect(Rect.fromCenter(center: Offset(screenX, groundY - ch / 2), width: cw, height: ch), Paint()..color = AppConstants.emeraldNeon);
          canvas.drawCircle(Offset(screenX, groundY - ch - 4 * scale), 4 * scale, Paint()..color = Colors.white);
        }
        _drawLabel(canvas, Offset(screenX, groundY - 48.0 * scale), item.name ?? "COMPANION", AppConstants.emeraldNeon);
      } else if (item.entity case final e?) {
        if (e.entityType == EntityType.environmentalTree) {
          // --- 3D PERSPECTIVE C&C TIBERIAN CONIFER GROVE ---
          final treeH = 55.0 * scale;
          final treeW = 28.0 * scale;
          // Tree Trunk
          canvas.drawRect(
            Rect.fromLTWH(screenX - 2.5 * scale, groundY - treeH * 0.35, 5 * scale, treeH * 0.35),
            Paint()..color = const Color(0xFF1B130E),
          );
          // Foliage Cone Layers
          for (int layer = 0; layer < 3; layer++) {
            final lBottom = groundY - treeH * (0.28 + layer * 0.22);
            final lTop = lBottom - treeH * 0.32;
            final lWidth = treeW * (1.0 - layer * 0.25);
            final cPath = Path()
              ..moveTo(screenX, lTop)
              ..lineTo(screenX - lWidth * 0.5, lBottom)
              ..lineTo(screenX + lWidth * 0.5, lBottom)
              ..close();
            canvas.drawPath(
              cPath,
              Paint()..color = (layer == 2) ? const Color(0xFF1E5235) : const Color(0xFF103620),
            );
            canvas.drawPath(
              cPath,
              Paint()
                ..color = AppConstants.emeraldNeon.withValues(alpha: 0.35)
                ..style = PaintingStyle.stroke
                ..strokeWidth = 1.0,
            );
          }
        } else if (e.entityType == EntityType.waterTileDecal) {
          // --- 3D PERSPECTIVE C&C TIDAL WATER BASIN ---
          final poolW = 60.0 * scale;
          final poolH = 18.0 * scale;
          canvas.drawOval(
            Rect.fromCenter(center: Offset(screenX, groundY), width: poolW, height: poolH),
            Paint()
              ..shader = RadialGradient(
                colors: [
                  const Color(0xFF00E5FF).withValues(alpha: 0.65),
                  const Color(0xFF083354).withValues(alpha: 0.8),
                  Colors.transparent,
                ],
              ).createShader(Rect.fromCenter(center: Offset(screenX, groundY), width: poolW, height: poolH)),
          );
          canvas.drawOval(
            Rect.fromCenter(center: Offset(screenX, groundY), width: poolW, height: poolH),
            Paint()..color = AppConstants.cyanNeon.withValues(alpha: 0.4)..style = PaintingStyle.stroke..strokeWidth = 1.2,
          );
        } else if (e.entityType == EntityType.forwardCrawler) {
          // --- 3D PERSPECTIVE C&C GDI MOBILE CRAWLER RIG ---
          final cw = 70.0 * scale;
          final ch = 42.0 * scale;
          final hullPaint = Paint()..color = const Color(0xFF0F3042);
          canvas.drawRRect(
            RRect.fromRectAndRadius(Rect.fromCenter(center: Offset(screenX, groundY - ch * 0.5), width: cw, height: ch), Radius.circular(6 * scale)),
            hullPaint,
          );
          // Tread base
          canvas.drawRect(Rect.fromLTWH(screenX - cw * 0.55, groundY - 8 * scale, cw * 1.1, 8 * scale), Paint()..color = const Color(0xFF12161E));
          // Heavy Command Bridge
          canvas.drawCircle(Offset(screenX, groundY - ch * 0.7), 9 * scale, Paint()..color = AppConstants.amberGold);
          _drawLabel(canvas, Offset(screenX, groundY - ch - 16 * scale), "GDI CRAWLER RIG [${item.dist.toInt()}m]", AppConstants.amberGold);
        } else {
          final unitMesh = mecha1Mesh ?? mecha5Mesh ?? mecha0BossMesh;
          if (unitMesh != null && unitMesh.polygons.isNotEmpty) {
            _render3dModel(
              canvas,
              unitMesh,
              screenX,
              groundY - 20.0 * scale,
              0.85 * scale,
              rotY: pFacing + math.pi,
            );
          } else {
            final uw = 24.0 * scale;
            final uh = 14.0 * scale;
            final uColor = e.isSelected ? AppConstants.cyanNeon : const Color(0xFF1A3848);
            canvas.drawRect(Rect.fromCenter(center: Offset(screenX, groundY - uh / 2), width: uw, height: uh), Paint()..color = uColor);
          }
          _drawLabel(canvas, Offset(screenX, groundY - 40.0 * scale), e.name.split(' ').first, e.isSelected ? AppConstants.cyanNeon : Colors.white70);
        }
      }
    }
  }

  void _paintFpsForegroundWeapons(Canvas canvas, Size size) {
    final bobY = math.sin(walkBobTimer) * 6.0;
    final bobX = math.cos(walkBobTimer * 0.5) * 4.0;

    // --- 1. LEFT FOREARM: CYBERNETIC PLASMA CANNON ---
    final cannonOriginX = size.width * 0.22 + bobX;
    final cannonOriginY = size.height * 0.88 + bobY;
    final recoil = muzzleFlashAnim * 18.0;

    final gauntletPaint = Paint()..color = const Color(0xFF121B24);
    final gauntletPath = Path()
      ..moveTo(cannonOriginX - 45, size.height)
      ..lineTo(cannonOriginX - 25, cannonOriginY + 25 + recoil)
      ..lineTo(cannonOriginX + 25, cannonOriginY + 25 + recoil)
      ..lineTo(cannonOriginX + 45, size.height)
      ..close();
    canvas.drawPath(gauntletPath, gauntletPaint);

    final barrelPaint = Paint()..color = const Color(0xFF1F3545);
    canvas.drawRRect(
      RRect.fromRectAndRadius(Rect.fromCenter(center: Offset(cannonOriginX - 10, cannonOriginY + recoil), width: 12, height: 50), const Radius.circular(4)),
      barrelPaint,
    );
    canvas.drawRRect(
      RRect.fromRectAndRadius(Rect.fromCenter(center: Offset(cannonOriginX + 10, cannonOriginY + recoil), width: 12, height: 50), const Radius.circular(4)),
      barrelPaint,
    );

    final conduitPaint = Paint()
      ..color = AppConstants.cyanNeon
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2.4;
    canvas.drawLine(Offset(cannonOriginX - 10, cannonOriginY + 20 + recoil), Offset(cannonOriginX - 10, cannonOriginY - 18 + recoil), conduitPaint);
    canvas.drawLine(Offset(cannonOriginX + 10, cannonOriginY + 20 + recoil), Offset(cannonOriginX + 10, cannonOriginY - 18 + recoil), conduitPaint);

    if (muzzleFlashAnim > 0.05) {
      final flashPaint = Paint()
        ..color = Colors.white.withValues(alpha: muzzleFlashAnim.clamp(0.0, 1.0))
        ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 8);
      canvas.drawCircle(Offset(cannonOriginX, cannonOriginY - 26 + recoil), 28 * muzzleFlashAnim, flashPaint);

      final flashCore = Paint()..color = AppConstants.cyanNeon;
      canvas.drawCircle(Offset(cannonOriginX, cannonOriginY - 26 + recoil), 16 * muzzleFlashAnim, flashCore);
    }

    // --- 2. RIGHT HAND: HIGH-FREQUENCY CELESTIAL KATANA BLADE ---
    // Rendered with assets/models/weapons/cyberpunk_katana.glb when loaded!
    final katanaBaseX = size.width * 0.78 + bobX;
    final katanaBaseY = size.height * 0.88 + bobY;
    final slashOffset = slashAnim * 55.0;

    final kMesh = katanaMesh;
    if (kMesh != null && kMesh.polygons.isNotEmpty) {
      _render3dModel(
        canvas,
        kMesh,
        katanaBaseX - slashOffset * 0.4,
        katanaBaseY - slashOffset * 0.25,
        2.2,
        rotX: -0.2,
        rotY: -0.6 + slashOffset * 0.02,
        rotZ: -0.75 + slashAnim * 0.45,
      );
    } else {
      // Procedural fallback
      final hiltPaint = Paint()..color = const Color(0xFF141920);
      canvas.drawRect(Rect.fromCenter(center: Offset(katanaBaseX, katanaBaseY), width: 14, height: 35), hiltPaint);

      canvas.drawCircle(Offset(katanaBaseX, katanaBaseY - 18), 12, Paint()..color = AppConstants.amberGold);
      canvas.drawCircle(Offset(katanaBaseX, katanaBaseY - 18), 6, Paint()..color = Colors.white);

      final bladeTipX = katanaBaseX - 45.0 - slashOffset;
      final bladeTipY = size.height * 0.42 - slashOffset * 0.5;

      final bladePath = Path()
        ..moveTo(katanaBaseX - 5, katanaBaseY - 18)
        ..lineTo(bladeTipX, bladeTipY)
        ..lineTo(katanaBaseX + 5, katanaBaseY - 18)
        ..close();
      canvas.drawPath(bladePath, Paint()..color = Colors.white);

      final edgePaint = Paint()
        ..color = AppConstants.cyanNeon
        ..strokeWidth = 3.5
        ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4);
      canvas.drawLine(Offset(katanaBaseX, katanaBaseY - 18), Offset(bladeTipX, bladeTipY), edgePaint);
    }

    if (slashAnim > 0.05) {
      final bladeTipX = katanaBaseX - 45.0 - slashOffset;
      final bladeTipY = size.height * 0.42 - slashOffset * 0.5;
      final arcPath = Path()
        ..moveTo(bladeTipX - 80 * slashAnim, bladeTipY + 40 * slashAnim)
        ..quadraticBezierTo(size.width * 0.5, size.height * 0.45, katanaBaseX, katanaBaseY);
      final slashPaint = Paint()
        ..color = AppConstants.cyanNeon.withValues(alpha: slashAnim.clamp(0.0, 1.0))
        ..strokeWidth = 6.0 * slashAnim
        ..style = PaintingStyle.stroke
        ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 6);
      canvas.drawPath(arcPath, slashPaint);
    }
  }

  void _render3dModelWithSize(
    Canvas canvas,
    Mesh3D mesh,
    double cx,
    double cy,
    double targetPixelSize, {
    double rotX = 0.0,
    double rotY = 0.0,
    double rotZ = 0.0,
  }) {
    if (mesh.polygons.isEmpty) return;
    final scale = targetPixelSize / mesh.maxDimension;
    _render3dModel(canvas, mesh, cx, cy, scale, rotX: rotX, rotY: rotY, rotZ: rotZ);
  }

  void _render3dModel(
    Canvas canvas,
    Mesh3D mesh,
    double cx,
    double cy,
    double modelScale, {
    double rotX = 0.0,
    double rotY = 0.0,
    double rotZ = 0.0,
  }) {
    if (mesh.polygons.isEmpty) return;

    final cosY = math.cos(rotY);
    final sinY = math.sin(rotY);
    final cosX = math.cos(rotX);
    final sinX = math.sin(rotX);
    final cosZ = math.cos(rotZ);
    final sinZ = math.sin(rotZ);

    final renderedPolys = <_RenderedPoly>[];

    for (final poly in mesh.polygons) {
      final verts = poly.vertices;
      if (verts.length < 3) continue;

      final screenPts = <Offset>[];
      double sumZ = 0.0;

      // Transform 3D vertices
      final rotVerts = <Vertex3D>[];
      for (final v in verts) {
        final vx = v.x * modelScale;
        final vy = v.y * modelScale;
        final vz = v.z * modelScale;

        // Yaw
        final x1 = vx * cosY - vz * sinY;
        final z1 = vx * sinY + vz * cosY;

        // Pitch
        final y2 = vy * cosX - z1 * sinX;
        final z2 = vy * sinX + z1 * cosX;

        // Roll
        final x3 = x1 * cosZ - y2 * sinZ;
        final y3 = x1 * sinZ + y2 * cosZ;

        sumZ += z2;
        rotVerts.add(Vertex3D(x3, y3, z2));
        screenPts.add(Offset(cx + x3, cy - y3));
      }

      // Directional illumination normal
      final v0 = rotVerts[0];
      final v1 = rotVerts[1];
      final v2 = rotVerts[2];
      final ax = v1.x - v0.x;
      final ay = v1.y - v0.y;
      final az = v1.z - v0.z;
      final bx = v2.x - v0.x;
      final by = v2.y - v0.y;
      final bz = v2.z - v0.z;

      final nx = ay * bz - az * by;
      final ny = az * bx - ax * bz;
      final nz = ax * by - ay * bx;
      final len = math.sqrt(nx * nx + ny * ny + nz * nz);
      final normX = len > 0 ? nx / len : 0.0;
      final normY = len > 0 ? ny / len : 0.0;
      final normZ = len > 0 ? nz / len : 1.0;

      final lightDot = (normX * (-0.4) + normY * 0.6 + normZ * 0.7).abs().clamp(0.25, 1.0);
      final baseC = poly.emissiveColor ?? poly.baseColor;
      final shadedColor = Color.fromARGB(
        255,
        ((baseC.r * 255) * lightDot).toInt().clamp(0, 255),
        ((baseC.g * 255) * lightDot).toInt().clamp(0, 255),
        ((baseC.b * 255) * lightDot).toInt().clamp(0, 255),
      );

      final avgZ = sumZ / verts.length;
      renderedPolys.add(_RenderedPoly(
        points: screenPts,
        avgZ: avgZ,
        color: shadedColor,
      ));
    }

    // Painter's algorithm: sort back to front (furthest Z drawn first)
    renderedPolys.sort((a, b) => a.avgZ.compareTo(b.avgZ));

    final fillPaint = Paint()..style = PaintingStyle.fill;
    final strokePaint = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = 0.5;

    for (final rPoly in renderedPolys) {
      if (rPoly.points.length < 3) continue;

      final pPath = Path()..moveTo(rPoly.points[0].dx, rPoly.points[0].dy);
      for (int i = 1; i < rPoly.points.length; i++) {
        pPath.lineTo(rPoly.points[i].dx, rPoly.points[i].dy);
      }
      pPath.close();

      fillPaint.color = rPoly.color;
      strokePaint.color = rPoly.color.withValues(alpha: 0.35);

      canvas.drawPath(pPath, fillPaint);
      canvas.drawPath(pPath, strokePaint);
    }
  }

  void _paintFpsCrosshair(Canvas canvas, Size size, double cx, double cy) {
    final reticlePaint = Paint()
      ..color = AppConstants.cyanNeon.withValues(alpha: 0.85)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.4;

    canvas.drawCircle(Offset(cx, cy), 18, reticlePaint);
    canvas.drawCircle(Offset(cx, cy), 2.5, Paint()..color = AppConstants.cyanNeon);

    canvas.drawLine(Offset(cx - 26, cy), Offset(cx - 19, cy), reticlePaint);
    canvas.drawLine(Offset(cx + 19, cy), Offset(cx + 26, cy), reticlePaint);
    canvas.drawLine(Offset(cx, cy - 26), Offset(cx, cy - 19), reticlePaint);
    canvas.drawLine(Offset(cx, cy + 19), Offset(cx, cy + 26), reticlePaint);

    const compassTapeY = 85.0;
    final headingDeg = (world.playerFacing * 180.0 / math.pi) % 360.0;
    final normalizedDeg = headingDeg < 0 ? headingDeg + 360.0 : headingDeg;
    _drawLabel(
      canvas,
      Offset(cx, compassTapeY),
      "▲ HDG ${normalizedDeg.toInt().toString().padLeft(3, '0')}° // FPS TACTICAL VISOR",
      AppConstants.cyanNeon,
    );
  }

  double _sampleHeight(double wx, double wy) {
    final home = teamWorld.homeNode;
    final dHome = math.sqrt(math.pow(wx - home.x, 2) + math.pow(wy - home.y, 2));
    if (dHome < 65) {
      return 10.0;
    } else if (dHome < 90) {
      final t = (dHome - 65) / 25.0;
      return 10.0 * (1.0 - t);
    }

    final dCrater = math.sqrt(math.pow(wx - 140, 2) + math.pow(wy - (-120), 2));
    if (dCrater < 65) {
      if (dCrater < 35) {
        return -18.0 * (1.0 - dCrater / 35.0);
      } else {
        final t = (dCrater - 35) / 30.0;
        return math.sin(t * math.pi) * 15.0;
      }
    }

    final h1 = math.sin(wx * 0.012) * math.cos(wy * 0.014) * 24.0;
    final h2 = math.sin((wx + wy) * 0.026) * 12.0;
    final h3 = math.cos(wx * 0.05) * math.sin(wy * 0.05) * 5.0;
    return h1 + h2 + h3;
  }

  _SpherePoint _worldToPlanar(double wx, double wy, Offset center) {
    final zoom = (260.0 / cameraDistance.clamp(1.8, 1500.0)) * 1.6;
    final h = _sampleHeight(wx, wy);
    final playerH = _sampleHeight(world.playerX, world.playerY);
    final sx = center.dx + (wx - world.playerX) * zoom;
    final sy = center.dy - (wy - world.playerY) * zoom - ((h - playerH) * zoom * 0.35);
    return _SpherePoint(sx, sy, 1.0);
  }

  _SpherePoint _worldToSpherical(double wx, double wy, Offset center, double R) {
    final lon = MmoGameCanvasState.baseLon + wx * MmoGameCanvasState.coordScale;
    final lat = (MmoGameCanvasState.baseLat + wy * MmoGameCanvasState.coordScale).clamp(-math.pi * 0.485, math.pi * 0.485);
    return _projectSpherical(lat, lon, center, R);
  }

  _SpherePoint _worldToSphere(double wx, double wy, Offset center, double R) {
    if (cameraDistance <= MmoGameCanvasState.globeTransitionDistance) {
      return _worldToPlanar(wx, wy, center);
    }
    return _worldToSpherical(wx, wy, center, R);
  }

  _SpherePoint _projectSpherical(double lat, double lon, Offset center, double R) {
    final dLon = lon - yaw;

    final x = R * math.cos(lat) * math.sin(dLon);
    final y = R * math.sin(lat);
    final z = R * math.cos(lat) * math.cos(dLon);

    final cosP = math.cos(pitch);
    final sinP = math.sin(pitch);
    final yPrime = y * cosP - z * sinP;
    final zPrime = y * sinP + z * cosP;

    return _SpherePoint(center.dx + x, center.dy - yPrime, zPrime);
  }

  void _drawLabel(Canvas canvas, Offset offset, String text, Color color) {
    final tp = TextPainter(
      text: TextSpan(
        text: text,
        style: TextStyle(color: color, fontSize: 9, fontWeight: FontWeight.bold),
      ),
      textDirection: TextDirection.ltr,
    )..layout();
    tp.paint(canvas, Offset(offset.dx - tp.width / 2, offset.dy));
  }

  @override
  bool shouldRepaint(covariant _SeraphimWorldPainter oldDelegate) => true;
}

class _SpherePoint {
  final double x;
  final double y;
  final double z;
  _SpherePoint(this.x, this.y, this.z);
}

class _FpsEntityItem {
  final double dist;
  final double right;
  final WorldEntity? entity;
  final String? name;
  final bool isBoss;
  final bool isCompanion;

  _FpsEntityItem({
    required this.dist,
    required this.right,
    this.entity,
    this.name,
    this.isBoss = false,
    this.isCompanion = false,
  });
}

class _RenderedPoly {
  final List<Offset> points;
  final double avgZ;
  final Color color;

  const _RenderedPoly({
    required this.points,
    required this.avgZ,
    required this.color,
  });
}
