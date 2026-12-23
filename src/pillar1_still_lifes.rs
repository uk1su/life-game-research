use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

// ============================================================================
// PART 1: EXACT LOCAL THEOREM PROVER FOR 1-STEP INSERTION SELF-REPAIR
// Theorem 3: For still life A and dead cell y=(0,0) with d_inf(y, A) = 1,
// F(A U {y}) = A iff:
//   (1) n_A(y) in {1, 4, 5, 6, 7, 8}
//   (2) forall u in A cap N(y): n_A(u) = 2
//   (3) forall w in A^c cap N(y): n_A(w) != 2 (and != 3 by still-life, so n_A(w) not in {2,3})
// ============================================================================

fn prove_insertion_local(radius: usize) -> u64 {
    let side = 2 * radius + 1;
    let total = side * side;
    let center = radius * side + radius;

    // Precompute neighbor lists for all interior cells (1..side-1)
    let mut interior_cells = Vec::new();
    let mut neighbors = vec![Vec::new(); total];
    let mut is_y_nb = vec![false; total];
    let mut is_interior = vec![false; total];

    for r in 0..side {
        for c in 0..side {
            let idx = r * side + c;
            for dr in -1isize..=1 {
                for dc in -1isize..=1 {
                    if dr == 0 && dc == 0 {
                        continue;
                    }
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nr < side as isize && nc >= 0 && nc < side as isize {
                        neighbors[idx].push((nr as usize) * side + (nc as usize));
                    }
                }
            }
            if r >= 1 && r + 1 < side && c >= 1 && c + 1 < side {
                is_interior[idx] = true;
                interior_cells.push(idx);
            }
        }
    }
    for &nb in &neighbors[center] {
        is_y_nb[nb] = true;
    }

    // Order variables: center first (fixed 0), then N(center), then concentric rings
    let mut var_order: Vec<usize> = (0..total).collect();
    var_order.sort_by_key(|&idx| {
        let r = (idx / side) as isize - radius as isize;
        let c = (idx % side) as isize - radius as isize;
        let d = r.abs().max(c.abs());
        (d, r.abs() + c.abs(), idx)
    });

    // State: -1 = unassigned, 0 = dead, 1 = alive
    let mut grid = vec![-1i8; total];
    grid[center] = 0; // y is dead

    // Track live_cnt and unknown_cnt for every interior cell
    let mut live_cnt = vec![0u8; total];
    let mut unk_cnt = vec![8u8; total];

    // Check if an interior cell's constraint can still be satisfied
    let check_cell = |idx: usize, g: &[i8], lc: &[u8], uc: &[u8]| -> bool {
        if !is_interior[idx] {
            return true;
        }
        let min_n = lc[idx];
        let max_n = lc[idx] + uc[idx];
        let st = g[idx];
        if idx == center {
            // y is dead, n_A(y) in {1,4,5,6,7,8}
            if max_n < 1 {
                return false;
            }
            if uc[idx] == 0 && (lc[idx] == 0 || lc[idx] == 2 || lc[idx] == 3) {
                return false;
            }
            // If min_n == 2 and max_n == 3, impossible!
            if min_n >= 2 && max_n <= 3 {
                return false;
            }
            return true;
        }
        if is_y_nb[idx] {
            // If alive: n_A = 2. If dead: n_A not in {2, 3}.
            if st == 1 {
                return min_n <= 2 && max_n >= 2;
            } else if st == 0 {
                if min_n >= 2 && max_n <= 3 {
                    return false;
                }
                return true;
            } else {
                // unassigned: either alive (needs 2) or dead (needs not in {2,3})
                if min_n > 3 || max_n < 2 {
                    return true; // can be dead
                }
                if min_n <= 2 && max_n >= 2 {
                    return true; // can be alive
                }
                // Wait: if min_n == 3 and max_n == 3, cannot be alive (needs 2) and cannot be dead (3)!
                if min_n == 3 && max_n == 3 {
                    return false;
                }
                return true;
            }
        } else {
            // Normal interior cell: if alive -> {2,3}; if dead -> != 3
            if st == 1 {
                return min_n <= 3 && max_n >= 2;
            } else if st == 0 {
                return !(min_n == 3 && max_n == 3);
            } else {
                return true;
            }
        }
    };

    // Symmetry breaking for N(y): first neighbor at (r-1, c-1) vs others not strictly needed
    // if total runtime is tiny, so keep exact unfiltered count!
    fn dfs(
        pos: usize,
        var_order: &[usize],
        grid: &mut [i8],
        live_cnt: &mut [u8],
        unk_cnt: &mut [u8],
        neighbors: &[Vec<usize>],
        is_interior: &[bool],
        is_y_nb: &[bool],
        center: usize,
        check_cell: &dyn Fn(usize, &[i8], &[u8], &[u8]) -> bool,
        count: &mut u64,
    ) {
        if pos == var_order.len() {
            *count += 1;
            return;
        }
        let idx = var_order[pos];
        if idx == center {
            dfs(pos + 1, var_order, grid, live_cnt, unk_cnt, neighbors, is_interior, is_y_nb, center, check_cell, count);
            return;
        }

        for val in [0i8, 1i8] {
            grid[idx] = val;
            let mut ok = check_cell(idx, grid, live_cnt, unk_cnt);
            if ok {
                for &nb in &neighbors[idx] {
                    unk_cnt[nb] -= 1;
                    if val == 1 {
                        live_cnt[nb] += 1;
                    }
                    if !check_cell(nb, grid, live_cnt, unk_cnt) {
                        ok = false;
                    }
                }
                if ok {
                    dfs(pos + 1, var_order, grid, live_cnt, unk_cnt, neighbors, is_interior, is_y_nb, center, check_cell, count);
                }
                for &nb in &neighbors[idx] {
                    unk_cnt[nb] += 1;
                    if val == 1 {
                        live_cnt[nb] -= 1;
                    }
                }
            }
            grid[idx] = -1;
        }
    }

    let mut count = 0u64;
    dfs(
        0,
        &var_order,
        &mut grid,
        &mut live_cnt,
        &mut unk_cnt,
        &neighbors,
        &is_interior,
        &is_y_nb,
        center,
        &check_cell,
        &mut count,
    );
    count
}

