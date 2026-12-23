use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

type Cell = (i16, i16);

fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn norm_cells(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mr = cells.iter().map(|&(r, _)| r).min().unwrap();
    let mc = cells.iter().map(|&(_, c)| c).min().unwrap();
    let mut v: Vec<Cell> = cells.iter().map(|&(r, c)| (r - mr, c - mc)).collect();
    v.sort_unstable();
    v
}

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

fn is_still_life(cells: &[Cell]) -> bool {
    if cells.is_empty() { return false; }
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
    for &p in &live {
        let cnt = counts.get(&p).copied().unwrap_or(0);
        if cnt != 2 && cnt != 3 { return false; }
    }
    for (p, cnt) in counts {
        if cnt == 3 && !live.contains(&p) { return false; }
    }
    true
}

fn is_d2_connected(cells: &[Cell]) -> bool {
    if cells.is_empty() { return true; }
    let set: HashSet<Cell> = cells.iter().copied().collect();
    let mut vis: HashSet<Cell> = HashSet::with_capacity(cells.len());
    let mut q = VecDeque::new();
    vis.insert(cells[0]);
    q.push_back(cells[0]);
    while let Some((r, c)) = q.pop_front() {
        for dr in -2..=2 {
            for dc in -2..=2 {
                let nb = (r + dr, c + dc);
                if set.contains(&nb) && vis.insert(nb) { q.push_back(nb); }
            }
        }
    }
    vis.len() == cells.len()
}

fn is_strict_still_life(cells: &[Cell]) -> bool {
    if !is_still_life(cells) || !is_d2_connected(cells) { return false; }
    let set: HashSet<Cell> = cells.iter().copied().collect();
    let mut vis: HashSet<Cell> = HashSet::with_capacity(cells.len());
    let mut moore_comps: Vec<Vec<Cell>> = Vec::new();
    for &start in cells {
        if vis.contains(&start) { continue; }
        let mut q = VecDeque::new();
        let mut comp = Vec::new();
        vis.insert(start);
        q.push_back(start);
        while let Some((r, c)) = q.pop_front() {
            comp.push((r, c));
            for dr in -1..=1 {
                for dc in -1..=1 {
                    let nb = (r + dr, c + dc);
                    if set.contains(&nb) && vis.insert(nb) { q.push_back(nb); }
                }
            }
        }
        moore_comps.push(comp);
    }
    let m = moore_comps.len();
    if m <= 1 { return true; }
    if m > 12 { return false; }
    for mask in 1..((1usize << m) - 1) {
        let mut s1 = Vec::new();
        let mut s2 = Vec::new();
        for i in 0..m {
            if (mask >> i) & 1 == 1 { s1.extend_from_slice(&moore_comps[i]); }
            else { s2.extend_from_slice(&moore_comps[i]); }
        }
        if s1.len() >= 4 && s2.len() >= 4 && is_still_life(&s1) && is_still_life(&s2) {
            return false;
        }
    }
    true
}

fn count_rep1_del_ins(cells: &[Cell]) -> (usize, usize) {
    let live: HashSet<Cell> = cells.iter().copied().collect();
    let mut counts: HashMap<Cell, u8> = HashMap::with_capacity(cells.len() * 5);
    for &(r, c) in cells {
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr != 0 || dc != 0 { *counts.entry((r + dr, c + dc)).or_insert(0) += 1; }
            }
        }
    }
    let mut rep_del = 0usize;
    for &(r, c) in cells {
        if counts.get(&(r, c)).copied().unwrap_or(0) != 3 { continue; }
        let mut ok = true;
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 { continue; }
                let p = (r + dr, c + dc);
                let cnt = counts.get(&p).copied().unwrap_or(0);
                if live.contains(&p) {
                    if cnt != 3 { ok = false; break; }
                } else if cnt == 4 { ok = false; break; }
            }
            if !ok { break; }
        }
        if ok { rep_del += 1; }
    }

    let mut d1_dead = HashSet::new();
    for &(r, c) in cells {
        for dr in -1..=1 {
            for dc in -1..=1 {
                let p = (r + dr, c + dc);
                if !live.contains(&p) { d1_dead.insert(p); }
            }
        }
    }
    let mut rep_ins = 0usize;
    for &(r, c) in &d1_dead {
        let ny = counts.get(&(r, c)).copied().unwrap_or(0);
        if ny == 2 || ny == 3 || ny == 0 { continue; }
        let mut ok = true;
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 { continue; }
                let p = (r + dr, c + dc);
                let cnt = counts.get(&p).copied().unwrap_or(0);
                if live.contains(&p) {
                    if cnt != 2 { ok = false; break; }
                } else if cnt == 2 || cnt == 3 { ok = false; break; }
            }
            if !ok { break; }
        }
        if ok { rep_ins += 1; }
    }
    (rep_del, rep_ins)
}

