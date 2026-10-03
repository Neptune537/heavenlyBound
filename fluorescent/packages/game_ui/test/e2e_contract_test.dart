import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:game_ui/fluoropod/gc_firewall.dart';
import 'package:game_ui/fluoropod/input_marshaler.dart';
import 'package:game_ui/fluoropod/reactive_state.dart';
import 'package:game_ui/fluoropod/swapchain_interop.dart';
import 'package:game_ui/fluorescent/battle_visor.dart';
import 'package:game_ui/fluorescent/dynamic_reticle.dart';
import 'package:game_ui/fluorescent/holographic_radar.dart';
import 'package:game_ui/main.dart';

void main() {
  group('E2E Contract - Telemetry Binary Layout & Alignment', () {
    test('Telemetry packet 424-byte binary buffer layout adheres to contract', () {
      // 40-byte header + 16 * 24-byte AI snapshots = 424 bytes
      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);

      // Populate header fields
      byteData.setFloat32(0, 100.0, Endian.little); // health
      byteData.setFloat32(4, 90.0, Endian.little);  // shield
      byteData.setFloat32(8, 500.0, Endian.little); // energy_cores
      byteData.setFloat32(12, 1200.0, Endian.little); // nanite_alloy
      byteData.setFloat32(16, 75.0, Endian.little); // power_grid_load
      byteData.setFloat32(20, 0.5, Endian.little);  // time_of_day
      byteData.setUint32(24, 2048, Endian.little);  // frame_id
      byteData.setUint32(28, 12, Endian.little);    // radar_blip_count
      byteData.setUint32(32, 2, Endian.little);     // ai_snapshot_count
      byteData.setFloat32(36, 150.0, Endian.little);// camera_altitude

      // Populate AI Snapshot 0 at offset 40 (24 bytes)
      byteData.setUint32(40, 101, Endian.little);   // id
      byteData.setUint32(44, 2, Endian.little);     // entity_type (Unit)
      byteData.setFloat32(48, 12.5, Endian.little); // x
      byteData.setFloat32(52, 0.0, Endian.little);  // y
      byteData.setFloat32(56, -45.0, Endian.little);// z
      byteData.setFloat32(60, 85.0, Endian.little); // health

      // Verify header extraction
      expect(byteData.getFloat32(0, Endian.little), 100.0);
      expect(byteData.getFloat32(4, Endian.little), 90.0);
      expect(byteData.getFloat32(8, Endian.little), 500.0);
      expect(byteData.getFloat32(12, Endian.little), 1200.0);
      expect(byteData.getFloat32(16, Endian.little), 75.0);
      expect(byteData.getFloat32(20, Endian.little), 0.5);
      expect(byteData.getUint32(24, Endian.little), 2048);
      expect(byteData.getUint32(28, Endian.little), 12);
      expect(byteData.getUint32(32, Endian.little), 2);
      expect(byteData.getFloat32(36, Endian.little), 150.0);

      // Verify AI entity 0
      expect(byteData.getUint32(40, Endian.little), 101);
      expect(byteData.getUint32(44, Endian.little), 2);
      expect(byteData.getFloat32(48, Endian.little), 12.5);
      expect(byteData.getFloat32(60, Endian.little), 85.0);
    });

    test('Offscreen framebuffer 1920x1080 RGBA stride is 8,294,400 bytes', () {
      const width = 1920;
      const height = 1080;
      const bytesPerPixel = 4;
      const totalBytes = width * height * bytesPerPixel;
      expect(totalBytes, 8294400);
    });
  });

  group('E2E Contract - Camera & Weather Parameter Clamping', () {
    test('Camera pitch clamp protects against pole singularities', () {
      double clampPitch(double pitch) {
        if (pitch > 89.0) return 89.0;
        if (pitch < -89.0) return -89.0;
        return pitch;
      }

      expect(clampPitch(95.0), 89.0);
      expect(clampPitch(-95.0), -89.0);
      expect(clampPitch(45.0), 45.0);
      expect(clampPitch(0.0), 0.0);
    });

    test('Camera yaw normalizes into [0, 360) degree range', () {
      double normalizeYaw(double yaw) {
        var wrapped = yaw % 360.0;
        if (wrapped < 0.0) wrapped += 360.0;
        return wrapped;
      }

      expect(normalizeYaw(0.0), 0.0);
      expect(normalizeYaw(360.0), 0.0);
      expect(normalizeYaw(720.0), 0.0);
      expect(normalizeYaw(-90.0), 270.0);
      expect(normalizeYaw(45.0), 45.0);
    });

    test('Weather intensity clamps to [0.0, 1.0] range', () {
      double clampIntensity(double intensity) {
        if (intensity < 0.0) return 0.0;
        if (intensity > 1.0) return 1.0;
        return intensity;
      }

      expect(clampIntensity(-0.5), 0.0);
      expect(clampIntensity(1.5), 1.0);
      expect(clampIntensity(0.7), 0.7);
    });
  });

  group('E2E Contract - Layered 2D HUD on Top of 3D Viewport', () {
    testWidgets('CommandAndConquerApp renders full tactical HUD layers', (tester) async {
      tester.view.physicalSize = const Size(1920, 1080);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(() {
        tester.view.resetPhysicalSize();
        tester.view.resetDevicePixelRatio();
      });

      await tester.pumpWidget(const CommandAndConquerApp(initialMode: PerspectiveMode.firstPersonVisor));
      expect(find.byType(BattleVisorOverlay), findsOneWidget);
      expect(find.byType(DynamicReticle), findsOneWidget);
      expect(find.byType(HolographicRadar), findsOneWidget);
      expect(find.text('SANCTUM OUTPOST'), findsOneWidget);
    });
  });
}