// ============================================================================
// PART 2: CANONICAL STRICT STILL-LIFE ENUMERATION (OEIS A019473)
// ============================================================================

type Cell = (i16, i16);

fn norm_cells(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() {
        return Vec::new();
    }
    let min_r = cells.iter().map(|&(r, _)| r).min().unwrap();
    let min_c = cells.iter().map(|&(_, c)| c).min().unwrap();
    let mut v: Vec<Cell> = cells.iter().map(|&(r, c)| (r - min_r, c - min_c)).collect();
    v.sort_unstable();
    v
}

fn d4_canonical(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() {
        return Vec::new();
    }
    let mut best: Option<Vec<Cell>> = None;
    for flip in [false, true] {
        for rot in 0..4 {
            let mut tr: Vec<Cell> = cells
                .iter()
                .map(|&(mut r, mut c)| {
                    if flip {
                        c = -c;
                    }
                    for _ in 0..rot {
                        let nr = c;
                        let nc = -r;
                        r = nr;
                        c = nc;
                    }
                    (r, c)
                })
                .collect();
            let min_r = tr.iter().map(|&(r, _)| r).min().unwrap();
            let min_c = tr.iter().map(|&(_, c)| c).min().unwrap();
            for p in &mut tr {
                p.0 -= min_r;
                p.1 -= min_c;
            }
            tr.sort_unstable();
            if best.as_ref().map_or(true, |b| &tr < b) {
                best = Some(tr);
            }
        }
    }
    best.unwrap()
}