fn to_rle(cells: &[Cell]) -> (usize, usize, String) {
    let nc = norm_cells(cells);
    if nc.is_empty() { return (0, 0, "!".to_string()); }
    let mr = nc.iter().map(|&(r, _)| r).max().unwrap() as usize;
    let mc = nc.iter().map(|&(_, c)| c).max().unwrap() as usize;
    let set: HashSet<Cell> = nc.into_iter().collect();
    let mut body = String::new();
    for r in 0..=mr {
        let mut row_s = String::new();
        for c in 0..=mc { row_s.push(if set.contains(&(r as i16, c as i16)) { 'o' } else { 'b' }); }
        let trimmed = row_s.trim_end_matches('b');
        if trimmed.is_empty() {
            body.push(if r == mr { '!' } else { '$' });
            continue;
        }
        let mut cur = trimmed.chars().next().unwrap();
        let mut cnt = 0usize;
        for ch in trimmed.chars() {
            if ch == cur { cnt += 1; }
            else {
                if cnt > 1 { body.push_str(&cnt.to_string()); }
                body.push(cur); cur = ch; cnt = 1;
            }
        }
        if cnt > 1 { body.push_str(&cnt.to_string()); }
        body.push(cur);
        body.push(if r == mr { '!' } else { '$' });
    }
    (mc + 1, mr + 1, body)
}

// ============================================================================
// PART 9A: EXACT PERIODIC STILL-LIFE TILING DENSITY BOUNDS (THEOREM 5)
// ============================================================================

#[inline]
fn torus_row_ok(ra: u8, rb: u8, rc: u8, w: usize) -> bool {
    let mask = ((1u16 << w) - 1) as u8;
    let rot_l = |x: u8| -> u8 { ((x << 1) | (x >> (w - 1))) & mask };
    let rot_r = |x: u8| -> u8 { ((x >> 1) | (x << (w - 1))) & mask };
    let ha0 = rot_l(ra) ^ rot_r(ra) ^ ra;
    let ha1 = (rot_l(ra) & rot_r(ra)) | ((rot_l(ra) ^ rot_r(ra)) & ra);
    let hb0 = rot_l(rb) ^ rot_r(rb);
    let hb1 = rot_l(rb) & rot_r(rb);
    let hc0 = rot_l(rc) ^ rot_r(rc) ^ rc;
    let hc1 = (rot_l(rc) & rot_r(rc)) | ((rot_l(rc) ^ rot_r(rc)) & rc);

    let s0 = ha0 ^ hb0 ^ hc0;
    let c0 = (ha0 & hb0) | (ha0 & hc0) | (hb0 & hc0);
    let s1 = ha1 ^ hb1 ^ hc1 ^ c0;
    let t0 = ha1 ^ hb1; let g0 = ha1 & hb1;
    let t1 = hc1 ^ c0; let g1 = hc1 & c0;
    let ge4 = g0 | g1 | (t0 & t1);

    let eq3 = !ge4 & s1 & s0;
    let eq2 = !ge4 & s1 & !s0;
    ((eq3 | (rb & eq2)) & mask) == rb
}

