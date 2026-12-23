use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

type Cell = (i16, i16);

// ============================================================================
// PART 1: THEOREM 4 FORMAL LOCAL CERTIFICATE VERIFIER
// ============================================================================

fn verify_theorem4_certificate() -> (u64, usize, usize) {
    // Domain: rows -1..=4, cols -4..=5 (6 x 10 = 60 cells)
    // Interior checked: rows -1..=3, cols -3..=4
    let mut coords = Vec::new();
    let mut idx_map = HashMap::new();
    for r in -1i16..=4 {
        for c in -4i16..=5 {
            let idx = coords.len();
            coords.push((r, c));
            idx_map.insert((r, c), idx);
        }
    }
    let n_vars = coords.len();
    let mut nbs: Vec<Vec<usize>> = vec![Vec::new(); n_vars];
    let mut interior = Vec::new();
    for (i, &(r, c)) in coords.iter().enumerate() {
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 { continue; }
                if let Some(&j) = idx_map.get(&(r + dr, c + dc)) {
                    nbs[i].push(j);
                }
            }
        }
        if (-1..=3).contains(&r) && (-3..=4).contains(&c) {
            interior.push(i);
        }
    }

    let mut val = vec![-1i8; n_vars];
    for (i, &(r, c)) in coords.iter().enumerate() {
        if r == -1 || (r == 0 && c < 0) {
            val[i] = 0;
        } else if (r, c) == (0, 0) {
            val[i] = 1;
        }
    }
    let mut unassigned: Vec<usize> = (0..n_vars).filter(|&i| val[i] == -1).collect();
    unassigned.sort_by_key(|&i| (coords[i].0.abs() + coords[i].1.abs(), coords[i]));

    let b0: HashSet<Cell> = [(0,0),(0,1),(1,0),(1,1)].iter().copied().collect();
    let mut side_halo_adj = Vec::new();
    // 8 side-halo cells of B0: (-1,0),(-1,1),(0,-1),(1,-1),(0,2),(1,2),(2,0),(2,1)
    let side_halo = [(-1,0),(-1,1),(0,-1),(1,-1),(0,2),(1,2),(2,0),(2,1)];
    for &sh in &side_halo {
        for dr in -1..=1 {
            for dc in -1..=1 {
                let p = (sh.0 + dr, sh.1 + dc);
                if !b0.contains(&p) {
                    if let Some(&idx) = idx_map.get(&p) {
                        side_halo_adj.push(idx);
                    }
                }
            }
        }
    }

    let ok_partial = |val: &[i8]| -> bool {
        for &i in &interior {
            let ns = &nbs[i];
            if ns.len() < 8 && coords[i].0 != -1 { continue; }
            let mut lo = 0usize;
            let mut unk = 0usize;
            let mut adj_live = false;
            for &j in ns {
                if val[j] == 1 { lo += 1; adj_live = true; }
                else if val[j] == -1 { unk += 1; }
            }
            let hi = lo + unk;
            if val[i] == 1 {
                if lo > 3 || hi < 3 { return false; }
            } else if val[i] == 0 {
                if unk == 0 {
                    if lo == 3 { return false; }
                    if adj_live && lo == 4 { return false; }
                } else {
                    if lo == 3 && hi == 3 { return false; }
                    if adj_live && lo == 4 && hi == 4 { return false; }
                }
            }
        }
        true
    };

    let mut nodes = 0u64;
    let mut non_block = 0usize;
    let mut side_halo_viol = 0usize;

    #[allow(clippy::too_many_arguments)]
    fn dfs(
        k: usize,
        unassigned: &[usize],
        val: &mut [i8],
        ok_partial: &dyn Fn(&[i8]) -> bool,
        idx_map: &HashMap<Cell, usize>,
        b0: &HashSet<Cell>,
        side_halo_adj: &[usize],
        nodes: &mut u64,
        non_block: &mut usize,
        side_halo_viol: &mut usize,
    ) {
        *nodes += 1;
        if k == unassigned.len() {
            let b0_on = b0.iter().all(|p| val[idx_map[p]] == 1);
            let mut halo1_off = true;
            for r in -1..=2 {
                for c in -1..=2 {
                    if !b0.contains(&(r, c)) && val[idx_map[&(r, c)]] != 0 {
                        halo1_off = false;
                        break;
                    }
                }
            }
            if !(b0_on && halo1_off) {
                *non_block += 1;
            } else if side_halo_adj.iter().any(|&idx| val[idx] == 1) {
                *side_halo_viol += 1;
            }
            return;
        }
        let u = unassigned[k];
        for b in [0i8, 1i8] {
            val[u] = b;
            if ok_partial(val) {
                dfs(k + 1, unassigned, val, ok_partial, idx_map, b0, side_halo_adj, nodes, non_block, side_halo_viol);
            }
        }
        val[u] = -1;
    }

    dfs(0, &unassigned, &mut val, &ok_partial, &idx_map, &b0, &side_halo_adj, &mut nodes, &mut non_block, &mut side_halo_viol);
    (nodes, non_block, side_halo_viol)
}

