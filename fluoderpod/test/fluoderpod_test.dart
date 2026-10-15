import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoderpod/fluoderpod.dart';

void main() {
  group('CyanNativeBindings Tests', () {
    setUp(() {
      CyanNativeBindings.resetInstance();
    });

    test('verifies fallback / mock bindings when native library is loaded', () {
      final bindings = CyanNativeBindings(mockFallback: true);
      expect(bindings, isNotNull);

      // XR Subsystem
      expect(bindings.initOpenXR(), isTrue);
      expect(bindings.startPassthrough(), isTrue);
      expect(bindings.startHandTracking(), isTrue);
      expect(bindings.initSpatialAudio(), isTrue);
      expect(bindings.isXrSessionRunning(), isTrue);
      expect(bindings.getXrBatteryLevel(), greaterThan(0.0));
      expect(bindings.shutdownOpenXR(), isTrue);

      // Android Auto Subsystem
      expect(bindings.initAndroidAuto(), isTrue);
      expect(bindings.isCarScreenConnected(), isTrue);
      expect(bindings.sendCarNavigationEvent(1), isTrue);
      expect(bindings.sendCarNavigationEvent(-1), isFalse);
      expect(bindings.shutdownAndroidAuto(), isTrue);

      // Game Controller Subsystem
      expect(bindings.initGameController(), isTrue);
      expect(bindings.readControllerInput(), isTrue);
      expect(bindings.triggerHapticFeedback(), isTrue);

      final ctrl = bindings.getControllerState(controllerId: 0);
      expect(ctrl, isNotNull);
      expect(ctrl!.isConnected, isTrue);
      expect(ctrl.batteryPercentage, equals(1.0));
      expect(ctrl.toString(), contains('CyanControllerState'));
      expect(bindings.shutdownGameController(), isTrue);
    });
  });

  group('Riverpod State & Providers Tests', () {
    test('cyanNetworkProvider initial state and mutations', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final initialState = container.read(cyanNetworkProvider);
      expect(initialState.isConnected, isFalse);
      expect(initialState.selectedNodeId, isEmpty);
      expect(initialState.averageLatencyMs, equals(0));
      expect(initialState.activeNodes, isEmpty);
      expect(initialState.isSyncing, isFalse);

      final notifier = container.read(cyanNetworkProvider.notifier);
      notifier.selectNode('node-ap-east');
      expect(container.read(cyanNetworkProvider).selectedNodeId, equals('node-ap-east'));

      notifier.updateLatency(35);
      expect(container.read(cyanNetworkProvider).averageLatencyMs, equals(35));

      notifier.setSyncing(true, 0.75);
      expect(container.read(cyanNetworkProvider).isSyncing, isTrue);
      expect(container.read(cyanNetworkProvider).syncProgress, equals(0.75));

      notifier.setConnected(false);
      expect(container.read(cyanNetworkProvider).isConnected, isFalse);
    });

    test('cyanHardwareProvider telemetry queries and actions', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final hardware = container.read(cyanHardwareProvider);
      expect(hardware.isXrActive, isTrue);
      expect(hardware.isCarConnected, isTrue);
      expect(hardware.xrBattery, greaterThan(0.0));

      final notifier = container.read(cyanHardwareProvider.notifier);
      expect(notifier.triggerHapticFeedback(), isTrue);
      expect(notifier.sendCarNavStep(2), isTrue);

      notifier.refreshTelemetry();
      expect(container.read(cyanHardwareProvider).isXrActive, isTrue);
    });
  });

  group('Cyan UI Widgets Tests', () {
    testWidgets('CyanGlobeOverview renders and triggers node selection', (tester) async {
      CyanNode? selected;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: SizedBox(
                width: 300,
                height: 300,
                child: CyanGlobeOverview(
                  onNodeSelected: (node) {
                    selected = node;
                  },
                ),
              ),
            ),
          ),
        ),
      );

      expect(find.text('CYAN NETWORK'), findsOneWidget);
      expect(find.byIcon(Icons.public), findsOneWidget);

      // Pan to trigger rotation and pump a frame (avoid pumpAndSettle due to repeating pulse)
      await tester.drag(find.text('CYAN NETWORK'), const Offset(50, 0));
      await tester.pump(const Duration(milliseconds: 100));

      // Tap on one of the node circles if present
      final iconFinder = find.byIcon(Icons.circle);
      if (iconFinder.evaluate().isNotEmpty) {
        await tester.tap(iconFinder.first);
        await tester.pump(const Duration(milliseconds: 100));
        expect(selected, isNotNull);
      }
    });

    testWidgets('FluoritePopupMenu renders items and callbacks', (tester) async {
      bool navTapped = false;
      bool hudTapped = false;
      bool exitTapped = false;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: FluoritePopupMenu(
              onNavigate: () => navTapped = true,
              onToggleHud: () => hudTapped = true,
              onExit: () => exitTapped = true,
            ),
          ),
        ),
      );

      expect(find.text('FLUORITE MENU'), findsOneWidget);
      expect(find.text('Navigate Network'), findsOneWidget);
      expect(find.text('Toggle Tactical HUD'), findsOneWidget);
      expect(find.text('Return to Overview'), findsOneWidget);

      await tester.tap(find.text('Navigate Network'));
      expect(navTapped, isTrue);

      await tester.tap(find.text('Toggle Tactical HUD'));
      expect(hudTapped, isTrue);

      await tester.tap(find.text('Return to Overview'));
      expect(exitTapped, isTrue);
    });

    testWidgets('CyanTacticalHud renders reticle and telemetry metrics', (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            cyanHardwareProvider.overrideWith(
                () => CyanHardwareNotifier()..state = const CyanHardwareTelemetry(isXrActive: true, isCarConnected: true, isFallbackMode: false))
          ],
          child: const MaterialApp(
            home: Scaffold(
              body: CyanTacticalHud(
                latencyMs: 15,
                batteryLevel: 0.88,
                activeNodeName: "Tokyo Gateway",
                child: SizedBox(width: 400, height: 400),
              ),
            ),
          ),
        ),
      );

      expect(find.text('Tokyo Gateway • 15ms'), findsOneWidget);
      expect(find.text('XR'), findsOneWidget);
      expect(find.text('AUTO'), findsOneWidget);
      expect(find.text('88%'), findsOneWidget);
    });

    testWidgets('CyanDashboard switches between Overview, Immersive, and Tactical modes',
        (tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            cyanHardwareProvider.overrideWith(
                () => CyanHardwareNotifier()..state = const CyanHardwareTelemetry(isXrActive: false, isCarConnected: false, isFallbackMode: true))
          ],
          child: const MaterialApp(
            home: CyanDashboard(
              globeWidget: Text('Globe View'),
              immersiveAppWidget: Text('Immersive View'),
              initialHudVisible: false,
            ),
          ),
        ),
      );

      // We need to wait for Future.microtask to finish in build
      await tester.pumpAndSettle();

      // Initial overview
      expect(find.text('Globe View'), findsOneWidget);
      expect(find.text('Overview'), findsOneWidget);
      expect(find.text('Immersive'), findsOneWidget);
      expect(find.text('Tactical'), findsOneWidget);

      // Switch to Immersive
      await tester.tap(find.text('Immersive'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.text('Immersive View'), findsOneWidget);

      // Switch to Tactical
      await tester.tap(find.text('Tactical'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.text('Immersive View'), findsOneWidget);
      // Tactical mode displays the Tactical HUD
      expect(find.text('XR'), findsOneWidget);

      // Switch back to Overview
      await tester.tap(find.text('Overview'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.text('Globe View'), findsOneWidget);
    });

    testWidgets('CyanGlobeOverview renders both nodes and live flight trackers',
        (tester) async {
      final flight = EntityPacket.fromFlight(
        icao24: 'A1B2C3',
        latitude: 40.7128,
        longitude: -74.0060,
        altitudeMeters: 10500,
        callsign: 'UAL123',
      );

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SizedBox(
              width: 400,
              height: 400,
              child: CyanGlobeOverview(
                flights: [flight],
              ),
            ),
          ),
        ),
      );

      expect(find.byType(CyanGlobeOverview), findsOneWidget);
      expect(find.byIcon(Icons.flight), findsWidgets);
    });

    testWidgets('FluoderpodFallbackView renders fallback radar and entity counts',
        (tester) async {
      final flight = EntityPacket.fromFlight(
        icao24: 'XYZ789',
        latitude: 51.5074,
        longitude: -0.1278,
        callsign: 'BAW456',
      );
      const task = EntityPacket(
        id: 'task-101',
        x: 139.6917,
        y: 35.6895,
        type: FluoderpodEntityType.task,
        status: 1,
        bountyMicro: 50000000,
      );

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SizedBox(
              width: 500,
              height: 500,
              child: FluoderpodFallbackView(
                entities: [flight, task],
                activeGeofenceZone: 'TOKYO-DOCK-1',
                targetFps: 60,
              ),
            ),
          ),
        ),
      );

      expect(find.text('FALLBACK RADAR • 60 FPS'), findsOneWidget);
      expect(find.text('GEOFENCE: TOKYO-DOCK-1'), findsOneWidget);
      expect(find.text('1 Flights'), findsOneWidget);
      expect(find.text('1 Tasks'), findsOneWidget);
      expect(find.text('2 Tracked'), findsOneWidget);
    });
  });

  group('Entity Ingestion & 64-Byte Packet Layout Tests', () {
    test('strictly validates 64-byte little-endian wire packet layout', () {
      expect(EntityPacketEncoder.packetSize, equals(64));

      final flight = EntityPacket.fromFlight(
        icao24: 'TEST01',
        latitude: 45.5,
        longitude: -73.5,
        altitudeMeters: 3000.0,
        velocityMps: 220.0,
        callsign: 'ACA804',
      );

      const task = EntityPacket(
        id: 'task-geo-1',
        x: -122.4194,
        y: 37.7749,
        z: 15.0,
        type: FluoderpodEntityType.task,
        status: 2,
        faction: 1,
        bountyMicro: 25000000, // 25.0 USDC
      );

      final batch = [flight, task];
      final encoded = EntityPacketEncoder.encodeBatch(batch);

      // Total length must be exactly 2 * 64 = 128 bytes
      expect(encoded.length, equals(128));

      // Decode batch
      final decoded = EntityPacketDecoder.decodeBatch(encoded);
      expect(decoded.length, equals(2));

      // Verify Flight entity fields
      expect(decoded[0].type, equals(FluoderpodEntityType.aircraft));
      expect(decoded[0].x, closeTo(-73.5, 0.0001));
      expect(decoded[0].y, closeTo(45.5, 0.0001));
      expect(decoded[0].z, closeTo(3000.0, 0.0001));

      // Verify Task entity fields
      expect(decoded[1].type, equals(FluoderpodEntityType.task));
      expect(decoded[1].x, closeTo(-122.4194, 0.0001));
      expect(decoded[1].y, closeTo(37.7749, 0.0001));
      expect(decoded[1].z, closeTo(15.0, 0.0001));
      expect(decoded[1].status, equals(2));
      expect(decoded[1].faction, equals(1));
      expect(decoded[1].bountyMicro, equals(25000000));
    });

    test('EntityIngestApi manages and filters entities correctly', () {
      final api = EntityIngestApi();

      api.ingest(EntityPacket.fromFlight(
        icao24: 'AIR01',
        latitude: 10.0,
        longitude: 20.0,
      ));

      api.ingest(const EntityPacket(
        id: 'task-1',
        x: 10.0,
        y: 20.0,
        type: FluoderpodEntityType.task,
      ));

      expect(api.getAll().length, equals(2));
      expect(api.getByType(FluoderpodEntityType.aircraft).length, equals(1));
      expect(api.getByType(FluoderpodEntityType.task).length, equals(1));

      final rawBytes = api.encodeAll();
      expect(rawBytes.length, equals(128));

      api.clear();
      expect(api.getAll(), isEmpty);
    });

    test('cyanTelemetryProvider updates flights and geofence state', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final notifier = container.read(cyanTelemetryProvider.notifier);
      expect(container.read(cyanTelemetryProvider).flightCount, equals(0));

      notifier.ingestFlight(
        icao24: 'AIRCRAFT_1',
        latitude: 35.0,
        longitude: 139.0,
        callsign: 'JL001',
      );

      final state = container.read(cyanTelemetryProvider);
      expect(state.flightCount, equals(1));
      expect(state.activeEntities.first.type, equals(FluoderpodEntityType.aircraft));

      notifier.setGeofenceZones(['RESTRICTED-AIRSPACE-1', 'AIRPORT-ZONE']);
      expect(container.read(cyanTelemetryProvider).activeGeofenceZones.length, equals(2));

      notifier.setTargetFps(24);
      expect(container.read(cyanTelemetryProvider).targetFps, equals(24));
    });
  });

  group('Fluonder Foundation Tests', () {
    test('ECEF and Geodetic WGS-84 coordinate transforms', () {
      const geo = FluonderGeodetic(
        latitude: 37.7749,
        longitude: -122.4194,
        altitudeMeters: 50.0,
      );

      final ecef = geo.toEcef();
      expect(ecef.magnitude, closeTo(Wgs84.a, 50000.0));

      final roundTripGeo = ecef.toGeodetic();
      expect(roundTripGeo.latitude, closeTo(37.7749, 0.0001));
      expect(roundTripGeo.longitude, closeTo(-122.4194, 0.0001));
      expect(roundTripGeo.altitudeMeters, closeTo(50.0, 1.0));

      // Great circle interpolation
      const target = FluonderGeodetic(
        latitude: 40.7128,
        longitude: -74.0060,
      );
      final midPoint = FluonderGeodetic.interpolateGreatCircle(geo, target, 0.5);
      expect(midPoint.latitude, greaterThan(35.0));
      expect(midPoint.longitude, lessThan(-74.0));
    });

    test('FluonderAstronomy subsolar and daylight calculation', () {
      final utcNoon = DateTime.utc(2026, 6, 21, 12, 0, 0);
      final subsolar = FluonderAstronomy.calculateSubsolarPoint(utcNoon);

      // June 21 summer solstice: subsolar latitude should be near +23.4°
      expect(subsolar.latitude, closeTo(23.4, 1.0));
      // Noon at UTC: subsolar longitude should be near 0°
      expect(subsolar.longitude, closeTo(0.0, 5.0));

      // Noon at Greenwich should be daylight
      const greenwich = FluonderGeodetic(latitude: 51.4769, longitude: 0.0);
      expect(FluonderAstronomy.isDaylight(greenwich, utcNoon), isTrue);
    });

    test('CyanNode integrates with Fluonder coordinates', () {
      const node = CyanNode(
        id: 'node-test',
        name: 'Test Node',
        latitude: 50.1,
        longitude: 8.6,
        latencyMs: 20,
      );

      expect(node.geodetic.latitude, equals(50.1));
      expect(node.ecef.magnitude, greaterThan(6300000.0));
    });

    testWidgets('FluonderGlobe widget renders without error', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: FluonderGlobe(
              nodes: [
                FluonderGeodetic(latitude: 40.7, longitude: -74.0),
                FluonderGeodetic(latitude: 50.1, longitude: 8.6),
              ],
            ),
          ),
        ),
      );

      await tester.pump();
      expect(find.byType(FluonderGlobe), findsOneWidget);
    });
  });

  group('Pillar Upgrades & Enhancements Tests', () {
    test('NativeEntityRingBuffer zero-copy batch streaming', () {
      final ringBuffer = NativeEntityRingBuffer(capacity: 100);
      expect(ringBuffer.count, equals(0));
      expect(ringBuffer.rawBuffer.length, equals(100 * 64));

      final flight = EntityPacket.fromFlight(
        icao24: 'A00001',
        latitude: 37.77,
        longitude: -122.41,
        altitudeMeters: 10000,
        velocityMps: 250,
      );

      ringBuffer.pushBatch([flight]);
      expect(ringBuffer.count, equals(1));
      expect(ringBuffer.activeBytes.length, equals(64));

      // Verify that decoding the active bytes matches the ingested packet
      final decoded = EntityPacketDecoder.decodeBatch(ringBuffer.activeBytes);
      expect(decoded.length, equals(1));
      expect(decoded.first.x, closeTo(-122.41, 0.0001));
      expect(decoded.first.y, closeTo(37.77, 0.0001));

      ringBuffer.reset();
      expect(ringBuffer.count, equals(0));
    });

    test('ViewportQuadTree spatial partitioning and culling', () {
      const bounds = GeodeticBoundingBox(
        minLon: -180.0,
        maxLon: 180.0,
        minLat: -90.0,
        maxLat: 90.0,
      );
      final quadtree = ViewportQuadTree(bounds);

      final p1 = EntityPacket.fromFlight(
        icao24: 'US-EAST',
        latitude: 40.0,
        longitude: -75.0,
      );
      final p2 = EntityPacket.fromFlight(
        icao24: 'EU-CENTRAL',
        latitude: 50.0,
        longitude: 10.0,
      );
      final p3 = EntityPacket.fromFlight(
        icao24: 'AP-EAST',
        latitude: 35.0,
        longitude: 140.0,
      );

      quadtree.insert(p1);
      quadtree.insert(p2);
      quadtree.insert(p3);

      // Query only North American region
      const usViewport = GeodeticBoundingBox(
        minLon: -100.0,
        maxLon: -50.0,
        minLat: 20.0,
        maxLat: 60.0,
      );
      final usResults = quadtree.query(usViewport);
      expect(usResults.length, equals(1));
      expect(usResults.first.id, contains('US-EAST'));

      // Query global viewport
      final allResults = quadtree.query(bounds);
      expect(allResults.length, equals(3));
    });

    test('Granular Riverpod Selectors isolate updates', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      expect(container.read(cyanConnectionStatusProvider), isFalse);
      expect(container.read(cyanSelectedNodeProvider), isEmpty);
      expect(container.read(cyanLatencyProvider), equals(0));
      expect(container.read(cyanFlightCountProvider), equals(0));

      final netNotifier = container.read(cyanNetworkProvider.notifier);
      netNotifier.updateLatency(15);
      expect(container.read(cyanLatencyProvider), equals(15));

      netNotifier.handleGossipEvent({
        'type': 'event',
        'topic': CyanTopics.mesh,
        'event': {
          'id': 'evt_1',
          'did': 'did:nexus:abc',
          'eventType': 'MESH_HEARTBEAT',
          'payload': {
            'nodeId': 'pi-node-1',
            'lat': 30.27,
            'lon': -97.74,
            'capabilities': {'stun': true, 'turn': true, 'heliumMesh': true},
          },
          'signature': '',
          'createdAt': 0,
        },
      });
      expect(container.read(cyanActiveNodesProvider), equals(['pi-node-1']));
      expect(container.read(cyanNetworkProvider).peers['did:nexus:abc']!.capabilities.heliumMesh, isTrue);

      final telNotifier = container.read(cyanTelemetryProvider.notifier);
      telNotifier.ingestFlight(
        icao24: 'TEST01',
        latitude: 0,
        longitude: 0,
      );
      expect(container.read(cyanFlightCountProvider), equals(1));
    });

    testWidgets('CyanGlobeOverview renders with great-circle corridors and clusters', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: CyanGlobeOverview(
              nodes: [
                const CyanNode(
                  id: 'n1',
                  name: 'Node 1',
                  latitude: 40.0,
                  longitude: -74.0,
                  latencyMs: 15,
                  isHomebase: true,
                ),
                // Nearby node to trigger spatial clustering (<25px)
                const CyanNode(
                  id: 'n2',
                  name: 'Node 2',
                  latitude: 40.05,
                  longitude: -73.95,
                  latencyMs: 16,
                ),
                const CyanNode(
                  id: 'n3',
                  name: 'Node 3',
                  latitude: 50.0,
                  longitude: 8.0,
                  latencyMs: 25,
                ),
              ],
            ),
          ),
        ),
      );

      await tester.pump();
      expect(find.byType(CyanGlobeOverview), findsOneWidget);
    });
  });

  group('High-Res GeoJSON / TopoJSON Vector Map (Celestia-Punk Hologram) Tests', () {
    test('Natural Earth 110m dataset replaces 15-vertex arrays with hundreds of vector vertices', () {
      final dataset = NaturalEarth110mData.dataset;

      // Must have all major continents and key islands
      expect(dataset.features.length, greaterThanOrEqualTo(10));

      final names = dataset.features.map((f) => f.name).toSet();
      expect(names, containsAll([
        'Africa',
        'Eurasia',
        'North America',
        'South America',
        'Antarctica',
        'Australia',
        'Greenland',
        'Madagascar',
        'Great Britain',
        'Japan',
      ]));

      // Verify each continent has high-resolution vertex geometry far exceeding 15 vertices
      final africa = dataset.features.firstWhere((f) => f.name == 'Africa');
      expect(africa.totalVertices, greaterThan(40));

      final eurasia = dataset.features.firstWhere((f) => f.name == 'Eurasia');
      expect(eurasia.totalVertices, greaterThan(60));

      final northAmerica = dataset.features.firstWhere((f) => f.name == 'North America');
      expect(northAmerica.totalVertices, greaterThan(40));

      final southAmerica = dataset.features.firstWhere((f) => f.name == 'South America');
      expect(southAmerica.totalVertices, greaterThan(20));

      // Global total vertices must be substantial (hundreds of points)
      expect(dataset.totalVertices, greaterThan(300));

      // Coordinates bounds validation
      for (final feature in dataset.features) {
        for (final poly in feature.polygons) {
          for (final pt in poly.exteriorRing) {
            expect(pt.latitude, inInclusiveRange(-90.0, 90.0));
            expect(pt.longitude, inInclusiveRange(-180.0, 180.0));
          }
        }
      }
    });

    test('GeoVectorDataset parses standard GeoJSON FeatureCollection with Polygons and MultiPolygons', () {
      const geoJsonSample = '''
      {
        "type": "FeatureCollection",
        "features": [
          {
            "type": "Feature",
            "id": "polygon-sample",
            "properties": {"name": "Test Island"},
            "geometry": {
              "type": "Polygon",
              "coordinates": [
                [[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0], [-10.0, -10.0]]
              ]
            }
          },
          {
            "type": "Feature",
            "id": "multipolygon-sample",
            "properties": {"name": "Archipelago"},
            "geometry": {
              "type": "MultiPolygon",
              "coordinates": [
                [[[20.0, 20.0], [25.0, 20.0], [25.0, 25.0], [20.0, 25.0], [20.0, 20.0]]],
                [[[30.0, 30.0], [35.0, 30.0], [35.0, 35.0], [30.0, 35.0], [30.0, 30.0]]]
              ]
            }
          }
        ]
      }
      ''';

      final dataset = GeoVectorDataset.fromGeoJson(geoJsonSample, name: 'Sample Test');
      expect(dataset.features.length, equals(2));

      final island = dataset.features[0];
      expect(island.name, equals('Test Island'));
      expect(island.geometryType, equals(GeoGeometryType.polygon));
      expect(island.polygons.first.exteriorRing.length, equals(5));

      final archipelago = dataset.features[1];
      expect(archipelago.name, equals('Archipelago'));
      expect(archipelago.geometryType, equals(GeoGeometryType.multiPolygon));
      expect(archipelago.polygons.length, equals(2));
    });

    test('GeoVectorDataset parses TopoJSON with quantized arcs and transform', () {
      final topoJsonSample = {
        'type': 'Topology',
        'transform': {
          'scale': [0.1, 0.1],
          'translate': [0.0, 0.0],
        },
        'arcs': [
          // Arc 0: (0,0) -> (10, 0) -> (10, 10)
          [[0, 0], [100, 0], [0, 100]],
          // Arc 1: (10, 10) -> (0, 10) -> (0, 0)
          [[100, 100], [-100, 0], [0, -100]],
        ],
        'objects': {
          'land': {
            'type': 'Polygon',
            'id': 'topo-land',
            'properties': {'name': 'Topo Landmass'},
            'arcs': [
              [0, 1]
            ],
          }
        }
      };

      final dataset = GeoVectorDataset.fromTopoJson(topoJsonSample, name: 'Sample Topo');
      expect(dataset.features.length, equals(1));
      expect(dataset.features.first.name, equals('Topo Landmass'));
      expect(dataset.features.first.polygons.first.exteriorRing.length, equals(6));
    });

    testWidgets('FluonderGlobe renders Celestia-Punk vector map seamlessly', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: SizedBox(
                width: 320,
                height: 320,
                child: FluonderGlobe(
                  showVectorMap: true,
                  mapStyle: const CelestiaPunkMapStyle(
                    coastlineWidth: 1.5,
                    coastlineColor: Color(0xFF00FFFF),
                    enableNightPhosphor: true,
                  ),
                  nodes: const [
                    FluonderGeodetic(latitude: 40.7, longitude: -74.0),
                    FluonderGeodetic(latitude: 50.1, longitude: 8.6),
                  ],
                ),
              ),
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));
      expect(find.byType(FluonderGlobe), findsOneWidget);
    });

    testWidgets('CyanGlobeOverview vector map toggling and rendering', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: Center(
              child: SizedBox(
                width: 300,
                height: 300,
                child: CyanGlobeOverview(
                  showVectorMap: true,
                ),
              ),
            ),
          ),
        ),
      );

      await tester.pump(const Duration(milliseconds: 100));
      expect(find.byType(CyanGlobeOverview), findsOneWidget);
    });

    test('SphericalUnitVector and GeoPolygon precomputed culling', () {
      final poly = GeoPolygon(
        exteriorRing: const [
          FluonderGeodetic(latitude: 0.0, longitude: 0.0),
          FluonderGeodetic(latitude: 10.0, longitude: 0.0),
          FluonderGeodetic(latitude: 10.0, longitude: 10.0),
          FluonderGeodetic(latitude: 0.0, longitude: 0.0),
        ],
      );

      expect(poly.unitVectors.length, equals(4));
      expect(poly.boundingCenter.z, greaterThan(0.9));
      expect(poly.boundingAngularRadius, greaterThan(0.0));
      expect(poly.boundingAngularRadius, lessThan(0.5));
    });

    testWidgets('TacticalNodeMarker renders beacon, reticle, and telemetry tag', (tester) async {
      bool tapped = false;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: TacticalNodeMarker(
              label: 'TEST RELAY',
              subLabel: '12ms',
              latencyMs: 12,
              isSelected: true,
              isHomebase: true,
              onTap: () => tapped = true,
            ),
          ),
        ),
      );

      expect(find.text('TEST RELAY'), findsOneWidget);
      expect(find.text('12ms'), findsOneWidget);

      await tester.tap(find.byType(TacticalNodeMarker));
      expect(tapped, isTrue);
    });
  });
}



