# 摂動ライフゲームの厳密理論・反応速度論・11本柱統合研究モノグラフ
**Perturbed Conway's Game of Life: Exact Self-Repair Theorems, Winfree Phase Resetting, Coupled Kinetic Stabilization, Finite-Size Scaling, and Exhaustive 65,536-Rule Cartography**

[![Verification](https://img.shields.io/badge/RLE_Verification-57%2F57_PASS-brightgreen)](VERIFICATION_LOG.md)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Zenn 解説記事**: [Rust 16並列で「ノイズ入りライフゲーム」と全65,536ルール宇宙を網羅解析して見つけたこと](https://zenn.dev/uk1s/articles/ae141d34cfe50b)  
> **インタラクティブ・ブラウザデモ (GitHub Pages)**: [https://uk1su.github.io/life-game-research/](https://uk1su.github.io/life-game-research/)（`docs/index.html`）  
> **独立ゼロトラスト検証ログ**: [VERIFICATION_LOG.md](VERIFICATION_LOG.md)（全定理・OEIS 全1,082種・全57本の `.rle`・全JSONのSHA-256）

---

## 11個の柱 (11 Pillars of Discovery)

| Pillar | 内容 | 主な新発見 | 図版 / データ |
| --- | --- | --- | --- |
| **Pillar 1** | 定理1–3 & OEIS $N=4\dots 13$ | 最小1ステップ挿入修復 $N=10$、最小多ステップ修復 $N=9$ (`hat`) | [`fig1`](figures/fig1_still_life_robustness.png) |
| **Pillar 2** | 20,000スープ反応網 & 2体衝突 | `beehive` の超臨界暴走 ($M_{XX}=2.947$) をグライダー衝突が抑制 | [`fig2`](figures/fig2_reaction_network_and_cross_sections.png) |
| **Pillar 3** | $256\times 256$ 有限ノイズ相図 | $p_c \approx 3.01\times 10^{-3}$ で感受率ピーク、$p_{\text{opt}} \approx 1.35\times 10^{-2}$ で $C_{\text{JS}}$ 極大 | [`fig3`](figures/fig3_perturbed_phase_diagram_HC.png) |
| **Pillar 4** | 全 65,536 ルール宇宙地図 | B3/S23 は4次元パレート最適 **21ルール（上位0.032%）** に属する | [`fig4`](figures/fig4_65536_rule_universe_cartography.png) |
| **Pillar 5** | **定理4一意性 & $N=14$ & 2ビット耐性** | 100%削除修復は `Block` が唯一 (`176,679`ノード反例0)。`Boat` は0%(1-bit)→**8.66%(2-bit)** | [`fig5`](figures/fig5_n15_and_2bit_fault_tolerance.png) |
| **Pillar 6** | **振動子・宇宙船の Winfree PRC** | `Quadpole` で $\Delta\phi=1$ 位相リセット。宇宙船修復率はサイズで単調増 (`Glider` 1.54%→`HWSS` 8.84%) | [`fig6`](figures/fig6_winfree_phase_resetting.png) |
| **Pillar 7** | **異星人宇宙船・衝突ゲート自動発見** | `B378/S134` で新 $c/4$ 宇宙船＋反射器・イーター、計 **55** 伝播ルールを特定 | [`fig7`](figures/fig7_alien_pareto_universes.png) |
| **Pillar 8** | **$L=64\dots 512$ FSS & 反応フットプリント** | $\chi_\rho$ 非発散（滑らかなクロスオーバー）、`beehive` 反応面積 $1,202$ セル | [`fig8`](figures/fig8_fss_and_nonlinear_kinetics.png) |
| **Pillar 9** | **定理5（周期タイリング）& $2/N$ 上限突破** | $N=15$ で `rep1_del=4` (26.7%) 達成。$4\times 6$ 連結タイルで 100% 削除修復 | [`fig9`](figures/fig9_repair_density_bounds.png) |
| **Pillar 10** | **対称シード異星人銃 & 論理ゲート** | `B378/S134` で新7セル $c/4$・14セル $c/5$ 宇宙船＆2船90°偏向ゲート発見 | [`fig10`](figures/fig10_alien_engineering_gates.png) |
| **Pillar 11** | **代表8ルールの $H\times C$ 普遍性クラス** | コンウェイ族5ルールが共通の $C_{\text{JS}}\approx 0.265$ 普遍アーチに収束 | [`fig11`](figures/fig11_perturbed_universality_HC.png) |

---

## アニメーションプレビュー (Looping GIFs)

| Pillar 1 & 5: 多ステップ自己修復 (`hat`) | Pillar 6: Winfree 位相リセット (`quadpole`) |
| :---: | :---: |
| ![Anim 1](figures/animations/anim1_multistep_self_healing.gif) | ![Anim 2](figures/animations/anim2_winfree_phase_resetting.gif) |

| Pillar 7: 異星人 `B378/S134` $c/4$ 宇宙船 | Pillar 3: 確率共鳴 (`p=1.35e-2`) |
| :---: | :---: |
| ![Anim 3](figures/animations/anim3_alien_pareto_spaceships.gif) | ![Anim 4](figures/animations/anim4_perturbed_stochastic_resonance.gif) |

| Pillar 9: $N=15$ 4削除修復記録保持物体 | Pillar 10: `B378/S134` 2船90°偏向ゲート |
| :---: | :---: |
| ![Anim 5](figures/animations/anim5_repair_family.gif) | ![Anim 6](figures/animations/anim6_alien_logic_gates.gif) |

---

## 「黄金ルート」公開キット (`publications/` & GitHub Pages & Zenodo)
- **ConwayLife.com フォーラム投稿案**: [`publications/conwaylife_forum_post.md`](publications/conwaylife_forum_post.md)（LifeViewer `[code]` RLE 付き）
- **Reddit (`r/gameoflife` / `r/cellular_automata`)**: [`publications/reddit_showcase.md`](publications/reddit_showcase.md)
- **Zenn 技術解説記事**: [`publications/zenn_article_ja.md`](publications/zenn_article_ja.md)（続編: [`publications/zenn_part2_ja.md`](publications/zenn_part2_ja.md)）
- **情報処理学会 (IPSJ) 研究会予稿構成**: [`publications/ipsj_abstract_ja.md`](publications/ipsj_abstract_ja.md)
- **Zenodo DOI / 引用メタデータ**: [`.zenodo.json`](.zenodo.json), [`CITATION.cff`](CITATION.cff)（GitHub Releases を Zenodo と連携すれば即座に DOI が発行されます）
- **GitHub Pages 有効化手順**: リポジトリの `Settings -> Pages -> Source: Deploy from a branch -> Branch: main /docs` を選択するだけで `https://uk1su.github.io/life-game-research/` が公開されます。

---

## ディレクトリ構成
- [`paper/monograph_ja.md`](paper/monograph_ja.md) — 11本柱完全版・日本語研究モノグラフ
- [`paper/references.bib`](paper/references.bib) — 検証済み BibTeX 参考文献データベース（全13件）
- [`VERIFICATION_LOG.md`](VERIFICATION_LOG.md) — 全定理・OEIS・57本RLE・SHA-256 検証ログ
- `patterns/` — Golly / LifeViewer 互換 `.rle` パターン集（57本）
- `src/` — Rust 64bit 並列計算エンジン（`pillar1` 〜 `pillar11`）
- `scripts/` — Python 検証・解析・作図・GIF生成スクリプト & `reproduce_all.ps1`
- `data/` — 全実験の厳密 JSON データ
- `figures/` — 300 DPI 図版 11枚 (`fig1`〜`fig11`) + アニメーション GIF 6枚
- `docs/` — GitHub Pages 用インタラクティブ HTML5 ブラウザシミュレータ (`index.html`)

---

## 主な参考文献 (Key References)

本研究の理論定式化・ベンチマーク・比較解析は、以下の検証済み先行研究および標準データベースに基づいています（完全な BibTeX は [`paper/references.bib`](paper/references.bib) を参照）。

1. **M. Gardner** (1970), *"Mathematical Games: The Fantastic Combinations of John Conway's New Solitaire Game 'Life'"*, *Scientific American* 223(4), 120–123.
2. **L. S. Schulman & P. E. Seiden** (1978), *"Statistical mechanics of a dynamical system based on Conway's game of Life"*, *J. Stat. Phys.* 19, 293–314.
3. **P. Bak, K. Chen, & M. Creutz** (1989), *"Self-organized criticality in the 'Game of Life'"*, *Nature* 342, 780–782.
4. **N. D. Elkies** (1998), *"The Still-Life Density Problem and Its Generalizations"*, *Voronoi's Impact on Modern Science, Book I*, `arXiv:math/9905194`.
5. **A. T. Winfree** (2001), *The Geometry of Biological Time* (2nd ed.), Springer. DOI: `10.1007/978-1-4757-3484-3`.
6. **P. W. Lamberti, M. T. Martin, A. Plastino, & O. A. Rosso** (2004), *"Intensive entropic non-triviality measure"*, *Physica A* 334(1–2), 119–131. DOI: `10.1016/j.physa.2003.11.005`.
7. **N. Brown et al.** (2023), *"Conway's Game of Life is Omniperiodic"*, `arXiv:2312.02799`.
8. **J. McCrum & T. P. Kee** (2024), *"Conway's Game of Life as an Analogue to a Habitable World: Livingness beyond the Biological"*, *Proc. IAU Symp. 387*, `arXiv:2410.22389`.
9. **R. Vidūnas & A. Vaicekauskas** (2025), *"Conway's game Life perturbed"*, `arXiv:2503.19869`.
10. **L. M. Astore et al.** (2026), *"Spatiotemporal Dynamics of Conway's Game of Life in the Entropy–Complexity Plane"*, `arXiv:2610.31708`.
11. **OEIS A019473** (R. Munafo et al.): [Number of stable n-celled patterns ("still lifes")](https://oeis.org/A019473) / **Catagolue** (A. P. Goucher): [catagolue.hatsya.com](https://catagolue.hatsya.com/).