// ============================================================================
// PART 2: ULTRA-FAST ROW-BITMASK STRICT STILL-LIFE ENUMERATION (N=4..15)
// ============================================================================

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

fn is_still_life_slice(cells: &[Cell]) -> bool {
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
    if !is_d2_connected(cells) { return false; }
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
    for mask in 1..((1usize << m) - 1) {
        let mut s1 = Vec::new();
        let mut s2 = Vec::new();
        for i in 0..m {
            if (mask >> i) & 1 == 1 { s1.extend_from_slice(&moore_comps[i]); }
            else { s2.extend_from_slice(&moore_comps[i]); }
        }
        if s1.len() >= 4 && s2.len() >= 4 && is_still_life_slice(&s1) && is_still_life_slice(&s2) {
            return false;
        }
    }
    true
}

#[inline]
fn row_ok_u16(ra: u16, rb: u16, rc: u16, w: usize) -> bool {
    // Live bits in 1..=w; check still-life rule on row rb across bits 0..=(w+1)
    let mask: u16 = (1u16 << (w + 2)) - 1;
    let ha0 = (ra >> 1) ^ (ra << 1) ^ ra;
    let ha1 = ((ra >> 1) & (ra << 1)) | (((ra >> 1) ^ (ra << 1)) & ra);
    let hb0 = (rb >> 1) ^ (rb << 1);
    let hb1 = (rb >> 1) & (rb << 1);
    let hc0 = (rc >> 1) ^ (rc << 1) ^ rc;
    let hc1 = ((rc >> 1) & (rc << 1)) | (((rc >> 1) ^ (rc << 1)) & rc);

    let s0 = ha0 ^ hb0 ^ hc0;
    let c0 = (ha0 & hb0) | (ha0 & hc0) | (hb0 & hc0);
    let s1 = ha1 ^ hb1 ^ hc1 ^ c0;
    let t0 = ha1 ^ hb1;
    let g0 = ha1 & hb1;
    let t1 = hc1 ^ c0;
    let g1 = hc1 & c0;
    let ge4 = g0 | g1 | (t0 & t1);

    let eq3 = !ge4 & s1 & s0;
    let eq2 = !ge4 & s1 & !s0;
    let next_rb = (eq3 | (rb & eq2)) & mask;
    next_rb == rb
}

