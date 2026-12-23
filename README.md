# 摂動ライフゲームの厳密理論・反応速度論・65,536ルール宇宙の完全地図
**Exact Perturbation Theory, Coupled Kinetic Stabilization, and Exhaustive 65,536-Rule Cartography of Conway's Game of Life**

本研究プロジェクトは、John H. Conway のライフゲーム（**B3/S23**）および真空保存型 outer-totalistic セルオートマトン全体（$0,1 \notin B$ の全 **65,536 ルール**）を対象に、**厳密数学定理・16並列 Rust ビットボード網羅計算・反応速度論・有限ノイズ相図**を統合した原著研究リポジトリです。

---

## 主要な研究成果 (Key Discoveries)

1. **厳密自己修復定理（定理 1–3）と OEIS A019473 全463種（$N=4 \dots 13$）完全センサス**
   - $0, 1 \notin B$ の **65,536 ルール**が有限パターンを許容する完全宇宙であることを証明（定理1）。
   - B3/S23 静止物体の1ステップ削除（定理2）・挿入（定理3）自己修復の必要十分条件を定式化し、OEIS A019473 の全463種（$N=4 \dots 13$）を厳密検証（定理2との不一致 **0件**）。
   - **最小有限1ステップ挿入自己修復物体は $N=10$**（`OO.OO / OO.O. / ...O. / ...OO`）、**最小多ステップ自己修復物体は $N=9$ の `hat`**（$\tau=2$ ステップで上下反転復元）であることを実証。
2. **自然アッシュ反応網と2体グライダー衝突による動的安定化**
   - 20,000 スープ（18,285 収束, 38種）と厳密1ビット摂動ネットワークから、`beehive` が超臨界自己触媒（$M_{XX}=2.947, R_0^{\text{obj}}=7.474$）であることを発見。
   - 上位25静止種 $\times$ グライダーの厳密2体非弾性衝突断面積 $W_{\text{inel}}$ を計算し、グライダー衝突が `beehive` を 100% 破壊する一方 `block` を 16.7% 触媒生残させるため、結合系では `block` / `blinker` 優位へ反転（`beehive` 46.0% $\to$ 20.8%）し、$256\times 256$ トーラス実測値と整合することを解明。
3. **$256 \times 256$ 有限ノイズ相図と統計複雑性の確率共鳴**
   - 24点のノイズ率 $p \in [10^{-6}, 10^{-1}]$ 掃引により、$p_c \approx 3.01 \times 10^{-3}$ で密度の非単調ディップと感受率ピーク $\chi_\rho = 2.548$ を観測。
   - LMC 統計複雑性 $C_{\text{JS}}$ は **$p_{\text{opt}} \approx 1.35 \times 10^{-2}$ で確率共鳴極大 `0.27280`** をとる。
4. **全 65,536 ルール宇宙の完全地図作成**
   - 消滅 2,663 (4.1%)・アッシュ凝縮 18,184 (27.7%)・乱流 1,433 (2.2%)・爆発 43,256 (66.0%) に完全分類。
   - B3/S23 は局所エントロピー単体では中位（8,003/18,184）だが、$(H_{\text{out}}^{\text{native}}, p_{\text{crit}}, p_{\text{prop}}, p_{\text{mut}})$ の **4次元パレート・フロンティア（全65,536中わずか21ルール = 上位0.032%）** 上に位置。
   - 不変6種コア保存 256 ルール部分多様体（$0 \notin S$）では厳密 **第6位 / 256（上位 2.34%）**。

---

## 図版ギャラリー (Figures)

| Pillar 1: 厳密静止物体ロバスト性 | Pillar 2: 反応網と2体衝突断面積 |
| :---: | :---: |
| ![Pillar 1](figures/fig1_still_life_robustness.png) | ![Pillar 2](figures/fig2_reaction_network_and_cross_sections.png) |

| Pillar 3: $256\times 256$ 相図と $H \times C$ 平面 | Pillar 4: 全 65,536 ルール宇宙地図 |
| :---: | :---: |
| ![Pillar 3](figures/fig3_perturbed_phase_diagram_HC.png) | ![Pillar 4](figures/fig4_65536_rule_universe_cartography.png) |

---

## ディレクトリ構成

- [`paper/monograph_ja.md`](paper/monograph_ja.md) — 日本語研究モノグラフ全文
- `src/` — Rust 64bit 並列計算エンジン（`pillar1_still_lifes.rs`, `pillar2_ecosystem.rs`, `pillar3_phase_diagram.rs`, `pillar4_rule_universe.rs`）
- `scripts/` — Python 解析・作図スクリプト（`extract_special_still_lifes.py`, `analyze_and_plot.py`, `reproduce_all.ps1`）
- `data/` — 全実験の厳密 JSON データ（`pillar1_results.json` 〜 `pillar4_results.json`, `special_still_lifes.json`, `kinetic_synthesis.json`）
- `figures/` — 300 DPI 論文図版 4枚
