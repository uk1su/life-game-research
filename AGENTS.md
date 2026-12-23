# AGENTS.md — Project Guide for AI Assistants

This file provides essential context, repository conventions, verification rules, and workflow instructions for AI agents working in the `life-game-research` project.

---

## 1. Project Overview & Public Links

This repository investigates **Perturbed Conway's Game of Life (B3/S23)** and **all 65,536 vacuum-preserving outer-totalistic cellular automata ($0,1 \notin B$)** through formal local proofs, exhaustive enumeration, reaction kinetics, finite-size scaling, and automated pattern/gate discovery.

- **GitHub Repository**: https://github.com/uk1su/life-game-research
- **Interactive Browser Demo (GitHub Pages)**: https://uk1su.github.io/life-game-research/
- **Published Article (Zenn Part 1)**: https://zenn.dev/uk1s/articles/ae141d34cfe50b
- **Full Research Monograph (Japanese)**: `paper/monograph_ja.md`
- **Verified Bibliography**: `paper/references.bib` (13 verified prior works & databases)

---

## 2. Repository Map

| Path | Purpose |
| --- | --- |
| `src/` | High-performance 64-bit parallel Rust simulation & theorem-proving engines (`pillar1`–`pillar11`). |
| `bin/` | Local compiled `.exe` binaries (**gitignored** — never commit binaries). |
| `scripts/` | Python verification (`export_and_verify_rles.py`), figure/GIF plotting, and `reproduce_all.ps1`. |
| `data/` | Exact JSON outputs from all Rust/Python experiments. |
| `patterns/` | 57 Golly / LifeViewer-compatible `.rle` files (verified by `export_and_verify_rles.py`). |
| `figures/` | Publication-grade 300 DPI figures (`fig1`–`fig11`) and looping GIFs (`animations/anim1`–`anim6`). |
| `paper/` | `monograph_ja.md` (full monograph) and `references.bib` (BibTeX database). |
| `docs/` | Self-contained HTML5 interactive simulator (`index.html`) served via GitHub Pages. |
| `publications/` | Drafts for ConwayLife.com forums, Reddit, Zenn, and IPSJ. |
| `VERIFICATION_LOG.md` | Auto-generated log of theorem checks, OEIS A019473 matches, all 57 RLEs, and SHA-256 hashes. |
| `CITATION.cff`, `.zenodo.json` | Zenodo DOI & academic citation metadata. |

---

## 3. Environment & Mandatory Verification Commands

- **OS & Shell**: Windows, **PowerShell 5.1**. Do NOT use `&&` or `||` command chaining; use `;` and check `$LASTEXITCODE`.
- **Rust Build** (16-core parallel where applicable):
  ```powershell
  rustc -O src/<name>.rs -o bin/<name>.exe
  ```
- **Mandatory RLE & Pattern Verification** (run after any change to `patterns/` or pattern-related code):
  ```powershell
  python scripts/export_and_verify_rles.py
  ```
  All `.rle` files must pass 100% and `VERIFICATION_LOG.md` must stay in sync.
- **Full Reproduction**:
  ```powershell
  pwsh scripts/reproduce_all.ps1
  ```

---

## 4. Research Integrity & Writing Rules

1. **Zero Unverified Claims**:
   - Every newly discovered pattern (still life, oscillator, spaceship, logic gate, tiling) MUST be exported as a Golly-compatible `.rle` under `patterns/` and independently verified in Python (`scripts/export_and_verify_rles.py`).
   - Every theorem, census count, or scaling metric must be backed by reproducible code in `src/` or `scripts/` and recorded in `data/`.
2. **Strict Citation Discipline**:
   - Always cite relevant prior work (e.g., Gardner 1970, Schulman & Seiden 1978, Bak et al. 1989, Elkies 1998, Winfree 2001, Lamberti et al. 2004, Brown et al. 2023, McCrum & Kee 2024, Vidūnas & Vaicekauskas 2025, Astore et al. 2026, OEIS A019473, Catagolue).
   - Never fabricate or guess authors, titles, years, DOIs, or arXiv IDs. Verify every new reference before adding it to `paper/references.bib`.
3. **Public-Facing Prose (`README.md`, `paper/monograph_ja.md`, `publications/`)**:
   - Write for external researchers and engineers using standard academic/technical terminology.
   - Avoid internal jargon, colloquial labels, or author-only setup instructions in public documents.
   - Keep `README.md` concise, accurate, and synchronized with the actual number of verified `.rle` patterns, figures, and scripts.

---

## 5. Open Research Directions (Next Steps)

- **$N \ge 16$ Self-Repair Asymptotics**: Investigate whether `rep1_del / N` can exceed `4/15` (26.67%) in finite B3/S23 still lifes, and establish the exact asymptotic upper bound as $N \to \infty$.
- **Sharp Phase Transition in `B3578/S12678`**: Perform multi-lattice finite-size scaling ($L = 64 \dots 512$) on `B3578/S12678` ($\chi_\rho = 12.270$ at $p_c \approx 4.83\times 10^{-3}$) to determine its universality class and critical exponents.
- **Circuit Synthesis in Non-Conway Rules**: Combine the discovered $c/4$ and $c/5$ spaceships, 90° deflection gates, and eaters in `B378/S134` and `B38/S2378` to construct complete logic circuits or guns.
