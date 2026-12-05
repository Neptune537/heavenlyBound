import json
import struct

def check(path):
    with open(path, "rb") as f:
        data = f.read()
    chunk_len = struct.unpack_from("<I", data, 12)[0]
    gltf = json.loads(data[20:20+chunk_len].decode('utf-8'))
    nodes = gltf.get('nodes', [])
    humanoid_bones = {}
    vrm = gltf.get('extensions', {}).get('VRMC_vrm', {}) or gltf.get('extensions', {}).get('VRM', {})
    if 'humanoid' in vrm:
        humanBones = vrm['humanoid'].get('humanBones', {})
        print("Humanoid bones structure:", type(humanBones), list(humanBones.keys())[:10] if isinstance(humanBones, dict) else len(humanBones))
    print(f"{path}: Total nodes = {len(nodes)}")
    for i, n in enumerate(nodes):
        name = n.get('name', '')
        if any(b in name.lower() for b in ['arm', 'hand', 'leg', 'head', 'spine']):
            print(f"  Node {i}: {name}")

check('/home/zero/projects/heavenlyBound/dist/assets/models/charakuru_sample.vrm')