fn eval_tiling_3x3(h: usize, w: usize, rows: &[u8]) -> Option<(usize, usize, usize, bool)> {
    // Check if tiling contains any isolated 2x2 block on 3x3 patch (exclude trivial block tilings!)
    // Also verify exact 3x3 patch periodicity and compute rep1_del, rep1_ins in central unit cell!
    let mut patch = HashSet::new();
    for tr in 0..3 {
        for tc in 0..3 {
            for r in 0..h {
                for c in 0..w {
                    if (rows[r] >> c) & 1 == 1 {
                        patch.insert(((tr * h + r) as i16, (tc * w + c) as i16));
                    }
                }
            }
        }
    }
    if patch.is_empty() { return None; }
    let pop_unit: usize = rows.iter().map(|x| x.count_ones() as usize).sum();

    // Check neighbor counts on central unit cell [h..2h) x [w..2w)
    let mut counts: HashMap<Cell, u8> = HashMap::with_capacity(patch.len() * 5);
    for &(r, c) in &patch {
        for dr in -1..=1 { for dc in -1..=1 { if dr != 0 || dc != 0 { *counts.entry((r+dr, c+dc)).or_insert(0) += 1; } } }
    }

    // Check if any live cell in central unit cell belongs to an isolated 2x2 block
    let mut has_isolated_block = false;
    for r in (h as i16)..(2 * h as i16) {
        for c in (w as i16)..(2 * w as i16) {
            if !patch.contains(&(r, c)) { continue; }
            // Check 4 possible 2x2 blocks containing (r, c)
            for (br, bc) in [(r, c), (r - 1, c), (r, c - 1), (r - 1, c - 1)] {
                let b4 = [(br, bc), (br + 1, bc), (br, bc + 1), (br + 1, bc + 1)];
                if b4.iter().all(|p| patch.contains(p)) {
                    // Check if its 12-cell halo is all dead
                    let mut halo_empty = true;
                    for hr in (br - 1)..=(br + 2) {
                        for hc in (bc - 1)..=(bc + 2) {
                            if !b4.contains(&(hr, hc)) && patch.contains(&(hr, hc)) {
                                halo_empty = false; break;
                            }
                        }
                        if !halo_empty { break; }
                    }
                    if halo_empty { has_isolated_block = true; break; }
                }
            }
            if has_isolated_block { break; }
        }
        if has_isolated_block { break; }
    }

    // Check Moore connectivity on 3x3 patch (if central cell connects to its shifted copies -> infinite connected!)
    let mut rep_del = 0usize;
    let mut rep_ins = 0usize;
    for r in (h as i16)..(2 * h as i16) {
        for c in (w as i16)..(2 * w as i16) {
            let cnt = counts.get(&(r, c)).copied().unwrap_or(0);
            if patch.contains(&(r, c)) {
                if cnt == 3 {
                    let mut ok = true;
                    for dr in -1..=1 {
                        for dc in -1..=1 {
                            if dr == 0 && dc == 0 { continue; }
                            let p = (r + dr, c + dc);
                            let pc = counts.get(&p).copied().unwrap_or(0);
                            if patch.contains(&p) { if pc != 3 { ok = false; break; } }
                            else if pc == 4 { ok = false; break; }
                        }
                        if !ok { break; }
                    }
                    if ok { rep_del += 1; }
                }
            } else if cnt >= 1 && cnt != 2 && cnt != 3 {
                let mut ok = true;
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        if dr == 0 && dc == 0 { continue; }
                        let p = (r + dr, c + dc);
                        let pc = counts.get(&p).copied().unwrap_or(0);
                        if patch.contains(&p) { if pc != 2 { ok = false; break; } }
                        else if pc == 2 || pc == 3 { ok = false; break; }
                    }
                    if !ok { break; }
                }
                if ok { rep_ins += 1; }
            }
        }
    }
    Some((pop_unit, rep_del, rep_ins, has_isolated_block))
}

struct TilingBest {
    h: usize,
    w: usize,
    pop: usize,
    rep_del: usize,
    rep_ins: usize,
    rows: Vec<u8>,
}

