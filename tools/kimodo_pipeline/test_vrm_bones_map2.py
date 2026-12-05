import json
import struct

with open('/home/zero/projects/heavenlyBound/dist/assets/models/charakuru_sample.vrm', "rb") as f:
    data = f.read()
chunk_len = struct.unpack_from("<I", data, 12)[0]
gltf = json.loads(data[20:20+chunk_len].decode('utf-8'))
vrm = gltf.get('extensions', {}).get('VRMC_vrm', {})
hb = vrm['humanoid']['humanBones']
nodes = gltf['nodes']
for k, v in hb.items():
    if 'right' in k.lower():
        node_idx = v['node']
        print(f"HumanBone: {k} -> Node {node_idx} ({nodes[node_idx].get('name')})")
