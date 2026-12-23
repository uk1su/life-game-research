"""
Generate 3 new 300-DPI publication figures (fig9..fig11) for Pillars 9-11
and 2 looping animated GIFs (anim5, anim6).
"""
import json
import os
import re
from collections import defaultdict
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from PIL import Image, ImageDraw

REPO = r"C:\Users\koto\.gemini\antigravity\scratch\life-game-research"
DATA = os.path.join(REPO, "data")
FIGS = os.path.join(REPO, "figures")
ANIM = os.path.join(FIGS, "animations")
ART = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6"
os.makedirs(ANIM, exist_ok=True)

plt.rcParams.update({
    "font.family": "DejaVu Sans",
    "font.size": 9.5,
    "axes.titlesize": 10.8,
    "axes.titleweight": "bold",
    "axes.labelsize": 9.5,
    "xtick.labelsize": 8.5,
    "ytick.labelsize": 8.5,
    "legend.fontsize": 8.0,
    "figure.dpi": 300,
    "axes.spines.top": False,
    "axes.spines.right": False,
})

p9 = json.load(open(os.path.join(DATA, "pillar9_results.json")))
p10 = json.load(open(os.path.join(DATA, "pillar10_results.json")))
p11 = json.load(open(os.path.join(DATA, "pillar11_results.json")))

def save_fig(fig, name):
    fig.savefig(os.path.join(FIGS, name), dpi=300)
    fig.savefig(os.path.join(ART, name), dpi=300)
    plt.close(fig)

def decode_rle_cells(body):
    cells = []
    r, c, num = 0, 0, ""
    for ch in body:
        if ch.isdigit(): num += ch
        elif ch in ("b", "o"):
            cnt = int(num) if num else 1; num = ""
            if ch == "o":
                for k in range(cnt): cells.append((r, c + k))
            c += cnt
        elif ch == "$":
            cnt = int(num) if num else 1; num = ""
            r += cnt; c = 0
        elif ch == "!": break
    return cells

def draw_rle_inset(ax, rect, rle, w, h, title, color=(0.12, 0.25, 0.45)):
    sub = ax.inset_axes(rect)
    sub.set_xticks([]); sub.set_yticks([])
    cells = decode_rle_cells(rle)
    grid = np.ones((h, w, 3)) * 0.96
    for r, c in cells:
        if 0 <= r < h and 0 <= c < w:
            grid[r, c] = color
    sub.imshow(grid, interpolation="nearest")
    for x in np.arange(-0.5, w, 1): sub.axvline(x, color="#cbd5e0", lw=0.5)
    for y in np.arange(-0.5, h, 1): sub.axhline(y, color="#cbd5e0", lw=0.5)
    sub.set_title(title, fontsize=8.2, pad=3)

