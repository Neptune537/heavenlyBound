"""Create a reversible game LOD from the user's owned high-resolution humanoid.

Run with Blender in background. This never overwrites the source model.
"""
from pathlib import Path
import math
import bpy

project = Path(__file__).resolve().parents[1]
source = project / 'game assets/218d4a6d86a45cb86341e9218248c219.glb'
target = project / 'dist/assets/models/originals/owned_humanoid_lod0.glb'

bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
bpy.ops.import_scene.gltf(filepath=str(source))
mesh = next(obj for obj in bpy.data.objects if obj.type == 'MESH' and
            any(mod.type == 'ARMATURE' for mod in obj.modifiers))
armature = next(obj for obj in bpy.data.objects if obj.type == 'ARMATURE')
assert len(armature.data.bones) == 22
assert mesh.vertex_groups and any(mod.type == 'ARMATURE' for mod in mesh.modifiers)
original_faces = len(mesh.data.polygons)

decimate = mesh.modifiers.new('game LOD triangle budget', 'DECIMATE')
decimate.ratio = 0.045
bpy.context.view_layer.objects.active = mesh
bpy.ops.object.modifier_apply(modifier=decimate.name)
assert len(mesh.data.polygons) < original_faces / 10
assert mesh.vertex_groups and any(mod.type == 'ARMATURE' for mod in mesh.modifiers)

for image in bpy.data.images:
    if image.size[0] > 1024 or image.size[1] > 1024:
        factor = min(1024 / image.size[0], 1024 / image.size[1])
        image.scale(max(1, round(image.size[0] * factor)),
                    max(1, round(image.size[1] * factor)))
        image.pack()

def movement_action(name, frames, amount):
    armature.animation_data_create()
    action = bpy.data.actions.new(name)
    armature.animation_data.action = action
    for bone_name in ('LeftUpLeg', 'RightUpLeg', 'LeftLeg', 'RightLeg',
                      'LeftArm', 'RightArm', 'Spine'):
        bone = armature.pose.bones.get(bone_name)
        if bone is None:
            continue
        bone.rotation_mode = 'XYZ'
        for frame in frames:
            phase = (frame - frames[0]) / (frames[-1] - frames[0]) * 2 * math.pi
            wave = math.sin(phase) * amount
            side = 1 if bone_name.startswith('Left') else -1
            if 'UpLeg' in bone_name: swing = side * wave
            elif bone_name.endswith('Leg'): swing = max(0, side * wave) * 0.52
            elif 'Arm' in bone_name: swing = -side * wave * 0.65
            else: swing = wave * 0.05
            bone.rotation_euler = (swing, 0, 0)
            bone.keyframe_insert(data_path='rotation_euler', frame=frame)
        bone.rotation_euler = (0, 0, 0)
    armature.animation_data.action = None

movement_action('standing', [1, 8, 16, 23, 31], 0.015)
movement_action('Walk', [1, 7, 13, 19, 25], 0.30)
movement_action('Run', [1, 5, 10, 14, 19], 0.53)

def gesture_action(name, arm_angle, spine_angle):
    armature.animation_data_create()
    action = bpy.data.actions.new(name)
    armature.animation_data.action = action
    for bone_name, target in (('RightArm', arm_angle), ('RightForeArm', -arm_angle * 0.4),
                              ('LeftArm', -arm_angle * 0.35), ('Spine', spine_angle)):
        bone = armature.pose.bones.get(bone_name)
        if bone is None: continue
        bone.rotation_mode = 'XYZ'
        for frame, fraction in ((1, 0), (5, 1), (10, 1), (16, 0)):
            bone.rotation_euler = (target * fraction, 0, 0)
            bone.keyframe_insert(data_path='rotation_euler', frame=frame)
        bone.rotation_euler = (0, 0, 0)
    armature.animation_data.action = None

gesture_action('Cast', -0.8, 0.10)
gesture_action('TurnLeft', -0.24, -0.12)
gesture_action('TurnRight', 0.24, 0.12)

target.parent.mkdir(parents=True, exist_ok=True)
bpy.ops.export_scene.gltf(filepath=str(target), export_format='GLB',
                          export_apply=False, export_animations=True,
                          export_animation_mode='ACTIONS')
print('OWNED_HUMANOID_LOD', original_faces, len(mesh.data.polygons),
      len(mesh.data.vertices), target.stat().st_size, target)