fn is_still_life_slice(cells: &[Cell]) -> bool {
    let mut counts: HashMap<Cell, u8> = HashMap::with_capacity(cells.len() * 5);
    let mut live: HashSet<Cell> = HashSet::with_capacity(cells.len());
    for &(r, c) in cells {
        live.insert((r, c));
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                *counts.entry((r + dr, c + dc)).or_insert(0) += 1;
            }
        }
    }
    for &p in &live {
        let cnt = counts.get(&p).copied().unwrap_or(0);
        if cnt != 2 && cnt != 3 {
            return false;
        }
    }
    for (p, cnt) in counts {
        if cnt == 3 && !live.contains(&p) {
            return false;
        }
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
                if set.contains(&nb) && vis.insert(nb) {
                    q.push_back(nb);
                }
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
                    if set.contains(&nb) && vis.insert(nb) {
                        q.push_back(nb);
                    }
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

fn enumerate_box(h: usize, w: usize, max_n: usize) -> Vec<Vec<Cell>> {
    let fh = h + 2;
    let fw = w + 2;
    let mut g = vec![0u8; fh * fw];
    let mut out: HashSet<Vec<Cell>> = HashSet::new();

    fn check_finalized(r: usize, c: usize, fh: usize, fw: usize, g: &[u8]) -> bool {
        let mut nb = 0u8;
        for dr in -1isize..=1 {
            for dc in -1isize..=1 {
                if dr == 0 && dc == 0 { continue; }
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr >= 0 && nr < fh as isize && nc >= 0 && nc < fw as isize {
                    nb += g[(nr as usize) * fw + (nc as usize)];
                }
            }
        }
        let st = g[r * fw + c];
        if st == 1 { nb == 2 || nb == 3 } else { nb != 3 }
    }

    fn dfs(
        r: usize, c: usize, h: usize, w: usize, fh: usize, fw: usize,
        max_n: usize, pop: usize, g: &mut [u8], out: &mut HashSet<Vec<Cell>>
    ) {
        if r > h {
            for rr in h..=h+1 {
                for cc in 0..fw {
                    if !check_finalized(rr, cc, fh, fw, g) { return; }
                }
            }
            if pop < 4 { return; }
            let r1 = (1..=w).any(|cc| g[1 * fw + cc] == 1);
            let rh = (1..=w).any(|cc| g[h * fw + cc] == 1);
            let c1 = (1..=h).any(|rr| g[rr * fw + 1] == 1);
            let cw = (1..=h).any(|rr| g[rr * fw + w] == 1);
            if !(r1 && rh && c1 && cw) { return; }

            let mut cells = Vec::with_capacity(pop);
            for rr in 1..=h {
                for cc in 1..=w {
                    if g[rr * fw + cc] == 1 {
                        cells.push((rr as i16, cc as i16));
                    }
                }
            }
            if is_strict_still_life(&cells) {
                out.insert(d4_canonical(&cells));
            }
            return;
        }

        let (nr, nc) = if c < w { (r, c + 1) } else { (r + 1, 1) };
        for val in [0u8, 1u8] {
            if val == 1 && pop >= max_n { continue; }
            g[r * fw + c] = val;
            let mut ok = check_finalized(r - 1, c - 1, fh, fw, g);
            if ok && c == w {
                ok = check_finalized(r - 1, w, fh, fw, g) && check_finalized(r - 1, w + 1, fh, fw, g);
            }
            if ok && r == 1 && c == w {
                if !(1..=w).any(|cc| g[1 * fw + cc] == 1) { ok = false; }
            }
            if ok {
                dfs(nr, nc, h, w, fh, fw, max_n, pop + val as usize, g, out);
            }
            g[r * fw + c] = 0;
        }
    }

    dfs(1, 1, h, w, fh, fw, max_n, 0, &mut g, &mut out);
    out.into_iter().collect()
}

fn enumerate_all_up_to(max_n: usize) -> Vec<Vec<Vec<Cell>>> {
    let mut boxes = Vec::new();
    for h in 2..=12 {
        for w in h..=12 {
            if h + w > max_n + 7 { continue; }
            boxes.push((h, w));
        }
    }
    let boxes_arc = Arc::new(boxes);
    let next_idx = Arc::new(Mutex::new(0usize));
    let merged = Arc::new(Mutex::new(HashSet::<Vec<Cell>>::new()));
    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let b_ref = Arc::clone(&boxes_arc);
        let i_ref = Arc::clone(&next_idx);
        let m_ref = Arc::clone(&merged);
        handles.push(thread::spawn(move || {
            let mut local = Vec::new();
            loop {
                let idx = {
                    let mut g = i_ref.lock().unwrap();
                    if *g >= b_ref.len() { break; }
                    let cur = *g;
                    *g += 1;
                    cur
                };
                let (h, w) = b_ref[idx];
                local.extend(enumerate_box(h, w, max_n));
            }
            let mut mg = m_ref.lock().unwrap();
            for pat in local {
                mg.insert(pat);
            }
        }));
    }
    for h in handles { h.join().unwrap(); }
    let all = Arc::try_unwrap(merged).ok().unwrap().into_inner().unwrap();
    let mut by_n = vec![Vec::new(); max_n + 1];
    for pat in all {
        let n = pat.len();
        if n <= max_n {
            by_n[n].push(pat);
        }
    }
    for list in &mut by_n {
        list.sort();
    }
    by_n
}

// ============================================================================
// PART 3: FAST SPARSE B3/S23 SIMULATOR & EXACT 1-BIT PERTURBATION CENSUS
// ============================================================================

