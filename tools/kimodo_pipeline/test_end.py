import math

WIDTH = 1280
HEIGHT = 720
FOV_SCALE = 850.0

def project_point(pt, cam_pos, cam_yaw, cam_pitch):
    dx = pt[0] - cam_pos[0]
    dy = pt[1] - cam_pos[1]
    dz = pt[2] - cam_pos[2]
    
    cy, sy = math.cos(cam_yaw), math.sin(cam_yaw)
    rx = dx * cy - dz * sy
    rz = dx * sy + dz * cy
    ry = dy

    cp, sp = math.cos(cam_pitch), math.sin(cam_pitch)
    fy = ry * cp - rz * sp
    fz = ry * sp + rz * cp

    print(f"pt={pt}, cam_pos={cam_pos}, rx={rx}, fy={fy}, fz={fz}")
    if fz <= 0.2:
        return None
    sx = (WIDTH * 0.5) + (rx / fz) * FOV_SCALE
    sy_scr = (HEIGHT * 0.5) - (fy / fz) * FOV_SCALE
    return (sx, sy_scr, fz)

# End: p1_pos = (-0.5, 0.2, 0.0), cam_pos = (0.5, 1.4, 5.2), cam_pitch = -0.08, cam_yaw = math.pi
print("p1_pos:", project_point((-0.5, 0.2, 0.0), (0.5, 1.4, 5.2), math.pi, -0.08))
