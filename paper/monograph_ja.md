# 摂動ライフゲームの厳密理論・反応速度論・65,536ルール宇宙の完全地図（11本柱統合モノグラフ）

> [!IMPORTANT]
> 本モノグラフは、**5つの厳密数学定理（定理1–5）**、**OEIS A019473 全1,082種（$N=4 \dots 14$）の1ビット・2ビット耐性センサス**、**17種の振動子・宇宙船の Winfree 位相リセット曲線 (PRC)**、**20,000スープ反応網と2体グライダー衝突断面積**、**$L=64 \dots 512$ 有限サイズスケーリング**、および **全 65,536 ルール宇宙の網羅的地図と異星人宇宙船・論理ゲート自動発見**を統合した原著研究報告です。引用文献の BibTeX データベースは [`references.bib`](references.bib) に収録しています。

---

## 1. 厳密数学定理（定理 1–4）と OEIS A019473 全1,082種センサス

Conway のライフゲーム（B3/S23）[Gardner, 1970] に微小確率のセル反転ノイズを加えた摂動系 [Vidūnas & Vaicekauskas, 2025] の極低ノイズ極限 $p \to 0^+$ を対象に、厳密静止物体データベース [OEIS A019473] に基づいて以下を定式化・証明した。

- **定理 1（$B0/B1$ 還元定理）**：$0 \in B$ または $1 \in B$ のルールでは有限静止物体・振動子は一切存在しない。ゆえに真空保存・パターン許容型 Life-like ルールの完全宇宙は $0, 1 \notin B$ の **$2^7 \times 2^9 = 65,536$ 個**に限定される。
- **定理 2・3（1ステップ削除・挿入自己修復の必要十分条件）**：任意の静止物体 $A$ に対し、1ステップ削除修復 $F(A \setminus \{x\}) = A$ および挿入修復 $F(A \cup \{y\}) = A$ の局所近傍次数条件を定式化。全1,082種（$N=4 \dots 14$）で定理2の不一致は **0件**。
- **定理 4（100%単一セル削除自己修復静止物体の一意性定理）**：有限静止物体 $A \subset \mathbb{Z}^2$ がすべての生セル削除を1ステップで修復できるのは、$A$ が互いに非干渉な $2\times 2$ `Block` の直和である場合のみ（厳密静止物体としては **$2\times 2$ Block ($N=4$) が唯一**）。辞書順最小セル $(0,0)$ 周りの局所制約探索（**`176,679` ノード全探索で反例 `0`、サイドハロ違反 `0`**）により厳密証明した。

### Pillar 5 の主要発見（$N=4 \dots 14$ 全1,082種 & $N \le 12$ 全223種 2ビット耐性）
1. **削除自己修復の $2/N$ 上限則**：$N \ge 8$ における単一セル削除修復率の上限 $\max_{|A|=N}(\text{rep1\_del}/N)$ は厳密に $2/N$ に従う（$N=8: 0.250$, $N=10: 0.200$, $N=12: 0.167$, $N=13: 0.154$, $N=14: 0.143$）。
2. **最小挿入修復・多ステップ修復**：1ステップ挿入修復の最小物体は **$N=10$**（`OO.OO / OO.O. / ...O. / ...OO`）、多ステップ動的修復の最小物体は **$N=9$ の `hat`**（$\tau=2$ で反転復元）。さらに $N=14$ で **2種の新規多ステップ修復物体**を発見した。
3. **2ビット同時誤り訂正の逆転現象**：`Boat`（$N=5$）は **1ビット自己修復率が 0% であるにもかかわらず、2ビット同時摂動の 8.66%（`20/231`）を修復**する（1削除＋1挿入のスワップ）。

![Pillar 1 Strict Still-Life Robustness](../figures/fig1_still_life_robustness.png)
![Pillar 5 N=4..14 and 2-Bit Fault Tolerance](../figures/fig5_n15_and_2bit_fault_tolerance.png)

---

## 2. Pillar 6：振動子・移動体の Winfree 位相リセット曲線 (PRC)

