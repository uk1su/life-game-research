import os
import re
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT_DIR = os.path.join(REPO, "figures", "thumbnails")
os.makedirs(OUT_DIR, exist_ok=True)

W_IMG, H_IMG = 1200, 630
BG_COLOR = np.array([11, 16, 32], dtype=np.float32)       # #0b1020
GRID_COLOR = np.array([20, 29, 54], dtype=np.float32)     # #141d36


def parse_rle(path):
    lines = open(path, encoding="utf-8").read().splitlines()
    rule_b, rule_s = {3}, {2, 3}
    body = []
    for line in lines:
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("x"):
            m = re.search(r"rule\s*=\s*B([0-8]*)/S([0-8]*)", line, re.I)
            if m:
                rule_b = {int(c) for c in m.group(1)}
                rule_s = {int(c) for c in m.group(2)}
        else:
            body.append(line)
    rle = "".join(body)
    cells = []
    x = y = 0
    num = ""
    for ch in rle:
        if ch.isdigit():
            num += ch
        elif ch in ("b", "o"):
            cnt = int(num) if num else 1
            num = ""
            if ch == "o":
                for k in range(cnt):
                    cells.append((x + k, y))
            x += cnt
        elif ch == "$":
            cnt = int(num) if num else 1
            num = ""
            y += cnt
            x = 0
        elif ch == "!":
            break
    return cells, rule_b, rule_s


def step_torus(grid, rule_b, rule_s):
    n = sum(
        np.roll(np.roll(grid, dy, axis=0), dx, axis=1)
        for dy in (-1, 0, 1)
        for dx in (-1, 0, 1)
        if not (dx == 0 and dy == 0)
    )
    birth = np.zeros_like(grid, dtype=bool)
    for b in rule_b:
        birth |= (n == b)
    surv = np.zeros_like(grid, dtype=bool)
    for s in rule_s:
        surv |= (n == s)
    return ((grid == 0) & birth) | ((grid == 1) & surv)


def step_bounded(grid, rule_b, rule_s):
    pad = np.pad(grid, 1, mode="constant", constant_values=0)
    n = np.zeros_like(grid, dtype=np.int32)
    h, w = grid.shape
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            if dx == 0 and dy == 0:
                continue
            n += pad[1 + dy : 1 + dy + h, 1 + dx : 1 + dx + w]
    birth = np.zeros_like(grid, dtype=bool)
    for b in rule_b:
        birth |= (n == b)
    surv = np.zeros_like(grid, dtype=bool)
    for s in rule_s:
        surv |= (n == s)
    return (((grid == 0) & birth) | ((grid == 1) & surv)).astype(np.uint8)