fn enumerate_box_u16(h: usize, w: usize, max_n: usize) -> Vec<Vec<Cell>> {
    // Build valid masks up to w bits (0..1<<w), shifted left by 1 (bits 1..=w)
    let mut masks_by_pop: Vec<Vec<u16>> = vec![Vec::new(); max_n + 1];
    for m in 0u16..(1u16 << w) {
        let p = m.count_ones() as usize;
        if p <= max_n {
            masks_by_pop[p].push(m << 1);
        }
    }

    // Group valid next rows rc by (ra, rb)? Even faster: for each (ra, rb),
    // we only try rc with pop <= rem_pop! To avoid O(2^(2w)), generate row r recursively
    // cell-by-cell OR precompute valid rc for small w, or cell-by-cell u16!
    // Wait: for w <= 13, 2^13 = 8192 is too large to iterate naively at every row.
    // Instead, do cell-by-cell inside row r using bitmasks for instant column pruning!
    let mut rows = vec![0u16; h + 2];
    let mut out: HashSet<Vec<Cell>> = HashSet::new();
    let full_mask: u16 = (1u16 << (w + 2)) - 1;

    #[inline]
    fn check_prev_cell(r: usize, c: usize, rows: &[u16]) -> bool {
        // Check cell (r-1, c-1) which has all 8 neighbors finalized!
        let pr = r - 1;
        let pc = c - 1;
        let m3 = 0b111u16 << pc.saturating_sub(1);
        let ra = if pr == 0 { 0 } else { rows[pr - 1] };
        let rb = rows[pr];
        let rc = rows[pr + 1];
        let st = ((rb >> pc) & 1) as u32;
        let nb = if pc == 0 {
            let m2 = 0b11u16;
            (ra & m2).count_ones() + (rb & m2).count_ones() + (rc & m2).count_ones() - st
        } else {
            (ra & m3).count_ones() + (rb & m3).count_ones() + (rc & m3).count_ones() - st
        };
        if st == 1 { nb == 2 || nb == 3 } else { nb != 3 }
    }

    fn dfs(
        r: usize, c: usize, h: usize, w: usize, max_n: usize, pop: usize,
        rows: &mut [u16], full_mask: u16, out: &mut HashSet<Vec<Cell>>
    ) {
        if r > h {
            if pop < 4 { return; }
            if !row_ok_u16(rows[h - 1], rows[h], 0, w) { return; }
            if !row_ok_u16(rows[h], 0, 0, w) { return; }
            if rows[1] == 0 || rows[h] == 0 { return; }
            let mut or_all = 0u16;
            for rr in 1..=h { or_all |= rows[rr]; }
            if (or_all & (1 << 1)) == 0 || (or_all & (1 << w)) == 0 { return; }

            let mut cells = Vec::with_capacity(pop);
            for rr in 1..=h {
                let mut m = rows[rr];
                while m != 0 {
                    let cc = m.trailing_zeros() as i16;
                    cells.push((rr as i16, cc));
                    m &= m - 1;
                }
            }
            if is_strict_still_life(&cells) {
                out.insert(d4_canonical(&cells));
            }
            return;
        }

        let (nr, nc) = if c < w { (r, c + 1) } else { (r + 1, 1) };
        // Try 0
        let mut ok0 = check_prev_cell(r, c, rows);
        if ok0 && c == w {
            let ra = if r >= 2 { rows[r - 2] } else { 0 };
            ok0 = row_ok_u16(ra, rows[r - 1], rows[r], w);
        }
        if ok0 && r == 1 && c == w && rows[1] == 0 { ok0 = false; }
        if ok0 {
            dfs(nr, nc, h, w, max_n, pop, rows, full_mask, out);
        }

        // Try 1
        if pop < max_n {
            rows[r] |= 1u16 << c;
            let mut ok1 = check_prev_cell(r, c, rows);
            if ok1 && c == w {
                let ra = if r >= 2 { rows[r - 2] } else { 0 };
                ok1 = row_ok_u16(ra, rows[r - 1], rows[r], w);
            }
            if ok1 {
                dfs(nr, nc, h, w, max_n, pop + 1, rows, full_mask, out);
            }
            rows[r] &= !(1u16 << c);
        }
    }

    let _ = masks_by_pop;
    dfs(1, 1, h, w, max_n, 0, &mut rows, full_mask, &mut out);
    out.into_iter().collect()
}

fn enumerate_all_up_to(max_n: usize) -> Vec<Vec<Vec<Cell>>> {
    let mut boxes = Vec::new();
    for h in 2..=11 {
        for w in h..=13 {
            if h + w > max_n + 8 { continue; }
            boxes.push((h, w));
        }
    }
    let boxes_arc = Arc::new(boxes);
    let next_idx = Arc::new(Mutex::new(0usize));
    let merged = Arc::new(Mutex::new(HashSet::<Vec<Cell>>::new()));
    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let ba = Arc::clone(&boxes_arc);
        let ni = Arc::clone(&next_idx);
        let mg = Arc::clone(&merged);
        handles.push(thread::spawn(move || {
            let mut loc = Vec::new();
            loop {
                let idx = {
                    let mut g = ni.lock().unwrap();
                    if *g >= ba.len() { break; }
                    let c = *g; *g += 1; c
                };
                let (h, w) = ba[idx];
                loc.extend(enumerate_box_u16(h, w, max_n));
            }
            let mut m = mg.lock().unwrap();
            for p in loc { m.insert(p); }
        }));
    }
    for h in handles { h.join().unwrap(); }
    let all = Arc::try_unwrap(merged).ok().unwrap().into_inner().unwrap();
    let mut by_n = vec![Vec::new(); max_n + 1];
    for p in all {
        let n = p.len();
        if n <= max_n { by_n[n].push(p); }
    }
    for l in &mut by_n { l.sort(); }
    by_n
}