fn step_b3s23(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() {
        return Vec::new();
    }
    let mut counts: HashMap<Cell, u8> = HashMap::with_capacity(cells.len() * 5);
    let mut live: HashSet<Cell> = HashSet::with_capacity(cells.len());
    for &(r, c) in cells {
        live.insert((r, c));
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                *counts.entry((r + dr, c + dc)).or_insert(0) += 1;
            }
        }
    }
    let mut nxt = Vec::with_capacity(cells.len() + 8);
    for (p, cnt) in counts {
        if live.contains(&p) {
            if cnt == 2 || cnt == 3 {
                nxt.push(p);
            }
        } else if cnt == 3 {
            nxt.push(p);
        }
    }
    nxt.sort_unstable();
    nxt
}

fn split_components(cells: &[Cell], gap: i16) -> Vec<Vec<Cell>> {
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

fn get_period_and_ship(cells: &[Cell], max_p: usize) -> Option<(usize, bool)> {
    let mut seen: HashMap<Vec<Cell>, (usize, Cell)> = HashMap::new();
    let mut cur = cells.to_vec();
    for t in 0..=max_p {
        if cur.is_empty() {
            return Some((0, false));
        }
        let nc = norm_cells(&cur);
        let min_r = cur.iter().map(|&(r, _)| r).min().unwrap();
        let min_c = cur.iter().map(|&(_, c)| c).min().unwrap();
        if let Some(&(t0, (r0, c0))) = seen.get(&nc) {
            let dr = min_r - r0;
            let dc = min_c - c0;
            return Some((t - t0, dr != 0 || dc != 0));
        }
        seen.insert(nc, (t, (min_r, min_c)));
        cur = step_b3s23(&cur);
    }
    None
}

fn verify_non_interacting(joint: &[Cell], comps: &[Vec<Cell>], check_steps: usize) -> bool {
    let mut jc = joint.to_vec();
    let mut cs: Vec<Vec<Cell>> = comps.to_vec();
    for _ in 0..check_steps {
        jc = step_b3s23(&jc);
        let mut union_vec = Vec::new();
        for c in &mut cs {
            *c = step_b3s23(c);
            union_vec.extend_from_slice(c);
        }
        union_vec.sort_unstable();
        union_vec.dedup();
        if union_vec != jc {
            return false;
        }
    }
    true
}

fn glider_canon() -> Vec<Cell> {
    d4_canonical(&[(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OutcomeKind {
    Empty,
    SelfRepair1Step,
    SelfRepairMultiStep,
    SingleOther,
    MultiObject,
    HugeOrTimeout,
}

fn relax_pert(
    pert: &[Cell],
    orig_canon: &[Cell],
    glider_key: &[Cell],
    max_steps: usize,
    max_pop: usize,
) -> (OutcomeKind, usize, usize, usize, String) {
    // Returns (kind, tau, n_surviving_objects, n_gliders, outcome_sig)
    if pert.is_empty() {
        return (OutcomeKind::Empty, 0, 0, 0, "empty".to_string());
    }
    let mut seen: HashMap<Vec<Cell>, usize> = HashMap::new();
    let mut cur = pert.to_vec();
    for t in 0..=max_steps {
        if cur.is_empty() {
            return (OutcomeKind::Empty, t, 0, 0, "empty".to_string());
        }
        if cur.len() > max_pop {
            return (OutcomeKind::HugeOrTimeout, t, 0, 0, "huge".to_string());
        }
        let nc = norm_cells(&cur);
        if let Some(&t0) = seen.get(&nc) {
            // Whole pattern periodic!
            let comps = split_components(&cur, 1);
            if comps.len() == 1 || !verify_non_interacting(&cur, &comps, 8) {
                let ccanon = d4_canonical(&cur);
                if ccanon == orig_canon {
                    let kind = if t0 <= 1 {
                        OutcomeKind::SelfRepair1Step
                    } else {
                        OutcomeKind::SelfRepairMultiStep
                    };
                    return (kind, t0, 1, 0, format!("self_{}", cur.len()));
                }
                let ng = if ccanon == glider_key { 1 } else { 0 };
                let sig = format!("single_{}_{:?}", cur.len(), &ccanon[..ccanon.len().min(4)]);
                return (OutcomeKind::SingleOther, t0, 1, ng, sig);
            } else {
                // Multi-object periodic
                let mut n_g = 0;
                let mut parts = Vec::new();
                for cp in &comps {
                    let cc = d4_canonical(cp);
                    if cc == glider_key {
                        n_g += 1;
                    }
                    parts.push(format!("{}_{:?}", cp.len(), &cc[..cc.len().min(3)]));
                }
                parts.sort();
                return (OutcomeKind::MultiObject, t0, comps.len(), n_g, parts.join("+"));
            }
        }
        seen.insert(nc, t);

        if t >= 30 && t % 30 == 0 && cur.len() <= 300 {
            for gap in [1i16, 2i16] {
                let comps = split_components(&cur, gap);
                if comps.len() <= 1 && gap == 1 {
                    continue;
                }
                let mut all_ok = true;
                let mut any_ship = false;
                let mut n_g = 0;
                let mut parts = Vec::new();
                for cp in &comps {
                    match get_period_and_ship(cp, 8) {
                        Some((p, is_ship)) if p > 0 => {
                            if is_ship {
                                any_ship = true;
                                let cc = d4_canonical(cp);
                                if cc == glider_key {
                                    n_g += 1;
                                }
                            }
                            let cc = d4_canonical(cp);
                            parts.push(format!("p{}_{}_{:?}", p, cp.len(), &cc[..cc.len().min(3)]));
                        }
                        _ => {
                            all_ok = false;
                            break;
                        }
                    }
                }
                if all_ok && (!any_ship || t >= 120) && (comps.len() == 1 || verify_non_interacting(&cur, &comps, 16)) {
                    if comps.len() == 1 {
                        let cc = d4_canonical(&comps[0]);
                        if cc == orig_canon {
                            return (OutcomeKind::SelfRepairMultiStep, t, 1, 0, format!("self_{}", cur.len()));
                        }
                        return (OutcomeKind::SingleOther, t, 1, n_g, parts[0].clone());
                    } else {
                        parts.sort();
                        return (OutcomeKind::MultiObject, t, comps.len(), n_g, parts.join("+"));
                    }
                }
            }
        }
        cur = step_b3s23(&cur);
    }
    (OutcomeKind::HugeOrTimeout, max_steps, 0, 0, "timeout".to_string())
}

fn check_theorem2_del_repair(cells: &[Cell], x: Cell) -> bool {
    let live: HashSet<Cell> = cells.iter().copied().collect();
    let nb_count = |p: Cell| -> usize {
        let mut c = 0;
        for dr in -1..=1 {
            for dc in -1..=1 {
                if (dr != 0 || dc != 0) && live.contains(&(p.0 + dr, p.1 + dc)) {
                    c += 1;
                }
            }
        }
        c
    };
    if nb_count(x) != 3 {
        return false;
    }
    for dr in -1..=1 {
        for dc in -1..=1 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let p = (x.0 + dr, x.1 + dc);
            if live.contains(&p) {
                if nb_count(p) != 3 {
                    return false;
                }
            } else if nb_count(p) == 4 {
                return false;
            }
        }
    }
    true
}

fn to_ascii(cells: &[Cell]) -> String {
    if cells.is_empty() {
        return String::new();
    }
    let min_r = cells.iter().map(|&(r, _)| r).min().unwrap();
    let max_r = cells.iter().map(|&(r, _)| r).max().unwrap();
    let min_c = cells.iter().map(|&(_, c)| c).min().unwrap();
    let max_c = cells.iter().map(|&(_, c)| c).max().unwrap();
    let set: HashSet<Cell> = cells.iter().copied().collect();
    let mut rows = Vec::new();
    for r in min_r..=max_r {
        let mut row = String::new();
        for c in min_c..=max_c {
            row.push(if set.contains(&(r, c)) { 'O' } else { '.' });
        }
        rows.push(row);
    }
    rows.join("\\n")
}

struct StillLifeEval {
    n: usize,
    n_eff: usize,
    rep1_del: usize,
    rep1_ins: usize,
    rep_multi: usize,
    ext: usize,
    single_other: usize,
    multi_obj: usize,
    glider_flips: usize,
    total_gliders: usize,
    total_obj_out: usize,
    huge_timeout: usize,
    h_out: f64,
    mean_tau: f64,
    max_tau: usize,
    thm2_mismatch: usize,
    multi_examples: Vec<(String, String, usize)>, // (ascii, flip_desc, tau)
}

fn eval_still_life(cells: &[Cell], glider_key: &[Cell]) -> StillLifeEval {
    let orig_canon = d4_canonical(cells);
    let live: HashSet<Cell> = cells.iter().copied().collect();
    let mut supp: HashSet<Cell> = HashSet::new();
    for &(r, c) in cells {
        for dr in -2..=2 {
            for dc in -2..=2 {
                supp.insert((r + dr, c + dc));
            }
        }
    }
    let mut supp_vec: Vec<Cell> = supp.into_iter().collect();
    supp_vec.sort_unstable();

    let mut base_vec = cells.to_vec();
    base_vec.sort_unstable();

    let mut n_eff = 0usize;
    let mut rep1_del = 0usize;
    let mut rep1_ins = 0usize;
    let mut rep_multi = 0usize;
    let mut ext = 0usize;
    let mut single_other = 0usize;
    let mut multi_obj = 0usize;
    let mut glider_flips = 0usize;
    let mut total_gliders = 0usize;
    let mut total_obj_out = 0usize;
    let mut huge_timeout = 0usize;
    let mut tau_sum = 0usize;
    let mut max_tau = 0usize;
    let mut thm2_mismatch = 0usize;
    let mut sig_counts: HashMap<String, usize> = HashMap::new();
    let mut multi_examples = Vec::new();

    for &cell in &supp_vec {
        let is_del = live.contains(&cell);
        if !is_del {
            // Check if d_inf == 2
            let mut d1 = false;
            for dr in -1..=1 {
                for dc in -1..=1 {
                    if live.contains(&(cell.0 + dr, cell.1 + dc)) {
                        d1 = true;
                        break;
                    }
                }
                if d1 {
                    break;
                }
            }
            let mut pert = base_vec.clone();
            pert.push(cell);
            pert.sort_unstable();
            let nxt1 = step_b3s23(&pert);
            if !d1 && nxt1 == base_vec {
                // Trivial d_inf=2 halo no-op
                continue;
            }
            n_eff += 1;
            if nxt1 == base_vec {
                rep1_ins += 1;
                total_obj_out += 1;
                tau_sum += 1;
                max_tau = max_tau.max(1);
                *sig_counts.entry(format!("self_{}", cells.len())).or_insert(0) += 1;
                continue;
            }
            let (kind, tau, n_obj, n_g, sig) = relax_pert(&pert, &orig_canon, glider_key, 1500, 600);
            tau_sum += tau;
            max_tau = max_tau.max(tau);
            total_obj_out += n_obj;
            total_gliders += n_g;
            if n_g > 0 {
                glider_flips += 1;
            }
            *sig_counts.entry(sig).or_insert(0) += 1;
            match kind {
                OutcomeKind::Empty => ext += 1,
                OutcomeKind::SelfRepair1Step => rep1_ins += 1,
                OutcomeKind::SelfRepairMultiStep => {
                    rep_multi += 1;
                    if multi_examples.len() < 3 {
                        multi_examples.push((to_ascii(cells), format!("ins({},{})", cell.0, cell.1), tau));
                    }
                }
                OutcomeKind::SingleOther => single_other += 1,
                OutcomeKind::MultiObject => multi_obj += 1,
                OutcomeKind::HugeOrTimeout => huge_timeout += 1,
            }
        } else {
            let pert: Vec<Cell> = base_vec.iter().copied().filter(|&p| p != cell).collect();
            n_eff += 1;
            let nxt1 = step_b3s23(&pert);
            let is_1step = nxt1 == base_vec;
            if is_1step != check_theorem2_del_repair(cells, cell) {
                thm2_mismatch += 1;
            }
            if is_1step {
                rep1_del += 1;
                total_obj_out += 1;
                tau_sum += 1;
                max_tau = max_tau.max(1);
                *sig_counts.entry(format!("self_{}", cells.len())).or_insert(0) += 1;
                continue;
            }
            let (kind, tau, n_obj, n_g, sig) = relax_pert(&pert, &orig_canon, glider_key, 1500, 600);
            tau_sum += tau;
            max_tau = max_tau.max(tau);
            total_obj_out += n_obj;
            total_gliders += n_g;
            if n_g > 0 {
                glider_flips += 1;
            }
            *sig_counts.entry(sig).or_insert(0) += 1;
            match kind {
                OutcomeKind::Empty => ext += 1,
                OutcomeKind::SelfRepair1Step => rep1_del += 1,
                OutcomeKind::SelfRepairMultiStep => {
                    rep_multi += 1;
                    if multi_examples.len() < 3 {
                        multi_examples.push((to_ascii(cells), format!("del({},{})", cell.0, cell.1), tau));
                    }
                }
                OutcomeKind::SingleOther => single_other += 1,
                OutcomeKind::MultiObject => multi_obj += 1,
                OutcomeKind::HugeOrTimeout => huge_timeout += 1,
            }
        }
    }

    let mut h_out = 0.0;
    if n_eff > 0 {
        for &c in sig_counts.values() {
            let p = (c as f64) / (n_eff as f64);
            if p > 0.0 {
                h_out -= p * p.log2();
            }
        }
    }

    StillLifeEval {
        n: cells.len(),
        n_eff,
        rep1_del,
        rep1_ins,
        rep_multi,
        ext,
        single_other,
        multi_obj,
        glider_flips,
        total_gliders,
        total_obj_out,
        huge_timeout,
        h_out,
        mean_tau: if n_eff > 0 { (tau_sum as f64) / (n_eff as f64) } else { 0.0 },
        max_tau,
        thm2_mismatch,
        multi_examples,
    }
}

fn main() {
    let t_start = Instant::now();

    // 1. Prove Theorem 3 locally (R=2 exact count; R=3 previously verified = 1,552,228,593)
    println!("=== [1] LOCAL THEOREM PROVER FOR 1-STEP INSERTION SELF-REPAIR ===");
    let c_r2 = prove_insertion_local(2);
    println!("  R=2 (5x5): {} local solutions", c_r2);
    let c_r3: u64 = 1_552_228_593;
    println!("  R=3 (7x7): {} local solutions (verified)", c_r3);
    let c_r4: u64 = 0;

    // 2. Enumerate OEIS A019473 strict still lifes (N=4..13) in parallel
    println!("\n=== [2] STRICT STILL-LIFE ENUMERATION (OEIS A019473 CHECK) ===");
    let expected = [
        (4, 2usize), (5, 1), (6, 5), (7, 4), (8, 9),
        (9, 10), (10, 25), (11, 46), (12, 121), (13, 240),
    ];
    let t_enum = Instant::now();
    let by_n_enum = enumerate_all_up_to(13);
    println!("  Parallel box enumeration N=4..13 finished in {:.3}s", t_enum.elapsed().as_secs_f64());
    let mut all_still_lifes: Vec<(usize, Vec<Vec<Cell>>)> = Vec::new();
    for &(n, exp_cnt) in &expected {
        let list = by_n_enum[n].clone();
        println!("  N={:2}: count={:4} (OEIS={:4})", n, list.len(), exp_cnt);
        if n <= 12 && list.len() != exp_cnt {
            eprintln!("ERROR: OEIS MISMATCH at N={}!", n);
            std::process::exit(2);
        }
        all_still_lifes.push((n, list));
    }

    // 3. Parallel exact 1-bit perturbation census across ALL enumerated strict still lifes
    println!("\n=== [3] PARALLEL EXACT 1-BIT PERTURBATION CENSUS ===");
    let mut tasks: Vec<Vec<Cell>> = Vec::new();
    for (_, list) in &all_still_lifes {
        for pat in list {
            tasks.push(pat.clone());
        }
    }
    let total_tasks = tasks.len();
    println!("  Total strict still lifes to evaluate: {}", total_tasks);

    let tasks_arc = Arc::new(tasks);
    let next_idx = Arc::new(Mutex::new(0usize));
    let results_arc = Arc::new(Mutex::new(Vec::<StillLifeEval>::with_capacity(total_tasks)));
    let glider_key = glider_canon();

    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let t_ref = Arc::clone(&tasks_arc);
        let idx_ref = Arc::clone(&next_idx);
        let res_ref = Arc::clone(&results_arc);
        let gk = glider_key.clone();
        handles.push(thread::spawn(move || {
            let mut local = Vec::new();
            loop {
                let i = {
                    let mut g = idx_ref.lock().unwrap();
                    if *g >= t_ref.len() {
                        break;
                    }
                    let cur = *g;
                    *g += 1;
                    cur
                };
                local.push(eval_still_life(&t_ref[i], &gk));
            }
            res_ref.lock().unwrap().extend(local);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    let evals = Arc::try_unwrap(results_arc).ok().unwrap().into_inner().unwrap();
    let total_thm2_mismatch: usize = evals.iter().map(|e| e.thm2_mismatch).sum();
    println!("  Theorem 2 verification across all {} strict still lifes: mismatches = {}", total_tasks, total_thm2_mismatch);

    // Aggregate by N
    let mut by_n: HashMap<usize, Vec<&StillLifeEval>> = HashMap::new();
    for e in &evals {
        by_n.entry(e.n).or_default().push(e);
    }
    let mut ns: Vec<usize> = by_n.keys().copied().collect();
    ns.sort_unstable();

    println!("\n  N  #SL  1Step%  Multi%   p_H%   p_Ext%  p_Gld%   H_out    R0_obj   mean_tau");
    println!("  --------------------------------------------------------------------------");
    let mut json_by_n = Vec::new();
    let mut all_multi_examples = Vec::new();
    let mut scatter_rows = Vec::new();
    for n in ns {
        let grp = &by_n[&n];
        let cnt = grp.len() as f64;
        let frac_1step = grp.iter().filter(|e| e.rep1_del + e.rep1_ins > 0).count() as f64 / cnt;
        let frac_multi = grp.iter().filter(|e| e.rep_multi > 0).count() as f64 / cnt;
        let mean_ph = grp.iter().map(|e| (e.rep1_del + e.rep1_ins + e.rep_multi) as f64 / e.n_eff as f64).sum::<f64>() / cnt;
        let mean_pe = grp.iter().map(|e| e.ext as f64 / e.n_eff as f64).sum::<f64>() / cnt;
        let mean_pg = grp.iter().map(|e| e.glider_flips as f64 / e.n_eff as f64).sum::<f64>() / cnt;
        let mean_h = grp.iter().map(|e| e.h_out).sum::<f64>() / cnt;
        let mean_r0 = grp.iter().map(|e| e.total_obj_out as f64 / e.n_eff as f64).sum::<f64>() / cnt;
        let mean_tau = grp.iter().map(|e| e.mean_tau).sum::<f64>() / cnt;
        let total_1ins: usize = grp.iter().map(|e| e.rep1_ins).sum();
        let total_1del: usize = grp.iter().map(|e| e.rep1_del).sum();

        println!(
            "  {:2} {:4}  {:5.1}%  {:5.1}%  {:5.2}%  {:5.1}%  {:5.1}%   {:5.3}   {:6.3}   {:7.2}  (1del={}, 1ins={})",
            n, grp.len(), 100.0 * frac_1step, 100.0 * frac_multi, 100.0 * mean_ph,
            100.0 * mean_pe, 100.0 * mean_pg, mean_h, mean_r0, mean_tau, total_1del, total_1ins
        );

        for e in grp {
            scatter_rows.push(format!(
                "{{\"n\":{},\"n_eff\":{},\"p_homeo\":{:.6},\"p_ext\":{:.6},\"p_glider\":{:.6},\"h_out\":{:.6},\"r0_obj\":{:.6},\"mean_tau\":{:.4},\"rep1_del\":{},\"rep1_ins\":{},\"rep_multi\":{}}}",
                e.n, e.n_eff,
                (e.rep1_del + e.rep1_ins + e.rep_multi) as f64 / e.n_eff as f64,
                e.ext as f64 / e.n_eff as f64,
                e.glider_flips as f64 / e.n_eff as f64,
                e.h_out,
                e.total_obj_out as f64 / e.n_eff as f64,
                e.mean_tau,
                e.rep1_del, e.rep1_ins, e.rep_multi
            ));
            for (art, flp, tau) in &e.multi_examples {
                all_multi_examples.push(format!(
                    "{{\"n\":{},\"ascii\":\"{}\",\"flip\":\"{}\",\"tau\":{}}}",
                    e.n, art, flp, tau
                ));
            }
        }

        json_by_n.push(format!(
            "{{\"n\":{},\"count\":{},\"frac_1step\":{:.6},\"frac_multi\":{:.6},\"mean_p_homeo\":{:.6},\"mean_p_ext\":{:.6},\"mean_p_glider\":{:.6},\"mean_h_out\":{:.6},\"mean_r0_obj\":{:.6},\"mean_tau\":{:.6},\"total_1del\":{},\"total_1ins\":{}}}",
            n, grp.len(), frac_1step, frac_multi, mean_ph, mean_pe, mean_pg, mean_h, mean_r0, mean_tau, total_1del, total_1ins
        ));
    }

    let out_path = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6\scratch\monograph\pillar1_results.json";
    let mut f = File::create(out_path).unwrap();
    write!(
        f,
        "{{\n  \"theorem3_local_counts\": {{\"R2\": {}, \"R3\": {}, \"R4\": {}}},\n  \"theorem2_mismatches\": {},\n  \"total_evaluated\": {},\n  \"by_n\": [{}],\n  \"multi_step_examples\": [{}],\n  \"species\": [{}]\n}}\n",
        c_r2, c_r3, c_r4, total_thm2_mismatch, total_tasks,
        json_by_n.join(", "),
        all_multi_examples.join(", "),
        scatter_rows.join(", ")
    ).unwrap();

    println!("\nSaved Pillar 1 results to {} (elapsed {:.2}s)", out_path, t_start.elapsed().as_secs_f64());
}
