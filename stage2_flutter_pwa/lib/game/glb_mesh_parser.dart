import 'dart:convert';
import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'vector_3d_mesh.dart';
import '../core/constants/app_constants.dart';

/// High-performance GLTF 2.0 Binary (GLB) Parser for Flutter Canvas
/// Loads 3D models directly from the assets folder (.glb) into Mesh3D and Polygon3D structures.
class GlbMeshParser {
  static final Map<String, Mesh3D> _cache = {};

  /// Preloads and parses a GLB asset into a Mesh3D
  static Future<Mesh3D?> loadGlbAsset(
    String assetPath, {
    String? name,
    Color defaultColor = AppConstants.cyanNeon,
    Color? emissiveColor,
    double scale = 1.0,
    int maxPolys = 2400, // Decimate high-poly meshes for buttery 60 FPS software rasterization
  }) async {
    if (_cache.containsKey(assetPath)) {
      return _cache[assetPath];
    }

    try {
      final ByteData data = await rootBundle.load(assetPath);
      final Uint8List bytes = data.buffer.asUint8List();
      final mesh = parseGlb(
        bytes,
        name: name ?? assetPath.split('/').last.split('.').first,
        defaultColor: defaultColor,
        emissiveColor: emissiveColor,
        scale: scale,
        maxPolys: maxPolys,
      );

      if (mesh != null) {
        _cache[assetPath] = mesh;
        debugPrint('[GlbMeshParser] Loaded "$assetPath": ${mesh.polygons.length} polygons');
      }
      return mesh;
    } catch (e) {
      debugPrint('[GlbMeshParser] Failed to load "$assetPath": $e');
      return null;
    }
  }

