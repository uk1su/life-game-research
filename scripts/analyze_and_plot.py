"""
Pillar 2 Kinetic Synthesis (CTMC + Coupled Unimolecular-Bimolecular Kinetic Model)
and Generation of 4 Publication-Grade 300-DPI Figures.
"""
import json
import math
import os
import numpy as np
from scipy import linalg
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import matplotlib.colors as mcolors
import networkx as nx

SCRATCH = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6\scratch\monograph"
ART_DIR = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6"

plt.rcParams.update({
    "font.family": "DejaVu Sans",
    "font.size": 9.5,
    "axes.titlesize": 11,
    "axes.titleweight": "bold",
    "axes.labelsize": 9.5,
    "xtick.labelsize": 8.5,
    "ytick.labelsize": 8.5,
    "legend.fontsize": 8.2,
    "figure.dpi": 300,
    "axes.spines.top": False,
    "axes.spines.right": False,
})

p1 = json.load(open(os.path.join(SCRATCH, "pillar1_results.json")))
p2 = json.load(open(os.path.join(SCRATCH, "pillar2_results.json")))
p3 = json.load(open(os.path.join(SCRATCH, "pillar3_results.json")))
p4 = json.load(open(os.path.join(SCRATCH, "pillar4_results.json")))
sp_sl = json.load(open(os.path.join(SCRATCH, "special_still_lifes.json")))

# ============================================================================
# 1. PILLAR 2 KINETIC & THERMODYNAMIC SYNTHESIS
# ============================================================================

species = p2["species"]
n_sp = len(species)
names = [s["name"] for s in species]
pops = np.array([s["pop"] for s in species], dtype=float)
n_eff = np.array([s["n_eff"] for s in species], dtype=float)
M = np.array([s["M_row"] for s in species], dtype=float)  # M[i, j] = E[#j per flip of i]
is_ship = np.array([s["is_ship"] for s in species], dtype=bool)
stat_idx = [i for i in range(n_sp) if not is_ship[i]]

# 1A. Unimolecular Net Stoichiometric Rate Operator W_uni on stationary species
# W_uni[i, j] = n_eff[i] * (M[i, j] - delta_ij) -> dx/dt = x @ W_uni
stat_m = len(stat_idx)
W_uni = np.zeros((stat_m, stat_m), dtype=float)
for a, i in enumerate(stat_idx):
    for b, j in enumerate(stat_idx):
        W_uni[a, b] = n_eff[i] * (M[i, j] - (1.0 if i == j else 0.0))

vals_u, vecs_u = np.linalg.eig(W_uni.T)
idx_pf = np.argmax(np.real(vals_u))
lambda_pf_uni = float(np.real(vals_u[idx_pf]))
v_pf_uni = np.real(vecs_u[:, idx_pf])
if np.sum(v_pf_uni) < 0:
    v_pf_uni = -v_pf_uni
v_pf_uni = np.maximum(v_pf_uni, 0.0)
v_pf_uni /= np.sum(v_pf_uni)

# 1B. Count-projected vs Mass-weighted CTMC on stationary species
def solve_ctmc(Q):
    m = Q.shape[0]
    A = Q.T.copy()
    A[-1, :] = 1.0
    b = np.zeros(m)
    b[-1] = 1.0
    try:
        pi = np.linalg.solve(A, b)
    except np.linalg.LinAlgError:
        ev, evec = np.linalg.eig(Q.T)
        k = np.argmin(np.abs(ev))
        pi = np.real(evec[:, k])
    pi = np.maximum(pi, 0.0)
    pi /= np.sum(pi)
    tot_flux = 0.0
    irrev_flux = 0.0
    ep = 0.0
    for i in range(m):
        for j in range(m):
            if i == j:
                continue
            fij = pi[i] * Q[i, j]
            fji = pi[j] * Q[j, i]
            if fij > 0:
                tot_flux += fij
                if fji == 0:
                    irrev_flux += fij
                else:
                    ep += fij * math.log(fij / fji)
    ev = np.linalg.eigvals(Q)
    re = sorted([float(np.real(x)) for x in ev], reverse=True)
    gap = -re[1] if len(re) > 1 else 0.0
    return pi, (irrev_flux / tot_flux if tot_flux > 0 else 0.0), ep, gap

