#!/usr/bin/env python3
"""
CYBERPUNK TERMINAL 3D HYPERCUBE & PARTICLE VORTEX
"""

import math
import time
import sys
import os

# Terminal clear & hide cursor
def clear():
    sys.stdout.write("\033[2J\033[H\033[?25l")

def show_cursor():
    sys.stdout.write("\033[?25h\033[0m\n")

# Color mapping based on distance/depth
def get_color(z, max_z=10):
    val = max(0, min(1, (z + max_z/2) / max_z))
    colors = [
        "\033[38;5;17m", # dark blue
        "\033[38;5;33m", # blue
        "\033[38;5;51m", # cyan
        "\033[38;5;201m",# magenta
        "\033[38;5;226m" # neon yellow
    ]
    idx = int(val * (len(colors) - 1))
    return colors[idx]

def main():
    try:
        cols, rows = 80, 40
        try:
            sz = os.get_terminal_size()
            cols, rows = sz.columns, sz.lines
        except Exception:
            pass

        width, height = cols, rows - 2
        cx, cy = width // 2, height // 2

        # 4D Hypercube (Tesseract) vertices
        vertices = []
        for i in range(16):
            vertices.append([
                1 if (i & 1) else -1,
                1 if (i & 2) else -1,
                1 if (i & 4) else -1,
                1 if (i & 8) else -1
            ])

        # Hypercube edges
        edges = []
        for i in range(16):
            for j in range(i + 1, 16):
                diff = sum(1 for k in range(4) if vertices[i][k] != vertices[j][k])
                if diff == 1:
                    edges.append((i, j))

        angle_xy = 0
        angle_zw = 0
        angle_yz = 0

        chars = " .:-=+*#%@"

        for frame in range(150): # 150 frames demo
            buffer = [[' ' for _ in range(width)] for _ in range(height)]
            color_buf = [['' for _ in range(width)] for _ in range(height)]
            z_buf = [[-9999.0 for _ in range(width)] for _ in range(height)]

            angle_xy += 0.04
            angle_zw += 0.03
            angle_yz += 0.02

            # Rotation matrices in 4D
            proj_verts = []
            for v in vertices:
                x, y, z, w = v

                # Rotate XY
                cos_xy, sin_xy = math.cos(angle_xy), math.sin(angle_xy)
                x, y = x * cos_xy - y * sin_xy, x * sin_xy + y * cos_xy

                # Rotate ZW
                cos_zw, sin_zw = math.cos(angle_zw), math.sin(angle_zw)
                z, w = z * cos_zw - w * sin_zw, z * sin_zw + w * cos_zw

                # Rotate YZ
                cos_yz, sin_yz = math.cos(angle_yz), math.sin(angle_yz)
                y, z = y * cos_yz - z * sin_yz, y * sin_yz + z * cos_yz

                # 4D to 3D perspective projection
                distance_4d = 2.5
                w_factor = 1 / (distance_4d - w)
                x3d, y3d, z3d = x * w_factor, y * w_factor, z * w_factor

                # 3D to 2D perspective projection
                distance_3d = 3.0
                z_factor = 1 / (distance_3d - z3d)
                sx = int(cx + x3d * z_factor * width * 0.8)
                sy = int(cy + y3d * z_factor * height * 0.8)

                proj_verts.append((sx, sy, z3d))

            # Draw 4D hypercube edges
            for e1, e2 in edges:
                x0, y0, z0 = proj_verts[e1]
                x1, y1, z1 = proj_verts[e2]

                steps = max(abs(x1 - x0), abs(y1 - y0), 1)
                for step in range(steps + 1):
                    t = step / steps
                    px = int(x0 + t * (x1 - x0))
                    py = int(y0 + t * (y1 - y0))
                    pz = z0 + t * (z1 - z0)

                    if 0 <= px < width and 0 <= py < height:
                        if pz > z_buf[py][px]:
                            z_buf[py][px] = pz
                            buffer[py][px] = '█'
                            color_buf[py][px] = get_color(pz)

            # Add dynamic particle swirl
            for p in range(40):
                pa = frame * 0.1 + p * (math.pi * 2 / 40)
                pr = 10 + 5 * math.sin(frame * 0.05 + p)
                px = int(cx + math.cos(pa) * pr * 1.5)
                py = int(cy + math.sin(pa) * pr * 0.8)
                pz = math.cos(pa * 2)
                if 0 <= px < width and 0 <= py < height:
                    char_idx = (p + frame) % len(chars)
                    buffer[py][px] = chars[char_idx]
                    color_buf[py][px] = "\033[38;5;198m" # Neon pink

            # Render frame to terminal
            out = ["\033[H"]
            for r in range(height):
                row_str = []
                last_col = ""
                for c in range(width):
                    col = color_buf[r][c]
                    ch = buffer[r][c]
                    if col != last_col:
                        row_str.append(col if col else "\033[0m")
                        last_col = col
                    row_str.append(ch)
                out.append("".join(row_str) + "\033[0m\n")

            out.append(f"\033[1;36m ⚡ 4D HYPERCUBE QUANTUM SIMULATOR | Frame {frame+1}/150 | Ctrl+C to stop ⚡\033[0m")
            sys.stdout.write("".join(out))
            sys.stdout.flush()
            time.sleep(0.04)

    except KeyboardInterrupt:
        pass
    finally:
        show_cursor()

if __name__ == '__main__':
    clear()
    main()
