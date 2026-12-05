import json
import struct

def measure(path):
    with open(path, "rb") as f:
        data = f.read()
    chunk_len = struct.unpack_from("<I", data, 12)[0]
    gltf = json.loads(data[20:20+chunk_len].decode('utf-8'))
    min_xyz = [float('inf')]*3
    max_xyz = [float('-inf')]*3
    for acc in gltf.get('accessors', []):
        if 'min' in acc and 'max' in acc and len(acc['min']) == 3:
            for c in range(3):
                min_xyz[c] = min(min_xyz[c], acc['min'][c])
                max_xyz[c] = max(max_xyz[c], acc['max'][c])
    size = [max_xyz[c] - min_xyz[c] for c in range(3)]
    print(f"{path}: bounding size: {size}")

measure('/home/zero/projects/heavenlyBound/dist/assets/models/originals/owned_humanoid_lod0.glb')
measure('/home/zero/projects/heavenlyBound/dist/assets/models/monsters/mecha1.glb')
measure('/home/zero/projects/heavenlyBound/dist/assets/models/weapons/cyberpunk_katana.glb')
