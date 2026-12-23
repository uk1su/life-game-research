# Exact 1-Bit & 2-Bit Self-Repair Theorems + Exhaustive 65,536-Rule Alien Spaceship/Gate Cartography

Hi everyone,

Following Vidūnas & Vaicekauskas (2025, *Conway's game Life perturbed*, arXiv:2503.19869), we noticed that in the rare-noise limit $p \to 0^+$ on $\mathbb{Z}^2$, every non-trivial 1-bit flip lies inside the finite 2-cell halo $S(A) = A \cup \{c \notin A : d_\infty(c, A) \le 2\}$. We wrote a multi-threaded Rust + Python verification suite covering **all 1,082 strict still lifes up to $N = 14$ (OEIS A019473)**, **223 species up to $N=12$ under simultaneous 2-bit flips**, **17 verified oscillators/spaceships**, and **all 65,536 outer-totalistic rules ($0,1 \notin B$)**.

Full repository, verification log (`57/57 RLEs PASS`), and interactive browser demo:
- **GitHub**: https://github.com/uk1su/life-game-research
- **Interactive Browser Demo**: https://uk1su.github.io/life-game-research/

---

## 1. Exact Self-Repair Results in B3/S23
- **Theorem 4 (100% Deletion Self-Repair Uniqueness)**: The $2 \times 2$ Block ($N=4$) is the **unique** finite strict still life in B3/S23 that repairs 100% of single-cell deletions in 1 step (local certificate verified with `0` counterexamples across `176,679` search nodes). For $N \ge 8$, the empirical maximum deletion-repair fraction is bounded by $2/N$.
- **Minimal $N=10$ 1-Step Insertion Self-Repair Still Life**: Zero strict still lifes with $N \le 9$ have active 1-step insertion repair. The minimal example occurs at $N=10$:
[code]x = 6, y = 4, rule = B3/S23
2ob2o$2obobo$3bobo$3b2o!
[/code]
(Unperturbed base at `x=5, y=4`: `2ob2o$2ob2o$3bo$3b2o!`; adding cell `(1,5)` or `(2,5)` repairs in $t=1$.)

- **Minimal $N=9$ Multi-Step Self-Repair (`hat`, $\tau = 2$)**:
[code]x = 5, y = 4, rule = B3/S23
2ob2o$bobob$b3ob$2bo!
[/code]

- **2-Bit Simultaneous Fault Tolerance**: `Boat` ($N=5$) has **0%** 1-bit self-repair, yet repairs **8.66% (`20/231`)** of simultaneous 2-bit perturbations (1-del + 1-ins swaps)!

---

## 2. Winfree Phase-Resetting & In-Flight Spaceship Self-Repair
- Spaceship 1-bit in-flight self-repair increases monotonically with size: `Glider` **1.54%**, `LWSS` **7.34%**, `MWSS` **7.81%**, `HWSS` **8.84%**.
- `Quadpole` (P2) shows **7.25%** recovery with **4.35%** non-zero Winfree phase reset ($\Delta \phi = 1$):
[code]x = 7, y = 8, rule = B3/S23
bo$2o$obo$$2bobo$$4bobo$5b2o!
[/code]

---

## 3. Newly Discovered Alien Spaceships & Collision Gates (from 65,536-Rule Scan)
Scanning all **65,536** rules ($0,1 \notin B$) identified **55** non-explosive propagating rules (`39` non-Conway alien, `16` Conway-family). Automated soup + collision searches yielded verified spaceships and gates in several unexplored alien rules:

- **`B378/S134`** (#1 alien propagator): 8-cell orthogonal $c/4$ spaceship + 90° reflector + eaters:
[code]x = 3, y = 5, rule = B378/S134
obo$obo$obo$bo$bo!
[/code]
- **`B3578/S12678`**: 6-cell orthogonal $c/3$ spaceship:
[code]x = 3, y = 4, rule = B3578/S12678
2bo$bo$2o$obo!
[/code]
- **`B358/S1267`**: 6-cell orthogonal $c/3$ spaceship:
[code]x = 4, y = 3, rule = B358/S1267
o2bo$b2o$2o!
[/code]
- **`B38/S2378`** (#1 global Pareto propagator): Glider + Block $\to$ 2 Gliders (0 ash) multiplier gate:
[code]x = 21, y = 24, rule = B38/S2378
20bo$18b2o$19b2o19$2o$2o!
[/code]

---

### References
- **M. Gardner** (1970), *"Mathematical Games: The Fantastic Combinations of John Conway's New Solitaire Game 'Life'"*, *Scientific American* 223(4), 120–123.
- **N. D. Elkies** (1998), *"The Still-Life Density Problem and Its Generalizations"*, *Voronoi's Impact on Modern Science, Book I*, `arXiv:math/9905194`.
- **A. T. Winfree** (2001), *The Geometry of Biological Time* (2nd ed.), Springer. DOI: `10.1007/978-1-4757-3484-3`.
- **N. Brown et al.** (2023), *"Conway's Game of Life is Omniperiodic"*, `arXiv:2312.02799`.
- **R. Vidūnas & A. Vaicekauskas** (2025), *"Conway's game Life perturbed"*, `arXiv:2503.19869`.
- **L. M. Astore et al.** (2026), *"Spatiotemporal Dynamics of Conway's Game of Life in the Entropy–Complexity Plane"*, `arXiv:2610.31708`.
- **OEIS A019473** (R. Munafo et al.), https://oeis.org/A019473
- **Catagolue** (A. P. Goucher), https://catagolue.hatsya.com/
