use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

// ============================================================================
// PART A: 64x64 OPEN-BOUNDARY BITBOARD ENGINE FOR ALL 65,536 (0,1 not in B) RULES
// ============================================================================

#[inline]
fn step_bs_64(cur: &[u64; 64], nxt: &mut [u64; 64], b_mask: u16, s_mask: u16) {
    let mut row_h0 = [0u64; 64];
    let mut row_h1 = [0u64; 64];
    for r in 0..64 {
        let w = cur[r];
        let left = w >> 1;
        let right = w << 1;
        let s0 = left ^ right;
        let c0 = left & right;
        row_h0[r] = s0 ^ w;
        row_h1[r] = c0 | (s0 & w);
    }
    for r in 0..64 {
        let w = cur[r];
        let left = w >> 1;
        let right = w << 1;
        let a0 = if r > 0 { row_h0[r - 1] } else { 0 };
        let a1 = if r > 0 { row_h1[r - 1] } else { 0 };
        let b0 = left ^ right;
        let b1 = left & right;
        let c0 = if r < 63 { row_h0[r + 1] } else { 0 };
        let c1 = if r < 63 { row_h1[r + 1] } else { 0 };

        // 3-row sum of (a1,a0) + (b1,b0) + (c1,c0) -> exact 4-bit count (bit3, bit2, bit1, bit0)
        let bit0 = a0 ^ b0 ^ c0;
        let carry0 = (a0 & b0) | (a0 & c0) | (b0 & c0);

        let t0 = a1 ^ b1;
        let g0 = a1 & b1;
        let t1 = c1 ^ carry0;
        let g1 = c1 & carry0;
        let bit1 = t0 ^ t1;
        let carry1_a = g0;
        let carry1_b = g1;
        let carry1_c = t0 & t1;

        let bit2 = carry1_a ^ carry1_b ^ carry1_c;
        let bit3 = (carry1_a & carry1_b) | (carry1_a & carry1_c) | (carry1_b & carry1_c);

        let nb3 = !bit3;
        let nb2 = !bit2;
        let nb1 = !bit1;
        let nb0 = !bit0;

        let eq = [
            nb3 & nb2 & nb1 & nb0,
            nb3 & nb2 & nb1 & bit0,
            nb3 & nb2 & bit1 & nb0,
            nb3 & nb2 & bit1 & bit0,
            nb3 & bit2 & nb1 & nb0,
            nb3 & bit2 & nb1 & bit0,
            nb3 & bit2 & bit1 & nb0,
            nb3 & bit2 & bit1 & bit0,
            bit3,
        ];

        let mut bh = 0u64;
        let mut sh = 0u64;
        for k in 0..9 {
            if (b_mask >> k) & 1 != 0 { bh |= eq[k]; }
            if (s_mask >> k) & 1 != 0 { sh |= eq[k]; }
        }
        nxt[r] = (w & sh) | (!w & bh);
    }
}

#[inline]
fn pop_64(b: &[u64; 64]) -> usize {
    b.iter().map(|w| w.count_ones() as usize).sum()
}

#[inline]
fn border_pop_64(b: &[u64; 64]) -> usize {
    let mut c = (b[0].count_ones() + b[1].count_ones() + b[62].count_ones() + b[63].count_ones()) as usize;
    let side_mask: u64 = 0b11 | (0b11u64 << 62);
    for r in 2..62 {
        c += (b[r] & side_mask).count_ones() as usize;
    }
    c
}

