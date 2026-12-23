# 確率的摂動を受けるライフゲームの厳密自己修復限界・反応速度論・65,536ルール宇宙地図

**著者**: uk1su（個人研究）  
**リポジトリ**: https://github.com/uk1su/life-game-research  

## 概要（2ページ研究会予稿構成案）

### 1. 研究背景と目的
Conway のライフゲーム（B3/S23）[1] に微小確率 $p$ のセル反転ノイズを導入した確率的ライフゲームの統計力学 [2, 3] において、近年の摂動アッシュ分布解析（Vidūnas & Vaicekauskas, 2025）[10]、生命性指標（McCrum & Kee, 2024）[9]、およびエントロピー–複雑性平面解析（Astore et al., 2026）[11] は、非平衡定常ダイナミクスの解明に注目している。本研究では、無限平面 $\mathbb{Z}^2$ の極低ノイズ極限 $p \to 0^+$ から有限サイズ格子 $L \in \{64, 128, 256, 512\}$、さらには真空保存型 outer-totalistic ルール全宇宙（65,536種）までを統一的に解析する。

### 2. 主な理論・計算結果
1. **厳密自己修復定理と OEIS A019473 全1,082種（$N=4 \dots 14$）センサス**：
   - 定理1（$B0/B1$ 還元定理）によりパターン許容宇宙を 65,536 ルールに限定。
   - 定理2・3・4により、100%単一セル削除修復を持つ有限厳密静止物体 [12] が `Block`（$N=4$）に限られることを証明（`176,679`ノード、反例 `0`）。一方、定理5として無限平面上では $4\times 6$ 周期ドミノ市松模様が連結なまま 100% 削除修復を達成し、Elkies の最大密度問題 [5] と対をなす自己修復密度の上界分離を示した。また $N=15$ において $2/N$ 上限を破る `rep1_del=4`（26.67%）静止物体を発見し、全223種（$N \le 12$）の2ビット同時摂動解析により `Boat`（$N=5$）の 0% (1-bit) $\to$ 8.66% (2-bit swap) 逆転現象を発見した。
2. **振動子・移動体の Winfree 位相リセット曲線 (PRC)**：
   - 全周期普遍性 [8] を持つ振動子群に生物時計の位相応答理論 [6] を適用し、`Quadpole`（P2）等で $\Delta\phi = 1$ の位相リセットを検出し、宇宙船の飛行中自己修復率がサイズとともに単調増加（`Glider` 1.54% $\to$ `HWSS` 8.84%）することを確認。
3. **結合反応速度論と $L=512$ 有限サイズスケーリング**：
   - 自然スープ頻度 [13] に基づく単分子摂動では `beehive` が超臨界増殖（$M_{XX}=2.947$）するが、2体グライダー非弾性衝突断面積（`beehive` 自己生残 0% vs `block` 16.7%）および巨大反応フットプリント（`beehive` $1,202$ セル vs `block` $24.6$ セル）の組込みにより定常優位種が反転。
   - $L=64 \dots 512$ の $\chi_\rho$ が発散せず飽和する滑らかなクロスオーバー転移と、Jensen–Shannon 複雑性 $C_{\text{JS}}$ [4, 7, 11] の $p_{\text{opt}} \approx 1.35\times 10^{-2}$ における確率共鳴極大を観測。
4. **全65,536ルール宇宙と 8ルール $H \times C$ 普遍性クラス**：
   - B3/S23 は4次元パレート最適 21 ルール（上位0.032%）に属し、不変6種コア保存 256 ルール中第6位。さらに `B378/S134` 等で新奇宇宙船（7セル $c/4$, 14セル $c/5$）と 90°偏向ゲートを自動発見した。代表8ルール比較では、コンウェイ族5ルールすべてが $H \times C$ 平面上で共通の普遍アーチ（$C_{\text{JS}}\approx 0.265$）に収束することを実証した。

### 参考文献
1. M. Gardner, "Mathematical Games: The Fantastic Combinations of John Conway's New Solitaire Game 'Life'", *Scientific American*, Vol. 223, No. 4, pp. 120–123, 1970.
2. L. S. Schulman and P. E. Seiden, "Statistical mechanics of a dynamical system based on Conway's game of Life", *J. Stat. Phys.*, Vol. 19, pp. 293–314, 1978.
3. P. Bak, K. Chen, and M. Creutz, "Self-organized criticality in the 'Game of Life'", *Nature*, Vol. 342, pp. 780–782, 1989.
4. R. López-Ruiz, H. L. Mancini, and X. Calbet, "A statistical measure of complexity", *Physics Letters A*, Vol. 209, No. 5–6, pp. 321–326, 1995. DOI: `10.1016/0375-9601(95)00867-5`.
5. N. D. Elkies, "The Still-Life Density Problem and Its Generalizations", *Voronoi's Impact on Modern Science, Book I*, 1998. `arXiv:math/9905194`.
6. A. T. Winfree, *The Geometry of Biological Time*, 2nd ed., Springer, 2001. DOI: `10.1007/978-1-4757-3484-3`.
7. P. W. Lamberti, M. T. Martin, A. Plastino, and O. A. Rosso, "Intensive entropic non-triviality measure", *Physica A*, Vol. 334, No. 1–2, pp. 119–131, 2004. DOI: `10.1016/j.physa.2003.11.005`.
8. N. Brown et al., "Conway's Game of Life is Omniperiodic", `arXiv:2312.02799`, 2023.
9. J. McCrum and T. P. Kee, "Conway's Game of Life as an Analogue to a Habitable World: Livingness beyond the Biological", *Proc. IAU Symp. 387*, `arXiv:2410.22389`, 2024.
10. R. Vidūnas and A. Vaicekauskas, "Conway's game Life perturbed", `arXiv:2503.19869`, 2025.
11. L. M. Astore, A. C. Frery, P. C. de Lima e Silva, and F. G. Guimarães, "Spatiotemporal Dynamics of Conway's Game of Life in the Entropy–Complexity Plane", `arXiv:2610.31708`, 2026.
12. R. Munafo et al., OEIS Sequence A019473 ("still lifes" in Conway's Game of Life), https://oeis.org/A019473.
13. A. P. Goucher, Catagolue, https://catagolue.hatsya.com/.