def render_canvas(rows, cols, cell_px, rgb_grid, glow_mask=None, glow_color=None):
    canvas = np.zeros((H_IMG, W_IMG, 3), dtype=np.float32)
    canvas[:, :] = BG_COLOR

    grid_w = cols * cell_px
    grid_h = rows * cell_px
    ox = (W_IMG - grid_w) // 2
    oy = (H_IMG - grid_h) // 2

    # Subtle grid lines
    for c in range(cols + 1):
        x = ox + c * cell_px
        if 0 <= x < W_IMG:
            canvas[max(0, oy) : min(H_IMG, oy + grid_h), x] = GRID_COLOR
    for r in range(rows + 1):
        y = oy + r * cell_px
        if 0 <= y < H_IMG:
            canvas[y, max(0, ox) : min(W_IMG, ox + grid_w)] = GRID_COLOR

    pad = max(1, cell_px // 8)
    for r in range(rows):
        for c in range(cols):
            col = rgb_grid[r, c]
            if np.any(col > 0):
                y0 = oy + r * cell_px + pad
                y1 = oy + (r + 1) * cell_px - pad + 1
                x0 = ox + c * cell_px + pad
                x1 = ox + (c + 1) * cell_px - pad + 1
                y0c, y1c = max(0, y0), min(H_IMG, y1)
                x0c, x1c = max(0, x0), min(W_IMG, x1)
                if y0c < y1c and x0c < x1c:
                    canvas[y0c:y1c, x0c:x1c] = col

    base_img = Image.fromarray(np.clip(canvas, 0, 255).astype(np.uint8))

    if glow_mask is not None:
        g_arr = np.zeros((H_IMG, W_IMG, 3), dtype=np.float32)
        for r in range(rows):
            for c in range(cols):
                if glow_mask[r, c]:
                    y0 = max(0, oy + r * cell_px)
                    y1 = min(H_IMG, oy + (r + 1) * cell_px)
                    x0 = max(0, ox + c * cell_px)
                    x1 = min(W_IMG, ox + (c + 1) * cell_px)
                    g_arr[y0:y1, x0:x1] = glow_color if glow_color is not None else rgb_grid[r, c]
        glow_img = Image.fromarray(np.clip(g_arr, 0, 255).astype(np.uint8)).filter(
            ImageFilter.GaussianBlur(radius=max(3, cell_px // 2))
        )
        comp = np.clip(np.array(base_img, dtype=np.float32) + 0.55 * np.array(glow_img, dtype=np.float32), 0, 255)
        return Image.fromarray(comp.astype(np.uint8))

    return base_img


def make_part1_perturbed_gol():
    rows, cols, cell_px = 63, 120, 10
    rng = np.random.default_rng(42)
    grid = (rng.random((rows, cols)) < 0.25).astype(np.uint8)
    age = np.zeros((rows, cols), dtype=np.int32)
    trail = np.zeros((rows, cols), dtype=np.float32)

    p_noise = 1.35e-2
    for _ in range(360):
        nxt = step_torus(grid, {3}, {2, 3}).astype(np.uint8)
        flips = rng.random((rows, cols)) < p_noise
        nxt ^= flips.astype(np.uint8)
        age = np.where(nxt == 1, np.where(grid == 1, age + 1, 1), 0)
        trail = np.maximum(trail * 0.82, nxt.astype(np.float32))
        grid = nxt

    rgb = np.zeros((rows, cols, 3), dtype=np.float32)
    glow = np.zeros((rows, cols), dtype=bool)
    for r in range(rows):
        for c in range(cols):
            if grid[r, c] == 1:
                if age[r, c] <= 2:
                    rgb[r, c] = [165, 243, 252]   # bright cyan-white (newborn/oscillating)
                    glow[r, c] = True
                elif age[r, c] <= 8:
                    rgb[r, c] = [56, 189, 248]    # sky blue
                else:
                    rgb[r, c] = [45, 212, 191]    # emerald-teal (stable still lifes)
            elif trail[r, c] > 0.15:
                t = trail[r, c]
                rgb[r, c] = BG_COLOR * (1 - t * 0.55) + np.array([79, 70, 229]) * (t * 0.55)

    img = render_canvas(rows, cols, cell_px, rgb, glow_mask=glow)
    out = os.path.join(OUT_DIR, "thumb_part1_perturbed_gol.png")
    img.save(out, quality=95)
    print("Saved", out)


def make_part2_deflection_gate():
    rle_path = os.path.join(REPO, "patterns", "alien_pareto_rules", "B378_S134_p10_gate_two_ship_deflect_3.rle")
    cells, rb, rs = parse_rle(rle_path)
    sim_h, sim_w = 140, 160
    grid = np.zeros((sim_h, sim_w), dtype=np.uint8)
    ox_sim, oy_sim = 45, 45
    for x, y in cells:
        grid[oy_sim + y, ox_sim + x] = 1

    history = [grid.copy()]
    for _ in range(95):
        grid = step_bounded(grid, rb, rs)
        history.append(grid.copy())

    # Find active bounding box across t=0..95
    union = np.zeros_like(grid, dtype=bool)
    for g in history:
        union |= (g == 1)
    ys, xs = np.where(union)
    cy = (ys.min() + ys.max()) // 2
    cx = (xs.min() + xs.max()) // 2

    rows, cols, cell_px = 45, 86, 14
    y0 = max(0, min(sim_h - rows, cy - rows // 2))
    x0 = max(0, min(sim_w - cols, cx - cols // 2))

    # Build trail from t=0..72 and live frame at t=72 (clean collision + 90-deg outgoing ship)
    t_snap = 72
    rgb = np.zeros((rows, cols, 3), dtype=np.float32)
    glow = np.zeros((rows, cols), dtype=bool)

    trail_early = np.zeros((rows, cols), dtype=np.float32)
    for t in range(0, t_snap, 2):
        sub = history[t][y0 : y0 + rows, x0 : x0 + cols]
        w = 0.25 + 0.55 * (t / t_snap)
        trail_early = np.maximum(trail_early, sub * w)

    snap = history[t_snap][y0 : y0 + rows, x0 : x0 + cols]
    for r in range(rows):
        for c in range(cols):
            if snap[r, c] == 1:
                rgb[r, c] = [103, 232, 249]  # glowing cyan live ship/gate
                glow[r, c] = True
            elif trail_early[r, c] > 0:
                t = trail_early[r, c]
                # Incoming ships trail in warm amber-violet
                rgb[r, c] = BG_COLOR * (1 - t * 0.45) + np.array([245, 158, 11]) * (t * 0.45)

    img = render_canvas(rows, cols, cell_px, rgb, glow_mask=glow)
    out = os.path.join(OUT_DIR, "thumb_part2_deflection_gate.png")
    img.save(out, quality=95)
    print("Saved", out)


def make_part2_tiling_100pct():
    # 4x6 domino checkerboard: obobo$obobo$bobobo$bobobo!
    tile = np.array(
        [
            [1, 0, 1, 0, 1, 0],
            [1, 0, 1, 0, 1, 0],
            [0, 1, 0, 1, 0, 1],
            [0, 1, 0, 1, 0, 1],
        ],
        dtype=np.uint8,
    )
    rows, cols, cell_px = 25, 48, 24
    grid = np.tile(tile, (rows // 4 + 1, cols // 6 + 1))[:rows, :cols]

    # Highlight 3 single-cell deletion sites to illustrate 100% 1-step self-repair
    deleted = [(8, 14), (12, 24), (16, 33)]
    # Ensure chosen cells are alive in the tiling
    live_deleted = []
    for r, c in deleted:
        if grid[r, c] == 0:
            c += 1
        live_deleted.append((r, c))

    rgb = np.zeros((rows, cols, 3), dtype=np.float32)
    glow = np.zeros((rows, cols), dtype=bool)
    for r in range(rows):
        for c in range(cols):
            if grid[r, c] == 1:
                rgb[r, c] = [45, 212, 191]  # crisp teal

    for r, c in live_deleted:
        rgb[r, c] = [251, 113, 133]     # coral highlight on deleted cell
        glow[r, c] = True
        for dr in (-1, 0, 1):
            for dc in (-1, 0, 1):
                if (dr, dc) != (0, 0) and grid[r + dr, c + dc] == 1:
                    rgb[r + dr, c + dc] = [253, 224, 71]  # amber neighbors repairing it

    img = render_canvas(rows, cols, cell_px, rgb, glow_mask=glow, glow_color=np.array([251, 113, 133]))
    out = os.path.join(OUT_DIR, "thumb_part2_tiling_100pct.png")
    img.save(out, quality=95)
    print("Saved", out)


if __name__ == "__main__":
    make_part1_perturbed_gol()
    make_part2_deflection_gate()
    make_part2_tiling_100pct()
