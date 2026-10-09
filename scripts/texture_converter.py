"""
Batch DDS to PNG/WebP High-Resolution Texture Converter for Fluorescent Engine.
Converts Beyond All Reason 4K/2K unit textures to standard PNGs for PBR rendering.
"""

import os
import glob
import time
from PIL import Image

def convert_textures(src_dir, dst_dir, max_size=2048):
    os.makedirs(dst_dir, exist_ok=True)
    dds_files = glob.glob(os.path.join(src_dir, "**", "*.dds"), recursive=True)
    print(f"Found {len(dds_files)} DDS texture files.")
    
    success = 0
    failed = 0
    start_time = time.time()
    
    for filepath in dds_files:
        basename = os.path.basename(filepath)
        name, _ = os.path.splitext(basename)
        out_png = os.path.join(dst_dir, f"{name.lower()}.png")
        
        if os.path.exists(out_png):
            continue
            
        try:
            with Image.open(filepath) as img:
                # Resize if exceeding max_size to maintain optimal GPU memory footprint
                if img.width > max_size or img.height > max_size:
                    img = img.resize((max_size, max_size), Image.Resampling.LANCZOS)
                img.save(out_png, format="PNG", optimize=True)
                success += 1
                if success % 50 == 0:
                    print(f"  -> Converted {success} textures...")
        except Exception as e:
            failed += 1
            
    elapsed = time.time() - start_time
    print(f"Texture conversion complete in {elapsed:.2f}s! Converted {success}, failed {failed}.")

if __name__ == '__main__':
    src = r"C:\Users\blue-\projects\Beyond-All-Reason\unittextures"
    dst = r"C:\Users\blue-\projects\my_fluorescent_game\assets\textures"
    convert_textures(src, dst)
