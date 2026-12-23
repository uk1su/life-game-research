"""
Generate 4 new 300-DPI publication figures (fig5..fig8) for Pillars 5-8
and 4 looping animated GIFs (figures/animations/anim1..anim4.gif).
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
    "legend.fontsize": 8.2,
    "figure.dpi": 300,
    "axes.spines.top": False,
    "axes.spines.right": False,
})

p2 = json.load(open(os.path.join(DATA, "pillar2_results.json")))
p3 = json.load(open(os.path.join(DATA, "pillar3_results.json")))
p4 = json.load(open(os.path.join(DATA, "pillar4_results.json")))
p5 = json.load(open(os.path.join(DATA, "pillar5_results.json")))
p6 = json.load(open(os.path.join(DATA, "pillar6_results.json")))
p7 = json.load(open(os.path.join(DATA, "pillar7_results.json")))
p8 = json.load(open(os.path.join(DATA, "pillar8_results.json")))
sp_sl = json.load(open(os.path.join(DATA, "special_still_lifes.json")))

def save_fig(fig, name):
    p_repo = os.path.join(FIGS, name)
    p_art = os.path.join(ART, name)
    fig.savefig(p_repo, dpi=300)
    fig.savefig(p_art, dpi=300)
    plt.close(fig)

# ============================================================================
# FIGURE 5: PILLAR 5 (N=4..14, THEOREM 4 CEILING, 2-BIT FAULT TOLERANCE)
# ============================================================================
fig = plt.figure(figsize=(13.5, 9.2), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

bn = p5["by_n_15"]
ns = np.array([d["n"] for d in bn])
cnts = np.array([d["count"] for d in bn])
f1 = np.array([100 * d["frac_1step"] for d in bn])
fm = np.array([100 * d["frac_multi"] for d in bn])
max_del = np.array([d["max_del_frac"] for d in bn])
max_ins = np.array([d["max_ins_frac"] for d in bn])

ax = fig.add_subplot(gs[0, 0])
ax.semilogy(ns, cnts, "o-", color="#1a365d", lw=2.2, label="OEIS A019473 Strict Still Lifes (Total 1,082)")
ax.set_xlabel("Population N")
ax.set_ylabel("Exact Species Count (log scale)")
ax.set_title("(a) Complete OEIS A019473 Census (N=4..14)")
ax.set_xticks(ns)
ax.legend(loc="upper left", frameon=True)

ax2 = fig.add_subplot(gs[0, 1])
ax2.plot(ns, max_del, "o-", color="#e53e3e", lw=2, label="Observed max(1-del / N)")
n_th = np.linspace(8, 14, 50)
ax2.plot(n_th, 2.0 / n_th, "--", color="#c53030", lw=1.4, label="Exact 2/N Envelope (N>=8)")
ax2.plot(ns, max_ins, "s-", color="#2f855a", lw=2, label="Observed max(1-ins / N)")
ax2.annotate("Theorem 4:\nUnique N=4 (100%)", xy=(4, 1.0), xytext=(5.5, 0.85),
             arrowprops=dict(arrowstyle="->", color="#e53e3e"), fontsize=8.5, fontweight="bold", color="#c53030")
ax2.set_xlabel("Population N")
ax2.set_ylabel("Max Self-Repairing Fraction per Cell")
ax2.set_title("(b) Theorem 4 Uniqueness & 2/N Deletion Ceiling")
ax2.set_xticks(ns)
ax2.legend(loc="upper right", frameon=True)

ax3 = fig.add_subplot(gs[1, 0])
e2 = p5["two_bit_n12"]
# Aggregate mean 2-bit vs 1-bit per N=4..12
n12_vals = list(range(4, 13))
p2_mean = [100 * np.mean([x["p_2bit"] for x in e2 if x["n"] == n]) for n in n12_vals]
p2_max = [100 * max([x["p_2bit"] for x in e2 if x["n"] == n]) for n in n12_vals]
p1_mean = [100 * d["mean_p_homeo"] for d in bn if d["n"] <= 12]
ax3.plot(n12_vals, p1_mean, "o-", color="#3182ce", lw=2, label="Mean 1-Bit Self-Repair (%)")
ax3.plot(n12_vals, p2_mean, "s-", color="#805ad5", lw=2, label="Mean 2-Bit Self-Repair (%)")
ax3.plot(n12_vals, p2_max, "^--", color="#d69e2e", lw=1.8, label="Max 2-Bit Self-Repair (%)")
ax3.annotate("Boat (N=5): 0% 1-bit\nbut 8.66% 2-bit swap!", xy=(5, 8.66), xytext=(6.2, 10.5),
             arrowprops=dict(arrowstyle="->", color="#d69e2e"), fontsize=8.3, fontweight="bold", color="#975a16")
ax3.set_xlabel("Population N (All 223 Species, N=4..12)")
ax3.set_ylabel("Self-Repair Probability (%)")
ax3.set_title("(c) 1-Bit vs. 2-Bit Simultaneous Fault Tolerance")
ax3.set_xticks(n12_vals)
ax3.legend(loc="upper right", frameon=True)

ax4 = fig.add_subplot(gs[1, 1])
top10 = e2[:10]
y10 = np.arange(len(top10))
r_2del = [100 * x["rep_2del"] / x["n_pairs"] for x in top10]
r_swap = [100 * x["rep_swap"] / x["n_pairs"] for x in top10]
r_2ins = [100 * x["rep_2ins"] / x["n_pairs"] for x in top10]
ax4.barh(y10, r_swap, color="#805ad5", label="1-Del + 1-Ins Swap")
ax4.barh(y10, r_2ins, left=r_swap, color="#2f855a", label="2-Insertion")
ax4.barh(y10, r_2del, left=np.array(r_swap)+np.array(r_2ins), color="#e53e3e", label="2-Deletion")
ax4.set_yticks(y10)
ax4.set_yticklabels([f"#{i+1} (N={x['n']})" for i, x in enumerate(top10)])
ax4.invert_yaxis()
ax4.set_xlabel("2-Bit Simultaneous Self-Repair Rate (%)")
ax4.set_title("(d) Top 10 Double-Error-Correcting Still Lifes")
ax4.legend(loc="lower right", frameon=True)

save_fig(fig, "fig5_n15_and_2bit_fault_tolerance.png")

# ============================================================================
# FIGURE 6: PILLAR 6 (WINFREE PHASE-RESETTING & SPACESHIP HOMEORRHESIS)
# ============================================================================
fig = plt.figure(figsize=(13.5, 9.2), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

objs = p6["objects"]
oscs = [o for o in objs if not o["is_ship"]]
ships = [o for o in objs if o["is_ship"]]

ax = fig.add_subplot(gs[0, 0])
y_o = np.arange(len(oscs))
pure_o = [100 * o["p_pure"] for o in oscs]
asst_o = [100 * o["p_assisted"] for o in oscs]
ax.barh(y_o, pure_o, color="#2b6cb0", label="Pure Homeorrhesis (%)")
ax.barh(y_o, asst_o, left=pure_o, color="#dd6b20", label="Assisted (w/ Emitted Debris) (%)")
ax.set_yticks(y_o)
ax.set_yticklabels([f"{o['name']} (P{o['period']})" for o in oscs])
ax.invert_yaxis()
ax.set_xlabel("1-Bit Homeorrhesis Recovery Rate (%)")
ax.set_title("(a) Oscillator Homeorrhesis Across Periods P=2..15")
ax.legend(loc="lower right", frameon=True)

ax2 = fig.add_subplot(gs[0, 1])
sp_names = [s["name"].upper() for s in ships]
sp_pops = [s["pop"] for s in ships]
sp_rec = [100 * (s["p_pure"] + s["p_assisted"]) for s in ships]
ax2.plot(sp_pops, sp_rec, "o-", color="#2f855a", lw=2.5, ms=9)
for nm, pp, rc in zip(sp_names, sp_pops, sp_rec):
    ax2.annotate(f"{nm}\n({rc:.2f}%)", xy=(pp, rc), xytext=(pp + 0.3, rc - 0.6), fontsize=8.5, fontweight="bold")
ax2.set_xlabel("Spaceship Population N")
ax2.set_ylabel("In-Flight Self-Repair Rate (%)")
ax2.set_title("(b) Spaceship In-Flight Self-Repair Scales with Size")
ax2.set_xlim(4, 15.5)
ax2.set_ylim(0, 10.5)

ax3 = fig.add_subplot(gs[1, 0])
for nm, col in [("quadpole", "#e53e3e"), ("figure_eight", "#2b6cb0"), ("kok_galaxy", "#805ad5"), ("pentadecathlon", "#2f855a")]:
    o = next(x for x in objs if x["name"] == nm)
    pv = o["phase_vuln"]
    phis = np.linspace(0, 1, len(pv), endpoint=False)
    ax3.plot(phis, [100 * v for v in pv], "o-", color=col, lw=1.8, label=f"{nm} (P{o['period']})")
ax3.set_xlabel("Normalized Impact Phase $\\phi / P$")
ax3.set_ylabel("Phase-Specific Recovery Rate (%)")
ax3.set_title("(c) Phase-Resolved Vulnerability Profiles")
ax3.legend(loc="upper right", frameon=True)

ax4 = fig.add_subplot(gs[1, 1])
nz = [o for o in objs if o["p_nonzero_dphi"] > 0]
names_nz = [o["name"] for o in nz]
dphi0 = [o["prc_hist"][0] * 100 for o in nz]
dphi_nz = [(1.0 - o["prc_hist"][0]) * 100 for o in nz]
x_nz = np.arange(len(nz))
ax4.bar(x_nz, dphi0, width=0.45, color="#3182ce", label="Phase-Locked ($\\Delta\\phi = 0$)")
ax4.bar(x_nz, dphi_nz, width=0.45, bottom=dphi0, color="#e53e3e", label="Phase-Reset ($\\Delta\\phi \\neq 0$)")
ax4.set_xticks(x_nz)
ax4.set_xticklabels([f"{o['name']} (P{o['period']})" for o in nz])
ax4.set_ylabel("Share of Recovered Trajectories (%)")
ax4.set_title("(d) Winfree Phase-Resetting Fraction Among Recoveries")
ax4.legend(loc="upper right", frameon=True)

save_fig(fig, "fig6_winfree_phase_resetting.png")

# ============================================================================
# FIGURE 7: PILLAR 7 (ALIEN SPACESHIPS & COLLISION GATES)
# ============================================================================
fig = plt.figure(figsize=(13.5, 9.2), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

# Panel (a): All 55 propagating non-explosive rules out of 65,536
ax = fig.add_subplot(gs[0, 0])
ash = p4["ash_rules"]
prop_all = [r for r in ash if r["huge"] < 0.25 and r["prop"] > 0]
conway_f = [r for r in prop_all if r["rule"].startswith("B3") and "/S23" in r["rule"]]
alien_f = [r for r in prop_all if not (r["rule"].startswith("B3") and "/S23" in r["rule"])]
ax.scatter([r["h_out"] for r in alien_f], [r["prop"] for r in alien_f], s=45, color="#805ad5", edgecolors="k", lw=0.5, label=f"Non-Conway Alien ({len(alien_f)})")
ax.scatter([r["h_out"] for r in conway_f], [r["prop"] for r in conway_f], s=55, color="#2b6cb0", edgecolors="k", lw=0.5, label=f"Conway-Family B3*/S23* ({len(conway_f)})")
b378 = next(r for r in alien_f if r["rule"] == "B378/S134")
ax.annotate("B378/S134\n(#1 Alien)", xy=(b378["h_out"], b378["prop"]), xytext=(3.1, 0.08),
            arrowprops=dict(arrowstyle="->", color="#805ad5"), fontsize=8.5, fontweight="bold", color="#553c9a")
b38 = next(r for r in conway_f if r["rule"] == "B38/S2378")
ax.annotate("B38/S2378\n(#1 Global)", xy=(b38["h_out"], b38["prop"]), xytext=(2.8, 0.27),
            arrowprops=dict(arrowstyle="->", color="#2b6cb0"), fontsize=8.5, fontweight="bold", color="#1a365d")
ax.set_xlabel("Native Outcome Entropy $H_{out}^{native}$ (bits)")
ax.set_ylabel("Non-Explosive Propagation Rate $p_{prop}$")
ax.set_title("(a) All 55 Propagating Rules in the 65,536-Rule Universe")
ax.legend(loc="upper left", frameon=True)

# Panel (b): Discovered Objects & Gates across 10 target rules
ax2 = fig.add_subplot(gs[0, 1])
r7 = p7["rules"]
yr7 = np.arange(len(r7))
ax2.barh(yr7 - 0.2, [r["n_ships"] for r in r7], height=0.35, color="#2f855a", label="Verified Spaceships")
ax2.barh(yr7 + 0.2, [len(r["gates"]) for r in r7], height=0.35, color="#dd6b20", label="Verified Collision Gates")
ax2.set_yticks(yr7)
ax2.set_yticklabels([f"{r['rule']} ({'A' if r['is_alien'] else 'P'})" for r in r7])
ax2.invert_yaxis()
ax2.set_xlabel("Count of Discovered Primitives")
ax2.set_title("(b) Automated Spaceship & Gate Discovery (10 Rules)")
ax2.legend(loc="lower right", frameon=True)

# Panel (c): Oscillator & Still-Life Richness
ax3 = fig.add_subplot(gs[1, 0])
ax3.barh(yr7 - 0.2, [r["n_oscs"] for r in r7], height=0.35, color="#3182ce", label="Distinct Oscillators")
ax3.barh(yr7 + 0.2, [r["n_stills"] for r in r7], height=0.35, color="#718096", label="Distinct Still Lifes")
ax3.set_yticks(yr7)
ax3.set_yticklabels([r["rule"] for r in r7])
ax3.invert_yaxis()
ax3.set_xlabel("Unique Species Discovered (25k Soups)")
ax3.set_title("(c) Native Ash & Oscillator Ecosystem Richness")
ax3.legend(loc="lower right", frameon=True)

# Panel (d): Grid plots of newly discovered Alien Spaceships!
ax4 = fig.add_subplot(gs[1, 1])
ax4.axis("off")
ax4.set_title("(d) Newly Discovered Alien Spaceships (Exact RLE Grids)")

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

alien_ships_to_draw = [
    ("B378/S134", "B378/S134: c/4 ortho (P4, pop=8)"),
    ("B3578/S12678", "B3578/S12678: c/3 ortho (P6, pop=6)"),
    ("B358/S1267", "B358/S1267: c/3 ortho (P6, pop=6)"),
    ("B38/S2378", "B38/S2378: c/2 ortho (P4, pop=12)"),
]
for idx, (rname, title) in enumerate(alien_ships_to_draw):
    rent = next(x for x in r7 if x["rule"] == rname)
    # Pick non-glider ship if B38/S2378
    sh = rent["ships"][1] if rname == "B38/S2378" else rent["ships"][0]
    cells = decode_rle_cells(sh["rle"])
    sub = ax4.inset_axes([0.04 + (idx % 2) * 0.50, 0.54 - (idx // 2) * 0.48, 0.42, 0.36])
    sub.set_xticks([]); sub.set_yticks([])
    H, W = sh["rle_h"], sh["rle_w"]
    grid = np.ones((H, W, 3)) * 0.96
    for rr, cc in cells:
        grid[rr, cc] = [0.35, 0.18, 0.55] if idx < 3 else [0.12, 0.32, 0.60]
    sub.imshow(grid, interpolation="nearest")
    for x in np.arange(-0.5, W, 1): sub.axvline(x, color="#cbd5e0", lw=0.6)
    for y in np.arange(-0.5, H, 1): sub.axhline(y, color="#cbd5e0", lw=0.6)
    sub.set_title(title, fontsize=8.3, pad=3)

save_fig(fig, "fig7_alien_pareto_universes.png")

# ============================================================================
# FIGURE 8: PILLAR 8 (MULTI-LATTICE FSS & ULTRA-LOW-P ASYMPTOTIC SCALING)
# ============================================================================
fig = plt.figure(figsize=(13.5, 9.2), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

fss = p8["fss"]
cols_l = {64: "#718096", 128: "#3182ce", 256: "#dd6b20", 512: "#e53e3e"}

ax = fig.add_subplot(gs[0, 0])
for L in [64, 128, 256, 512]:
    sub = [r for r in fss if r["L"] == L]
    ax.semilogx([r["p"] for r in sub], [r["rho"] for r in sub], "o-", ms=4, lw=1.7, color=cols_l[L], label=f"L={L}")
ax.set_xlabel("Flip Probability $p$")
ax.set_ylabel("Steady-State Density $\\rho^*(L, p)$")
ax.set_title("(a) Finite-Size Collapse of Density Across L=64..512")
ax.legend(loc="upper left", frameon=True)

ax2 = fig.add_subplot(gs[0, 1])
for L in [64, 128, 256, 512]:
    sub = [r for r in fss if r["L"] == L]
    ax2.semilogx([r["p"] for r in sub], [r["chi_rho"] for r in sub], "o-", ms=4, lw=1.7, color=cols_l[L], label=f"L={L}")
ax2.set_xlabel("Flip Probability $p$")
ax2.set_ylabel("Susceptibility $\\chi_\\rho = L^2 \\mathrm{Var}(\\rho_t)$")
ax2.set_title("(b) Non-Diverging $\\chi_\\rho$ Peak (Smooth Crossover)")
ax2.legend(loc="upper right", frameon=True)

ax3 = fig.add_subplot(gs[1, 0])
low = p8["ultra_low_512"]
pl = np.array([r["p"] for r in low])
rl = np.array([r["rho"] for r in low])
al = np.array([r["act"] for r in low])
ax3.loglog(pl, rl, "o-", color="#1a365d", lw=2, label="Live Density $\\rho^*(p)$ (L=512)")
ax3.loglog(pl, al, "s--", color="#2f855a", lw=2, label="Activity $a^*(p)$ (L=512)")
ax3.axhline(0.0285, color="#1a365d", ls=":", lw=1.2, alpha=0.7, label="Natural Ash Plateau (~0.0285)")
ax3.set_xlabel("Flip Probability $p$ (Ultra-Low Noise)")
ax3.set_ylabel("Density / Activity (log scale)")
ax3.set_title("(c) L=512 Ultra-Low-Noise Ash Plateau & Scaling")
ax3.legend(loc="lower right", frameon=True)

ax4 = fig.add_subplot(gs[1, 1])
fp = p8["reaction_footprints"]
fp_sorted = sorted(fp, key=lambda x: -x["A_react"])[:12]
yf = np.arange(len(fp_sorted))
ax4.barh(yf, [x["A_react"] for x in fp_sorted], color=["#e53e3e" if x["name"]=="beehive" else "#3182ce" for x in fp_sorted])
ax4.set_yticks(yf)
ax4.set_yticklabels([x["name"] for x in fp_sorted])
ax4.invert_yaxis()
ax4.set_xlabel("Mean Perturbation Reaction Footprint $A_{react}(X)$ (cells)")
ax4.set_title("(d) Spatial Reaction Footprint (Beehive = 1,202 cells!)")

save_fig(fig, "fig8_fss_and_nonlinear_kinetics.png")
print("Saved fig5..fig8 to", FIGS, "and", ART)

# ============================================================================
# 4 LOOPING ANIMATED GIFs (figures/animations/anim1..anim4.gif)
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

def render_grid_frame(cells, r0, r1, c0, c1, scale=18, fg=(30, 64, 130), hl=None, hl_col=(220, 50, 50), title=""):
    H = r1 - r0 + 1
    W = c1 - c0 + 1
    pad_top = 28
    img = Image.new("RGB", (W * scale + 2, H * scale + pad_top + 2), (248, 250, 252))
    draw = ImageDraw.Draw(img)
    draw.text((6, 6), title, fill=(20, 20, 20))
    for r in range(H):
        for c in range(W):
            x0, y0 = 1 + c * scale, pad_top + r * scale
            pt = (r0 + r, c0 + c)
            col = hl_col if (hl and pt in hl) else (fg if pt in cells else (240, 244, 248))
            draw.rectangle([x0, y0, x0 + scale - 2, y0 + scale - 2], fill=col)
    return img

# Anim 1: N=9 Hat multi-step self-healing (looping)
n9_tr = sp_sl["n9_multistep"][0]["trajectory"]
frames1 = []
for fi, fr in enumerate(n9_tr):
    cs = set(tuple(x) for x in fr["cells"])
    hl = {(2, 2)} if fi == 0 else None
    im = render_grid_frame(cs, -1, 4, -1, 5, scale=32, hl=hl, title=f"N=9 Hat Multi-Step Repair: t={fr['t']} (pop={fr['pop']})")
    frames1.extend([im] * (6 if fi in (0, len(n9_tr)-1) else 4))
frames1[0].save(os.path.join(ANIM, "anim1_multistep_self_healing.gif"), save_all=True, append_images=frames1[1:], duration=180, loop=0)

# Anim 2: Quadpole Winfree phase-resetting (t=0..16)
hl_q = next(h for h in p6["highlights"] if h["name"] == "quadpole" and h["delta_phi"] != 0)
qc = frozenset(tuple(x) for x in hl_q["cells_t0"])
B3, S23 = {3}, {2, 3}
frames2 = []
cur = qc
for t in range(14):
    im = render_grid_frame(cur, -2, 8, -2, 8, scale=24, fg=(43, 108, 176), title=f"Quadpole Winfree PRC (dPhi=1): t={t}")
    frames2.append(im)
    cur = step_bs(cur, B3, S23)
frames2[0].save(os.path.join(ANIM, "anim2_winfree_phase_resetting.gif"), save_all=True, append_images=frames2[1:], duration=220, loop=0)

# Anim 3: B378/S134 Alien c/4 Spaceship
b378_sh = next(x for x in p7["rules"] if x["rule"] == "B378/S134")["ships"][0]
cells_378 = set()
r, c, num = 0, 0, ""
for ch in b378_sh["rle"]:
    if ch.isdigit(): num += ch
    elif ch in ("b", "o"):
        cnt = int(num) if num else 1; num = ""
        if ch == "o":
            for k in range(cnt): cells_378.add((r, c + k))
        c += cnt
    elif ch == "$":
        cnt = int(num) if num else 1; num = ""
        r += cnt; c = 0
    elif ch == "!": break
B_a, S_a = parse_rule("B378/S134")
frames3 = []
cur = frozenset(cells_378)
for t in range(16):
    im = render_grid_frame(cur, -2, 10, -2, 6, scale=26, fg=(107, 70, 193), title=f"Alien B378/S134 c/4 Ship: t={t}")
    frames3.append(im)
    cur = step_bs(cur, B_a, S_a)
frames3[0].save(os.path.join(ANIM, "anim3_alien_pareto_spaceships.gif"), save_all=True, append_images=frames3[1:], duration=180, loop=0)

# Anim 4: Perturbed B3/S23 Stochastic Resonance (64x64 torus at p=1.35e-2)
rng = np.random.default_rng(42)
grid = (rng.random((64, 64)) < 0.375).astype(np.uint8)
frames4 = []
for t in range(80):
    nb = sum(np.roll(np.roll(grid, dr, axis=0), dc, axis=1) for dr in (-1,0,1) for dc in (-1,0,1) if (dr or dc))
    grid = (((grid == 1) & ((nb == 2) | (nb == 3))) | ((grid == 0) & (nb == 3))).astype(np.uint8)
    grid ^= (rng.random((64, 64)) < 0.0135).astype(np.uint8)
    if t >= 30:
        arr = np.where(grid[..., None] == 1, np.array([26, 54, 93], dtype=np.uint8), np.array([245, 247, 250], dtype=np.uint8))
        im = Image.fromarray(arr).resize((256, 256), Image.NEAREST)
        draw = ImageDraw.Draw(im)
        draw.rectangle([0, 0, 256, 22], fill=(255, 255, 255))
        draw.text((6, 4), f"Perturbed B3/S23 (p=1.35e-2, C_JS max): t={t}", fill=(20, 20, 20))
        frames4.append(im)
frames4[0].save(os.path.join(ANIM, "anim4_perturbed_stochastic_resonance.gif"), save_all=True, append_images=frames4[1:], duration=120, loop=0)
print("Saved 4 animated GIFs to", ANIM)
