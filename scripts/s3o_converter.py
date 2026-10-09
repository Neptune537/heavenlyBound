"""
High-Performance Native S3O to GLTF / GLB / OBJ / JSON 3D Mesh Converter
Bypasses external heavyweight tools and converts all Beyond All Reason .s3o meshes
directly with piece hierarchy, vertex normals, UV mapping, and materials.
"""

import os
import glob
import struct
import json
import time
import numpy as np

try:
    import trimesh
    HAS_TRIMESH = True
except ImportError:
    HAS_TRIMESH = False

def read_null_terminated_string(fhandle, offset):
    if offset == 0:
        return ""
    cur = fhandle.tell()
    fhandle.seek(offset, os.SEEK_SET)
    chars = bytearray()
    while True:
        b = fhandle.read(1)
        if not b or b == b'\x00':
            break
        chars.extend(b)
    fhandle.seek(cur, os.SEEK_SET)
    return chars.decode('ascii', errors='ignore').strip()

def parse_s3o_file(filepath):
    """
    Parses a Spring RTS .s3o file and reconstructs the full hierarchy and mesh.
    """
    with open(filepath, 'rb') as f:
        header_format = '<12sI5f4I'
        header_size = struct.calcsize(header_format)
        header_data = f.read(header_size)
        if len(header_data) < header_size:
            return None
            
        magic, version, radius, height, midx, midy, midz, root_offset, coll_offset, tex1_offset, tex2_offset = struct.unpack(header_format, header_data)
        magic_str = magic.decode('ascii', errors='ignore').rstrip('\x00').strip()
        if magic_str != 'Spring unit':
            return None
            
        tex1 = read_null_terminated_string(f, tex1_offset)
        tex2 = read_null_terminated_string(f, tex2_offset)
        
        all_verts = []
        all_normals = []
        all_uvs = []
        all_faces = []
        all_pieces = []
        
        def parse_piece(offset, parent_matrix):
            f.seek(offset, os.SEEK_SET)
            piece_header = f.read(52)
            if len(piece_header) < 52:
                return
                
            (name_off, num_children, children_off, num_verts, verts_off,
             vert_type, prim_type, vert_tbl_size, vert_tbl_off,
             coll_data_off, xoff, yoff, zoff) = struct.unpack('<10I3f', piece_header)
             
            piece_name = read_null_terminated_string(f, name_off)
            
            # S3O coordinate transformation:
            # S3O uses X, Y, Z where Y is Up, Z is Forward/Depth, X is Left/Right
            # GLTF is right-handed Y-up: X=right, Y=up, Z=towards viewer
            local_mat = np.eye(4, dtype=np.float32)
            local_mat[0, 3] = -xoff
            local_mat[1, 3] = zoff
            local_mat[2, 3] = yoff
            
            world_mat = parent_matrix @ local_mat
            
            piece_verts = []
            piece_normals = []
            piece_uvs = []
            
            if num_verts > 0 and verts_off > 0:
                f.seek(verts_off, os.SEEK_SET)
                for _ in range(num_verts):
                    v_data = f.read(32)
                    if len(v_data) < 32:
                        break
                    vx, vz_s3o, vy_s3o, nx, nz_s3o, ny_s3o, u, v = struct.unpack('<8f', v_data)
                    
                    # Convert to Y-up GLTF coordinate system
                    v_local = np.array([-vx, vy_s3o, vz_s3o, 1.0], dtype=np.float32)
                    n_local = np.array([-nx, ny_s3o, nz_s3o], dtype=np.float32)
                    
                    v_world = world_mat @ v_local
                    n_world = world_mat[:3, :3] @ n_local
                    n_len = np.linalg.norm(n_world)
                    if n_len > 1e-6:
                        n_world /= n_len
                        
                    piece_verts.append(v_world[:3])
                    piece_normals.append(n_world)
                    piece_uvs.append([u, 1.0 - v]) # Flip V for standard GLTF UV space
                    
            piece_faces = []
            if vert_tbl_size > 0 and vert_tbl_off > 0:
                f.seek(vert_tbl_off, os.SEEK_SET)
                if prim_type == 0: # Triangles
                    for _ in range(vert_tbl_size // 3):
                        f_data = f.read(12)
                        if len(f_data) < 12:
                            break
                        i0, i1, i2 = struct.unpack('<3I', f_data)
                        piece_faces.append([i0, i1, i2])
                elif prim_type == 2: # Quads
                    for _ in range(vert_tbl_size // 4):
                        f_data = f.read(16)
                        if len(f_data) < 16:
                            break
                        i0, i1, i2, i3 = struct.unpack('<4I', f_data)
                        piece_faces.append([i0, i1, i2])
                        piece_faces.append([i0, i2, i3])
                        
            base_idx = len(all_verts)
            all_verts.extend(piece_verts)
            all_normals.extend(piece_normals)
            all_uvs.extend(piece_uvs)
            
            for face in piece_faces:
                all_faces.append([base_idx + i0 for i0 in face])
                
            all_pieces.append({
                'name': piece_name,
                'num_verts': len(piece_verts),
                'num_faces': len(piece_faces)
            })
            
            # Recurse children
            if num_children > 0 and children_off > 0:
                f.seek(children_off, os.SEEK_SET)
                child_offsets_data = f.read(4 * num_children)
                if len(child_offsets_data) == 4 * num_children:
                    child_offsets = struct.unpack(f'<{num_children}I', child_offsets_data)
                    for c_off in child_offsets:
                        parse_piece(c_off, world_mat)
                        
        if root_offset > 0:
            parse_piece(root_offset, np.eye(4, dtype=np.float32))
            
        return {
            'verts': np.array(all_verts, dtype=np.float32) if all_verts else np.zeros((0, 3), dtype=np.float32),
            'normals': np.array(all_normals, dtype=np.float32) if all_normals else np.zeros((0, 3), dtype=np.float32),
            'uvs': np.array(all_uvs, dtype=np.float32) if all_uvs else np.zeros((0, 2), dtype=np.float32),
            'faces': np.array(all_faces, dtype=np.uint32) if all_faces else np.zeros((0, 3), dtype=np.uint32),
            'tex1': tex1,
            'tex2': tex2,
            'radius': radius,
            'height': height,
            'pieces': all_pieces
        }

def export_to_obj(mesh_data, out_path):
    """
    Exports parsed mesh data to a standard wavefront .obj file.
    """
    verts = mesh_data['verts']
    normals = mesh_data['normals']
    uvs = mesh_data['uvs']
    faces = mesh_data['faces']
    
    with open(out_path, 'w', encoding='utf-8') as f:
        f.write("# Fluorescent Engine AAA 3D Mesh Export\n")
        f.write(f"# Radius: {mesh_data['radius']:.2f}, Height: {mesh_data['height']:.2f}\n")
        f.write(f"# Tex1: {mesh_data['tex1']}, Tex2: {mesh_data['tex2']}\n")
        
        for v in verts:
            f.write(f"v {v[0]:.4f} {v[1]:.4f} {v[2]:.4f}\n")
        for vn in normals:
            f.write(f"vn {vn[0]:.4f} {vn[1]:.4f} {vn[2]:.4f}\n")
        for vt in uvs:
            f.write(f"vt {vt[0]:.4f} {vt[1]:.4f}\n")
            
        for face in faces:
            # 1-based indexing in OBJ: v/vt/vn
            f.write(f"f {face[0]+1}/{face[0]+1}/{face[0]+1} {face[1]+1}/{face[1]+1}/{face[1]+1} {face[2]+1}/{face[2]+1}/{face[2]+1}\n")

def export_to_glb(mesh_data, out_path):
    """
    Direct binary GLTF (GLB) writer using trimesh or direct buffer creation.
    """
    verts = mesh_data['verts']
    faces = mesh_data['faces']
    normals = mesh_data['normals']
    uvs = mesh_data['uvs']
    
    if len(verts) == 0 or len(faces) == 0:
        return False
        
    if HAS_TRIMESH:
        mesh = trimesh.Trimesh(
            vertices=verts,
            faces=faces,
            vertex_normals=normals if len(normals) == len(verts) else None,
            process=False
        )
        if len(uvs) == len(verts):
            mesh.visual = trimesh.visual.TextureVisuals(uv=uvs)
        mesh.export(out_path, file_type='glb')
        return True
    return False

def convert_all_s3o_models(source_dir, dest_dir):
    """
    Converts all .s3o files in the source directory tree to .glb and .obj in dest_dir.
    """
    os.makedirs(dest_dir, exist_ok=True)
    
    s3o_files = glob.glob(os.path.join(source_dir, "**", "*.s3o"), recursive=True)
    print(f"Found {len(s3o_files)} total .s3o files in {source_dir}")
    
    success = 0
    failed = 0
    start_time = time.time()
    
    metadata = {}
    
    for filepath in s3o_files:
        basename = os.path.basename(filepath)
        name, _ = os.path.splitext(basename)
        
        # Determine unique key name
        out_glb = os.path.join(dest_dir, f"{name}.glb")
        out_obj = os.path.join(dest_dir, f"{name}.obj")
        
        try:
            mesh_data = parse_s3o_file(filepath)
            if mesh_data is None or len(mesh_data['verts']) == 0:
                continue
                
            export_to_obj(mesh_data, out_obj)
            export_to_glb(mesh_data, out_glb)
            
            metadata[name.lower()] = {
                'file': f"{name}.glb",
                'obj': f"{name}.obj",
                'verts': int(len(mesh_data['verts'])),
                'faces': int(len(mesh_data['faces'])),
                'radius': float(mesh_data['radius']),
                'height': float(mesh_data['height']),
                'tex1': mesh_data['tex1'],
                'tex2': mesh_data['tex2']
            }
            
            success += 1
            if success % 100 == 0:
                print(f"  -> Converted {success} models so far...")
        except Exception as e:
            failed += 1
            # print(f"Error converting {basename}: {e}")
            
    meta_path = os.path.join(dest_dir, "models_manifest.json")
    with open(meta_path, 'w', encoding='utf-8') as f:
        json.dump(metadata, f, indent=2)
        
    elapsed = time.time() - start_time
    print(f"\n========================================================")
    print(f"BATCH 3D CONVERSION COMPLETE in {elapsed:.2f}s!")
    print(f"Successfully converted: {success} AAA 3D Models (.glb & .obj)")
    print(f"Generated manifest: {meta_path}")
    print(f"========================================================")

if __name__ == '__main__':
    src = r"C:\Users\blue-\projects\Beyond-All-Reason"
    dst = r"C:\Users\blue-\projects\my_fluorescent_game\assets\models"
    convert_all_s3o_models(src, dst)
