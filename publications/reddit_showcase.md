# [OC] I exhaustively mapped all 65,536 Game-of-Life-like rules, proved which still life is uniquely 100% self-repairing, and found new alien spaceships (with interactive browser demo + verified RLEs)

**TL;DR:** Using 16-core Rust bitboards + Python, I ran an 8-pillar study of **Perturbed Conway's Game of Life** and the entire **65,536-rule** outer-totalistic universe ($0,1 \notin B$).

- **Interactive Browser Lab (click any cell to perturb & watch live healing!)**: https://uk1su.github.io/life-game-research/
- **Full Code, Verified RLEs (`38/38 PASS`), & Data**: https://github.com/uk1su/life-game-research

### Highlights (Attach GIFs `figures/animations/anim1..anim4.gif`!)
1. **Uniqueness Theorem & Minimal Healers (`anim1_multistep_self_healing.gif`)**: Proved the $2\times 2$ **Block** is the *only* finite strict still life in B3/S23 that repairs 100% of single-cell deletions. Found the minimal 1-step insertion healer at $N=10$ and minimal multi-step healer (`hat`) at $N=9$. Also discovered that `Boat` ($N=5$) has **0%** 1-bit self-repair, yet **8.66%** 2-bit swap self-repair!
2. **Winfree Phase Resetting (`anim2_winfree_phase_resetting.gif`)**: Bigger spaceships self-repair *better* in flight (`Glider` 1.54% $\to$ `LWSS` 7.34% $\to$ `MWSS` 7.81% $\to$ `HWSS` 8.84%), while `Quadpole` (P2) exhibits $\Delta \phi = 1$ clock-phase resets!
3. **New Alien Spaceships (`anim3_alien_pareto_spaceships.gif`)**: Out of all 65,536 rules, only **55** are non-explosive propagators—and `B3/S23` sits on the **21-rule 4D Pareto Frontier (top 0.032%)**! In the #1 non-Conway alien propagator `B378/S134`, we found an 8-cell $c/4$ spaceship (`obo$obo$obo$bo$bo!`) plus a 90° reflector and eaters.
4. **Stochastic Resonance in $256 \times 256$ & $512 \times 512$ (`anim4_perturbed_stochastic_resonance.gif`)**: Finite-size scaling across $L=64\dots 512$ shows the noise-induced transition at $p_c \approx 6 \times 10^{-3}$ is a smooth crossover ($\chi_\rho$ stays bounded!), with LMC statistical complexity peaking at $p_{\text{opt}} \approx 1.35 \times 10^{-2}$.
