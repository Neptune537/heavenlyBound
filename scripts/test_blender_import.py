import bpy
import os
import sys

def test_file(filepath):
    # Clear all existing mesh objects
    bpy.ops.wm.read_factory_settings(use_empty=True)
    ext = os.path.splitext(filepath)[1].lower()
    print(f"Testing {os.path.basename(filepath)} ({ext})...")
    try:
        if ext == '.glb' or ext == '.gltf':
            bpy.ops.import_scene.gltf(filepath=filepath)
        elif ext == '.stl':
            bpy.ops.wm.stl_import(filepath=filepath)
        elif ext == '.obj':
            bpy.ops.wm.obj_import(filepath=filepath)
        elif ext == '.fbx':
            bpy.ops.import_scene.fbx(filepath=filepath)
        else:
            print(f"Unknown extension: {ext}")
            return
        
        # Count total vertices and faces
        total_verts = sum(len(o.data.vertices) for o in bpy.data.objects if o.type == 'MESH')
        total_polys = sum(len(o.data.polygons) for o in bpy.data.objects if o.type == 'MESH')
        print(f"  SUCCESS: {total_verts} vertices, {total_polys} polygons across {len(bpy.data.objects)} objects.")
    except Exception as e:
        print(f"  ERROR: {e}")

test_files = [
    r"C:\Users\blue-\projects\my_fluorescent_game\game assets\MECH_T1.stl",
    r"C:\Users\blue-\projects\my_fluorescent_game\game assets\CYBERPUNK+KATANA.glb",
    r"C:\Users\blue-\projects\my_fluorescent_game\assets\mecha0.glb",
    r"C:\Users\blue-\projects\my_fluorescent_game\assets\extracted_units\BATTLE DROID KORAH\DROID.obj",
    r"C:\Users\blue-\projects\my_fluorescent_game\assets\space_ship_final.fbx",
]

for tf in test_files:
    if os.path.exists(tf):
        test_file(tf)
    else:
        print(f"File not found: {tf}")