  /// Parses raw GLB binary bytes into Mesh3D
  static Mesh3D? parseGlb(
    Uint8List bytes, {
    String name = "GlbMesh",
    Color defaultColor = Colors.white,
    Color? emissiveColor,
    double scale = 1.0,
    int maxPolys = 2400,
  }) {
    if (bytes.lengthInBytes < 12) return null;
    final ByteData bd = ByteData.sublistView(bytes);

    // 1. Verify 12-byte GLB header
    final magic = bd.getUint32(0, Endian.little);
    if (magic != 0x46546C67) {
      // Not 'glTF'
      return null;
    }
    final version = bd.getUint32(4, Endian.little);
    if (version < 2) return null;

    int offset = 12;
    String? jsonStr;
    Uint8List? binData;

    // 2. Read chunks
    while (offset + 8 <= bytes.lengthInBytes) {
      final chunkLength = bd.getUint32(offset, Endian.little);
      final chunkType = bd.getUint32(offset + 4, Endian.little);
      final chunkStart = offset + 8;
      final chunkEnd = chunkStart + chunkLength;

      if (chunkEnd > bytes.lengthInBytes) break;

      if (chunkType == 0x4E4F534A) {
        // 'JSON' chunk
        jsonStr = utf8.decode(bytes.sublist(chunkStart, chunkEnd));
      } else if (chunkType == 0x004E4942) {
        // 'BIN\0' chunk
        binData = bytes.sublist(chunkStart, chunkEnd);
      }

      offset = chunkEnd;
      // Padding to 4 bytes
      while (offset % 4 != 0 && offset < bytes.lengthInBytes) {
        offset++;
      }
    }

    if (jsonStr == null || binData == null) return null;

    final Map<String, dynamic> gltf = json.decode(jsonStr) as Map<String, dynamic>;
    final List<dynamic>? meshes = gltf['meshes'] as List<dynamic>?;
    final List<dynamic>? accessors = gltf['accessors'] as List<dynamic>?;
    final List<dynamic>? bufferViews = gltf['bufferViews'] as List<dynamic>?;
    final List<dynamic>? materials = gltf['materials'] as List<dynamic>?;

    if (meshes == null || accessors == null || bufferViews == null) return null;

    final ByteData binBd = ByteData.sublistView(binData);
    final polygons = <Polygon3D>[];

    // Helper to read accessor data
    List<double> readAccessorFloats(int accIdx) {
      final acc = accessors[accIdx] as Map<String, dynamic>;
      final bViewIdx = acc['bufferView'] as int? ?? 0;
      final bView = bufferViews[bViewIdx] as Map<String, dynamic>;
      final bViewOffset = bView['byteOffset'] as int? ?? 0;
      final accOffset = acc['byteOffset'] as int? ?? 0;
      final count = acc['count'] as int? ?? 0;
      final type = acc['type'] as String? ?? "SCALAR";

      int components = 1;
      if (type == "VEC2") components = 2;
      if (type == "VEC3") components = 3;
      if (type == "VEC4") components = 4;

      final totalFloats = count * components;
      final list = <double>[];
      final start = bViewOffset + accOffset;

      for (int i = 0; i < totalFloats; i++) {
        final pos = start + i * 4;
        if (pos + 4 <= binData!.lengthInBytes) {
          list.add(binBd.getFloat32(pos, Endian.little));
        } else {
          list.add(0.0);
        }
      }
      return list;
    }

    List<int> readAccessorIndices(int accIdx) {
      final acc = accessors[accIdx] as Map<String, dynamic>;
      final bViewIdx = acc['bufferView'] as int? ?? 0;
      final bView = bufferViews[bViewIdx] as Map<String, dynamic>;
      final bViewOffset = bView['byteOffset'] as int? ?? 0;
      final accOffset = acc['byteOffset'] as int? ?? 0;
      final count = acc['count'] as int? ?? 0;
      final compType = acc['componentType'] as int? ?? 5123; // 5123 = uint16, 5125 = uint32, 5121 = uint8

      final list = <int>[];
      final start = bViewOffset + accOffset;

      for (int i = 0; i < count; i++) {
        if (compType == 5123) {
          // unsigned short (2 bytes)
          final pos = start + i * 2;
          if (pos + 2 <= binData!.lengthInBytes) {
            list.add(binBd.getUint16(pos, Endian.little));
          }
        } else if (compType == 5125) {
          // unsigned int (4 bytes)
          final pos = start + i * 4;
          if (pos + 4 <= binData!.lengthInBytes) {
            list.add(binBd.getUint32(pos, Endian.little));
          }
        } else if (compType == 5121) {
          // unsigned byte (1 byte)
          final pos = start + i;
          if (pos < binData!.lengthInBytes) {
            list.add(binData[pos]);
          }
        }
      }
      return list;
    }

    // 3. Pre-calculate total model triangle count to determine global decimation stride
    int totalModelTriangles = 0;
    for (final meshObj in meshes) {
      final primitives = meshObj['primitives'] as List<dynamic>?;
      if (primitives == null) continue;
      for (final prim in primitives) {
        if (prim.containsKey('indices')) {
          final indAccIdx = prim['indices'] as int;
          if (indAccIdx < accessors.length) {
            final acc = accessors[indAccIdx] as Map<String, dynamic>;
            final count = acc['count'] as int? ?? 0;
            totalModelTriangles += count ~/ 3;
          }
        } else {
          final attrs = prim['attributes'] as Map<String, dynamic>?;
          if (attrs != null && attrs.containsKey('POSITION')) {
            final posAccIdx = attrs['POSITION'] as int;
            if (posAccIdx < accessors.length) {
              final acc = accessors[posAccIdx] as Map<String, dynamic>;
              final count = acc['count'] as int? ?? 0;
              totalModelTriangles += count ~/ 3;
            }
          }
        }
      }
    }

    final globalStride = (totalModelTriangles > maxPolys && maxPolys > 0)
        ? (totalModelTriangles / maxPolys).ceil()
        : 1;

    // 4. Extract mesh primitives with global decimation
    for (final meshObj in meshes) {
      if (polygons.length >= maxPolys) break;
      final primitives = meshObj['primitives'] as List<dynamic>?;
      if (primitives == null) continue;

      for (final prim in primitives) {
        if (polygons.length >= maxPolys) break;
        final attrs = prim['attributes'] as Map<String, dynamic>?;
        if (attrs == null || !attrs.containsKey('POSITION')) continue;

        final posAccIdx = attrs['POSITION'] as int;
        final positions = readAccessorFloats(posAccIdx);

        // Check material color
        Color polyColor = defaultColor;
        Color? polyEmissive = emissiveColor;
        if (prim.containsKey('material') && materials != null) {
          final matIdx = prim['material'] as int;
          if (matIdx < materials.length) {
            final mat = materials[matIdx] as Map<String, dynamic>;
            final pbr = mat['pbrMetallicRoughness'] as Map<String, dynamic>?;
            if (pbr != null && pbr.containsKey('baseColorFactor')) {
              final factors = (pbr['baseColorFactor'] as List<dynamic>).map((e) => (e as num).toDouble()).toList();
              if (factors.length >= 3) {
                polyColor = Color.fromARGB(
                  255,
                  (factors[0] * 255).toInt().clamp(0, 255),
                  (factors[1] * 255).toInt().clamp(0, 255),
                  (factors[2] * 255).toInt().clamp(0, 255),
                );
              }
            }
          }
        }

        // Build Vertex3D list
        final verts = <Vertex3D>[];
        for (int i = 0; i < positions.length; i += 3) {
          verts.add(
            Vertex3D(
              positions[i] * scale,
              positions[i + 1] * scale,
              positions[i + 2] * scale,
            ),
          );
        }

        // Read indices or sequential triangles
        if (prim.containsKey('indices')) {
          final indAccIdx = prim['indices'] as int;
          final indices = readAccessorIndices(indAccIdx);

          for (int i = 0; i < indices.length - 2; i += 3 * globalStride) {
            if (polygons.length >= maxPolys) break;
            final i0 = indices[i];
            final i1 = indices[i + 1];
            final i2 = indices[i + 2];

            if (i0 < verts.length && i1 < verts.length && i2 < verts.length) {
              polygons.add(
                Polygon3D(
                  vertices: [verts[i0], verts[i1], verts[i2]],
                  baseColor: polyColor,
                  emissiveColor: polyEmissive,
                  metallic: 0.65,
                  roughness: 0.45,
                ),
              );
            }
          }
        } else {
          // Sequential vertices
          for (int i = 0; i < verts.length - 2; i += 3 * globalStride) {
            if (polygons.length >= maxPolys) break;
            polygons.add(
              Polygon3D(
                vertices: [verts[i], verts[i + 1], verts[i + 2]],
                baseColor: polyColor,
                emissiveColor: polyEmissive,
                metallic: 0.65,
                roughness: 0.45,
              ),
            );
          }
        }
      }
    }

    return Mesh3D(name: name, polygons: polygons);
  }
}
