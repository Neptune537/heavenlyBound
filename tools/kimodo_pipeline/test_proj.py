import math

WIDTH = 1280
HEIGHT = 720
FOV_SCALE = 850.0

def project_point(pt, cam_pos, cam_yaw, cam_pitch):
    # dx, dy, dz
    dx = pt[0] - cam_pos[0]
    dy = pt[1] - cam_pos[1]
    dz = pt[2] - cam_pos[2]
    # cam_yaw = math.pi means looking along -Z
    cy, sy = math.cos(cam_yaw), math.sin(cam_yaw)
    rx = dx * cy - dz * sy
    rz = dx * sy + dz * cy
    ry = dy
    cp, sp = math.cos(cam_pitch), math.sin(cam_pitch)
    fy = ry * cp - rz * sp
    fz = ry * sp + rz * cp
    if fz <= 0.2:
        return None
    sx = (WIDTH * 0.5) + (rx / fz) * FOV_SCALE
    sy_scr = (HEIGHT * 0.5) - (fy / fz) * FOV_SCALE
    return (sx, sy_scr, fz)

# cam at (0, 1.8, 5.8), looking at (0, 0.4, 0) -> looking at -Z -> yaw = math.pi
print(project_point((-2.2, 0.4, 0.0), (0.0, 1.8, 5.8), math.pi, -0.1))