B3/S23 の全周期普遍性（omniperiodicity）[Brown et al., 2023] を背景に、生物時計の位相応答理論 [Winfree, 2001] をセル・オートマトンの周期解へ拡張し、検証済み 17 種の周期パターン（振動子 13 種 $P=2\dots 15$、宇宙船 4 種）の全位相 1 ビット摂動を評価：
- **`Quadpole` (P2)** は 7.25% の自己回復率を示し、うち **4.35% が非ゼロ位相シフト $\Delta \phi = 1$（180°時計リセット）** を引き起こす。`Mold` (P2) は 9.25% の総回復率（純粋 4.62%＋グライダー放出伴う支援回復 4.62%、平均緩和 $\tau = 226.5$ ステップ）を示す。
- **宇宙船の飛行中自己修復率はサイズとともに単調増加する**：`Glider` ($N=5$) **1.54%** $\to$ `LWSS` ($N=9$) **7.34%** $\to$ `MWSS` ($N=11$) **7.81%** $\to$ `HWSS` ($N=13$) **8.84%**。

![Pillar 6 Winfree Phase Resetting](../figures/fig6_winfree_phase_resetting.png)

---

## 3. Pillar 2・3・8：結合反応速度論と $L=64 \dots 512$ 有限サイズスケーリング

確率的ライフゲームの統計力学・相転移 [Schulman & Seiden, 1978]、自己組織化臨界性 (SOC) [Bak, Chen, & Creutz, 1989]、および摂動定常アッシュ分布・生命性指標 [Vidūnas & Vaicekauskas, 2025; McCrum & Kee, 2024] の枠組みを反応ネットワークとエントロピー–複雑性平面 [López-Ruiz, Mancini, & Calbet, 1995; Lamberti et al., 2004; Astore et al., 2026] へ統合した：

- **単分子暴走と2体グライダー衝突による逆転**：20,000 スープ（自然生成頻度は [Catagolue] と整合）から抽出した上位38種の単分子1ビット摂動網では、`beehive` が超臨界自己増幅（$M_{XX}=2.947, R_0^{\text{obj}}=7.474$、Perron–Frobenius 固有値 $\lambda_{\text{PF}}(0)=+90.81$）を示す。しかし上位25種の2体グライダー非弾性衝突断面積 $W_{\text{inel}}$ を組み込むと、`beehive` は衝突時 100% 破壊（自己生残 0%）される一方、`block` は 16.7% 生残するため、結合系（$\gamma=10$）では `block` (38.2%)・`blinker` (25.7%) 優位・`beehive` (20.8%) へ逆転し、$256\times 256$ トーラス実測値と整合する。
- **空間反応フットプリントの 49 倍格差**：1ビット摂動が掃引する平均反応面積 $A_{\text{react}}(X)$ は `block` が **24.62 セル**、`blinker` が **32.92 セル** であるのに対し、`beehive` は **1,202.37 セル** に達する。
- **多格子有限サイズスケーリング（$L=64, 128, 256, 512$）**：密度感受率 $\chi_\rho$ のピークは $L=64$ (`2.811`) $\to$ $L=512$ (`2.183` at $p_c \approx 7.42\times 10^{-3}$) と発散せず有限値に飽和し、2次元イジング型の相転移ではなく**滑らかなクロスオーバー転移**であることを実証した。$L=512$ の極低ノイズ極限（$p \le 1.5\times 10^{-6}$）では自然アッシュ密度プラトー $\rho^* \approx 0.0285$ に収束し、$p_{\text{opt}} \approx 1.35\times 10^{-2}$ で LMC 複雑性 $C_{\text{JS}}$ が確率共鳴極大（`0.27280`）をとる。

![Pillar 2 Reaction Network and Cross-Sections](../figures/fig2_reaction_network_and_cross_sections.png)
![Pillar 3 Perturbed Phase Diagram and HxC Trajectory](../figures/fig3_perturbed_phase_diagram_HC.png)
![Pillar 8 FSS and Nonlinear Kinetics](../figures/fig8_fss_and_nonlinear_kinetics.png)

---

## 4. Pillar 4・7：全 65,536 ルール宇宙の完全地図と異星人宇宙船・論理ゲート発見

古典的 Life-like ルール空間 [Gardner, 1970] の全容と複雑性・生命性指標 [McCrum & Kee, 2024] を 65,536 ルール規模で網羅定量化した。

