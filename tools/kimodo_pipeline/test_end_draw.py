import math
from render_dbz_fight import compute_fighter_joints, draw_fighter, WIDTH, HEIGHT, FOV_SCALE
from PIL import Image, ImageDraw

img = Image.new("RGB", (WIDTH, HEIGHT), (4, 8, 22))
draw = ImageDraw.Draw(img)

cam_pos = (0.5, 1.4, 5.2)
cam_yaw = math.pi
cam_pitch = -0.08

p1_pos = (-0.5, 0.2, 0.0)
p2_pos = (1.8, -0.4, 0.0)
p1_joints = compute_fighter_joints(p1_pos, 1.0, 9.5, 'charging', scale=1.18)
p2_joints = compute_fighter_joints(p2_pos, -1.0, 9.5, 'parry', scale=1.12)

print("p1 chest:", p1_joints['chest'])
print("p2 chest:", p2_joints['chest'])

draw_fighter(draw, p1_joints, armor_col=(14, 165, 233), hi_col=(56, 189, 248), cam_pos=cam_pos, cam_yaw=cam_yaw, cam_pitch=cam_pitch)
draw_fighter(draw, p2_joints, armor_col=(236, 72, 153), hi_col=(244, 114, 182), cam_pos=cam_pos, cam_yaw=cam_yaw, cam_pitch=cam_pitch)

img.save("/home/zero/.gemini/antigravity/brain/52dc0c99-27d2-40ef-930d-61868263e63d/test_end_draw.png")
print("Saved!")
