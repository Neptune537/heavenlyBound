import 'dart:io';
import 'dart:typed_data';
import 'package:flutter_test/flutter_test.dart';
import 'package:game_ui/fluoropod/telemetry_stream.dart';

void main() {
  group('Empirical Challenge 1: Zero-Copy Deserialization across Byte Offsets 0..424', () {
    test('Strict field layout and offset alignment across entire 424 bytes', () {
      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);

      // Unique non-zero test patterns
      const testHealth = 99.5;
      const testShield = 88.25;
      const testEnergyCores = 1234.5;
      const testNaniteAlloy = 5678.0;
      const testPowerGridLoad = 42.125;
      const testTimeOfDay = 0.875;
      const testFrameId = 0x12345678;
      const testRadarBlips = 0x0000000F;
      const testAiCount = 16;
      const testCameraAltitude = 175.5;

      byteData.setFloat32(0, testHealth, Endian.little);
      byteData.setFloat32(4, testShield, Endian.little);
      byteData.setFloat32(8, testEnergyCores, Endian.little);
      byteData.setFloat32(12, testNaniteAlloy, Endian.little);
      byteData.setFloat32(16, testPowerGridLoad, Endian.little);
      byteData.setFloat32(20, testTimeOfDay, Endian.little);
      byteData.setUint32(24, testFrameId, Endian.little);
      byteData.setUint32(28, testRadarBlips, Endian.little);
      byteData.setUint32(32, testAiCount, Endian.little);
      byteData.setFloat32(36, testCameraAltitude, Endian.little);

      // Populate all 16 AI snapshots (offsets 40 .. 423)
      for (int i = 0; i < 16; i++) {
        final base = 40 + (i * 24);
        byteData.setUint32(base + 0, 1000 + i, Endian.little); // id
        byteData.setUint32(base + 4, (i % 3), Endian.little); // entityType
        byteData.setFloat32(base + 8, 10.0 * i, Endian.little); // x
        byteData.setFloat32(base + 12, 20.0 * i, Endian.little); // y
        byteData.setFloat32(base + 16, 30.0 * i, Endian.little); // z
        byteData.setFloat32(base + 20, 50.0 + i, Endian.little); // health
      }

      final packet = TelemetryPacketDart.fromByteData(byteData, 0);

      // Verify header fields
      expect(packet.health, testHealth);
      expect(packet.shield, testShield);
      expect(packet.energyCores, testEnergyCores);
      expect(packet.naniteAlloy, testNaniteAlloy);
      expect(packet.powerGridLoad, testPowerGridLoad);
      expect(packet.timeOfDay, testTimeOfDay);
      expect(packet.frameId, testFrameId);
      expect(packet.radarBlipCount, testRadarBlips);
      expect(packet.aiSnapshotCount, testAiCount);
      expect(packet.cameraAltitude, testCameraAltitude);

      // Verify all 16 AI snapshots
      expect(packet.aiSnapshots.length, 16);
      for (int i = 0; i < 16; i++) {
        final snap = packet.aiSnapshots[i];
        expect(snap.id, 1000 + i);
        expect(snap.entityType, i % 3);
        expect(snap.x, 10.0 * i);
        expect(snap.y, 20.0 * i);
        expect(snap.z, 30.0 * i);
        expect(snap.health, 50.0 + i);
      }
    });

    test('Field isolation: mutating byte offset N affects only target field', () {
      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);

      // Set base values
      byteData.setUint32(32, 0, Endian.little); // aiSnapshotCount = 0
      byteData.setFloat32(36, 100.0, Endian.little); // cameraAltitude = 100.0

      var packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.aiSnapshotCount, 0);
      expect(packet.cameraAltitude, 100.0);

      // Mutate byte at offset 32 only (first byte of aiSnapshotCount)
      buffer[32] = 0x05;
      packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.aiSnapshotCount, 5);
      expect(packet.cameraAltitude, 100.0, reason: 'camera_altitude must not be corrupted by offset 32 edit');

      // Mutate byte at offset 36 only
      byteData.setFloat32(36, 999.0, Endian.little);
      packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.aiSnapshotCount, 5, reason: 'aiSnapshotCount must not be corrupted by offset 36 edit');
      expect(packet.cameraAltitude, 999.0);
    });

    test('Zero-copy deserialization with arbitrary non-zero base offset', () {
      const baseOffset = 128;
      final largeBuffer = Uint8List(baseOffset + 424 + 64);
      final byteData = ByteData.sublistView(largeBuffer);

      byteData.setFloat32(baseOffset + 0, 77.0, Endian.little);
      byteData.setUint32(baseOffset + 32, 1, Endian.little);
      byteData.setFloat32(baseOffset + 36, 250.0, Endian.little);

      // Snapshot 0 at baseOffset + 40
      byteData.setUint32(baseOffset + 40, 42, Endian.little);
      byteData.setFloat32(baseOffset + 60, 100.0, Endian.little); // health at offset 40 + 20

      final packet = TelemetryPacketDart.fromByteData(byteData, baseOffset);
      expect(packet.health, 77.0);
      expect(packet.aiSnapshotCount, 1);
      expect(packet.cameraAltitude, 250.0);
      expect(packet.aiSnapshots.length, 1);
      expect(packet.aiSnapshots[0].id, 42);
      expect(packet.aiSnapshots[0].health, 100.0);
    });
  });

  group('Empirical Challenge 2: Fuzz Testing of Buffer Sizes (< 424 Bytes)', () {
    test('Fuzz all buffer sizes from 0 to 423 bytes when aiSnapshotCount == 16', () {
      int rangeErrorCount = 0;

      for (int size = 0; size < 424; size++) {
        final truncatedBuffer = Uint8List(size);
        final byteData = ByteData.sublistView(truncatedBuffer);

        if (size >= 36) {
          // If buffer is large enough to contain aiSnapshotCount, set it to 16
          byteData.setUint32(32, 16, Endian.little);
        }

        try {
          final _ = TelemetryPacketDart.fromByteData(byteData, 0);
          fail('Buffer of size $size should have thrown RangeError when aiSnapshotCount=16');
        } on RangeError {
          rangeErrorCount++;
        } catch (e) {
          fail('Buffer of size $size threw unexpected exception: $e');
        }
      }

      // Every single size from 0 to 423 must throw RangeError gracefully
      expect(rangeErrorCount, 424);
    });

    test('Header-only parsing edge case: buffer size between 40 and 423 with aiSnapshotCount == 0', () {
      // If aiSnapshotCount == 0, only offsets 0..39 are accessed
      for (int size = 40; size < 424; size++) {
        final buffer = Uint8List(size);
        final byteData = ByteData.sublistView(buffer);
        byteData.setUint32(32, 0, Endian.little); // aiSnapshotCount = 0
        byteData.setFloat32(36, 12.0, Endian.little);

        final packet = TelemetryPacketDart.fromByteData(byteData, 0);
        expect(packet.aiSnapshotCount, 0);
        expect(packet.aiSnapshots.isEmpty, isTrue);
        expect(packet.cameraAltitude, 12.0);
      }
    });

    test('Adversarial input: aiSnapshotCount > 16 does not cause buffer overrun beyond 424 bytes', () {
      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);
      byteData.setUint32(32, 999999, Endian.little); // Malicious snapshot count
      byteData.setFloat32(36, 50.0, Endian.little);

      // Populate snapshot 0..15 with valid data
      for (int i = 0; i < 16; i++) {
        final base = 40 + (i * 24);
        byteData.setUint32(base, 100 + i, Endian.little);
      }

      final packet = TelemetryPacketDart.fromByteData(byteData, 0);
      // The deserializer loop is strictly bounded by 16 iterations (i < 16)
      expect(packet.aiSnapshots.length, 16, reason: 'Must clamp extracted snapshots to MAX 16');
      expect(packet.aiSnapshotCount, 999999, reason: 'Raw header value is preserved');
    });

    test('Buffer underrun with non-zero offset', () {
      final buffer = Uint8List(500);
      final byteData = ByteData.sublistView(buffer);
      // Offset 100 with 424 bytes needed requires at least 524 bytes.
      // 500 bytes is 24 bytes short.
      byteData.setUint32(100 + 32, 16, Endian.little);

      expect(
        () => TelemetryPacketDart.fromByteData(byteData, 100),
        throwsA(isA<RangeError>()),
      );
    });
  });

  group('Empirical Challenge 3: Precision & Endianness of Offset 32 and Offset 36', () {
    test('ai_snapshot_count (offset 32) preserves full 32-bit unsigned range', () {
      final testCases = [
        0,
        1,
        2,
        15,
        16,
        255,
        65535,
        0x12345678,
        0x7FFFFFFF,
        0x80000000,
        0xFFFFFFFF,
      ];

      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);

      for (final val in testCases) {
        byteData.setUint32(32, val, Endian.little);
        // Set aiSnapshots count to avoid reading beyond buffer if val > 16
        // Note: fromByteData reads snapshots based on val, but caps at 16
        final packet = TelemetryPacketDart.fromByteData(byteData, 0);
        expect(packet.aiSnapshotCount, val, reason: 'ai_snapshot_count must match 0x${val.toRadixString(16)}');
      }
    });

    test('ai_snapshot_count endianness corruption test', () {
      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);

      // Write 0x0000000A in Little-Endian: bytes are [0x0A, 0x00, 0x00, 0x00]
      byteData.setUint32(32, 10, Endian.little);

      // If read with Big-Endian, 0x0A000000 = 167,772,160 (endian corruption)
      final corruptedVal = byteData.getUint32(32, Endian.big);
      expect(corruptedVal, 0x0A000000);
      expect(corruptedVal, isNot(10));

      // TelemetryPacketDart MUST use Endian.little
      final packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.aiSnapshotCount, 10);
    });

    test('camera_altitude (offset 36) IEEE-754 precision fidelity', () {
      final altitudes = [
        0.0,
        -0.0,
        -50.0,
        0.125,
        0.5,
        1.0,
        45.0,
        120.75,
        500.125,
        100000.0,
        3.4028234663852886e+38, // Float32 max
        1.1754943508222875e-38, // Float32 min normal
      ];

      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);

      for (final alt in altitudes) {
        byteData.setFloat32(36, alt, Endian.little);
        final packet = TelemetryPacketDart.fromByteData(byteData, 0);
        expect(packet.cameraAltitude, alt, reason: 'camera_altitude precision preserved for $alt');
      }
    });

    test('camera_altitude special IEEE-754 values (NaN, Inf, -Inf)', () {
      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);

      // +Infinity
      byteData.setFloat32(36, double.infinity, Endian.little);
      var packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.cameraAltitude.isInfinite, isTrue);
      expect(packet.cameraAltitude.isNegative, isFalse);

      // -Infinity
      byteData.setFloat32(36, double.negativeInfinity, Endian.little);
      packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.cameraAltitude.isInfinite, isTrue);
      expect(packet.cameraAltitude.isNegative, isTrue);

      // NaN
      byteData.setFloat32(36, double.nan, Endian.little);
      packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.cameraAltitude.isNaN, isTrue);
    });

    test('camera_altitude endianness corruption test', () {
      final buffer = Uint8List(424);
      final byteData = ByteData.sublistView(buffer);

      // Write 45.0f in Little-Endian: 45.0f = 0x42340000
      // Little-endian bytes: [0x00, 0x00, 0x34, 0x42]
      byteData.setFloat32(36, 45.0, Endian.little);

      // If read with Big-Endian, bytes [0x00, 0x00, 0x34, 0x42] evaluate to ~1.865e-41
      final corruptedAlt = byteData.getFloat32(36, Endian.big);
      expect(corruptedAlt, isNot(45.0));

      final packet = TelemetryPacketDart.fromByteData(byteData, 0);
      expect(packet.cameraAltitude, 45.0);
    });
  });

  group('Empirical Challenge 4: DLL Binary Format (PE32+ 64-bit AMD64 Validation)', () {
    test('Validate fluorite_core.dll headers across deployed targets', () {
      final pathsToTest = [
        'fluorite_core.dll',
        'build/windows/x64/runner/Debug/fluorite_core.dll',
        'build/windows/x64/runner/Release/fluorite_core.dll',
        '../../../fluorite_core/target/release/fluorite_core.dll',
      ];

      int testedCount = 0;
      for (final relPath in pathsToTest) {
        final file = File(relPath);
        if (!file.existsSync()) {
          continue;
        }

        final bytes = file.readAsBytesSync();
        expect(bytes.length, greaterThan(1024), reason: 'DLL $relPath must be > 1KB');

        final byteData = ByteData.sublistView(bytes);

        // 1. DOS Header: 'MZ' (0x5A4D)
        final eMagic = byteData.getUint16(0, Endian.little);
        expect(eMagic, 0x5A4D, reason: '$relPath: DOS signature must be MZ (0x5A4D)');

        // 2. Offset to PE Header (e_lfanew at 0x3C)
        final peOffset = byteData.getUint32(0x3C, Endian.little);
        expect(peOffset, greaterThan(0), reason: '$relPath: e_lfanew must be valid');
        expect(peOffset + 24, lessThan(bytes.length));

        // 3. PE Signature: 'PE\0\0' (0x00004550)
        final peSig = byteData.getUint32(peOffset, Endian.little);
        expect(peSig, 0x00004550, reason: '$relPath: PE signature must be PE\\0\\0 (0x00004550)');

        // 4. COFF Machine: IMAGE_FILE_MACHINE_AMD64 (0x8664)
        final machine = byteData.getUint16(peOffset + 4, Endian.little);
        expect(machine, 0x8664, reason: '$relPath: Target machine must be AMD64 (0x8664)');

        // 5. COFF Characteristics: IMAGE_FILE_DLL (0x2000)
        final characteristics = byteData.getUint16(peOffset + 22, Endian.little);
        expect(characteristics & 0x2000, isNot(0), reason: '$relPath: Characteristics must have IMAGE_FILE_DLL');

        // 6. Optional Header Magic: PE32+ (0x020B) for 64-bit binary
        final optMagic = byteData.getUint16(peOffset + 24, Endian.little);
        expect(optMagic, 0x020B, reason: '$relPath: Optional header must be PE32+ (0x020B, 64-bit)');

        // 7. Parse PE Sections and Export Directory
        final numSections = byteData.getUint16(peOffset + 6, Endian.little);
        final sizeOfOptHeader = byteData.getUint16(peOffset + 20, Endian.little);
        final sectionHeadersOffset = peOffset + 24 + sizeOfOptHeader;

        // Export Data Directory RVA & Size (offset 112 in Optional Header for PE32+)
        final exportRva = byteData.getUint32(peOffset + 24 + 112, Endian.little);
        final exportSize = byteData.getUint32(peOffset + 24 + 116, Endian.little);

        int rvaToFileOffset(int rva) {
          for (int s = 0; s < numSections; s++) {
            final sOff = sectionHeadersOffset + (s * 40);
            final sVAddr = byteData.getUint32(sOff + 12, Endian.little);
            final sVSize = byteData.getUint32(sOff + 8, Endian.little);
            final sRawPtr = byteData.getUint32(sOff + 20, Endian.little);
            final sRawSize = byteData.getUint32(sOff + 16, Endian.little);
            final effectiveSize = sVSize > sRawSize ? sVSize : sRawSize;
            if (rva >= sVAddr && rva < sVAddr + effectiveSize) {
              return sRawPtr + (rva - sVAddr);
            }
          }
          return -1;
        }

        final exportedNames = <String>[];
        if (exportRva != 0 && exportSize > 0) {
          final expOffset = rvaToFileOffset(exportRva);
          if (expOffset >= 0 && expOffset + 40 <= bytes.length) {
            final numNames = byteData.getUint32(expOffset + 24, Endian.little);
            final namesRva = byteData.getUint32(expOffset + 32, Endian.little);
            final namesOffset = rvaToFileOffset(namesRva);

            if (namesOffset >= 0) {
              for (int n = 0; n < numNames; n++) {
                final nameRva = byteData.getUint32(namesOffset + (n * 4), Endian.little);
                final nameFileOff = rvaToFileOffset(nameRva);
                if (nameFileOff >= 0) {
                  final chars = <int>[];
                  int ptr = nameFileOff;
                  while (ptr < bytes.length && bytes[ptr] != 0) {
                    chars.add(bytes[ptr]);
                    ptr++;
                  }
                  exportedNames.add(String.fromCharCodes(chars));
                }
              }
            }
          }
        }

        print('[$relPath] Valid 64-bit PE32+ (AMD64) DLL. Exported symbols (${exportedNames.length}): $exportedNames');
        testedCount++;
      }

      expect(testedCount, greaterThan(0), reason: 'At least one fluorite_core.dll must be found and validated');
    });
  });
}
