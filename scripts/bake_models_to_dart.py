import bpy
import os
import sys
import math

def process_and_bake(models_config, output_dart_file):
    dart_lines = [
        "// AUTO-GENERATED BAKED 3D ASSETS FOR FLUORESCENT ENGINE",
        "// Generated from user assets via Blender 5.2 Decimator & Normalizer",
        "import 'package:flutter/material.dart';",
        "import 'mesh_3d.dart';",
        "",
        "class BakedExtraMeshes {",
    ]

    registry_entries = []

    for item in models_config:
        model_id = item['id']
        model_name = item['name']
        filepath = item['path']
        primary_hex = item.get('primary_color', '0xFF00E5FF')
        accent_hex = item.get('accent_color', '0xFF00FF9D')
        target_faces = item.get('target_faces', 650)
        
        if not os.path.exists(filepath):
            print(f"Skipping {model_id}, file not found: {filepath}")
            continue

        print(f"\nProcessing {model_id} from {filepath}...")
        
        # Reset blender scene
        bpy.ops.wm.read_factory_settings(use_empty=True)
        ext = os.path.splitext(filepath)[1].lower()
        
        try:
            if ext in ['.glb', '.gltf']:
                bpy.ops.import_scene.gltf(filepath=filepath)
            elif ext == '.stl':
                bpy.ops.wm.stl_import(filepath=filepath)
            elif ext == '.obj':
                bpy.ops.wm.obj_import(filepath=filepath)
            elif ext == '.fbx':
                bpy.ops.import_scene.fbx(filepath=filepath)
            else:
                print(f"Unsupported format: {ext}")
                continue
        except Exception as e:
            print(f"Failed to import {filepath}: {e}")
            continue

        # Get all mesh objects
        mesh_objs = [o for o in bpy.data.objects if o.type == 'MESH']
        if not mesh_objs:
            print(f"No mesh objects found in {filepath}!")
            continue

        # Select all and join
        bpy.ops.object.select_all(action='DESELECT')
        for o in mesh_objs:
            o.select_set(True)
        bpy.context.view_layer.objects.active = mesh_objs[0]
        if len(mesh_objs) > 1:
            bpy.ops.object.join()

        main_obj = bpy.context.active_object
        
        # Apply transforms
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

        # Triangulate
        mod_tri = main_obj.modifiers.new(name="Triangulate", type='TRIANGULATE')
        bpy.ops.object.modifier_apply(modifier=mod_tri.name)

        # Decimate to crisp game-ready low poly (200-260 faces for silky smooth 120 FPS)
        poly_count = len(main_obj.data.polygons)
        if poly_count > target_faces:
            ratio = min(1.0, max(0.0001, target_faces / poly_count))
            print(f"  Decimating from {poly_count} to ~{target_faces} (ratio {ratio:.5f})")
            mod_dec = main_obj.modifiers.new(name="Decimate", type='DECIMATE')
            mod_dec.ratio = ratio
            bpy.ops.object.modifier_apply(modifier=mod_dec.name)

        # Get mesh data
        mesh = main_obj.data

        # Find bounds
        verts = mesh.vertices
        if len(verts) == 0:
            continue

        xs = [v.co.x for v in verts]
        ys = [v.co.y for v in verts]
        zs = [v.co.z for v in verts]

        min_x, max_x = min(xs), max(xs)
        min_y, max_y = min(ys), max(ys)
        min_z, max_z = min(zs), max(zs)

        center_x = (min_x + max_x) * 0.5
        center_y = (min_y + max_y) * 0.5
        ground_z = min_z

        span_x = max_x - min_x
        span_y = max_y - min_y
        span_z = max_z - min_z
        max_dim = max(span_x, span_y, span_z)
        if max_dim < 1e-4:
            max_dim = 1.0

        # Target size in game units (~24.0 radius)
        target_size = item.get('scale_size', 24.0)
        scale_factor = target_size / max_dim

        # Extract normalized vertices
        dart_verts = []
        for v in verts:
            nx = (v.co.x - center_x) * scale_factor
            ny = (v.co.y - center_y) * scale_factor
            nz = (v.co.z - ground_z) * scale_factor
            norm = v.normal
            dart_verts.append(f"Vertex3D(x: {nx:.2f}, y: {ny:.2f}, z: {nz:.2f}, nx: {norm.x:.2f}, ny: {norm.y:.2f}, nz: {norm.z:.2f})")

        # Extract faces (triangles)
        dart_faces = []
        for poly in mesh.polygons:
            if len(poly.vertices) == 3:
                dart_faces.append(f"Face3D({poly.vertices[0]}, {poly.vertices[1]}, {poly.vertices[2]})")
            elif len(poly.vertices) > 3:
                v0 = poly.vertices[0]
                for i in range(1, len(poly.vertices) - 1):
                    dart_faces.append(f"Face3D({v0}, {poly.vertices[i]}, {poly.vertices[i+1]})")

        var_name = f"mesh_{model_id}"
        dart_lines.append(f"  // ==========================================================================")
        dart_lines.append(f"  // {model_name} ({model_id}) - {len(dart_verts)} verts, {len(dart_faces)} faces")
        dart_lines.append(f"  // ==========================================================================")
        dart_lines.append(f"  static final Mesh3D {var_name} = Mesh3D(")
        dart_lines.append(f"    name: '{model_name}',")
        dart_lines.append(f"    primaryColor: const Color({primary_hex}),")
        dart_lines.append(f"    accentColor: const Color({accent_hex}),")
        dart_lines.append(f"    radius: {target_size * 0.5:.1f},")
        dart_lines.append(f"    height: {span_z * scale_factor:.1f},")
        dart_lines.append(f"    vertices: const [")
        for vstr in dart_verts:
            dart_lines.append(f"      {vstr},")
        dart_lines.append(f"    ],")
        dart_lines.append(f"    faces: const [")
        for fstr in dart_faces:
            dart_lines.append(f"      {fstr},")
        dart_lines.append(f"    ],")
        dart_lines.append(f"  );")
        dart_lines.append("")

        registry_entries.append((model_id, var_name))
        print(f"  Basked {model_id}: {len(dart_verts)} vertices, {len(dart_faces)} faces.")

    # Registry lookup helper
    dart_lines.append("  /// Lookup extra baked mesh by ID")
    dart_lines.append("  static Mesh3D? getExtraMesh(String unitId) {")
    dart_lines.append("    final id = unitId.toLowerCase().trim();")
    for mid, vname in registry_entries:
        dart_lines.append(f"    if (id.contains('{mid.lower()}')) return {vname};")
    dart_lines.append("    return null;")
    dart_lines.append("  }")
    dart_lines.append("}")
    dart_lines.append("")

    with open(output_dart_file, 'w', encoding='utf-8') as f:
        f.write('\n'.join(dart_lines))
    print(f"\nSuccessfully wrote {output_dart_file} with {len(registry_entries)} models!")