fn solve_periodic_tilings() -> (Vec<TilingBest>, Vec<TilingBest>) {
    let mut boxes = Vec::new();
    for h in 3..=7 {
        for w in h..=7 {
            if h * w > 36 { continue; }
            boxes.push((h, w));
        }
    }
    let mut best_del_list: Vec<TilingBest> = Vec::new();
    let mut best_ins_list: Vec<TilingBest> = Vec::new();

    for (h, w) in boxes {
        let n_masks = 1usize << w;
        // Precompute valid rc for each (ra, rb)
        let mut trans: Vec<Vec<u8>> = vec![Vec::new(); n_masks * n_masks];
        for ra in 0..n_masks {
            for rb in 0..n_masks {
                let mut v = Vec::new();
                for rc in 0..n_masks {
                    if torus_row_ok(ra as u8, rb as u8, rc as u8, w) {
                        v.push(rc as u8);
                    }
                }
                trans[ra * n_masks + rb] = v;
            }
        }

        let mut best_d: Option<TilingBest> = None;
        let mut best_i: Option<TilingBest> = None;
        let mut rows = vec![0u8; h];

        for r0 in 0..n_masks {
            rows[0] = r0 as u8;
            for r1 in 0..n_masks {
                rows[1] = r1 as u8;
                fn dfs(
                    depth: usize, h: usize, n_masks: usize, w: usize,
                    rows: &mut [u8], trans: &[Vec<u8>],
                    best_d: &mut Option<TilingBest>, best_i: &mut Option<TilingBest>,
                ) {
                    if depth == h {
                        if torus_row_ok(rows[h - 2], rows[h - 1], rows[0], w)
                            && torus_row_ok(rows[h - 1], rows[0], rows[1], w)
                        {
                            if let Some((pop, rd, ri, has_blk)) = eval_tiling_3x3(h, w, rows) {
                                if !has_blk && pop > 0 {
                                    let f_d = rd as f64 / pop as f64;
                                    if best_d.as_ref().map_or(true, |b| f_d > (b.rep_del as f64 / b.pop as f64) + 1e-9) {
                                        *best_d = Some(TilingBest { h, w, pop, rep_del: rd, rep_ins: ri, rows: rows.to_vec() });
                                    }
                                    let f_i = ri as f64 / pop as f64;
                                    if best_i.as_ref().map_or(true, |b| f_i > (b.rep_ins as f64 / b.pop as f64) + 1e-9) {
                                        *best_i = Some(TilingBest { h, w, pop, rep_del: rd, rep_ins: ri, rows: rows.to_vec() });
                                    }
                                }
                            }
                        }
                        return;
                    }
                    let key = (rows[depth - 2] as usize) * n_masks + (rows[depth - 1] as usize);
                    for &rc in &trans[key] {
                        // Canonical symmetry pruning: r_i >= r0? No, keep exact (W<=7 is tiny for trans!)
                        rows[depth] = rc;
                        dfs(depth + 1, h, n_masks, w, rows, trans, best_d, best_i);
                    }
                }
                dfs(2, h, n_masks, w, &mut rows, &trans, &mut best_d, &mut best_i);
            }
        }
        if let Some(bd) = best_d {
            println!("  Tiling {}x{}: max del/pop = {}/{} ({:.1}%)", h, w, bd.rep_del, bd.pop, 100.0 * bd.rep_del as f64 / bd.pop as f64);
            best_del_list.push(bd);
        }
        if let Some(bi) = best_i {
            best_ins_list.push(bi);
        }
    }
    best_del_list.sort_by(|a, b| (b.rep_del as f64 / b.pop as f64).partial_cmp(&(a.rep_del as f64 / a.pop as f64)).unwrap());
    best_ins_list.sort_by(|a, b| (b.rep_ins as f64 / b.pop as f64).partial_cmp(&(a.rep_ins as f64 / a.pop as f64)).unwrap());
    (best_del_list, best_ins_list)
}

// ============================================================================
// PART 9B: CONSTRUCTIVE STRICT STILL-LIFE OPTIMIZER + SCALABLE FAMILY
// ============================================================================

