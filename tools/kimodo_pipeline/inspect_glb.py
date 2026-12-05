import json
import struct

def inspect(path):
    with open(path, "rb") as f:
        data = f.read()
    magic, ver, length = struct.unpack_from("<III", data, 0)
    chunk_len, chunk_type = struct.unpack_from("<II", data, 12)
    json_bytes = data[20:20+chunk_len]
    gltf = json.loads(json_bytes.decode('utf-8'))
    print(f"=== {path} ===")
    print(f"Meshes: {len(gltf.get('meshes', []))}, Nodes: {len(gltf.get('nodes', []))}")
    if 'animations' in gltf:
        print(f"Animations: {[a.get('name') for a in gltf['animations']]}")
    else:
        print("No animations")

inspect('/home/zero/projects/heavenlyBound/dist/assets/models/sentinel_robot.glb')
inspect('/home/zero/projects/heavenlyBound/dist/assets/models/originals/owned_humanoid_lod0.glb')
inspect('/home/zero/projects/heavenlyBound/dist/assets/models/monsters/mecha0.glb')
