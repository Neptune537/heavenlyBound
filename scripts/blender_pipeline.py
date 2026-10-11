import bpy
import os
import glob

def process_assets(source_dir, target_dir):
    # Ensure the target directory exists
    if not os.path.exists(target_dir):
        os.makedirs(target_dir)

    # Allowed extensions
    extensions = ['*.blend', '*.fbx', '*.stl', '*.glb']
    files_to_process = []
    for ext in extensions:
        files_to_process.extend(glob.glob(os.path.join(source_dir, ext)))

    print(f"Found {len(files_to_process)} assets to process.")

    for filepath in files_to_process:
        filename = os.path.basename(filepath)
        name, ext = os.path.splitext(filename)
        ext = ext.lower()
        out_path = os.path.join(target_dir, f"{name}.glb")
        
        print(f"\n--- Processing: {filename} ---")
        
        # Clear existing scene to ensure a clean slate
        bpy.ops.wm.read_factory_settings(use_empty=True)
        
        # Import the model based on its extension
        try:
            if ext == '.blend':
                bpy.ops.wm.open_mainfile(filepath=filepath)
            elif ext == '.fbx':
                bpy.ops.import_scene.fbx(filepath=filepath)
            elif ext == '.stl':
                bpy.ops.import_mesh.stl(filepath=filepath)
            elif ext == '.glb':
                bpy.ops.import_scene.gltf(filepath=filepath)
            else:
                continue
        except Exception as e:
            print(f"Failed to import {filename}: {e}")
            continue
            
        # Process all mesh objects in the scene
        for obj in bpy.context.scene.objects:
            if obj.type == 'MESH':
                # Select object and make it active
                bpy.context.view_layer.objects.active = obj
                obj.select_set(True)
                
                # Make single user to prevent "Cannot apply to a multi user" errors
                bpy.ops.object.make_single_user(type='SELECTED_OBJECTS', object=True, obdata=True)
                
                # 1. Apply Transforms (Rotation & Scale)
                # This ensures the Rust engine reads the correct bounds and scale.
                try:
                    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
                except Exception as e:
                    print(f"Warning: Could not apply transforms to {obj.name}: {e}")
                
                # 2. Add Triangulate Modifier
                # fluorite's GltfMeshLoader chunks by max_triangles_per_cluster * 3 indices.
                mod = obj.modifiers.new(name="Triangulate_For_Fluorite", type='TRIANGULATE')
                mod.keep_custom_normals = True
                
                # Deselect when done
                obj.select_set(False)

        # Export to GLB
        print(f"Exporting to: {out_path}")
        try:
            bpy.ops.export_scene.gltf(
                filepath=out_path,
                export_format='GLB',
                export_apply=True, # Automatically applies the Triangulate modifier on export
                export_materials='EXPORT', # Bakes/Exports basic PBR materials
                export_yup=True
            )
        except Exception as e:
            print(f"Failed to export {filename}: {e}")

if __name__ == "__main__":
    # When running via `blender --background --python blender_pipeline.py`
    # the working directory might vary, so we calculate absolute paths.
    
    # We locate the script, then step up one directory to get the project root.
    script_path = os.path.abspath(__file__)
    project_root = os.path.dirname(os.path.dirname(script_path))
    
    source_dir = os.path.join(project_root, "game assets", "game assets")
    target_dir = os.path.join(project_root, "assets", "models")
    
    process_assets(source_dir, target_dir)