#[inline]
fn hash_64(b: &[u64; 64]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &w in b {
        h ^= w;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn make_standard_soups() -> [[u64; 64]; 8] {
    let mut soups = [[0u64; 64]; 8];
    for s in 0..8 {
        let mut rng = (s as u64 + 1) * 0x9e3779b97f4a7c15;
        for r in 25..39 {
            let mut w = 0u64;
            for c in 25..39 {
                if (splitmix64(&mut rng) & 7) < 3 {
                    w |= 1u64 << c;
                }
            }
            soups[s][r] = w;
        }
    }
    soups
}

fn count_clusters_64(b: &[u64; 64]) -> usize {
    let mut vis = [0u64; 64];
    let mut clusters = 0usize;
    let mut q = VecDeque::new();
    for r in 0..64 {
        let mut w = b[r] & !vis[r];
        while w != 0 {
            let c = w.trailing_zeros() as usize;
            clusters += 1;
            vis[r] |= 1u64 << c;
            q.push_back((r, c));
            while let Some((cr, cc)) = q.pop_front() {
                for dr in -2isize..=2 {
                    let nr = cr as isize + dr;
                    if nr < 0 || nr >= 64 { continue; }
                    let nur = nr as usize;
                    for dc in -2isize..=2 {
                        let nc = cc as isize + dc;
                        if nc < 0 || nc >= 64 { continue; }
                        let nuc = nc as usize;
                        if ((b[nur] >> nuc) & 1) != 0 && ((vis[nur] >> nuc) & 1) == 0 {
                            vis[nur] |= 1u64 << nuc;
                            q.push_back((nur, nuc));
                        }
                    }
                }
            }
            w = b[r] & !vis[r];
        }
    }
    clusters
}

fn bbox_64(b: &[u64; 64]) -> (usize, usize, usize, usize) {
    let mut rmin = 64; let mut rmax = 0;
    let mut cmin = 64; let mut cmax = 0;
    for r in 0..64 {
        let w = b[r];
        if w != 0 {
            rmin = rmin.min(r);
            rmax = rmax.max(r);
            cmin = cmin.min(w.trailing_zeros() as usize);
            cmax = cmax.max(63 - w.leading_zeros() as usize);
        }
    }
    (rmin, cmin, rmax, cmax)
}

fn mask_to_str(prefix: char, mask: u16) -> String {
    let mut s = String::new();
    s.push(prefix);
    for k in 0..=8 {
        if (mask >> k) & 1 != 0 {
            s.push((b'0' + k as u8) as char);
        }
    }
    s
}

#[derive(Clone)]
struct RuleResult {
    b_idx: usize,
    s_idx: usize,
    phase: u8, // 0=extinct, 1=ash_condensing, 2=turbulent, 3=explosive
    n_ash_soups: u8,
    n_flips_eval: usize,
    h_out: f64,
    mean_tau: f64,
    p_crit_tail: f64,
    p_homeo: f64,
    p_ext: f64,
    p_mut: f64,
    p_huge: f64,
    p_prop: f64,
}

fn evaluate_rule_64(b_idx: usize, s_idx: usize, soups: &[[u64; 64]; 8]) -> RuleResult {
    let b_mask = (b_idx as u16) << 2;
    let s_mask = s_idx as u16;

    let mut settled_boards: Vec<([u64; 64], usize, usize)> = Vec::new();
    let mut n_extinct = 0usize;
    let mut n_explosive = 0usize;

    let mut b1 = [0u64; 64];
    let mut b2 = [0u64; 64];

    for s in 0..8 {
        b1 = soups[s];
        let mut ring = [0u64; 13];
        let mut settled = false;
        let mut exploded = false;
        for t in 0..240 {
            ring[t % 13] = hash_64(&b1);
            step_bs_64(&b1, &mut b2, b_mask, s_mask);
            b1 = b2;
            if t >= 12 {
                let h = hash_64(&b1);
                let mut period = 0usize;
                for p in 1..=12 {
                    if ring[(t + 1 + 13 - p) % 13] == h {
                        period = p;
                        break;
                    }
                }
                if period > 0 {
                    let pop = pop_64(&b1);
                    if pop == 0 {
                        n_extinct += 1;
                    } else if pop <= 200 && border_pop_64(&b1) == 0 {
                        settled_boards.push((b1, period, pop));
                    } else {
                        n_explosive += 1;
                    }
                    settled = true;
                    break;
                }
            }
            if t % 20 == 19 {
                let pop = pop_64(&b1);
                if pop == 0 {
                    n_extinct += 1;
                    settled = true;
                    break;
                }
                if pop > 1000 || border_pop_64(&b1) > 24 {
                    n_explosive += 1;
                    exploded = true;
                    break;
                }
            }
        }
        if !settled && !exploded {
            let pop = pop_64(&b1);
            if pop > 900 || border_pop_64(&b1) > 20 {
                n_explosive += 1;
            }
        }
    }

    let n_ash = settled_boards.len();
    let phase = if n_ash >= 2 {
        1u8
    } else if n_explosive >= 4 {
        3u8
    } else if n_extinct >= 6 {
        0u8
    } else {
        2u8
    };

    if phase != 1 {
        return RuleResult {
            b_idx, s_idx, phase, n_ash_soups: n_ash as u8,
            n_flips_eval: 0, h_out: 0.0, mean_tau: 0.0, p_crit_tail: 0.0,
            p_homeo: 0.0, p_ext: 0.0, p_mut: 0.0, p_huge: 0.0, p_prop: 0.0,
        };
    }

    // Phase 2: Collect up to 48 stratified non-trivial 1-bit halo flips across settled ashes
    let mut flip_tasks: Vec<([u64; 64], usize, usize, (usize, usize, usize, usize))> = Vec::new();
    let max_flips = 48usize;
    let per_board = (max_flips / n_ash).max(6);

    for (bi, &(ref sb, orig_p, orig_pop)) in settled_boards.iter().enumerate() {
        if flip_tasks.len() >= max_flips { break; }
        let (rmin, cmin, rmax, cmax) = bbox_64(sb);
        // Only use interior ashes with plenty of margin
        if rmin < 14 || rmax > 49 || cmin < 14 || cmax > 49 { continue; }
        let mut base_nxt = [0u64; 64];
        step_bs_64(sb, &mut base_nxt, b_mask, s_mask);

        // Collect all d_inf <= 2 non-noop flips
        let mut candidates = Vec::new();
        for r in (rmin - 2)..=(rmax + 2) {
            for c in (cmin - 2)..=(cmax + 2) {
                let mut pert = *sb;
                pert[r] ^= 1u64 << c;
                let mut p_nxt = [0u64; 64];
                step_bs_64(&pert, &mut p_nxt, b_mask, s_mask);
                // Check if d_inf=2 dead flip no-op
                let mut d1 = false;
                for dr in -1isize..=1 {
                    for dc in -1isize..=1 {
                        if ((sb[(r as isize + dr) as usize] >> ((c as isize + dc) as usize)) & 1) != 0 {
                            d1 = true; break;
                        }
                    }
                    if d1 { break; }
                }
                if !d1 && p_nxt == base_nxt { continue; }
                candidates.push(pert);
            }
        }
        if candidates.is_empty() { continue; }
        let stride = (candidates.len() / per_board).max(1);
        for (k, cand) in candidates.into_iter().step_by(stride).enumerate() {
            if k >= per_board || flip_tasks.len() >= max_flips { break; }
            flip_tasks.push((cand, orig_p, orig_pop, (rmin, cmin, rmax, cmax)));
        }
        let _ = bi;
    }

    if flip_tasks.is_empty() {
        return RuleResult {
            b_idx, s_idx, phase, n_ash_soups: n_ash as u8,
            n_flips_eval: 0, h_out: 0.0, mean_tau: 0.0, p_crit_tail: 0.0,
            p_homeo: 0.0, p_ext: 0.0, p_mut: 0.0, p_huge: 0.0, p_prop: 0.0,
        };
    }

    let n_eval = flip_tasks.len();
    let mut sig_counts: HashMap<u32, usize> = HashMap::new();
    let mut cnt_homeo = 0usize;
    let mut cnt_ext = 0usize;
    let mut cnt_huge = 0usize;
    let mut cnt_mut = 0usize;
    let mut cnt_prop = 0usize;
    let mut cnt_crit_tail = 0usize;
    let mut tau_sum = 0usize;
    let mut tau_bounded = 0usize;

    for (init_b, orig_p, orig_pop, (rmin, cmin, rmax, cmax)) in flip_tasks {
        let mut cur = init_b;
        let mut nxt = [0u64; 64];
        let mut ring = [0u64; 13];
        let mut final_sig = 0u32;
        let mut is_bounded = false;
        let mut tau = 250usize;
        let mut propagated = false;

        for t in 0..250 {
            ring[t % 13] = hash_64(&cur);
            step_bs_64(&cur, &mut nxt, b_mask, s_mask);
            cur = nxt;

            if !propagated && t % 5 == 0 {
                let (cr0, cc0, cr1, cc1) = bbox_64(&cur);
                if cr0 <= rmin.saturating_sub(12) || cr1 >= (rmax + 12).min(63)
                    || cc0 <= cmin.saturating_sub(12) || cc1 >= (cmax + 12).min(63)
                {
                    if pop_64(&cur) <= 250 {
                        propagated = true;
                    }
                }
            }

            if t >= 1 {
                let h = hash_64(&cur);
                let mut period = 0usize;
                for p in 1..=12.min(t) {
                    if ring[(t + 1 + 13 - p) % 13] == h {
                        period = p;
                        break;
                    }
                }
                if period > 0 {
                    tau = t + 1 - period;
                    let pop = pop_64(&cur);
                    if pop == 0 {
                        cnt_ext += 1;
                        final_sig = 1;
                    } else if pop > 300 || border_pop_64(&cur) > 12 {
                        cnt_huge += 1;
                        final_sig = 2;
                    } else {
                        is_bounded = true;
                        let n_cl = count_clusters_64(&cur);
                        if n_cl == 1 && pop == orig_pop && period == orig_p {
                            cnt_homeo += 1;
                            final_sig = 3;
                        } else {
                            cnt_mut += 1;
                            final_sig = 1000 + ((period as u32) << 16) + ((pop as u32) << 6) + (n_cl as u32);
                        }
                    }
                    break;
                }
            }

            if t % 15 == 14 && pop_64(&cur) > 900 {
                cnt_huge += 1;
                final_sig = 2;
                tau = t;
                break;
            }
        }

        if final_sig == 0 {
            // Unsettled at T=250
            let pop = pop_64(&cur);
            if pop > 350 || border_pop_64(&cur) > 12 {
                cnt_huge += 1;
                final_sig = 2;
            } else {
                cnt_mut += 1;
                final_sig = 999;
                is_bounded = true;
                tau = 250;
            }
        }

        if is_bounded {
            tau_sum += tau;
            tau_bounded += 1;
            if tau >= 40 && tau < 250 {
                cnt_crit_tail += 1;
            }
            if propagated {
                cnt_prop += 1;
            }
        }
        *sig_counts.entry(final_sig).or_insert(0) += 1;
    }

    let mut h_out = 0.0;
    for &c in sig_counts.values() {
        let p = (c as f64) / (n_eval as f64);
        if p > 0.0 { h_out -= p * p.log2(); }
    }

    RuleResult {
        b_idx, s_idx, phase, n_ash_soups: n_ash as u8, n_flips_eval: n_eval,
        h_out,
        mean_tau: if tau_bounded > 0 { (tau_sum as f64) / (tau_bounded as f64) } else { 0.0 },
        p_crit_tail: (cnt_crit_tail as f64) / (n_eval as f64),
        p_homeo: (cnt_homeo as f64) / (n_eval as f64),
        p_ext: (cnt_ext as f64) / (n_eval as f64),
        p_mut: (cnt_mut as f64) / (n_eval as f64),
        p_huge: (cnt_huge as f64) / (n_eval as f64),
        p_prop: (cnt_prop as f64) / (n_eval as f64),
    }
}

// ============================================================================
// PART B: EXACT INFINITE-PLANE SPARSE CENSUS ACROSS ALL 512 INVARIANT RULES
// B = {3} U B_{678}, S = {2,3} U S_{0,4,5,6,7,8}
// ============================================================================

type Cell = (i16, i16);

fn d4_canonical(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mut best: Option<Vec<Cell>> = None;
    for flip in [false, true] {
        for rot in 0..4 {
            let mut tr: Vec<Cell> = cells.iter().map(|&(mut r, mut c)| {
                if flip { c = -c; }
                for _ in 0..rot { let nr = c; c = -r; r = nr; }
                (r, c)
            }).collect();
            let mr = tr.iter().map(|&(r, _)| r).min().unwrap();
            let mc = tr.iter().map(|&(_, c)| c).min().unwrap();
            for p in &mut tr { p.0 -= mr; p.1 -= mc; }
            tr.sort_unstable();
            if best.as_ref().map_or(true, |b| &tr < b) { best = Some(tr); }
        }
    }
    best.unwrap()
}

fn norm_cells(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mr = cells.iter().map(|&(r, _)| r).min().unwrap();
    let mc = cells.iter().map(|&(_, c)| c).min().unwrap();
    let mut v: Vec<Cell> = cells.iter().map(|&(r, c)| (r - mr, c - mc)).collect();
    v.sort_unstable();
    v
}

fn step_sparse_bs(cells: &[Cell], b_mask: u16, s_mask: u16) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mut counts: HashMap<Cell, u8> = HashMap::with_capacity(cells.len() * 5);
    let mut live: HashSet<Cell> = HashSet::with_capacity(cells.len());
    for &(r, c) in cells {
        live.insert((r, c));
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr != 0 || dc != 0 { *counts.entry((r + dr, c + dc)).or_insert(0) += 1; }
            }
        }
    }
    let mut nxt = Vec::with_capacity(cells.len() + 8);
    for &p in &live {
        let cnt = counts.get(&p).copied().unwrap_or(0);
        if (s_mask >> cnt) & 1 != 0 { nxt.push(p); }
    }
    for (p, cnt) in counts {
        if !live.contains(&p) && ((b_mask >> cnt) & 1 != 0) {
            nxt.push(p);
        }
    }
    nxt.sort_unstable();
    nxt
}