// ============================================================================
// PART 3: FAST SPARSE B3/S23 SIMULATOR, 1-BIT & 2-BIT SELF-REPAIR CENSUS
// ============================================================================

fn step_b3s23(cells: &[Cell]) -> Vec<Cell> {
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
    for (p, cnt) in counts {
        if live.contains(&p) {
            if cnt == 2 || cnt == 3 { nxt.push(p); }
        } else if cnt == 3 { nxt.push(p); }
    }
    nxt.sort_unstable();
    nxt
}

fn relax_homeo_check(pert: &[Cell], orig_canon: &[Cell], max_steps: usize, max_pop: usize) -> (bool, usize, bool) {
    // Returns (is_pure_self_repair, tau_heal, is_extinct)
    if pert.is_empty() { return (false, 0, true); }
    let mut seen: HashMap<Vec<Cell>, usize> = HashMap::new();
    let mut cur = pert.to_vec();
    for t in 0..=max_steps {
        if cur.is_empty() { return (false, t, true); }
        if cur.len() > max_pop { return (false, t, false); }
        let nc = norm_cells(&cur);
        if let Some(&t0) = seen.get(&nc) {
            let cc = d4_canonical(&cur);
            return (cc == orig_canon, t0, false);
        }
        seen.insert(nc, t);
        cur = step_b3s23(&cur);
    }
    (false, max_steps, false)
}

