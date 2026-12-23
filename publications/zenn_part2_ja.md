# 続編：2/N自己修復限界の突破・異星人宇宙船と偏向ゲート・8ルール普遍性クラス（Zenn Part 2 記事案）

前回の記事（[Rust 16並列で「ノイズ入りライフゲーム」と全65,536ルール宇宙を網羅解析して見つけたこと](https://zenn.dev/uk1s/articles/ae141d34cfe50b)）に続き、**Pillar 9〜11** として3つの大きな追加成果を得ました。

- **GitHub リポジトリ**: https://github.com/uk1su/life-game-research
- **ブラウザデモ**: https://uk1su.github.io/life-game-research/
- **自動検証ログ (57/57 RLE PASS)**: https://github.com/uk1su/life-game-research/blob/main/VERIFICATION_LOG.md

---

## 1. 「2/N の壁」を破る N=15 静止物体と、無限平面上の 100% 自己修復タイリング（定理 5）

$N=4 \dots 14$ の全1,082種（[OEIS A019473]）では単一セル削除修復の上限が $2/N$（最大2セル）に抑えられていましたが、$N \ge 15$ を探索した結果、**$N=15$ で初めて `rep1_del = 4`（26.67%）を達成する厳密静止物体**を発見しました（`long_ship` の $2/8=25.0\%$ も更新）。

```text
x = 7, y = 5, rule = B3/S23
2ob2o$2obo$3bo$3bob2o$2b2ob2o!
```

さらに、Elkies (1998) の無限平面静止物体密度問題と対応する周期タイリングを全探索したところ、**$4 \times 6$ 周期のドミノ市松模様（`obobo$obobo$bobobo$bobobo!`）は連結な単一無限島でありながら、すべての生セル（12/12 = 100%）が1ステップで削除修復する**ことを証明しました（定理4の「有限性」仮定が不可欠であることの厳密反例＝定理5）。

![Pillar 9](https://raw.githubusercontent.com/uk1su/life-game-research/main/figures/fig9_repair_density_bounds.png)

---

## 2. 対称シード探索による異星人宇宙船（7セル c/4, 14セル c/5）と 90°偏向ゲート

`B378/S134` などの非コンウェイルールに対し各36,000個の対称シードを走らせた結果、**7セル $c/4$ 宇宙船**（`bo$bo$$3o$$obo!`）、**14セル $c/5$ 対称宇宙船**（`b3o$2obo$o$o$2obo$b3o!`）、さらに**2機の宇宙船が衝突して90°向きを変える論理ゲート**を自動発見しました。

![B378/S134 2船90度偏向ゲート](https://raw.githubusercontent.com/uk1su/life-game-research/main/figures/animations/anim6_alien_logic_gates.gif)

---

## 3. 8つの代表ルールで描く「確率的セルオートマトンの普遍性クラス」

$256\times 256$ トーラス上で代表8ルールの $H \times C$ 軌道（Lamberti et al., 2004; Astore et al., 2026）を比較したところ、**コンウェイ族5ルールすべてが $H \times C$ 平面上で同一の普遍アーチ（極大値 $C_{\text{JS}} \approx 0.263 \sim 0.269$）に収束する**一方、異星人ルール `B3578/S12678` は $p_c \approx 4.83\times 10^{-3}$ で $\chi_\rho = 12.27$ という極めて鋭い相転移を示すことを明らかにしました。

![Pillar 11](https://raw.githubusercontent.com/uk1su/life-game-research/main/figures/fig11_perturbed_universality_HC.png)

---

## 参考文献

1. **N. D. Elkies** (1998), *"The Still-Life Density Problem and Its Generalizations"*, *Voronoi's Impact on Modern Science, Book I*, `arXiv:math/9905194`.
2. **P. W. Lamberti, M. T. Martin, A. Plastino, & O. A. Rosso** (2004), *"Intensive entropic non-triviality measure"*, *Physica A*, 334(1–2), 119–131. DOI: `10.1016/j.physa.2003.11.005`.
3. **R. Vidūnas & A. Vaicekauskas** (2025), *"Conway's game Life perturbed"*, `arXiv:2503.19869`.
4. **L. M. Astore, A. C. Frery, P. C. de Lima e Silva, & F. G. Guimarães** (2026), *"Spatiotemporal Dynamics of Conway's Game of Life in the Entropy–Complexity Plane"*, `arXiv:2610.31708`.
5. **OEIS A019473** (R. Munafo et al.): [Number of stable n-celled patterns ("still lifes") in Conway's Game of Life](https://oeis.org/A019473).