- **宇宙の4相地図**：全 65,536 ルール（$0,1 \notin B$）を消滅（2,663）・アッシュ凝縮（18,184）・乱流（1,433）・爆発（43,256）に完全分類。非爆発的伝播（`prop > 0`, `huge < 0.25`）を持つルールは全宇宙でわずか **55 個**（コンウェイ族 `B3*/S23*` 16個＋異星人族 39個）、4次元パレート・フロンティアは **21 個（上位 0.032%）** であり、`B3/S23` は厳密にその上に位置する（不変6種コア保存 256 ルール中では第6位）。
- **新奇異星人宇宙船と衝突ゲート**：
  - **`B378/S134`**（異星人1位）：8セル直交 $c/4$ 宇宙船（`obo$obo$obo$bo$bo!`）、221振動子、90°反射器＋イーター2種＋対消滅ゲートを発見。
  - **`B3578/S12678`**・**`B358/S1267`**：各々 6セル直交 $c/3$ 宇宙船、P12振動子、イーター群を発見。
  - **`B38/S2378`**（全宇宙パレート1位）：`Glider + Block -> 2 Gliders`（残骸ゼロ）のグライダー乗算ゲートを発見。

![Pillar 4 65536-Rule Universe Cartography](../figures/fig4_65536_rule_universe_cartography.png)
![Pillar 7 Alien Spaceships and Collision Gates](../figures/fig7_alien_pareto_universes.png)

---

## 5. Pillar 9–11：2/N 上限突破・対称シード異星人論理ゲート・8ルール普遍性クラス

### 5.1 Pillar 9：定理 5（無限連結 100% 削除修復タイリング）と $N=15$ 上限突破
Elkies による無限平面上の静止物体最大密度問題 [Elkies, 1998] および有限静止物体列挙 [OEIS A019473] に対し、自己修復密度の上界を有限系と無限周期系で分離した：
- **定理 5（無限連結 100% 削除修復タイリングの存在）**：$4\times 6$ 周期のドミノ市松模様（`obobo$obobo$bobobo$bobobo!`）は、互いに孤立した $2\times 2$ ブロックを一切含まない単一モーア連結な無限平面パターンでありながら、**すべての生セル（12/12 = 100%）が 1 ステップで自身の削除を修復**する。これは定理 4 における「有限性」仮定が本質的であることを示す厳密構成反例である。さらに $5\times 5$ トーラスでは挿入修復密度 **150%（`15/10`）** を達成する。
- **$N=15$ における $2/N$ 上限突破**：$N=4 \dots 14$ で観測された $2/N$ 上限を破り、**$N=15$（`2ob2o$2obo$3bo$3bob2o$2b2ob2o!`）で `rep1_del = 4`（26.67%）** を達成する厳密静止物体を発見した（`long_ship` の $2/8 = 25.0\%$ を更新）。

![Pillar 9 Repair Density Bounds](../figures/fig9_repair_density_bounds.png)

### 5.2 Pillar 10：対称シードによる異星人宇宙船・論理ゲートの拡充
各ルール 36,000 個の対称シード探索により、**`B378/S134`** で **7 セル $c/4$ 宇宙船**（`bo$bo$$3o$$obo!`）・**14 セル $c/5$ 宇宙船**（`b3o$2obo$o$o$2obo$b3o!`）・**2 船 90° 偏向ゲート**、**`B3578/S12678`** と **`B358/S1267`** で各々 **9 セル $c/3$ 宇宙船**、**`B38/S2378`** で **15 個の多放出シード**・**ゼロ残骸グライダー乗算ゲート**を発見した。

![Pillar 10 Alien Engineering Gates](../figures/fig10_alien_engineering_gates.png)

### 5.3 Pillar 11：8 ルール $H \times C$ 普遍性クラスの確立
Jensen–Shannon 統計的複雑性 $C_{\text{JS}}$ [Lamberti et al., 2004] に基づく時空間 $H \times C$ 平面解析 [Astore et al., 2026] を摂動ルール群へ拡張し、代表 8 ルール（計 640 ラン）の $256\times 256$ トーラス掃引により、**コンウェイ族 5 ルールすべてが $H \times C$ 平面上で同一の普遍アーチ（$C_{\text{JS}} \approx 0.263 \sim 0.269$）に収束する**一方、異星人 `B3578/S12678` は $p_c = 4.83\times 10^{-3}$ で $\chi_\rho = 12.270$ の鋭い転移を示すことを実証した。

![Pillar 11 Perturbed Universality Class](../figures/fig11_perturbed_universality_HC.png)