# ============================================================================
# FIGURE 9: PILLAR 9 (THEOREM 5 PERIODIC BOUNDS & 2/N CEILING BREAKER)
# ============================================================================
fig = plt.figure(figsize=(13.5, 9.2), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

ax = fig.add_subplot(gs[0, 0])
td = p9["periodic_best_del"]
labels_td = [f"{x['h']}x{x['w']}" for x in td]
vals_td = [100 * x["del_frac"] for x in td]
y_td = np.arange(len(td))
ax.barh(y_td, vals_td, color=["#e53e3e" if v >= 99.9 else "#3182ce" for v in vals_td])
ax.set_yticks(y_td); ax.set_yticklabels(labels_td)
ax.invert_yaxis()
ax.set_xlabel("1-Step Deletion Self-Repair Density (%)")
ax.set_title("(a) Exact Periodic Still-Life Tilings (Excl. Isolated 2x2 Blocks)")

ax2 = fig.add_subplot(gs[0, 1])
sd = p9["strict_top_del"]
ns_d = [x["n"] for x in sd]
fr_d = [100 * x["del_frac"] for x in sd]
n_line = np.linspace(8, 22, 60)
ax2.plot(n_line, 100 * 2.0 / n_line, "--", color="#718096", lw=1.6, label="2/N Exhaustive Envelope (N=8..14)")
ax2.scatter(ns_d, fr_d, s=75, color="#e53e3e", edgecolors="k", lw=0.6, zorder=4, label="Constructed Strict Still Lifes (rep1_del >= 4)")
ax2.scatter([8], [25.0], s=85, marker="s", color="#2b6cb0", zorder=5, label="long_ship (N=8, 2/8=25.0%)")
ax2.annotate("N=15 Ceiling Breaker!\nrep1_del=4 (26.67%)", xy=(15, 26.67), xytext=(15.5, 31.5),
             arrowprops=dict(arrowstyle="->", color="#c53030"), fontsize=8.5, fontweight="bold", color="#c53030")
ax2.set_xlabel("Population N")
ax2.set_ylabel("1-Step Deletion Repair Rate (%)")
ax2.set_title("(b) Breaking the 2/N Ceiling at N=15 (rep1_del = 4)")
ax2.legend(loc="upper right", frameon=True)

ax3 = fig.add_subplot(gs[1, 0])
ax3.axis("off")
ax3.set_title("(c) Theorem 5: Infinite Connected 100% Deletion Tiling (4x6)")
# Tile 3x2 of 4x6 obobo$obobo$bobobo$bobobo!
c46 = decode_rle_cells("obobo$obobo$bobobo$bobobo!")
tiled = []
for tr in range(2):
    for tc in range(2):
        for r, c in c46:
            tiled.append((tr * 4 + r, tc * 6 + c))
sub3 = ax3.inset_axes([0.08, 0.22, 0.84, 0.68])
sub3.set_xticks([]); sub3.set_yticks([])
g3 = np.ones((8, 12, 3)) * 0.96
for r, c in tiled: g3[r, c] = [0.18, 0.42, 0.68]
sub3.imshow(g3, interpolation="nearest")
for x in np.arange(-0.5, 12, 1): sub3.axvline(x, color="#cbd5e0", lw=0.6)
for y in np.arange(-0.5, 8, 1): sub3.axhline(y, color="#cbd5e0", lw=0.6)
ax3.text(0.5, 0.08, "Moore-connected 2x1 domino checkerboard: EVERY live cell (12/12 = 100%) repairs its own deletion in 1 step!\nProves finiteness in Theorem 4 is strictly necessary.",
         transform=ax3.transAxes, ha="center", fontsize=8.3, bbox=dict(boxstyle="round,pad=0.35", facecolor="#f7fafc", edgecolor="#cbd5e0"))

ax4 = fig.add_subplot(gs[1, 1])
ax4.axis("off")
ax4.set_title("(d) Finite Record Holders (Exact Grids)")
top_d = sd[0]
top_i = p9["strict_top_ins"][0]
draw_rle_inset(ax4, [0.04, 0.48, 0.44, 0.40], top_d["rle"], top_d["rle_w"], top_d["rle_h"],
               f"N={top_d['n']} Record 4-Deletion (26.7%)\n{top_d['rle']}", color=(0.78, 0.18, 0.18))
draw_rle_inset(ax4, [0.52, 0.48, 0.44, 0.40], top_i["rle"], top_i["rle_w"], top_i["rle_h"],
               f"N={top_i['n']} Record 4-Insertion (33.3%)\n{top_i['rle']}", color=(0.18, 0.52, 0.28))
p5_ins = p9["periodic_best_ins"][0]
draw_rle_inset(ax4, [0.28, 0.04, 0.44, 0.36], p5_ins["rle"], p5_ins["w"], p5_ins["h"],
               f"5x5 Periodic Tiling: 150% Insertion ({p5_ins['rep_ins']}/{p5_ins['pop']})", color=(0.45, 0.25, 0.65))

save_fig(fig, "fig9_repair_density_bounds.png")

# ============================================================================
# FIGURE 10: PILLAR 10 (SYMMETRIC-SEED ALIEN ENGINEERING & GATES)
# ============================================================================
fig = plt.figure(figsize=(13.5, 9.2), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

ax = fig.add_subplot(gs[0, 0])
r10 = p10["rules"]
yr = np.arange(len(r10))
ax.barh(yr - 0.2, [len(r["ships"]) for r in r10], height=0.35, color="#805ad5", label="Spaceships Discovered")
ax.barh(yr + 0.2, [len(r["gates"]) for r in r10], height=0.35, color="#dd6b20", label="Logic Gates Verified")
ax.set_yticks(yr); ax.set_yticklabels([r["rule"] for r in r10])
ax.invert_yaxis()
ax.set_xlabel("Count")
ax.set_title("(a) Symmetric-Seed Discovery Across 4 Target Rules (36k Seeds Each)")
ax.legend(loc="lower right", frameon=True)

ax2 = fig.add_subplot(gs[0, 1])
for r_ent, col in zip(r10, ["#805ad5", "#2f855a", "#d69e2e", "#2b6cb0"]):
    for sh in r_ent["ships"]:
        spd = (abs(sh["vel"][0]) + abs(sh["vel"][1])) / sh["period"]
        ax2.scatter(sh["period"], spd, s=30 + sh["pop"] * 6, color=col, alpha=0.8, edgecolors="k", lw=0.6)
    ax2.scatter([], [], s=60, color=col, label=r_ent["rule"])
ax2.set_xlabel("Period P")
ax2.set_ylabel("Manhattan Speed $(|\\Delta r|+|\\Delta c|)/P$")
ax2.set_title("(b) Velocity–Period Spectrum of Alien & Pareto Spaceships")
ax2.legend(loc="upper right", frameon=True)

ax3 = fig.add_subplot(gs[1, 0])
ax3.axis("off")
ax3.set_title("(c) Newly Discovered Symmetric Alien Spaceships")
sh_378_5 = p10["rules"][0]["ships"][0]
sh_378_4 = p10["rules"][0]["ships"][1]
sh_3578 = p10["rules"][1]["ships"][0]
sh_358 = p10["rules"][2]["ships"][0]
draw_rle_inset(ax3, [0.04, 0.52, 0.42, 0.38], sh_378_5["rle"], sh_378_5["rle_w"], sh_378_5["rle_h"],
               f"B378/S134: c/5 (P5, pop={sh_378_5['pop']})", color=(0.45, 0.22, 0.65))
draw_rle_inset(ax3, [0.54, 0.52, 0.42, 0.38], sh_378_4["rle"], sh_378_4["rle_w"], sh_378_4["rle_h"],
               f"B378/S134: c/4 (P4, pop={sh_378_4['pop']})", color=(0.45, 0.22, 0.65))
draw_rle_inset(ax3, [0.04, 0.06, 0.42, 0.38], sh_3578["rle"], sh_3578["rle_w"], sh_3578["rle_h"],
               f"B3578/S12678: c/3 (P6, pop={sh_3578['pop']})", color=(0.18, 0.52, 0.35))
draw_rle_inset(ax3, [0.54, 0.06, 0.42, 0.38], sh_358["rle"], sh_358["rle_w"], sh_358["rle_h"],
               f"B358/S1267: c/3 (P6, pop={sh_358['pop']})", color=(0.75, 0.52, 0.12))

ax4 = fig.add_subplot(gs[1, 1])
ax4.axis("off")
ax4.set_title("(d) Verified Alien & Pareto Logic Gates (Exact RLEs)")
g_378 = next(g for g in p10["rules"][0]["gates"] if g["kind"] == "two_ship_deflect")
g_38_sp = next(g for g in p10["rules"][3]["gates"] if g["kind"] == "splitter")
draw_rle_inset(ax4, [0.04, 0.08, 0.44, 0.80], g_378["rle"], g_378["rle_w"], g_378["rle_h"],
               f"B378/S134 2-Ship 90° Deflect\n({g_378['rle_w']}x{g_378['rle_h']})", color=(0.55, 0.20, 0.65))
draw_rle_inset(ax4, [0.52, 0.08, 0.44, 0.80], g_38_sp["rle"], g_38_sp["rle_w"], g_38_sp["rle_h"],
               f"B38/S2378 Glider Splitter (2 out)\n({g_38_sp['rle_w']}x{g_38_sp['rle_h']})", color=(0.12, 0.35, 0.65))

save_fig(fig, "fig10_alien_engineering_gates.png")

# ============================================================================
# FIGURE 11: PILLAR 11 (8-RULE PERTURBED UNIVERSALITY CLASS IN H x C PLANE)
# ============================================================================
fig = plt.figure(figsize=(13.5, 9.2), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

r11 = p11["rules"]
palette = ["#1a365d", "#3182ce", "#00b5d8", "#718096", "#2f855a", "#805ad5", "#dd6b20", "#e53e3e"]

ax = fig.add_subplot(gs[0, 0])
for ent, col in zip(r11, palette):
    c = ent["curve"]
    ax.semilogx([x["p"] for x in c], [x["rho"] for x in c], "-", lw=1.8, color=col, label=ent["rule"])
ax.set_xlabel("Flip Probability $p$")
ax.set_ylabel("Steady-State Density $\\rho^*(p)$")
ax.set_title("(a) Density Curves Across 8 Landmark Rules (256x256)")
ax.legend(loc="upper left", frameon=True, ncol=2, fontsize=7.4)

ax2 = fig.add_subplot(gs[0, 1])
for ent, col in zip(r11, palette):
    c = ent["curve"]
    ax2.semilogx([x["p"] for x in c], [x["chi_rho"] for x in c], "-", lw=1.8, color=col, label=ent["rule"])
ax2.set_xlabel("Flip Probability $p$")
ax2.set_ylabel("Susceptibility $\\chi_\\rho(p)$")
ax2.set_title("(b) Fluctuation Susceptibility (B3578/S12678 Peaks at 12.27!)")
ax2.legend(loc="upper right", frameon=True, fontsize=7.4)

ax3 = fig.add_subplot(gs[1, 0])
for ent, col in zip(r11, palette):
    c = ent["curve"]
    ax3.semilogx([x["p"] for x in c], [x["C_JS"] for x in c], "o-", ms=3, lw=1.7, color=col, label=ent["rule"])
ax3.set_xlabel("Flip Probability $p$")
ax3.set_ylabel("LMC Statistical Complexity $C_{JS}(p)$")
ax3.set_title("(c) Conway-Family Stochastic Resonance Envelope (~0.265)")
ax3.legend(loc="upper left", frameon=True, ncol=2, fontsize=7.4)

ax4 = fig.add_subplot(gs[1, 1])
for ent, col in zip(r11, palette):
    c = ent["curve"]
    ax4.plot([x["H_3x3"] for x in c], [x["C_JS"] for x in c], "o-", ms=3.5, lw=1.7, color=col, label=ent["rule"])
ax4.set_xlabel("Normalized $3\\times 3$ Block Entropy $H_{3\\times 3}$")
ax4.set_ylabel("LMC Statistical Complexity $C_{JS}$")
ax4.set_title("(d) Unified 8-Rule Trajectories in the $H \\times C$ Plane")
ax4.legend(loc="upper right", frameon=True, fontsize=7.4)

save_fig(fig, "fig11_perturbed_universality_HC.png")
print("Saved fig9..fig11 to", FIGS, "and", ART)

# ============================================================================
# 2 NEW ANIMATED GIFs (anim5, anim6)
# ============================================================================
NEIGH = [(-1,-1),(-1,0),(-1,1),(0,-1),(0,1),(1,-1),(1,0),(1,1)]
def parse_rule(rs):
    m = re.match(r"B([0-8]*)/S([0-8]*)", rs)
    return {int(c) for c in m.group(1)}, {int(c) for c in m.group(2)}

def step_bs(cells, B, S):
    cnt = defaultdict(int)
    for r, c in cells:
        for dr, dc in NEIGH: cnt[(r+dr, c+dc)] += 1
    return frozenset([p for p, k in cnt.items() if (p in cells and k in S) or (p not in cells and k in B)])

def render_frame(cells, r0, r1, c0, c1, scale=22, fg=(30, 64, 130), hl=None, title=""):
    H, W = r1 - r0 + 1, c1 - c0 + 1
    im = Image.new("RGB", (W * scale + 2, H * scale + 30), (248, 250, 252))
    draw = ImageDraw.Draw(im)
    draw.text((6, 6), title, fill=(20, 20, 20))
    for r in range(H):
        for c in range(W):
            x0, y0 = 1 + c * scale, 28 + r * scale
            pt = (r0 + r, c0 + c)
            col = (220, 50, 50) if (hl and pt in hl) else (fg if pt in cells else (240, 244, 248))
            draw.rectangle([x0, y0, x0 + scale - 2, y0 + scale - 2], fill=col)
    return im

# Anim 5: N=15 Record 4-Deletion Ceiling Breaker (delete cell (1, 3) -> heals at t=1!)
c15 = frozenset(decode_rle_cells(p9["strict_top_del"][0]["rle"]))
# Find one of its 4 deletion-repairable cells
B3, S23 = {3}, {2, 3}
del_site = next(p for p in c15 if step_bs(c15 - {p}, B3, S23) == c15)
frames5 = []
frames5.extend([render_frame(c15, -1, 5, -1, 7, scale=32, title="N=15 Record 4-Del Still Life (Intact, pop=15)")] * 5)
frames5.extend([render_frame(c15 - {del_site}, -1, 5, -1, 7, scale=32, hl={del_site}, title=f"Delete cell {del_site} -> pop=14")] * 6)
frames5.extend([render_frame(c15, -1, 5, -1, 7, scale=32, title="t=1: Exact 1-Step Self-Repair! (pop=15)")] * 7)
frames5[0].save(os.path.join(ANIM, "anim5_repair_family.gif"), save_all=True, append_images=frames5[1:], duration=220, loop=0)

# Anim 6: B378/S134 2-Ship 90-deg Deflection Gate
g378 = next(g for g in p10["rules"][0]["gates"] if g["kind"] == "two_ship_deflect")
cg = frozenset(decode_rle_cells(g378["rle"]))
Ba, Sa = parse_rule("B378/S134")
frames6 = []
cur = cg
for t in range(42):
    frames6.append(render_frame(cur, -2, g378["rle_h"] + 4, -2, g378["rle_w"] + 4, scale=12, fg=(107, 70, 193),
                                title=f"B378/S134 2-Ship 90-deg Deflection Gate: t={t}"))
    cur = step_bs(cur, Ba, Sa)
frames6[0].save(os.path.join(ANIM, "anim6_alien_logic_gates.gif"), save_all=True, append_images=frames6[1:], duration=140, loop=0)
print("Saved anim5 and anim6 to", ANIM)
