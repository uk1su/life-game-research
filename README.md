# 摂動ライフゲームの厳密自己修復理論・反応速度論・全65,536ルール網羅解析
**Perturbed Conway's Game of Life: Exact Self-Repair Theorems, Winfree Phase Resetting, Coupled Kinetic Stabilization, Finite-Size Scaling, and Exhaustive 65,536-Rule Cartography**

[![Verification](https://img.shields.io/badge/RLE_Verification-57%2F57_PASS-brightgreen)](VERIFICATION_LOG.md)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

本リポジトリは、Conway のライフゲーム（B3/S23）および真空保存型 outer-totalistic セル・オートマトン全 65,536 ルール（$0,1 \notin B$）を対象に、確率的セル反転ノイズ下での自己修復限界・反応速度論・有限サイズスケーリング・新規宇宙船および衝突論理ゲートを、厳密数学証明と大規模数値計算（Rust / Python）により統合的に解析した研究アーカイブです。

- **研究モノグラフ（日本語全文）**: [`paper/monograph_ja.md`](paper/monograph_ja.md)
- **インタラクティブ・ブラウザデモ (GitHub Pages)**: [https://uk1su.github.io/life-game-research/](https://uk1su.github.io/life-game-research/)
- **解説記事 (Zenn)**: [Rust 16並列で「ノイズ入りライフゲーム」と全65,536ルール宇宙を網羅解析して見つけたこと](https://zenn.dev/uk1s/articles/ae141d34cfe50b)
- **自動検証ログ (57/57 RLE PASS)**: [`VERIFICATION_LOG.md`](VERIFICATION_LOG.md)（全定理・OEIS A019473 全1,082種・全57本の `.rle`・JSONハッシュ）

---

## 主な研究成果 (Summary of Results)

| 研究項目 | 解析対象・手法 | 主な発見 | 図版 |
| --- | --- | --- | --- |
| **厳密自己修復定理 (1–3)** | $B0/B1$ 還元 & OEIS $N=4\dots 13$ | 最小1ステップ挿入修復 $N=10$、最小多ステップ修復 $N=9$ (`hat`) を特定 | [`fig1`](figures/fig1_still_life_robustness.png) |
| **反応網 & 2体衝突断面積** | 20,000スープ網 & グライダー衝突 | `beehive` の単分子暴走 ($M_{XX}=2.947$) をグライダー衝突が抑制し定常優位種が逆転 | [`fig2`](figures/fig2_reaction_network_and_cross_sections.png) |
| **有限ノイズ相図と確率共鳴** | $256\times 256$ トーラス掃引 | $p_c \approx 3.01\times 10^{-3}$ で感受率ピーク、$p_{\text{opt}} \approx 1.35\times 10^{-2}$ で複雑性 $C_{\text{JS}}$ 極大 | [`fig3`](figures/fig3_perturbed_phase_diagram_HC.png) |
| **全 65,536 ルール空間分類** | 4次元動態評価 & パレート解析 | B3/S23 は非爆発伝播55ルール中の4次元パレート最適 **21ルール（上位0.032%）** に属する | [`fig4`](figures/fig4_65536_rule_universe_cartography.png) |
| **一意性定理 4 & 2ビット耐性** | 局所制約全探索 & $N=4\dots 14$ | 100%削除修復は `Block` が唯一 (`176,679`ノード反例0)。`Boat` は0%(1-bit)→**8.66%(2-bit)** | [`fig5`](figures/fig5_n15_and_2bit_fault_tolerance.png) |
| **振動子・宇宙船の位相応答** | 17種周期解の Winfree PRC | `Quadpole` で $\Delta\phi=1$ 位相リセット。宇宙船修復率はサイズで単調増 (`Glider` 1.54%→`HWSS` 8.84%) | [`fig6`](figures/fig6_winfree_phase_resetting.png) |
| **非コンウェイ系宇宙船・ゲート** | 55伝播ルールの自動探索 | `B378/S134` で新 $c/4$ 宇宙船＋反射器・イーター、`B38/S2378` で乗算ゲートを発見 | [`fig7`](figures/fig7_alien_pareto_universes.png) |
| **有限サイズスケーリング (FSS)** | $L=64\dots 512$ 掃引 & 反応面積 | $\chi_\rho$ 非発散（滑らかなクロスオーバー）、`beehive` 反応面積 $1,202$ セルに対し `block` $24.6$ セル | [`fig8`](figures/fig8_fss_and_nonlinear_kinetics.png) |
| **定理 5 & $2/N$ 上限突破** | 周期タイリング & $N=15$ 探索 | $N=15$ で `rep1_del=4` (26.7%) 達成。$4\times 6$ 連結タイルで 100% 削除修復を証明 | [`fig9`](figures/fig9_repair_density_bounds.png) |
| **対称シード論理ゲート探索** | 各ルール 36,000 対称シード | `B378/S134` で新7セル $c/4$・14セル $c/5$ 宇宙船および 2船 90° 偏向ゲートを発見 | [`fig10`](figures/fig10_alien_engineering_gates.png) |
| **代表8ルール $H\times C$ 普遍性** | 8ルール $\times 20$ ノイズ率 ($640$ ラン) | コンウェイ族5ルールが共通の $C_{\text{JS}}\approx 0.265$ 普遍アーチに収束 | [`fig11`](figures/fig11_perturbed_universality_HC.png) |

---

## アニメーション例 (Visual Examples)

| 多ステップ自己修復 (`hat`) | Winfree 位相リセット (`quadpole`) |
| :---: | :---: |
| ![Anim 1](figures/animations/anim1_multistep_self_healing.gif) | ![Anim 2](figures/animations/anim2_winfree_phase_resetting.gif) |

| 非コンウェイ系 `B378/S134` $c/4$ 宇宙船 | 有限ノイズ下の確率共鳴 (`p=1.35e-2`) |
| :---: | :---: |
| ![Anim 3](figures/animations/anim3_alien_pareto_spaceships.gif) | ![Anim 4](figures/animations/anim4_perturbed_stochastic_resonance.gif) |

| $N=15$ 4削除修復達成パターン | `B378/S134` 2船90°偏向ゲート |
| :---: | :---: |
| ![Anim 5](figures/animations/anim5_repair_family.gif) | ![Anim 6](figures/animations/anim6_alien_logic_gates.gif) |

---

## 再現・検証方法 (Reproducibility)

全 57 本の Golly 互換 `.rle` パターンは独立した Python スクリプトで厳密検証できます（必要環境: Python 3.10+ / `numpy`, `scipy`, `matplotlib`, `networkx`, `pillow`、および全実験の再計算には Rust `rustc`）。

```powershell
# 1. 全 57 本の RLE パターンと周期・速度・修復特性を検証
python scripts/export_and_verify_rles.py

# 2. Rust 計算エンジンのビルドから全実験・図版再生成までを一括実行
pwsh scripts/reproduce_all.ps1
```

---

## リポジトリ構成 (Repository Structure)

- [`paper/monograph_ja.md`](paper/monograph_ja.md) — 統合研究モノグラフ（日本語全文）
- [`paper/references.bib`](paper/references.bib) — BibTeX 参考文献データベース（全13件）
- [`VERIFICATION_LOG.md`](VERIFICATION_LOG.md) — 全定理・OEIS・57本RLE・JSON の自動検証ログ
- `patterns/` — Golly / LifeViewer 互換 `.rle` パターン集（57本）
- `src/` — Rust 64bit 並列計算エンジン（`pillar1` 〜 `pillar11`）
- `scripts/` — Python 検証・解析・作図・GIF 生成スクリプト & `reproduce_all.ps1`
- `data/` — 全実験の数値結果 JSON データ
- `figures/` — 300 DPI 図版 11枚 (`fig1`〜`fig11`) + アニメーション GIF 6枚
- `docs/` — GitHub Pages 用インタラクティブ HTML5 ブラウザシミュレータ (`index.html`)
- `publications/` — コミュニティ・学会向け発表原稿（ConwayLife.com / Reddit / Zenn / IPSJ）

---

## 参考文献 (References)

本研究の理論定式化・ベンチマーク・比較解析は、以下の検証済み先行研究および標準データベースに基づいています（完全な BibTeX は [`paper/references.bib`](paper/references.bib) を参照）。

1. **M. Gardner** (1970), *"Mathematical Games: The Fantastic Combinations of John Conway's New Solitaire Game 'Life'"*, *Scientific American* 223(4), 120–123.
2. **L. S. Schulman & P. E. Seiden** (1978), *"Statistical mechanics of a dynamical system based on Conway's game of Life"*, *J. Stat. Phys.* 19, 293–314.
3. **P. Bak, K. Chen, & M. Creutz** (1989), *"Self-organized criticality in the 'Game of Life'"*, *Nature* 342, 780–782.
4. **R. López-Ruiz, H. L. Mancini, & X. Calbet** (1995), *"A statistical measure of complexity"*, *Physics Letters A* 209(5–6), 321–326. DOI: `10.1016/0375-9601(95)00867-5`.
5. **N. D. Elkies** (1998), *"The Still-Life Density Problem and Its Generalizations"*, *Voronoi's Impact on Modern Science, Book I*, `arXiv:math/9905194`.
6. **A. T. Winfree** (2001), *The Geometry of Biological Time* (2nd ed.), Springer. DOI: `10.1007/978-1-4757-3484-3`.
7. **P. W. Lamberti, M. T. Martin, A. Plastino, & O. A. Rosso** (2004), *"Intensive entropic non-triviality measure"*, *Physica A* 334(1–2), 119–131. DOI: `10.1016/j.physa.2003.11.005`.
8. **N. Brown et al.** (2023), *"Conway's Game of Life is Omniperiodic"*, `arXiv:2312.02799`.
9. **J. McCrum & T. P. Kee** (2024), *"Conway's Game of Life as an Analogue to a Habitable World: Livingness beyond the Biological"*, *Proc. IAU Symp. 387*, `arXiv:2410.22389`.
10. **R. Vidūnas & A. Vaicekauskas** (2025), *"Conway's game Life perturbed"*, `arXiv:2503.19869`.
11. **L. M. Astore et al.** (2026), *"Spatiotemporal Dynamics of Conway's Game of Life in the Entropy–Complexity Plane"*, `arXiv:2610.31708`.
12. **OEIS A019473** (R. Munafo et al.): [Number of stable n-celled patterns ("still lifes")](https://oeis.org/A019473) / **Catagolue** (A. P. Goucher): [catagolue.hatsya.com](https://catagolue.hatsya.com/).

---

## 引用・ライセンス (Citation & License)

本リポジトリのコード・データ・パターンを引用する場合は [`CITATION.cff`](CITATION.cff) または [`.zenodo.json`](.zenodo.json) をご参照ください。ライセンスは [MIT License](LICENSE) です。