---

## 6. 「黄金ルート」公開アセット（すべて検証・プッシュ済み）
- **Zenn 公開記事**: `https://zenn.dev/uk1s/articles/ae141d34cfe50b`
- **GitHub リポジトリ**: `https://github.com/uk1su/life-game-research`
- **ブラウザデモ (GitHub Pages)**: [`docs/index.html`](../docs/index.html)
- **独立検証ログ (57/57 RLE PASS)**: [`VERIFICATION_LOG.md`](../VERIFICATION_LOG.md)
- **投稿・公開用パッケージ**: [`conwaylife_forum_post.md`](../publications/conwaylife_forum_post.md), [`reddit_showcase.md`](../publications/reddit_showcase.md), [`zenn_article_ja.md`](../publications/zenn_article_ja.md), [`zenn_part2_ja.md`](../publications/zenn_part2_ja.md), [`ipsj_abstract_ja.md`](../publications/ipsj_abstract_ja.md), [`.zenodo.json`](../.zenodo.json), [`references.bib`](references.bib)

---

## 7. 参考文献 (References)

1. **[Gardner, 1970]** M. Gardner, "Mathematical Games: The Fantastic Combinations of John Conway's New Solitaire Game 'Life'", *Scientific American*, Vol. 223, No. 4, pp. 120–123, Oct. 1970.
2. **[Schulman & Seiden, 1978]** L. S. Schulman and P. E. Seiden, "Statistical mechanics of a dynamical system based on Conway's game of Life", *Journal of Statistical Physics*, Vol. 19, pp. 293–314, 1978.
3. **[Bak, Chen, & Creutz, 1989]** P. Bak, K. Chen, and M. Creutz, "Self-organized criticality in the 'Game of Life'", *Nature*, Vol. 342, pp. 780–782, 1989.
4. **[López-Ruiz, Mancini, & Calbet, 1995]** R. López-Ruiz, H. L. Mancini, and X. Calbet, "A statistical measure of complexity", *Physics Letters A*, Vol. 209, No. 5–6, pp. 321–326, 1995. DOI: `10.1016/0375-9601(95)00867-5`.
5. **[Elkies, 1998]** N. D. Elkies, "The Still-Life Density Problem and Its Generalizations", in *Voronoi's Impact on Modern Science, Book I*, 1998. `arXiv:math/9905194`.
6. **[Winfree, 2001]** A. T. Winfree, *The Geometry of Biological Time*, 2nd ed., Springer, New York, 2001. DOI: `10.1007/978-1-4757-3484-3`.
7. **[Lamberti et al., 2004]** P. W. Lamberti, M. T. Martin, A. Plastino, and O. A. Rosso, "Intensive entropic non-triviality measure", *Physica A*, Vol. 334, No. 1–2, pp. 119–131, 2004. DOI: `10.1016/j.physa.2003.11.005`.
8. **[Brown et al., 2023]** N. Brown, C. Cheng, T. Jacobi, M. Karpovich, M. Merzenich, D. Raucci, and M. Riley, "Conway's Game of Life is Omniperiodic", `arXiv:2312.02799`, 2023.
9. **[McCrum & Kee, 2024]** J. McCrum and T. P. Kee, "Conway's Game of Life as an Analogue to a Habitable World: Livingness beyond the Biological", *Proceedings of IAU Symposium 387*, Cambridge University Press, `arXiv:2410.22389`, 2024.
10. **[Vidūnas & Vaicekauskas, 2025]** R. Vidūnas and A. Vaicekauskas, "Conway's game Life perturbed", `arXiv:2503.19869`, 2025.
11. **[Astore et al., 2026]** L. M. Astore, A. C. Frery, P. C. de Lima e Silva, and F. G. Guimarães, "Spatiotemporal Dynamics of Conway's Game of Life in the Entropy–Complexity Plane", `arXiv:2610.31708`, 2026.
12. **[OEIS A019473]** R. Munafo et al., "Number of stable n-celled patterns ('still lifes') in Conway's Game of Life", The On-Line Encyclopedia of Integer Sequences, https://oeis.org/A019473.
13. **[Catagolue]** A. P. Goucher, "Catagolue: An online database of objects in Conway's Game of Life and similar cellular automata", https://catagolue.hatsya.com/.