config = [
    {
        'id': 'mech_t1',
        'name': 'Titan Assault Walker T1',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\game assets\MECH_T1.stl",
        'primary_color': '0xFF00E5FF',
        'accent_color': '0xFFFF9800',
        'target_faces': 240,
        'scale_size': 26.0,
    },
    {
        'id': 'mech_t2',
        'name': 'Siege Titan Walker T2',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\game assets\mech_t2.stl",
        'primary_color': '0xFF00FF9D',
        'accent_color': '0xFFFF3333',
        'target_faces': 240,
        'scale_size': 30.0,
    },
    {
        'id': 'mecha0',
        'name': 'Cyber Mecha Strike Walker',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\assets\mecha0.glb",
        'primary_color': '0xFF00E5FF',
        'accent_color': '0xFF00FFCC',
        'target_faces': 220,
        'scale_size': 28.0,
    },
    {
        'id': 'mecha5',
        'name': 'Assault Quad Mecha',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\assets\mecha5.glb",
        'primary_color': '0xFFD500F9',
        'accent_color': '0xFF00E5FF',
        'target_faces': 200,
        'scale_size': 25.0,
    },
    {
        'id': 'cyber_katana',
        'name': 'Cyberpunk Plasma Katana',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\game assets\CYBERPUNK+KATANA.glb",
        'primary_color': '0xFFFF007F',
        'accent_color': '0xFF00FFFF',
        'target_faces': 150,
        'scale_size': 20.0,
    },
    {
        'id': 'droid_korah',
        'name': 'Battle Droid Korah',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\assets\extracted_units\BATTLE DROID KORAH\DROID.obj",
        'primary_color': '0xFFFF5722',
        'accent_color': '0xFFFFEB3B',
        'target_faces': 220,
        'scale_size': 24.0,
    },
    {
        'id': 'toon_trooper',
        'name': 'Heavy Cyber Trooper',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\assets\extracted_units\TOON TROOPER\TROOPER.obj",
        'primary_color': '0xFF2196F3',
        'accent_color': '0xFFFFC107',
        'target_faces': 200,
        'scale_size': 22.0,
    },
    {
        'id': 'space_ship',
        'name': 'Orbital Dropship Gunship',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\assets\space_ship_final.fbx",
        'primary_color': '0xFF607D8B',
        'accent_color': '0xFF00E5FF',
        'target_faces': 240,
        'scale_size': 32.0,
    },
    {
        'id': 'deliverer',
        'name': 'Deliverer Siege Transport',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\assets\Deliverer.fbx",
        'primary_color': '0xFF4CAF50',
        'accent_color': '0xFFFFD700',
        'target_faces': 220,
        'scale_size': 30.0,
    },
    {
        'id': 'robot_foreman',
        'name': 'Robot Foreman Builder',
        'path': r"C:\Users\blue-\projects\my_fluorescent_game\assets\extracted_units\robot foremanfbx.fbx",
        'primary_color': '0xFFFF9800',
        'accent_color': '0xFF00E5FF',
        'target_faces': 200,
        'scale_size': 24.0,
    },
]

out_file = r"C:\Users\blue-\projects\my_fluorescent_game\fluorescent\packages\game_ui\lib\engine_3d\baked_extra_meshes.dart"
process_and_bake(config, out_file)