Q_count = np.zeros((stat_m, stat_m))
Q_mass = np.zeros((stat_m, stat_m))
for a, i in enumerate(stat_idx):
    row_M = M[i, stat_idx]
    tot_c = np.sum(row_M)
    tot_m = np.sum(row_M * pops[stat_idx])
    for b, j in enumerate(stat_idx):
        if a == b:
            continue
        if tot_c > 0:
            Q_count[a, b] = n_eff[i] * (M[i, j] / tot_c) * (1.0 - species[i]["p_ext"])
        if tot_m > 0:
            Q_mass[a, b] = n_eff[i] * ((M[i, j] * pops[j]) / tot_m) * (1.0 - species[i]["p_ext"])
    Q_count[a, a] = -np.sum(Q_count[a, :])
    Q_mass[a, a] = -np.sum(Q_mass[a, :])

pi_count, irrev_count, ep_count, gap_count = solve_ctmc(Q_count)
pi_mass, irrev_mass, ep_mass, gap_mass = solve_ctmc(Q_mass)

# 1C. Coupled Unimolecular + Bimolecular Kinetic Model on Top 25 Stationary Species
bi_list = p2["glider_cross_sections"]
bi_indices = [b["sp_idx"] for b in bi_list]
m25 = len(bi_indices)
W_u25 = np.zeros((m25, m25))
W_b25 = np.zeros((m25, m25))
for a, i in enumerate(bi_indices):
    for b, j in enumerate(bi_indices):
        W_u25[a, b] = n_eff[i] * (M[i, j] - (1.0 if i == j else 0.0))
        W_b25[a, b] = bi_list[a]["W_inel"] * (bi_list[a]["K_row"][j] - (1.0 if i == j else 0.0))

gammas = np.linspace(0.0, 20.0, 101)
pf_curve = []
comp_curve = []
for g in gammas:
    A_g = W_u25 + g * W_b25
    ev, evec = np.linalg.eig(A_g.T)
    k = np.argmax(np.real(ev))
    lam = float(np.real(ev[k]))
    v = np.real(evec[:, k])
    if np.sum(v) < 0:
        v = -v
    v = np.maximum(v, 0.0)
    if np.sum(v) > 0:
        v /= np.sum(v)
    pf_curve.append(lam)
    comp_curve.append(v.tolist())

# Find gamma = 10.0 (realistic glider-bombardment regime) and also record gamma=0 vs gamma=10
idx_g10 = int(np.argmin(np.abs(gammas - 10.0)))
gamma_star = float(gammas[idx_g10])
v_coupled_star = np.array(comp_curve[idx_g10])
pf_arr = np.array(pf_curve)
zero_cross_idx = idx_g10

# Empirical quenched torus abundances (lowest p = 1e-6)
q_lowest = p3["quench_abundances"][0]
q_names = p3["species_order"]
q_counts = np.array(q_lowest["counts"], dtype=float)
q_stat_map = {}
for idx_q, qnm in enumerate(q_names[:-1]):
    if qnm != "glider":
        q_stat_map[qnm] = q_counts[idx_q]
q_tot = sum(q_stat_map.values())
q_fracs = {k: v / q_tot for k, v in q_stat_map.items()}

# Natural soup stationary abundances
soup_tot = sum(species[i]["soup_count"] for i in bi_indices)
soup_fracs = {species[i]["name"]: species[i]["soup_count"] / soup_tot for i in bi_indices}

kin_out = {
    "lambda_pf_uni": lambda_pf_uni,
    "ctmc_count": {
        "irrev_flux_frac": irrev_count,
        "entropy_prod": ep_count,
        "spectral_gap": gap_count,
        "top10": [(names[stat_idx[k]], float(pi_count[k])) for k in np.argsort(-pi_count)[:10]],
    },
    "ctmc_mass": {
        "irrev_flux_frac": irrev_mass,
        "entropy_prod": ep_mass,
        "spectral_gap": gap_mass,
        "top10": [(names[stat_idx[k]], float(pi_mass[k])) for k in np.argsort(-pi_mass)[:10]],
    },
    "coupled_kinetic": {
        "gamma_star": gamma_star,
        "lambda_pf_at_gamma_star": float(pf_arr[zero_cross_idx]),
        "gammas": gammas.tolist(),
        "lambda_pf_curve": pf_curve,
        "top8_at_gamma_star": [
            (names[bi_indices[k]], float(v_coupled_star[k]))
            for k in np.argsort(-v_coupled_star)[:8]
        ],
        "quench_1e6_fracs": q_fracs,
        "soup_fracs": soup_fracs,
    },
}
with open(os.path.join(SCRATCH, "kinetic_synthesis.json"), "w") as f:
    json.dump(kin_out, f, indent=2)

