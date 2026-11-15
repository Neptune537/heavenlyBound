"""Build HeavenlyBound's original lightweight animated civilian avatar with Blender."""
import math
import json
import struct
from pathlib import Path
import bpy

bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)

def material(name, color, roughness=0.8):
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = (*color, 1)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get('Principled BSDF')
    bsdf.inputs['Base Color'].default_value = (*color, 1)
    bsdf.inputs['Roughness'].default_value = roughness
    return mat

skin = material('warm umber skin', (0.43, 0.255, 0.17))
hair = material('dark natural hair', (0.07, 0.055, 0.05))
coat = material('deep blue woven coat', (0.075, 0.16, 0.24))
cloth = material('slate cloth', (0.13, 0.18, 0.21))
trim = material('muted cyan seam', (0.14, 0.58, 0.61))
boots = material('leather boots', (0.12, 0.09, 0.075))
eye = material('dark iris', (0.025, 0.025, 0.027))

def pivot(name, parent=None, xyz=(0, 0, 0)):
    obj = bpy.data.objects.new(name, None)
    bpy.context.collection.objects.link(obj)
    obj.location = xyz
    if parent: obj.parent = parent
    return obj

def ellipsoid(name, parent, xyz, scale, mat, segments=16, rings=12):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=rings, location=(0, 0, 0))
    obj = bpy.context.object
    obj.name = name
    obj.parent = parent
    obj.location = xyz
    obj.scale = scale
    obj.data.materials.append(mat)
    bpy.ops.object.shade_smooth()
    return obj

root = pivot('CivilianRoot')
hips = pivot('Hips', root, (0, 0, 1.08))
ellipsoid('coat lower hem', hips, (0, 0, 0.02), (0.34, 0.19, 0.33), coat)
ellipsoid('torso tailored coat', hips, (0, 0, 0.39), (0.31, 0.18, 0.44), coat)
ellipsoid('collar', hips, (0, 0, 0.73), (0.19, 0.15, 0.11), cloth)
ellipsoid('front seam', hips, (0, -0.175, 0.35), (0.015, 0.012, 0.36), trim, 10, 8)
ellipsoid('belt', hips, (0, 0, 0.06), (0.34, 0.195, 0.045), boots)

head = pivot('Head', hips, (0, 0, 0.88))
ellipsoid('face', head, (0, -0.015, 0.15), (0.16, 0.14, 0.21), skin)
ellipsoid('jaw', head, (0, -0.055, 0.05), (0.11, 0.09, 0.09), skin)
ellipsoid('hair cap', head, (0, 0.018, 0.30), (0.166, 0.15, 0.105), hair)
for side in (-1, 1):
    ellipsoid(('left' if side < 0 else 'right') + ' hair side', head,
              (side * 0.145, 0.015, 0.19), (0.047, 0.12, 0.15), hair)
    ellipsoid(('left' if side < 0 else 'right') + ' eye', head,
              (side * 0.062, -0.143, 0.175), (0.022, 0.015, 0.019), eye, 10, 8)

arms, forearms, legs, shins = [], [], [], []
for side, side_name in ((-1, 'Left'), (1, 'Right')):
    arm = pivot(side_name + 'Arm', hips, (side * 0.31, 0, 0.70)); arms.append(arm)
    ellipsoid(side_name + 'Sleeve', arm, (side * 0.065, 0, -0.20), (0.115, 0.11, 0.27), coat)
    forearm = pivot(side_name + 'ForeArm', arm, (side * 0.06, 0, -0.42)); forearms.append(forearm)
    ellipsoid(side_name + 'Cuff', forearm, (0, 0, -0.14), (0.09, 0.085, 0.20), cloth)
    ellipsoid(side_name + 'Hand', forearm, (0, -0.015, -0.34), (0.068, 0.07, 0.105), skin)
    leg = pivot(side_name + 'UpLeg', hips, (side * 0.175, 0, -0.13)); legs.append(leg)
    ellipsoid(side_name + 'Trouser', leg, (0, 0, -0.27), (0.145, 0.14, 0.34), cloth)
    shin = pivot(side_name + 'Leg', leg, (0, 0, -0.56)); shins.append(shin)
    ellipsoid(side_name + 'LowerTrouser', shin, (0, 0, -0.20), (0.115, 0.11, 0.26), cloth)
    ellipsoid(side_name + 'Boot', shin, (0, -0.075, -0.44), (0.13, 0.22, 0.115), boots)

def make_clip(name, frames, stride):
    # Separate NLA tracks export as named GLB clips; all motion is node rotation.
    for obj in [hips, head, *arms, *forearms, *legs, *shins]:
        obj.animation_data_create()
        action = bpy.data.actions.new(name + '_' + obj.name)
        obj.animation_data.action = action
        for frame in frames:
            phase = (frame - frames[0]) / (frames[-1] - frames[0]) * 2 * math.pi
            swing = math.sin(phase) * stride
            if obj == hips: obj.rotation_euler = (0, 0, math.sin(phase) * 0.025 * stride)
            elif obj == head: obj.rotation_euler = (math.sin(phase) * 0.025 * stride, 0, 0)
            elif obj in legs: obj.rotation_euler = ((1 if obj == legs[0] else -1) * swing, 0, 0)
            elif obj in shins: obj.rotation_euler = (max(0, (1 if obj == shins[0] else -1) * swing) * 0.65, 0, 0)
            elif obj in arms: obj.rotation_euler = ((-1 if obj == arms[0] else 1) * swing * 0.7, 0, 0)
            else: obj.rotation_euler = (0.08 * stride, 0, 0)
            obj.keyframe_insert(data_path='rotation_euler', frame=frame)
        track = obj.animation_data.nla_tracks.new()
        track.name = name
        track.strips.new(name, frames[0], action)
        obj.animation_data.action = None
        obj.rotation_euler = (0, 0, 0)

make_clip('standing', [1, 8, 16, 23, 31], 0.035)
make_clip('Walk', [1, 7, 13, 19, 25], 0.32)
make_clip('Run', [1, 5, 10, 14, 19], 0.58)

path = Path(__file__).resolve().parents[1] / 'dist/assets/models/originals/wayfarer_civilian_v1.glb'
path.parent.mkdir(parents=True, exist_ok=True)
bpy.ops.export_scene.gltf(filepath=str(path), export_format='GLB',
    export_apply=False, export_animations=True, export_animation_mode='ACTIONS')
# Blender exports one Action per moving object. Combine each movement's channels
# into a single GLB animation so the web player can update the whole figure.
blob = path.read_bytes()
json_size = struct.unpack_from('<I', blob, 12)[0]
document = json.loads(blob[20:20 + json_size])
binary_start = 20 + json_size
binary_chunk = blob[binary_start:]
groups = {}
for animation in document.get('animations', []):
    name = animation['name'].split('_', 1)[0]
    group = groups.setdefault(name, {'name': name, 'channels': [], 'samplers': []})
    offset = len(group['samplers'])
    group['samplers'].extend(animation['samplers'])
    for channel in animation['channels']:
        group['channels'].append({**channel, 'sampler': channel['sampler'] + offset})
document['animations'] = [groups[name] for name in ('standing', 'Walk', 'Run')]
json_chunk = json.dumps(document, separators=(',', ':')).encode('utf8')
json_chunk += b' ' * (-len(json_chunk) % 4)
path.write_bytes(struct.pack('<III', 0x46546c67, 2, 20 + len(json_chunk) + len(binary_chunk))
                 + struct.pack('<I', len(json_chunk)) + b'JSON' + json_chunk + binary_chunk)
print('WROTE', path, path.stat().st_size)