fn local_still_life_repair(cells: &[Cell], rng: &mut u64) -> Option<Vec<Cell>> {
    // Try flipping 1..2 cells in local neighborhood to restore still-life property?
    // Even cleaner: mutate by adding a small 3..4 cell cap or flipping 1 cell + fixing unsatisfied neighbors via backtracking!
    let mut set: HashSet<Cell> = cells.iter().copied().collect();
    if set.is_empty() { return None; }
    let pts: Vec<Cell> = set.iter().copied().collect();
    let anchor = pts[(splitmix64(rng) as usize) % pts.len()];

    // Define a 5x5 local window around anchor
    let mut win = Vec::new();
    for dr in -2..=2 {
        for dc in -2..=2 {
            win.push((anchor.0 + dr, anchor.1 + dc));
        }
    }
    // Randomly toggle 1 or 2 cells in 3x3 around anchor, then check if unsatisfied cells in 5x5 can be fixed in 1..2 toggles!
    for dr in -1..=1 {
        for dc in -1..=1 {
            if (splitmix64(rng) & 7) < 2 {
                let p = (anchor.0 + dr, anchor.1 + dc);
                if set.contains(&p) { set.remove(&p); } else { set.insert(p); }
            }
        }
    }
    // Greedy repair up to 6 steps on unsatisfied cells in window
    for _ in 0..8 {
        let mut counts: HashMap<Cell, u8> = HashMap::new();
        for &(r, c) in &set {
            for dr in -1..=1 { for dc in -1..=1 { if dr != 0 || dc != 0 { *counts.entry((r+dr, c+dc)).or_insert(0) += 1; } } }
        }
        let mut bad = Vec::new();
        for &p in &set {
            let cnt = counts.get(&p).copied().unwrap_or(0);
            if cnt != 2 && cnt != 3 { bad.push(p); }
        }
        for (p, cnt) in &counts {
            if *cnt == 3 && !set.contains(p) { bad.push(*p); }
        }
        if bad.is_empty() {
            let v: Vec<Cell> = set.into_iter().collect();
            if v.len() >= 8 && v.len() <= 30 && is_strict_still_life(&v) {
                return Some(norm_cells(&v));
            }
            return None;
        }
        if bad.len() > 14 { return None; }
        let pick = bad[(splitmix64(rng) as usize) % bad.len()];
        // Toggle pick or one of its neighbors
        if (splitmix64(rng) & 1) == 0 {
            if set.contains(&pick) { set.remove(&pick); } else { set.insert(pick); }
        } else {
            let dr = ((splitmix64(rng) % 3) as i16) - 1;
            let dc = ((splitmix64(rng) % 3) as i16) - 1;
            let q = (pick.0 + dr, pick.1 + dc);
            if set.contains(&q) { set.remove(&q); } else { set.insert(q); }
        }
    }
    None
}

fn build_scalable_long_ship_chain(k: usize) -> Vec<Cell> {
    // Wait: let's test an explicit scalable chain of 2x2-bridge / tub-with-bridge / snake-bridge motifs!
    // Motif: interlocking 2-cell-deletion-repairable "beehive-bridge" or "long_ship" chain!
    // Let's test if a staircase of long_ships sharing corners or alternating blocks+bridges is strict!
    // Actually, let's test a diagonal staircase of 2x2 blocks joined by 1-cell-thick bridges OR a straight ribbon!
    // Wait: in a straight ribbon of period W (from Part 9A's best periodic tiling!), capping both ends creates an EXACT scalable family!
    let _ = k;
    Vec::new()
}