fn split_components_sparse(cells: &[Cell], gap: i16) -> Vec<Vec<Cell>> {
    let mut remaining: HashSet<Cell> = cells.iter().copied().collect();
    let mut comps = Vec::new();
    let mut q = VecDeque::new();
    while let Some(&start) = remaining.iter().next() {
        remaining.remove(&start);
        q.push_back(start);
        let mut comp = vec![start];
        while let Some((r, c)) = q.pop_front() {
            for dr in -gap..=gap {
                for dc in -gap..=gap {
                    let nb = (r + dr, c + dc);
                    if remaining.remove(&nb) {
                        comp.push(nb);
                        q.push_back(nb);
                    }
                }
            }
        }
        comp.sort_unstable();
        comps.push(comp);
    }
    comps
}

fn component_period(cells: &[Cell], b_mask: u16, s_mask: u16, max_p: usize) -> Option<usize> {
    let mut seen: HashMap<Vec<Cell>, usize> = HashMap::new();
    let mut cur = cells.to_vec();
    for t in 0..=max_p {
        if cur.is_empty() { return Some(0); }
        let nc = norm_cells(&cur);
        if let Some(&t0) = seen.get(&nc) { return Some(t - t0); }
        seen.insert(nc, t);
        cur = step_sparse_bs(&cur, b_mask, s_mask);
    }
    None
}

