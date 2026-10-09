import bpy
import os
import glob
import time

def clear_scene():
    """Deletes all objects in the current scene to prepare for the next import."""
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete(use_global=False)
    
    # Purge orphaned data blocks to prevent memory leaks during huge batch exports
    for block in bpy.data.meshes:
        if block.users == 0: bpy.data.meshes.remove(block)
    for block in bpy.data.materials:
        if block.users == 0: bpy.data.materials.remove(block)
    for block in bpy.data.textures:
        if block.users == 0: bpy.data.textures.remove(block)
    for block in bpy.data.images:
        if block.users == 0: bpy.data.images.remove(block)

def bulk_convert():
    """
    Finds all .s3o files in the BAR objects3d directory, imports them into Blender
    (requires the Spring S3O importer plugin), and exports them as binary .glb files.
    """
    s3o_dir = r"C:\Users\blue-\projects\Beyond-All-Reason\objects3d"
    out_dir = r"C:\Users\blue-\projects\my_fluorescent_game\assets\models"
    
    # Ensure output directory exists
    if not os.path.exists(out_dir):
        os.makedirs(out_dir)
        
    s3o_files = glob.glob(os.path.join(s3o_dir, "*.s3o"))
    print(f"Found {len(s3o_files)} .s3o files to convert.")
    
    success_count = 0
    fail_count = 0
    start_time = time.time()
    
    for filepath in s3o_files:
        filename = os.path.basename(filepath)
        name = os.path.splitext(filename)[0]
        out_path = os.path.join(out_dir, f"{name}.glb")
        
        # Skip if we already exported this one (allows resuming if Blender crashes)
        if os.path.exists(out_path):
            continue
            
        clear_scene()
        
        try:
            # 1. IMPORT S3O
            # This requires the "Spring S3O importer" plugin to be enabled in Blender
            # Download plugin from: https://github.com/beyond-all-reason/spring-blender-s3o
            bpy.ops.import_scene.s3o(filepath=filepath)
            
            # 2. FIX SCALING (Optional but recommended, S3O units are usually large)
            # bpy.ops.object.select_all(action='SELECT')
            # bpy.ops.transform.resize(value=(0.1, 0.1, 0.1))
            
            # 3. EXPORT GLTF (Binary GLB)
            # We export Y-up (GLTF standard) and embed materials. 
            # Note: The S3O importer usually sets up material nodes automatically.
            bpy.ops.export_scene.gltf(
                filepath=out_path,
                export_format='GLB',
                export_yup=True,
                export_materials='EXPORT',
                export_colors=True,
                export_cameras=False,
                export_lights=False
            )
            success_count += 1
            print(f"[{success_count}] Successfully converted: {name}")
            
        except Exception as e:
            fail_count += 1
            print(f"Failed to convert {name}: {e}")
            
    elapsed = time.time() - start_time
    print(f"--- BATCH CONVERSION COMPLETE ---")
    print(f"Converted {success_count} models successfully.")
    print(f"Failed {fail_count} models.")
    print(f"Time taken: {elapsed:.2f} seconds.")

if __name__ == "__main__":
    bulk_convert()