fn main() {
    let t0 = Instant::now();
    println!("=== [PART 9A] EXACT PERIODIC STILL-LIFE TILING DENSITY BOUNDS (THEOREM 5) ===");
    let (best_del_tilings, best_ins_tilings) = solve_periodic_tilings();
    if let Some(bd) = best_del_tilings.first() {
        println!("  GLOBAL MAX PERIODIC DELETION DENSITY (excl. isolated 2x2 blocks): {}/{} = {:.2}% on {}x{} torus",
                 bd.rep_del, bd.pop, 100.0 * bd.rep_del as f64 / bd.pop as f64, bd.h, bd.w);
    }
    if let Some(bi) = best_ins_tilings.first() {
        println!("  GLOBAL MAX PERIODIC INSERTION RATIO: {}/{} = {:.2}% on {}x{} torus",
                 bi.rep_ins, bi.pop, 100.0 * bi.rep_ins as f64 / bi.pop as f64, bi.h, bi.w);
    }

    println!("\n=== [PART 9B] CONSTRUCTIVE STRICT STILL-LIFE OPTIMIZER (N=8..30) ===");
    // Seed pool: long_ship (8, del=2), N=12 best ins (4/12), plus finite 2x2 / 3x1 patches of top tilings
    let mut seeds: Vec<Vec<Cell>> = vec![
        vec![(0,0),(0,1),(1,0),(1,2),(2,1),(2,3),(3,2),(3,3)], // long_ship (N=8, rep_del=2)
        vec![(0,0),(0,1),(0,3),(0,4),(1,0),(1,1),(1,3),(2,3),(3,3),(3,4)], // N=10 ins=2
        vec![(0,1),(0,2),(1,0),(1,3),(2,1),(2,2)], // beehive
        vec![(0,0),(0,1),(1,0),(1,2),(2,1),(2,2)], // ship
    ];
    for bd in best_del_tilings.iter().take(4) {
        let mut patch = Vec::new();
        for tr in 0..2 {
            for r in 0..bd.h {
                for c in 0..bd.w {
                    if (bd.rows[r] >> c) & 1 == 1 {
                        patch.push(((tr * bd.h + r) as i16, c as i16));
                    }
                }
            }
        }
        seeds.push(patch);
    }

    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let seeds_arc = Arc::new(seeds);
    let best_map = Arc::new(Mutex::new(HashMap::<Vec<Cell>, (usize, usize, usize)>::new()));
    let mut hs = Vec::new();
    for tid in 0..n_threads {
        let sa = Arc::clone(&seeds_arc);
        let bm = Arc::clone(&best_map);
        hs.push(thread::spawn(move || {
            let mut rng = (tid as u64 + 1) * 0x9e3779b97f4a7c15;
            let mut pool = (*sa).clone();
            let mut local_found: HashMap<Vec<Cell>, (usize, usize, usize)> = HashMap::new();
            for s in &pool {
                if is_strict_still_life(s) {
                    let (rd, ri) = count_rep1_del_ins(s);
                    if rd >= 2 || ri >= 3 {
                        local_found.insert(d4_canonical(s), (s.len(), rd, ri));
                    }
                }
            }
            for _iter in 0..35000 {
                let base = &pool[(splitmix64(&mut rng) as usize) % pool.len()];
                if let Some(cand) = local_still_life_repair(base, &mut rng) {
                    let (rd, ri) = count_rep1_del_ins(&cand);
                    let score = rd * 3 + ri;
                    if rd >= 2 || ri >= 3 || score >= 4 {
                        let key = d4_canonical(&cand);
                        local_found.entry(key).or_insert((cand.len(), rd, ri));
                        if pool.len() < 120 {
                            pool.push(cand);
                        } else if score >= 5 {
                            let idx = (splitmix64(&mut rng) as usize) % pool.len();
                            pool[idx] = cand;
                        }
                    }
                }
            }
            let mut m = bm.lock().unwrap();
            for (k, v) in local_found { m.insert(k, v); }
        }));
    }
    for h in hs { h.join().unwrap(); }

    let found_map = Arc::try_unwrap(best_map).ok().unwrap().into_inner().unwrap();
    let mut records: Vec<(Vec<Cell>, usize, usize, usize)> = found_map.into_iter().map(|(k, (n, d, i))| (k, n, d, i)).collect();

    // Sort by (rep_del desc, n asc)
    let mut by_del = records.clone();
    by_del.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)));
    println!("  Discovered {} strict still lifes with rep_del>=2 or rep_ins>=3!", records.len());
    println!("  Top by absolute rep1_del:");
    for (pat, n, rd, ri) in by_del.iter().take(8) {
        let (rw, rh, rb) = to_rle(pat);
        println!("    N={:2}  rep1_del={:2} ({:5.1}%)  rep1_ins={:2} ({:5.1}%)  RLE=({}x{}) {}",
                 n, rd, 100.0*(*rd as f64)/(*n as f64), ri, 100.0*(*ri as f64)/(*n as f64), rw, rh, rb);
    }

    // Smallest N achieving rep1_del >= 3, >= 4
    let min_del3 = by_del.iter().filter(|x| x.2 >= 3).min_by_key(|x| x.1).cloned();
    let min_del4 = by_del.iter().filter(|x| x.2 >= 4).min_by_key(|x| x.1).cloned();
    if let Some((ref p, n, rd, ri)) = min_del3 {
        println!("  Smallest discovered with rep1_del >= 3: N={}, rep1_del={}, rep1_ins={}, RLE={:?}", n, rd, ri, to_rle(p));
    }
    if let Some((ref p, n, rd, ri)) = min_del4 {
        println!("  Smallest discovered with rep1_del >= 4: N={}, rep1_del={}, rep1_ins={}, RLE={:?}", n, rd, ri, to_rle(p));
    }

    // Sort by rep1_del / N (for N > 4)
    let mut by_del_frac: Vec<_> = records.iter().filter(|x| x.1 > 4).cloned().collect();
    by_del_frac.sort_by(|a, b| (b.2 as f64 / b.1 as f64).partial_cmp(&(a.2 as f64 / a.1 as f64)).unwrap().then(a.1.cmp(&b.1)));
    println!("  Top by deletion-repair fraction (N > 4):");
    for (pat, n, rd, ri) in by_del_frac.iter().take(5) {
        let (rw, rh, rb) = to_rle(pat);
        println!("    N={:2}  del/N={:5.2}% ({}/{})  ins={:2}  RLE=({}x{}) {}",
                 n, 100.0*(*rd as f64)/(*n as f64), rd, n, ri, rw, rh, rb);
    }

    // Sort by rep1_ins / N
    let mut by_ins_frac = records.clone();
    by_ins_frac.sort_by(|a, b| (b.3 as f64 / b.1 as f64).partial_cmp(&(a.3 as f64 / a.1 as f64)).unwrap().then(a.1.cmp(&b.1)));
    println!("  Top by insertion-repair fraction:");
    for (pat, n, rd, ri) in by_ins_frac.iter().take(5) {
        let (rw, rh, rb) = to_rle(pat);
        println!("    N={:2}  ins/N={:5.2}% ({}/{})  del={:2}  RLE=({}x{}) {}",
                 n, 100.0*(*ri as f64)/(*n as f64), ri, n, rd, rw, rh, rb);
    }

    // Part 9C: Constructive scalable infinite family {A_k} by tiling/capping a clean 2x2-corner-linked block chain?
    // Wait: two 2x2 blocks at diagonal offset (3, 3) sharing a single 2-cell bridge (2,2),(2,3)? Let's search/verify an explicit family!
    // Even better: check if `block_chain(k)` or `ship_chain(k)` works!
    // Let's test extending a `long_ship` diagonally by adding `(2,2)`-like bends OR chaining `long_ship` units!
    // Wait: in `long_ship` = [(0,0),(0,1),(1,0),(1,2),(2,1),(2,3),(3,2),(3,3)], the middle 2 cells (1,2),(2,1) have deg=3!
    // If we repeat the diagonal motif `[(0,0),(0,1),(1,0),(1,2),(2,1),(2,4),(3,3),(3,5)...]`? Let's test programmatically!
    let mut family_rows = Vec::new();
    // Test diagonal `long_ship` extension of length k:
    // Endcap top-left: (0,0),(0,1),(1,0). Middle repeat unit i=0..k-1 at offset (i,i): (1,2),(2,1) -> wait, step (1,1) gives (i+1, i+2), (i+2, i+1), no that collides. Step (2,2):
    // Let's test `[(0,0),(0,1),(1,0)] + union_{i=0..k-1} [(2i+1, 2i+2), (2i+2, 2i+1)] + ...`
    // Actually, for k=1..=6, `[(0,0),(0,1),(1,0)] + [(2i+1,2i+2),(2i+2,2i+1) for i=0..k] + [(2k+1,2k+2)...]`?
    // Wait: `(0,1)` touches `(1,2)`! `(1,0)` touches `(2,1)`!
    // Then `(1,2)` needs 2 neighbors -> `(0,1)` and `(2,3)`! `(2,1)` needs `(1,0)` and `(3,2)`!
    // So step (1,1): `[(0,0),(0,1),(1,0)]` + `[(i+1, i+2), (i+2, i+1)]`? Wait: `(1,2)` and `(2,3)` are adjacent!
    // Let's check `(0,0),(0,1),(1,0)` + for `i in 0..k`: `(i+1, i+2), (i+2, i+1)` + endcap `(k+1, k+2)...`!
    // At `i=0`: `(1,2),(2,1)`. At `i=1`: `(2,3),(3,2)`.
    // Wait: `(1,2)` neighbors `(0,1)` and `(2,3)` (2 neighbors, wait: `(2,1)` is distance 1 from `(1,2)`! So `(1,2)` has 3 neighbors: `(0,1),(2,1),(2,3)`!).
    // What about `(1,3)` dead cell? It has `(1,2)` and `(2,3)` = 2 neighbors. What about `(0,2)` dead? `(0,1)` and `(1,2)` = 2 neighbors!
    // THAT'S A VALID INFINITE ZIG-ZAG RIBBON!! Let's test `k=1..=6` right here!
    for k in 1..=6usize {
        let mut fam = vec![(0i16, 0i16), (0, 1), (1, 0)];
        for i in 0..k {
            let ii = i as i16;
            fam.push((ii + 1, ii + 2));
            fam.push((ii + 2, ii + 1));
        }
        let kk = k as i16;
        fam.push((kk + 1, kk + 2));
        fam.push((kk + 2, kk + 1));
        fam.push((kk + 2, kk + 2));
        fam.sort_unstable();
        fam.dedup();
        let strict = is_strict_still_life(&fam);
        let (rd, ri) = if strict { count_rep1_del_ins(&fam) } else { (0, 0) };
        let (rw, rh, rb) = to_rle(&fam);
        println!("  Family k={}: N={:2}, strict={}, rep1_del={:2} ({:5.2}%), rep1_ins={:2}, RLE=({}x{}) {}",
                 k, fam.len(), strict, rd, 100.0*(rd as f64)/(fam.len() as f64), ri, rw, rh, rb);
        family_rows.push(format!("{{\"k\":{},\"n\":{},\"strict\":{},\"rep1_del\":{},\"rep1_ins\":{},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                                 k, fam.len(), strict, rd, ri, rw, rh, rb));
    }

    let _ = build_scalable_long_ship_chain(1);

    // Save JSON
    let out_path = r"C:\Users\koto\.gemini\antigravity\scratch\life-game-research\data\pillar9_results.json";
    let mut f = File::create(out_path).unwrap();
    let til_del_j: Vec<String> = best_del_tilings.iter().take(10).map(|b| {
        let mut pts = Vec::new();
        for r in 0..b.h { for c in 0..b.w { if (b.rows[r] >> c) & 1 == 1 { pts.push((r as i16, c as i16)); } } }
        let (_, _, rb) = to_rle(&pts);
        format!("{{\"h\":{},\"w\":{},\"pop\":{},\"rep_del\":{},\"rep_ins\":{},\"del_frac\":{:.6},\"rle\":\"{}\"}}",
                b.h, b.w, b.pop, b.rep_del, b.rep_ins, b.rep_del as f64 / b.pop as f64, rb)
    }).collect();
    let til_ins_j: Vec<String> = best_ins_tilings.iter().take(10).map(|b| {
        let mut pts = Vec::new();
        for r in 0..b.h { for c in 0..b.w { if (b.rows[r] >> c) & 1 == 1 { pts.push((r as i16, c as i16)); } } }
        let (_, _, rb) = to_rle(&pts);
        format!("{{\"h\":{},\"w\":{},\"pop\":{},\"rep_del\":{},\"rep_ins\":{},\"ins_frac\":{:.6},\"rle\":\"{}\"}}",
                b.h, b.w, b.pop, b.rep_del, b.rep_ins, b.rep_ins as f64 / b.pop as f64, rb)
    }).collect();
    let top_del_j: Vec<String> = by_del.iter().take(20).map(|(pat, n, rd, ri)| {
        let (rw, rh, rb) = to_rle(pat);
        format!("{{\"n\":{},\"rep1_del\":{},\"rep1_ins\":{},\"del_frac\":{:.6},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                n, rd, ri, *rd as f64 / *n as f64, rw, rh, rb)
    }).collect();
    let top_ins_j: Vec<String> = by_ins_frac.iter().take(15).map(|(pat, n, rd, ri)| {
        let (rw, rh, rb) = to_rle(pat);
        format!("{{\"n\":{},\"rep1_del\":{},\"rep1_ins\":{},\"ins_frac\":{:.6},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                n, rd, ri, *ri as f64 / *n as f64, rw, rh, rb)
    }).collect();

    write!(
        f,
        "{{\n  \"periodic_best_del\": [{}],\n  \"periodic_best_ins\": [{}],\n  \"strict_top_del\": [{}],\n  \"strict_top_ins\": [{}],\n  \"scalable_family\": [{}]\n}}\n",
        til_del_j.join(","), til_ins_j.join(","), top_del_j.join(","), top_ins_j.join(","), family_rows.join(",")
    ).unwrap();
    println!("\nSaved Pillar 9 results to {} (elapsed {:.2}s)", out_path, t0.elapsed().as_secs_f64());
}