fn verify_non_interacting_bs(joint: &[Cell], comps: &[Vec<Cell>], b_mask: u16, s_mask: u16, steps: usize) -> bool {
    let mut jc = joint.to_vec();
    let mut cs: Vec<Vec<Cell>> = comps.to_vec();
    for _ in 0..steps {
        jc = step_sparse_bs(&jc, b_mask, s_mask);
        let mut u = Vec::new();
        for c in &mut cs {
            *c = step_sparse_bs(c, b_mask, s_mask);
            u.extend_from_slice(c);
        }
        u.sort_unstable();
        u.dedup();
        if u != jc { return false; }
    }
    true
}

fn eval_invariant_submanifold_rule(b_mask: u16, s_mask: u16) -> (f64, f64, f64, f64, f64, f64) {
    // 6 shared objects: block, beehive, loaf, boat, tub, blinker (2 phases)
    let core: Vec<(&str, Vec<Vec<Cell>>)> = vec![
        ("block", vec![vec![(0,0),(0,1),(1,0),(1,1)]]),
        ("beehive", vec![vec![(0,1),(0,2),(1,0),(1,3),(2,1),(2,2)]]),
        ("loaf", vec![vec![(0,1),(0,2),(1,0),(1,3),(2,1),(2,3),(3,2)]]),
        ("boat", vec![vec![(0,0),(0,1),(1,0),(1,2),(2,1)]]),
        ("tub", vec![vec![(0,1),(1,0),(1,2),(2,1)]]),
        ("blinker", vec![vec![(0,0),(0,1),(0,2)], vec![(0,0),(1,0),(2,0)]]),
    ];

    let mut h_sum = 0.0;
    let mut ph_sum = 0.0;
    let mut pe_sum = 0.0;
    let mut pmut_sum = 0.0;
    let mut phug_sum = 0.0;
    let mut tau_sum = 0.0;

    for (_nm, phases) in &core {
        let p_len = phases.len() as f64;
        let orig_canon = d4_canonical(&phases[0]);
        let mut sigs: HashMap<String, f64> = HashMap::new();
        let mut n_eff = 0.0;
        let mut rh = 0.0; let mut re = 0.0; let mut rmut = 0.0; let mut rhug = 0.0;
        let mut t_s = 0.0;

        for ph in phases {
            let live: HashSet<Cell> = ph.iter().copied().collect();
            let mut supp: HashSet<Cell> = HashSet::new();
            for &(r, c) in ph {
                for dr in -2..=2 {
                    for dc in -2..=2 {
                        supp.insert((r + dr, c + dc));
                    }
                }
            }
            let base_next = step_sparse_bs(ph, b_mask, s_mask);
            for cell in supp {
                let is_del = live.contains(&cell);
                let pert: Vec<Cell> = if is_del {
                    ph.iter().copied().filter(|&p| p != cell).collect()
                } else {
                    let mut d1 = false;
                    for dr in -1..=1 {
                        for dc in -1..=1 {
                            if live.contains(&(cell.0 + dr, cell.1 + dc)) { d1 = true; break; }
                        }
                        if d1 { break; }
                    }
                    let mut v = ph.clone();
                    v.push(cell);
                    v.sort_unstable();
                    if !d1 && step_sparse_bs(&v, b_mask, s_mask) == base_next { continue; }
                    v
                };

                n_eff += 1.0 / p_len;
                let mut seen: HashMap<Vec<Cell>, usize> = HashMap::new();
                let mut cur = pert;
                let mut done = false;
                for t in 0..=450 {
                    if cur.is_empty() {
                        re += 1.0 / p_len;
                        *sigs.entry("empty".to_string()).or_insert(0.0) += 1.0 / p_len;
                        t_s += (t as f64) / p_len;
                        done = true;
                        break;
                    }
                    if cur.len() > 350 {
                        rhug += 1.0 / p_len;
                        *sigs.entry("huge".to_string()).or_insert(0.0) += 1.0 / p_len;
                        t_s += (t as f64) / p_len;
                        done = true;
                        break;
                    }
                    let nc = norm_cells(&cur);
                    if let Some(&t0) = seen.get(&nc) {
                        let cc = d4_canonical(&cur);
                        if cc == orig_canon {
                            rh += 1.0 / p_len;
                            *sigs.entry("self".to_string()).or_insert(0.0) += 1.0 / p_len;
                        } else {
                            rmut += 1.0 / p_len;
                            *sigs.entry(format!("p{}_{:?}", t - t0, &cc[..cc.len().min(4)])).or_insert(0.0) += 1.0 / p_len;
                        }
                        t_s += (t0 as f64) / p_len;
                        done = true;
                        break;
                    }
                    seen.insert(nc, t);
                    if t >= 100 && t % 25 == 0 && cur.len() <= 200 {
                        let comps = split_components_sparse(&cur, 2);
                        if comps.len() > 1 {
                            let mut all_ok = true;
                            let mut parts = Vec::with_capacity(comps.len());
                            for cp in &comps {
                                match component_period(cp, b_mask, s_mask, 8) {
                                    Some(p) if p > 0 => {
                                        let cc = d4_canonical(cp);
                                        parts.push(format!("p{}_{}_{:?}", p, cp.len(), &cc[..cc.len().min(3)]));
                                    }
                                    _ => { all_ok = false; break; }
                                }
                            }
                            if all_ok && verify_non_interacting_bs(&cur, &comps, b_mask, s_mask, 12) {
                                parts.sort();
                                rmut += 1.0 / p_len;
                                *sigs.entry(format!("m_{}", parts.join("+"))).or_insert(0.0) += 1.0 / p_len;
                                t_s += (t as f64) / p_len;
                                done = true;
                                break;
                            }
                        }
                    }
                    cur = step_sparse_bs(&cur, b_mask, s_mask);
                }
                if !done {
                    rhug += 1.0 / p_len;
                    *sigs.entry("timeout".to_string()).or_insert(0.0) += 1.0 / p_len;
                    t_s += 450.0 / p_len;
                }
            }
        }

        let mut h = 0.0;
        for &v in sigs.values() {
            let p = v / n_eff;
            if p > 0.0 { h -= p * p.log2(); }
        }
        h_sum += h / 6.0;
        ph_sum += (rh / n_eff) / 6.0;
        pe_sum += (re / n_eff) / 6.0;
        pmut_sum += (rmut / n_eff) / 6.0;
        phug_sum += (rhug / n_eff) / 6.0;
        tau_sum += (t_s / n_eff) / 6.0;
    }
    (h_sum, ph_sum, pe_sum, pmut_sum, phug_sum, tau_sum)
}