fn to_ascii(cells: &[Cell]) -> String {
    let nc = norm_cells(cells);
    let mr = nc.iter().map(|&(r, _)| r).max().unwrap_or(0);
    let mc = nc.iter().map(|&(_, c)| c).max().unwrap_or(0);
    let set: HashSet<Cell> = nc.into_iter().collect();
    (0..=mr).map(|r| (0..=mc).map(|c| if set.contains(&(r, c)) { 'O' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("\\n")
}

struct Eval1Bit {
    n: usize,
    n_eff: usize,
    rep1_del: usize,
    rep1_ins: usize,
    rep_multi: usize,
    ext: usize,
    multi_records: Vec<(usize, String, String, usize)>, // (n, ascii, flip, tau)
}

fn eval_1bit(cells: &[Cell]) -> Eval1Bit {
    let orig_canon = d4_canonical(cells);
    let live: HashSet<Cell> = cells.iter().copied().collect();
    let mut supp = HashSet::new();
    for &(r, c) in cells {
        for dr in -2..=2 { for dc in -2..=2 { supp.insert((r + dr, c + dc)); } }
    }
    let mut supp_vec: Vec<Cell> = supp.into_iter().collect();
    supp_vec.sort_unstable();
    let mut base = cells.to_vec();
    base.sort_unstable();
    let base_next = step_b3s23(&base);

    let mut n_eff = 0usize;
    let mut rep1_del = 0usize;
    let mut rep1_ins = 0usize;
    let mut rep_multi = 0usize;
    let mut ext = 0usize;
    let mut multi_records = Vec::new();

    for cell in supp_vec {
        let is_del = live.contains(&cell);
        let pert: Vec<Cell> = if is_del {
            base.iter().copied().filter(|&p| p != cell).collect()
        } else {
            let mut d1 = false;
            for dr in -1..=1 { for dc in -1..=1 { if live.contains(&(cell.0 + dr, cell.1 + dc)) { d1 = true; break; } } if d1 { break; } }
            let mut v = base.clone();
            v.push(cell);
            v.sort_unstable();
            if !d1 && step_b3s23(&v) == base_next { continue; }
            v
        };
        n_eff += 1;
        let nxt1 = step_b3s23(&pert);
        if nxt1 == base {
            if is_del { rep1_del += 1; } else { rep1_ins += 1; }
            continue;
        }
        let (is_self, tau, is_ext) = relax_homeo_check(&pert, &orig_canon, 800, 450);
        if is_ext { ext += 1; }
        else if is_self {
            rep_multi += 1;
            multi_records.push((
                cells.len(),
                to_ascii(cells),
                format!("{}({},{})", if is_del { "del" } else { "ins" }, cell.0, cell.1),
                tau,
            ));
        }
    }

    Eval1Bit { n: cells.len(), n_eff, rep1_del, rep1_ins, rep_multi, ext, multi_records }
}

struct Eval2Bit {
    n: usize,
    ascii: String,
    n_pairs: usize,
    rep_2del: usize,
    tot_2del: usize,
    rep_swap: usize,
    tot_swap: usize,
    rep_2ins: usize,
    tot_2ins: usize,
    rep_total: usize,
    best_example: String,
}

fn eval_2bit(cells: &[Cell]) -> Eval2Bit {
    let orig_canon = d4_canonical(cells);
    let live: HashSet<Cell> = cells.iter().copied().collect();
    let mut s1: HashSet<Cell> = HashSet::new();
    for &(r, c) in cells {
        for dr in -1..=1 { for dc in -1..=1 { s1.insert((r + dr, c + dc)); } }
    }
    let mut s1_vec: Vec<Cell> = s1.into_iter().collect();
    s1_vec.sort_unstable();
    let m = s1_vec.len();

    let mut rep_2del = 0usize; let mut tot_2del = 0usize;
    let mut rep_swap = 0usize; let mut tot_swap = 0usize;
    let mut rep_2ins = 0usize; let mut tot_2ins = 0usize;
    let mut best_example = String::new();

    for i in 0..m {
        let ci = s1_vec[i];
        let di = live.contains(&ci);
        for j in (i + 1)..m {
            let cj = s1_vec[j];
            let dj = live.contains(&cj);
            let mut pert = Vec::with_capacity(cells.len() + 2);
            for &p in cells {
                if p != ci && p != cj { pert.push(p); }
            }
            if !di { pert.push(ci); }
            if !dj { pert.push(cj); }
            pert.sort_unstable();

            let (is_self, tau, _) = relax_homeo_check(&pert, &orig_canon, 500, 350);
            if di && dj {
                tot_2del += 1;
                if is_self {
                    rep_2del += 1;
                    if best_example.is_empty() {
                        best_example = format!("2del:({},{})+({},{})@t={}", ci.0, ci.1, cj.0, cj.1, tau);
                    }
                }
            } else if !di && !dj {
                tot_2ins += 1;
                if is_self {
                    rep_2ins += 1;
                    if best_example.is_empty() {
                        best_example = format!("2ins:({},{})+({},{})@t={}", ci.0, ci.1, cj.0, cj.1, tau);
                    }
                }
            } else {
                tot_swap += 1;
                if is_self {
                    rep_swap += 1;
                    if best_example.is_empty() {
                        best_example = format!("swap:({},{})+({},{})@t={}", ci.0, ci.1, cj.0, cj.1, tau);
                    }
                }
            }
        }
    }
    let rep_total = rep_2del + rep_swap + rep_2ins;
    Eval2Bit {
        n: cells.len(),
        ascii: to_ascii(cells),
        n_pairs: m * (m - 1) / 2,
        rep_2del, tot_2del, rep_swap, tot_swap, rep_2ins, tot_2ins, rep_total,
        best_example,
    }
}

fn main() {
    let t_start = Instant::now();
    println!("=== [1] THEOREM 4 FORMAL LOCAL CERTIFICATE VERIFIER ===");
    let (nodes, non_block, side_viol) = verify_theorem4_certificate();
    println!("  Search tree nodes={}, non_block_counterexamples={}, side_halo_violations={}",
             nodes, non_block, side_viol);
    assert_eq!(non_block, 0);
    assert_eq!(side_viol, 0);

    println!("\n=== [2] ULTRA-FAST U16 STRICT STILL-LIFE ENUMERATION (N=4..14) ===");
    let t_enum = Instant::now();
    let max_n = 14usize;
    let by_n = enumerate_all_up_to(max_n);
    let expected = [
        (4,2usize),(5,1),(6,5),(7,4),(8,9),(9,10),
        (10,25),(11,46),(12,121),(13,240),(14,619),
    ];
    println!("  Enumeration finished in {:.2}s", t_enum.elapsed().as_secs_f64());
    let mut all_pats = Vec::new();
    let mut pats_n12 = Vec::new();
    for &(n, exp) in &expected {
        println!("  N={:2}: count={:4} (OEIS={:4})", n, by_n[n].len(), exp);
        if by_n[n].len() != exp {
            eprintln!("ERROR: OEIS mismatch at N={}!", n);
            std::process::exit(2);
        }
        for p in &by_n[n] {
            all_pats.push(p.clone());
            if n <= 12 { pats_n12.push(p.clone()); }
        }
    }
    println!("  Total strict still lifes N=4..15: {}", all_pats.len());

    println!("\n=== [3] 1-BIT PERTURBATION CENSUS ACROSS ALL {} SPECIES ===", all_pats.len());
    let t_1b = Instant::now();
    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let eval1_list: Vec<Eval1Bit> = {
        let pa = Arc::new(all_pats);
        let ni = Arc::new(Mutex::new(0usize));
        let ov = Arc::new(Mutex::new(Vec::new()));
        let mut hs = Vec::new();
        for _ in 0..n_threads {
            let p_ref = Arc::clone(&pa); let i_ref = Arc::clone(&ni); let o_ref = Arc::clone(&ov);
            hs.push(thread::spawn(move || {
                let mut loc = Vec::new();
                loop {
                    let i = { let mut g = i_ref.lock().unwrap(); if *g >= p_ref.len() { break; } let c = *g; *g += 1; c };
                    loc.push(eval_1bit(&p_ref[i]));
                }
                o_ref.lock().unwrap().extend(loc);
            }));
        }
        for h in hs { h.join().unwrap(); }
        Arc::try_unwrap(ov).ok().unwrap().into_inner().unwrap()
    };
    println!("  1-bit census finished in {:.2}s", t_1b.elapsed().as_secs_f64());

    let mut by_n_map: HashMap<usize, Vec<&Eval1Bit>> = HashMap::new();
    let mut all_multi = Vec::new();
    for e in &eval1_list {
        by_n_map.entry(e.n).or_default().push(e);
        all_multi.extend(e.multi_records.iter().cloned());
    }
    let mut json_1b = Vec::new();
    println!("  N  #SL  1Step%  Multi%   p_H%   max(del/N)  max(ins/N)  (1del, 1ins, multi)");
    for n in 4..=14 {
        let grp = &by_n_map[&n];
        let cnt = grp.len() as f64;
        let f1 = grp.iter().filter(|e| e.rep1_del + e.rep1_ins > 0).count() as f64 / cnt;
        let fm = grp.iter().filter(|e| e.rep_multi > 0).count() as f64 / cnt;
        let mh = grp.iter().map(|e| (e.rep1_del + e.rep1_ins + e.rep_multi) as f64 / e.n_eff as f64).sum::<f64>() / cnt;
        let max_del = grp.iter().map(|e| e.rep1_del as f64 / e.n as f64).fold(0.0f64, f64::max);
        let max_ins = grp.iter().map(|e| e.rep1_ins as f64 / e.n as f64).fold(0.0f64, f64::max);
        let s_del: usize = grp.iter().map(|e| e.rep1_del).sum();
        let s_ins: usize = grp.iter().map(|e| e.rep1_ins).sum();
        let s_mul: usize = grp.iter().map(|e| e.rep_multi).sum();
        println!("  {:2} {:4}  {:5.1}%  {:5.1}%  {:5.2}%    {:6.3}      {:6.3}    ({}, {}, {})",
                 n, grp.len(), 100.0*f1, 100.0*fm, 100.0*mh, max_del, max_ins, s_del, s_ins, s_mul);
        json_1b.push(format!(
            "{{\"n\":{},\"count\":{},\"frac_1step\":{:.6},\"frac_multi\":{:.6},\"mean_p_homeo\":{:.6},\"max_del_frac\":{:.6},\"max_ins_frac\":{:.6},\"sum_1del\":{},\"sum_1ins\":{},\"sum_multi\":{}}}",
            n, grp.len(), f1, fm, mh, max_del, max_ins, s_del, s_ins, s_mul
        ));
    }
    println!("  Total multi-step dynamic repair instances (N=4..15): {}", all_multi.len());

    println!("\n=== [4] EXHAUSTIVE 2-BIT FAULT-TOLERANCE CENSUS (N=4..12, {} SPECIES) ===", pats_n12.len());
    let t_2b = Instant::now();
    let mut eval2_list: Vec<Eval2Bit> = {
        let pa = Arc::new(pats_n12);
        let ni = Arc::new(Mutex::new(0usize));
        let ov = Arc::new(Mutex::new(Vec::new()));
        let mut hs = Vec::new();
        for _ in 0..n_threads {
            let p_ref = Arc::clone(&pa); let i_ref = Arc::clone(&ni); let o_ref = Arc::clone(&ov);
            hs.push(thread::spawn(move || {
                let mut loc = Vec::new();
                loop {
                    let i = { let mut g = i_ref.lock().unwrap(); if *g >= p_ref.len() { break; } let c = *g; *g += 1; c };
                    loc.push(eval_2bit(&p_ref[i]));
                }
                o_ref.lock().unwrap().extend(loc);
            }));
        }
        for h in hs { h.join().unwrap(); }
        Arc::try_unwrap(ov).ok().unwrap().into_inner().unwrap()
    };
    println!("  2-bit census finished in {:.2}s", t_2b.elapsed().as_secs_f64());

    eval2_list.sort_by(|a, b| {
        let ra = a.rep_total as f64 / a.n_pairs as f64;
        let rb = b.rep_total as f64 / b.n_pairs as f64;
        rb.partial_cmp(&ra).unwrap()
    });
    println!("  Top 15 Double-Error-Correcting Still Lifes (N=4..12):");
    for (i, e) in eval2_list.iter().take(15).enumerate() {
        println!("    #{:2} N={:2} pairs={:4} tot={:3} ({:5.2}%) 2del={:2}/{:2} swap={:2}/{:3} 2ins={:2}/{:3} [{}]",
                 i + 1, e.n, e.n_pairs, e.rep_total, 100.0 * e.rep_total as f64 / e.n_pairs as f64,
                 e.rep_2del, e.tot_2del, e.rep_swap, e.tot_swap, e.rep_2ins, e.tot_2ins, e.best_example);
    }

    let out_path = r"C:\Users\koto\.gemini\antigravity\scratch\life-game-research\data\pillar5_results.json";
    let mut f = File::create(out_path).unwrap();
    let multi_json: Vec<String> = all_multi.iter().map(|(n, art, flp, tau)| {
        format!("{{\"n\":{},\"ascii\":\"{}\",\"flip\":\"{}\",\"tau\":{}}}", n, art, flp, tau)
    }).collect();
    let e2_json: Vec<String> = eval2_list.iter().map(|e| {
        format!(
            "{{\"n\":{},\"ascii\":\"{}\",\"n_pairs\":{},\"rep_2del\":{},\"tot_2del\":{},\"rep_swap\":{},\"tot_swap\":{},\"rep_2ins\":{},\"tot_2ins\":{},\"rep_total\":{},\"p_2bit\":{:.6},\"best_example\":\"{}\"}}",
            e.n, e.ascii, e.n_pairs, e.rep_2del, e.tot_2del, e.rep_swap, e.tot_swap, e.rep_2ins, e.tot_2ins, e.rep_total,
            e.rep_total as f64 / e.n_pairs as f64, e.best_example
        )
    }).collect();

    write!(
        f,
        "{{\n  \"theorem4_certificate\": {{\"nodes\": {}, \"non_block\": {}, \"side_halo_violations\": {}}},\n  \"by_n_15\": [{}],\n  \"multi_step_all\": [{}],\n  \"two_bit_n12\": [{}]\n}}\n",
        nodes, non_block, side_viol, json_1b.join(", "), multi_json.join(", "), e2_json.join(", ")
    ).unwrap();
    println!("\nSaved Pillar 5 results to {} (elapsed {:.2}s)", out_path, t_start.elapsed().as_secs_f64());
}