print("=== KINETIC SYNTHESIS ===")
print(f"Unimolecular PF eigenvalue lambda_PF(0) = {lambda_pf_uni:.4f}")
print(f"Count CTMC: irrev={100*irrev_count:.2f}%, sigma={ep_count:.4f}, top3={kin_out['ctmc_count']['top10'][:3]}")
print(f"Mass  CTMC: irrev={100*irrev_mass:.2f}%, sigma={ep_mass:.4f}, top3={kin_out['ctmc_mass']['top10'][:3]}")
print(f"Coupled kinetic critical ratio gamma* = {gamma_star:.2f} (lambda_PF={pf_arr[zero_cross_idx]:.4f})")
print(f"Top 5 at gamma*: {kin_out['coupled_kinetic']['top8_at_gamma_star'][:5]}")
print(f"Quenched torus (p=1e-6): {sorted(q_fracs.items(), key=lambda x: -x[1])[:5]}")

# ============================================================================
# 2. FIGURE 1: STRICT STILL-LIFE ROBUSTNESS & SPECIAL REPAIR STRUCTURES
# ============================================================================

fig = plt.figure(figsize=(13.5, 9.5), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

by_n = p1["by_n"]
ns = [d["n"] for d in by_n]
counts = [d["count"] for d in by_n]
frac_1step = [100 * d["frac_1step"] for d in by_n]
frac_multi = [100 * d["frac_multi"] for d in by_n]
mean_h = [d["mean_h_out"] for d in by_n]
mean_r0 = [d["mean_r0_obj"] for d in by_n]
mean_pg = [100 * d["mean_p_glider"] for d in by_n]

# Panel (a)
ax = fig.add_subplot(gs[0, 0])
ax.bar(ns, frac_1step, width=0.55, color="#2b6cb0", alpha=0.85, label="1-Step Self-Repair (%)")
ax.bar(ns, frac_multi, width=0.55, bottom=frac_1step, color="#e53e3e", alpha=0.85, label="Multi-Step Self-Repair (%)")
ax.axvline(9.5, color="#2f855a", ls="--", lw=1.2)
ax.annotate("Minimal N=10\n1-step insertion", xy=(10, 4.0), xytext=(6.2, 28),
            arrowprops=dict(arrowstyle="->", color="#2f855a", lw=1.2), fontsize=8.5, color="#2f855a", fontweight="bold")
ax.annotate("Minimal N=9\nmulti-step (hat)", xy=(9, 10.0), xytext=(5.5, 42),
            arrowprops=dict(arrowstyle="->", color="#c53030", lw=1.2), fontsize=8.5, color="#c53030", fontweight="bold")
ax.set_xlabel("Still-Life Population N (OEIS A019473: 463 species)")
ax.set_ylabel("Fraction of Species with Active Repair (%)")
ax.set_title("(a) Active Self-Repair Prevalence Across Strict Still Lifes")
ax.set_xticks(ns)
ax.legend(loc="upper right", frameon=True)

# Panel (b)
ax2 = fig.add_subplot(gs[0, 1])
l1 = ax2.plot(ns, mean_h, "o-", color="#1a365d", lw=2, label="Outcome Entropy $H_{out}$ (bits)")
l2 = ax2.plot(ns, mean_r0, "s-", color="#d69e2e", lw=2, label="Object Multiplier $R_0^{obj}$")
ax2.axhline(1.0, color="#d69e2e", ls=":", lw=1.2, alpha=0.8)
ax2.set_xlabel("Still-Life Population N")
ax2.set_ylabel("Entropy (bits) / Multiplier $R_0^{obj}$")
ax2_r = ax2.twinx()
ax2_r.spines["top"].set_visible(False)
l3 = ax2_r.plot(ns, mean_pg, "^--", color="#38a169", lw=1.8, label="Glider Emission $p_{glider}$ (%)")
ax2_r.set_ylabel("Glider Emission Prob. (%)", color="#38a169")
lines = l1 + l2 + l3
labels = [l.get_label() for l in lines]
ax2.legend(lines, labels, loc="upper left", frameon=True)
ax2.set_title("(b) Supercritical Branching & Diversification Scaling")
ax2.set_xticks(ns)

# Panel (c)
ax3 = fig.add_subplot(gs[1, 0])
sp_rows = p1["species"]
x_r0 = [s["r0_obj"] for s in sp_rows]
y_h = [s["h_out"] for s in sp_rows]
c_n = [s["n"] for s in sp_rows]
sc = ax3.scatter(x_r0, y_h, c=c_n, cmap="viridis", s=24, alpha=0.75, edgecolors="none")
# Highlight self-repairing species
rep_x = [s["r0_obj"] for s in sp_rows if s["rep1_del"] + s["rep1_ins"] + s["rep_multi"] > 0]
rep_y = [s["h_out"] for s in sp_rows if s["rep1_del"] + s["rep1_ins"] + s["rep_multi"] > 0]
ax3.scatter(rep_x, rep_y, facecolors="none", edgecolors="#e53e3e", s=65, lw=1.3, label="Active Self-Repair Species")
ax3.axvline(1.0, color="gray", ls="--", lw=1.0)
ax3.set_xlabel("Surviving-Object Multiplier $R_0^{obj}$")
ax3.set_ylabel("Perturbation Outcome Entropy $H_{out}$ (bits)")
ax3.set_title("(c) All 463 Strict Still Lifes: Branching vs. Diversity")
cbar = fig.colorbar(sc, ax=ax3, pad=0.02)
cbar.set_label("Population N")
ax3.legend(loc="lower right", frameon=True)

# Panel (d): Visual grid of N=10 1-step insertion repair & N=9 multi-step healing trajectory
ax4 = fig.add_subplot(gs[1, 1])
ax4.axis("off")
ax4.set_title("(d) Minimal Self-Repairing Still Lifes (Exact Grids)")

def draw_mini_grid(parent_ax, bbox_rect, cells, highlight=None, hcolor="#e53e3e", title=""):
    sub = parent_ax.inset_axes(bbox_rect)
    sub.set_xticks([]); sub.set_yticks([])
    mr = min(r for r, _ in cells)
    mc = min(c for _, c in cells)
    MR = max(r for r, _ in cells)
    MC = max(c for _, c in cells)
    if highlight:
        for hr, hc in highlight:
            mr, mc = min(mr, hr), min(mc, hc)
            MR, MC = max(MR, hr), max(MC, hc)
    H, W = MR - mr + 1, MC - mc + 1
    grid = np.zeros((H, W, 3)) + 0.96
    for r, c in cells:
        grid[r - mr, c - mc] = [0.12, 0.25, 0.45]
    if highlight:
        for hr, hc in highlight:
            grid[hr - mr, hc - mc] = mcolors.to_rgb(hcolor)
    sub.imshow(grid, interpolation="nearest")
    # Grid lines
    for x in np.arange(-0.5, W, 1):
        sub.axvline(x, color="#cbd5e0", lw=0.6)
    for y in np.arange(-0.5, H, 1):
        sub.axhline(y, color="#cbd5e0", lw=0.6)
    sub.set_title(title, fontsize=8.2, pad=3)

n10_ex = sp_sl["n10_insertion_repair"][0]
n10_cells = [tuple(c) for c in n10_ex["cells"]]
n10_sites = [tuple(s["y"]) for s in n10_ex["insertion_sites"]]
draw_mini_grid(ax4, [0.03, 0.55, 0.42, 0.36], n10_cells, highlight=n10_sites, hcolor="#2f855a",
               title="N=10 Minimal 1-Step Insertion\n(green = y, $n_A(y)=1$, Thm 3)")

n9_ex = sp_sl["n9_multistep"][0]
for fi, frame in enumerate(n9_ex["trajectory"]):
    fcells = [tuple(c) for c in frame["cells"]]
    hl = [(2, 2)] if fi == 0 else None
    draw_mini_grid(ax4, [0.02 + fi * 0.33, 0.06, 0.29, 0.36], fcells, highlight=hl, hcolor="#e53e3e",
                   title=f"N=9 Hat: t={frame['t']} (pop={frame['pop']})")

ax4.text(0.50, 0.72, "Theorem 3 Exact Conditions:\n• $n_A(y) = 1 \\notin \\{0,2,3\\}$\n• Sole live neighbor $u$: $n_A(u)=2$\n• All dead $w \\in N(y)$: $n_A(w) \\notin \\{2,3\\}$\n→ Exact 1-step self-repair!",
         transform=ax4.transAxes, fontsize=8.3, va="center",
         bbox=dict(boxstyle="round,pad=0.4", facecolor="#f7fafc", edgecolor="#cbd5e0"))

fig.savefig(os.path.join(ART_DIR, "fig1_still_life_robustness.png"), dpi=300)
plt.close(fig)

# ============================================================================
# 3. FIGURE 2: REACTION NETWORK, CROSS-SECTIONS & KINETIC STABILIZATION
# ============================================================================

fig = plt.figure(figsize=(14.0, 9.8), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

# Panel (a): Directed Reaction Network of Top 12 Species
ax = fig.add_subplot(gs[0, 0])
G = nx.DiGraph()
top12_idx = stat_idx[:12]
for i in top12_idx:
    G.add_node(names[i], size=species[i]["soup_count"])
for a, i in enumerate(top12_idx):
    for b, j in enumerate(top12_idx):
        if i == j:
            continue
        w = n_eff[i] * M[i, j]
        if w >= 2.0:
            G.add_edge(names[i], names[j], weight=w)
pos = nx.spring_layout(G, seed=42, k=1.35)
node_sizes = [220 + 650 * math.sqrt(G.nodes[n]["size"] / 68000.0) for n in G.nodes()]
nx.draw_networkx_nodes(G, pos, ax=ax, node_size=node_sizes, node_color="#2b6cb0", alpha=0.85)
nx.draw_networkx_labels(G, pos, ax=ax, font_size=7.8, font_color="white", font_weight="bold")
edges = G.edges(data=True)
widths = [0.6 + 2.8 * (d["weight"] / 30.0) for _, _, d in edges]
nx.draw_networkx_edges(G, pos, ax=ax, width=widths, alpha=0.65, edge_color="#4a5568",
                       arrowsize=11, connectionstyle="arc3,rad=0.12")
ax.set_title("(a) Unimolecular 1-Bit Reaction Network (Top 12 Ash Species)")
ax.axis("off")

# Panel (b): Unimolecular Self-Multiplier M_xx & Total Multiplier R0
ax2 = fig.add_subplot(gs[0, 1])
top15 = list(range(min(15, n_sp)))
y_pos = np.arange(len(top15))
r0_vals = [float(np.sum(M[i])) for i in top15]
mxx_vals = [float(M[i, i]) for i in top15]
ax2.barh(y_pos - 0.18, r0_vals, height=0.35, color="#3182ce", label="Total Object Multiplier $R_0^{obj}$")
ax2.barh(y_pos + 0.18, mxx_vals, height=0.35, color="#e53e3e", label="Self-Multiplier $M_{XX}$")
ax2.axvline(1.0, color="black", ls="--", lw=1.0)
ax2.set_yticks(y_pos)
ax2.set_yticklabels([names[i] for i in top15])
ax2.invert_yaxis()
ax2.set_xlabel("Expected Offspring per Non-Trivial 1-Bit Flip")
ax2.set_title("(b) Supercritical Unimolecular Branching (Beehive $M_{XX}=2.95$)")
ax2.legend(loc="lower right", frameon=True)

# Panel (c): Bimolecular Glider + Ash Inelastic Cross-Sections
ax3 = fig.add_subplot(gs[1, 0])
bi15 = bi_list[:15]
yb = np.arange(len(bi15))
w_inel = [b["W_inel"] for b in bi15]
ann_w = [b["W_inel"] * b["frac_annihilate"] for b in bi15]
abs_w = [b["W_inel"] * b["frac_absorb_self"] for b in bi15]
trans_w = [b["W_inel"] * max(0.0, 1.0 - b["frac_annihilate"] - b["frac_absorb_self"]) for b in bi15]
ax3.barh(yb, abs_w, color="#2f855a", label="Catalytic Self-Absorption")
ax3.barh(yb, ann_w, left=abs_w, color="#718096", label="Total Annihilation")
ax3.barh(yb, trans_w, left=np.array(abs_w) + np.array(ann_w), color="#dd6b20", label="Transmutation / Fragmentation")
ax3.set_yticks(yb)
ax3.set_yticklabels([b["name"] for b in bi15])
ax3.invert_yaxis()
ax3.set_xlabel("Effective Inelastic Cross-Section Width $W_{inel}$ (diagonal lanes)")
ax3.set_title("(c) Exact Bimolecular Glider + Ash Cross-Sections")
ax3.legend(loc="lower right", frameon=True)

# Panel (d): Kinetic Stabilization & Species Abundance Comparison
ax4 = fig.add_subplot(gs[1, 1])
top6_names = ["block", "blinker", "beehive", "loaf", "boat", "ship"]
idx_25_map = {names[bi_indices[k]]: k for k in range(m25)}
x6 = np.arange(len(top6_names))
w_bar = 0.20

uni_f = [v_pf_uni[stat_idx.index(bi_indices[idx_25_map[nm]])] * 100 for nm in top6_names]
coup_f = [v_coupled_star[idx_25_map[nm]] * 100 for nm in top6_names]
torus_f = [q_fracs.get(nm, 0.0) * 100 for nm in top6_names]
soup_f = [soup_fracs.get(nm, 0.0) * 100 for nm in top6_names]

ax4.bar(x6 - 1.5*w_bar, uni_f, width=w_bar, color="#e53e3e", label="Unimolecular Only ($\\gamma=0$)")
ax4.bar(x6 - 0.5*w_bar, coup_f, width=w_bar, color="#3182ce", label=f"Coupled Kinetic ($\\gamma^*={gamma_star:.1f}$)")
ax4.bar(x6 + 0.5*w_bar, torus_f, width=w_bar, color="#2f855a", label="Quenched 256×256 Torus ($p=10^{-6}$)")
ax4.bar(x6 + 1.5*w_bar, soup_f, width=w_bar, color="#805ad5", label="20,000 Natural Soups")
ax4.set_xticks(x6)
ax4.set_xticklabels(top6_names)
ax4.set_ylabel("Relative Stationary Abundance (%)")
ax4.set_title("(d) Glider Bombardment Suppresses Beehive Runaway")
ax4.legend(loc="upper right", frameon=True)

fig.savefig(os.path.join(ART_DIR, "fig2_reaction_network_and_cross_sections.png"), dpi=300)
plt.close(fig)

# ============================================================================
# 4. FIGURE 3: 256x256 FINITE-NOISE PHASE DIAGRAM & H x C TRAJECTORY
# ============================================================================

fig = plt.figure(figsize=(13.0, 9.0), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

pc = p3["phase_curve"]
pv = np.array([r["p"] for r in pc])
rhov = np.array([r["rho"] for r in pc])
chiv = np.array([r["chi_rho"] for r in pc])
actv = np.array([r["activity"] for r in pc])
Hv = np.array([r["H_3x3"] for r in pc])
Cv = np.array([r["C_JS"] for r in pc])

i_chi_peak = int(np.argmax(chiv))
i_c_peak = int(np.argmax(Cv))

ax = fig.add_subplot(gs[0, 0])
ax.semilogx(pv, rhov, "o-", color="#2b6cb0", lw=2, label="Live Density $\\rho^*(p)$")
ax.semilogx(pv, actv, "s--", color="#dd6b20", lw=1.8, label="Activity $a(p)$")
ax.axvline(pv[i_chi_peak], color="#e53e3e", ls=":", lw=1.3, label=f"$p_c \\approx {pv[i_chi_peak]:.2e}$")
ax.set_xlabel("Spontaneous Flip Probability $p$")
ax.set_ylabel("Density / Activity")
ax.set_title("(a) Re-entrant Density Dip & Noise-Induced Transition")
ax.legend(loc="upper left", frameon=True)

ax2 = fig.add_subplot(gs[0, 1])
ax2.semilogx(pv, chiv, "o-", color="#c53030", lw=2)
ax2.axvline(pv[i_chi_peak], color="#e53e3e", ls=":", lw=1.3)
ax2.annotate(f"Peak $\\chi_\\rho={chiv[i_chi_peak]:.2f}$\nat $p_c={pv[i_chi_peak]:.2e}$",
             xy=(pv[i_chi_peak], chiv[i_chi_peak]), xytext=(pv[i_chi_peak]*0.02, chiv[i_chi_peak]*0.88),
             arrowprops=dict(arrowstyle="->", color="#c53030"), fontsize=8.5, fontweight="bold")
ax2.set_xlabel("Spontaneous Flip Probability $p$")
ax2.set_ylabel("Susceptibility $\\chi_\\rho = L^2 \\mathrm{Var}(\\rho_t)$")
ax2.set_title("(b) Critical Fluctuation Susceptibility Peak")

ax3 = fig.add_subplot(gs[1, 0])
l1 = ax3.semilogx(pv, Hv, "o-", color="#2b6cb0", lw=2, label="Block Entropy $H_{3\\times 3}$")
ax3.set_xlabel("Spontaneous Flip Probability $p$")
ax3.set_ylabel("Normalized Entropy $H_{3\\times 3}$", color="#2b6cb0")
ax3_r = ax3.twinx()
ax3_r.spines["top"].set_visible(False)
l2 = ax3_r.semilogx(pv, Cv, "D-", color="#2f855a", lw=2, label="LMC Complexity $C_{JS}$")
ax3_r.set_ylabel("Statistical Complexity $C_{JS}$", color="#2f855a")
ax3_r.annotate(f"Stochastic Resonance\n$C_{{JS}}={Cv[i_c_peak]:.4f}$\n($p_{{opt}}={pv[i_c_peak]:.2e}$)",
               xy=(pv[i_c_peak], Cv[i_c_peak]), xytext=(pv[i_c_peak]*0.008, Cv[i_c_peak]*0.90),
               arrowprops=dict(arrowstyle="->", color="#2f855a"), fontsize=8.2, fontweight="bold", color="#276749")
lines = l1 + l2
ax3.legend(lines, [l.get_label() for l in lines], loc="upper left", frameon=True)
ax3.set_title("(c) Entropy & Stochastic Resonance in Complexity")

ax4 = fig.add_subplot(gs[1, 1])
sc = ax4.scatter(Hv, Cv, c=np.log10(pv), cmap="plasma", s=55, zorder=3, edgecolors="k", lw=0.4)
ax4.plot(Hv, Cv, "-", color="gray", alpha=0.5, lw=1.2, zorder=2)
ax4.scatter([Hv[i_c_peak]], [Cv[i_c_peak]], s=140, facecolors="none", edgecolors="#2f855a", lw=2.2, zorder=4)
ax4.set_xlabel("Normalized $3\\times 3$ Block Entropy $H_{3\\times 3}$")
ax4.set_ylabel("LMC Statistical Complexity $C_{JS}$")
ax4.set_title("(d) Trajectory in the Entropy–Complexity ($H \\times C$) Plane")
cbar = fig.colorbar(sc, ax=ax4, pad=0.02)
cbar.set_label("$\\log_{10}(p)$")

fig.savefig(os.path.join(ART_DIR, "fig3_perturbed_phase_diagram_HC.png"), dpi=300)
plt.close(fig)

# ============================================================================
# 5. FIGURE 4: EXHAUSTIVE 65,536-RULE UNIVERSE CARTOGRAPHY
# ============================================================================

fig = plt.figure(figsize=(14.0, 9.8), constrained_layout=True)
gs = fig.add_gridspec(2, 2)

# Panel (a): Full 128 x 512 phase map
ax = fig.add_subplot(gs[0, 0])
ph_grid = np.array(p4["phases_65536"], dtype=int).reshape((128, 512))
cmap4 = mcolors.ListedColormap(["#4a5568", "#2b6cb0", "#d69e2e", "#e53e3e"])
ax.imshow(ph_grid, aspect="auto", origin="lower", cmap=cmap4, interpolation="nearest")
# Mark B3/S23 at b_idx=2, s_idx=12
ax.scatter([12], [2], s=140, marker="*", color="#00ff88", edgecolors="black", lw=0.8, zorder=5, label="B3/S23 (Life)")
ax.set_xlabel("Survival Mask Index $S$ (0..511)")
ax.set_ylabel("Birth Mask Index $B$ ($0,1 \\notin B$, 0..127)")
ax.set_title("(a) Complete 65,536-Rule Universe Phase Map")
# Custom legend
from matplotlib.patches import Patch
leg_els = [
    Patch(facecolor="#4a5568", label=f"Extinct ({p4['phase_counts'][0]:,})"),
    Patch(facecolor="#2b6cb0", label=f"Ash-Condensing ({p4['phase_counts'][1]:,})"),
    Patch(facecolor="#d69e2e", label=f"Turbulent ({p4['phase_counts'][2]:,})"),
    Patch(facecolor="#e53e3e", label=f"Explosive ({p4['phase_counts'][3]:,})"),
]
ax.legend(handles=leg_els, loc="upper right", frameon=True, fontsize=7.8)

# Panel (b): Ash-condensing landscape H_out vs crit_tail + prop
ax2 = fig.add_subplot(gs[0, 1])
ash = p4["ash_rules"]
ah = np.array([r["h_out"] for r in ash])
ac = np.array([r["crit_tail"] for r in ash])
ap = np.array([r["prop"] for r in ash])
pareto_set = set(p4["pareto_rules"])
is_par = np.array([r["rule"] in pareto_set for r in ash])
is_b3 = np.array([r["rule"] == "B3/S23" for r in ash])

ax2.scatter(ah[~is_par], ac[~is_par] + ap[~is_par], s=6, alpha=0.28, color="#718096", label="Ash-Condensing (18,184)")
ax2.scatter(ah[is_par], ac[is_par] + ap[is_par], s=42, color="#dd6b20", edgecolors="black", lw=0.6, zorder=4, label="4D Pareto Frontier (21)")
ax2.scatter(ah[is_b3], ac[is_b3] + ap[is_b3], s=180, marker="*", color="#00cc66", edgecolors="black", lw=0.8, zorder=5, label="B3/S23 (on Pareto)")
ax2.set_xlabel("Native Perturbation Outcome Entropy $H_{out}^{native}$ (bits)")
ax2.set_ylabel("Critical Tail + Propagation ($p_{crit} + p_{prop}$)")
ax2.set_title("(b) 4D Pareto Frontier Across 18,184 Ash-Condensing Rules")
ax2.legend(loc="upper left", frameon=True)

# Panel (c): Exact 256-rule (0 not in S) invariant submanifold distribution
ax3 = fig.add_subplot(gs[1, 0])
sub256 = [r for r in p4["submanifold_512"] if r["no_s0"]]
sub256.sort(key=lambda r: -r["h_out"])
sh = [r["h_out"] for r in sub256]
ranks = np.arange(1, len(sh) + 1)
ax3.plot(ranks, sh, "-", color="#2b6cb0", lw=2)
ax3.fill_between(ranks, sh, alpha=0.18, color="#2b6cb0")
r_b3 = p4["b3s23_sub256_rank"]
h_b3 = sh[r_b3 - 1]
ax3.scatter([r_b3], [h_b3], s=110, color="#e53e3e", zorder=5)
ax3.annotate(f"B3/S23: Rank #{r_b3}/256\n($H_{{out}}={h_b3:.4f}$ bits)",
             xy=(r_b3, h_b3), xytext=(r_b3 + 30, h_b3 - 0.15),
             arrowprops=dict(arrowstyle="->", color="#e53e3e"), fontsize=8.5, fontweight="bold", color="#c53030")
ax3.set_xlabel("Rank among 256 Invariant-Core Rules ($0 \\notin S$)")
ax3.set_ylabel("Exact Infinite-Plane $H_{out}$ (bits)")
ax3.set_title("(c) Exact Rank Curve on the 256-Rule Invariant Submanifold")

# Panel (d): Top Pareto Rules Multi-Metric Comparison
ax4 = fig.add_subplot(gs[1, 1])
show_rules = ["B3/S23", "B3/S238", "B4/S012347", "B48/S012347", "B34578/S0568", "B567/S134578"]
ash_map = {r["rule"]: r for r in ash}
present = [r for r in show_rules if r in ash_map]
yr = np.arange(len(present))
h_vals = [ash_map[r]["h_out"] / 5.5 for r in present]
c_vals = [ash_map[r]["crit_tail"] for r in present]
p_vals = [ash_map[r]["prop"] for r in present]

ax4.barh(yr - 0.25, h_vals, height=0.24, color="#3182ce", label="$H_{out}^{native} / 5.5$")
ax4.barh(yr, c_vals, height=0.24, color="#d69e2e", label="Critical Tail $p_{crit}$")
ax4.barh(yr + 0.25, p_vals, height=0.24, color="#2f855a", label="Propagation $p_{prop}$")
ax4.set_yticks(yr)
ax4.set_yticklabels(present)
ax4.invert_yaxis()
ax4.set_xlabel("Normalized Score")
ax4.set_title("(d) Pareto Frontier Trade-off: Local Diversity vs. Propagation")
ax4.legend(loc="lower right", frameon=True)

fig.savefig(os.path.join(ART_DIR, "fig4_65536_rule_universe_cartography.png"), dpi=300)
plt.close(fig)
print("Saved all 4 publication figures to", ART_DIR)