fn main() {
    let t_start = Instant::now();
    let soups = Arc::new(make_standard_soups());
    let n_rules = 128usize * 512usize; // 65,536

    println!("=== [TIER A] EXHAUSTIVE 65,536-RULE UNIVERSE SCAN (0,1 not in B) ===");
    let next_idx = Arc::new(Mutex::new(0usize));
    let out_vec = Arc::new(Mutex::new(Vec::<RuleResult>::with_capacity(n_rules)));
    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);

    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let ni = Arc::clone(&next_idx);
        let ov = Arc::clone(&out_vec);
        let sp = Arc::clone(&soups);
        handles.push(thread::spawn(move || {
            let mut local = Vec::new();
            loop {
                let start = {
                    let mut g = ni.lock().unwrap();
                    if *g >= n_rules { break; }
                    let s = *g;
                    *g = (*g + 64).min(n_rules);
                    s
                };
                let end = (start + 64).min(n_rules);
                for id in start..end {
                    let b_idx = id / 512;
                    let s_idx = id % 512;
                    local.push(evaluate_rule_64(b_idx, s_idx, &sp));
                }
            }
            ov.lock().unwrap().extend(local);
        }));
    }
    for h in handles { h.join().unwrap(); }

    let mut results = Arc::try_unwrap(out_vec).ok().unwrap().into_inner().unwrap();
    results.sort_by_key(|r| r.b_idx * 512 + r.s_idx);

    let mut phase_counts = [0usize; 4];
    for r in &results { phase_counts[r.phase as usize] += 1; }
    println!("  65,536 rules scanned in {:.2}s!", t_start.elapsed().as_secs_f64());
    println!("  Phase breakdown: Extinct={}, Ash-Condensing={}, Turbulent={}, Explosive={}",
             phase_counts[0], phase_counts[1], phase_counts[2], phase_counts[3]);

    // Rank B3/S23 among all ash-condensing rules with n_flips_eval >= 12
    let ash_eval: Vec<&RuleResult> = results.iter().filter(|r| r.phase == 1 && r.n_flips_eval >= 12).collect();
    let b3s23_id = (1usize << (3 - 2)) * 512 + ((1usize << 2) | (1usize << 3)); // b_idx=2, s_idx=12
    let b3s23 = &results[b3s23_id];
    let rank_h = ash_eval.iter().filter(|r| r.h_out > b3s23.h_out).count() + 1;
    let rank_crit = ash_eval.iter().filter(|r| r.p_crit_tail > b3s23.p_crit_tail).count() + 1;

    println!("\n  B3/S23 (Conway's Life) in 65,536-rule universe (among {} ash-condensing rules):", ash_eval.len());
    println!("    H_out={:.4} (rank {}/{}), p_crit_tail={:.4} (rank {}/{}), p_prop={:.4}, p_mut={:.4}, p_huge={:.4}, mean_tau={:.2}",
             b3s23.h_out, rank_h, ash_eval.len(), b3s23.p_crit_tail, rank_crit, ash_eval.len(),
             b3s23.p_prop, b3s23.p_mut, b3s23.p_huge, b3s23.mean_tau);

    // 4D Pareto frontier among ash-condensing rules with p_huge < 0.25
    let cand_p: Vec<&RuleResult> = ash_eval.iter().copied().filter(|r| r.p_huge < 0.25).collect();
    let mut pareto = Vec::new();
    for &r in &cand_p {
        let dominated = cand_p.iter().any(|&o| {
            (o.b_idx != r.b_idx || o.s_idx != r.s_idx)
                && o.h_out >= r.h_out
                && o.p_crit_tail >= r.p_crit_tail
                && o.p_prop >= r.p_prop
                && o.p_mut >= r.p_mut
                && (o.h_out > r.h_out || o.p_crit_tail > r.p_crit_tail || o.p_prop > r.p_prop || o.p_mut > r.p_mut)
        });
        if !dominated { pareto.push(r); }
    }
    pareto.sort_by(|a, b| b.h_out.partial_cmp(&a.h_out).unwrap());
    println!("\n  4D Pareto Frontier (H_out, p_crit_tail, p_prop, p_mut | p_huge < 0.25): {} rules!", pareto.len());
    let b3s23_on_pareto = pareto.iter().any(|r| r.b_idx == b3s23.b_idx && r.s_idx == b3s23.s_idx);
    println!("  Is B3/S23 on the 4D Pareto Frontier? {}", b3s23_on_pareto);
    for (i, r) in pareto.iter().take(15).enumerate() {
        let rname = format!("{}/{}", mask_to_str('B', (r.b_idx as u16) << 2), mask_to_str('S', r.s_idx as u16));
        println!("    #{:2} {:16} H={:.3} crit={:.3} prop={:.3} mut={:.3} huge={:.3} tau={:.1}",
                 i + 1, rname, r.h_out, r.p_crit_tail, r.p_prop, r.p_mut, r.p_huge, r.mean_tau);
    }

    // Tier B: All 512 rules of the invariant 6-object submanifold (256 with 0 not in S + 256 with 0 in S)
    println!("\n=== [TIER B] EXACT 512-RULE INVARIANT 6-OBJECT SUBMANIFOLD CENSUS ===");
    let t_b = Instant::now();
    let mut sub_rules = Vec::new();
    for b678 in 0..8u16 {
        let b_mask = (1u16 << 3) | (b678 << 6);
        for s0 in 0..2u16 {
            for s45678 in 0..32u16 {
                let s_mask = s0 | (1u16 << 2) | (1u16 << 3) | (s45678 << 4);
                sub_rules.push((b_mask, s_mask, s0 == 0));
            }
        }
    }
    let sub_arc = Arc::new(sub_rules);
    let sub_next = Arc::new(Mutex::new(0usize));
    let sub_out = Arc::new(Mutex::new(Vec::new()));
    let mut shandles = Vec::new();
    for _ in 0..n_threads {
        let sa = Arc::clone(&sub_arc);
        let sn = Arc::clone(&sub_next);
        let so = Arc::clone(&sub_out);
        shandles.push(thread::spawn(move || {
            let mut loc = Vec::new();
            loop {
                let i = {
                    let mut g = sn.lock().unwrap();
                    if *g >= sa.len() { break; }
                    let c = *g; *g += 1; c
                };
                let (bm, sm, no_s0) = sa[i];
                let (h, ph, pe, pmut, phug, tau) = eval_invariant_submanifold_rule(bm, sm);
                loc.push((bm, sm, no_s0, h, ph, pe, pmut, phug, tau));
            }
            so.lock().unwrap().extend(loc);
        }));
    }
    for h in shandles { h.join().unwrap(); }
    let mut sub_res = Arc::try_unwrap(sub_out).ok().unwrap().into_inner().unwrap();
    sub_res.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());
    let sub256: Vec<_> = sub_res.iter().filter(|x| x.2).collect();
    let b3s23_sub_rank_256 = sub256.iter().position(|x| x.0 == 8 && x.1 == 12).unwrap() + 1;
    let b3s23_sub_rank_512 = sub_res.iter().position(|x| x.0 == 8 && x.1 == 12).unwrap() + 1;
    println!("  512 submanifold rules finished in {:.2}s", t_b.elapsed().as_secs_f64());
    println!("  B3/S23 exact H_out rank: #{}/256 (0 not in S), #{}/512 (all)",
             b3s23_sub_rank_256, b3s23_sub_rank_512);
    for (i, x) in sub256.iter().take(10).enumerate() {
        let rname = format!("{}/{}", mask_to_str('B', x.0), mask_to_str('S', x.1));
        println!("    #{:2} {:16} H_out={:.4} homeo={:.3} ext={:.3} mut={:.3} huge={:.3} tau={:.2}",
                 i + 1, rname, x.3, x.4, x.5, x.6, x.7, x.8);
    }

    // Save JSON (compact phase array for all 65,536 + full metrics for ash-condensing + Pareto + 512 submanifold)
    let out_path = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6\scratch\monograph\pillar4_results.json";
    let mut f = File::create(out_path).unwrap();
    let phase_str: Vec<String> = results.iter().map(|r| r.phase.to_string()).collect();
    let ash_json: Vec<String> = ash_eval.iter().map(|r| {
        format!(
            "{{\"b\":{},\"s\":{},\"rule\":\"{}/{}\",\"h_out\":{:.5},\"crit_tail\":{:.5},\"prop\":{:.5},\"homeo\":{:.5},\"ext\":{:.5},\"mut\":{:.5},\"huge\":{:.5},\"tau\":{:.2}}}",
            r.b_idx, r.s_idx, mask_to_str('B', (r.b_idx as u16) << 2), mask_to_str('S', r.s_idx as u16),
            r.h_out, r.p_crit_tail, r.p_prop, r.p_homeo, r.p_ext, r.p_mut, r.p_huge, r.mean_tau
        )
    }).collect();
    let pareto_json: Vec<String> = pareto.iter().map(|r| {
        format!("\"{}/{}\"", mask_to_str('B', (r.b_idx as u16) << 2), mask_to_str('S', r.s_idx as u16))
    }).collect();
    let sub_json: Vec<String> = sub_res.iter().map(|x| {
        format!(
            "{{\"rule\":\"{}/{}\",\"no_s0\":{},\"h_out\":{:.5},\"homeo\":{:.5},\"ext\":{:.5},\"mut\":{:.5},\"huge\":{:.5},\"tau\":{:.2}}}",
            mask_to_str('B', x.0), mask_to_str('S', x.1), x.2, x.3, x.4, x.5, x.6, x.7, x.8
        )
    }).collect();

    write!(
        f,
        "{{\n  \"phase_counts\": [{},{},{},{}],\n  \"b3s23_on_pareto\": {},\n  \"b3s23_sub256_rank\": {},\n  \"b3s23_sub512_rank\": {},\n  \"pareto_rules\": [{}],\n  \"phases_65536\": [{}],\n  \"ash_rules\": [{}],\n  \"submanifold_512\": [{}]\n}}\n",
        phase_counts[0], phase_counts[1], phase_counts[2], phase_counts[3],
        b3s23_on_pareto, b3s23_sub_rank_256, b3s23_sub_rank_512,
        pareto_json.join(","), phase_str.join(","), ash_json.join(","), sub_json.join(",")
    ).unwrap();
    println!("\nSaved Pillar 4 results to {} (total elapsed {:.2}s)", out_path, t_start.elapsed().as_secs_f64());
}
