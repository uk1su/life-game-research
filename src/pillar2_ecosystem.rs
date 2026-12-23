use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

type Cell = (i16, i16);

// ============================================================================
// CORE SPARSE & CANONICALIZATION UTILITIES
// ============================================================================

fn norm_cells(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mr = cells.iter().map(|&(r, _)| r).min().unwrap();
    let mc = cells.iter().map(|&(_, c)| c).min().unwrap();
    let mut v: Vec<Cell> = cells.iter().map(|&(r, c)| (r - mr, c - mc)).collect();
    v.sort_unstable();
    v
}

fn d4_transform(cells: &[Cell], flip: bool, rot: usize) -> Vec<Cell> {
    let mut tr: Vec<Cell> = cells.iter().map(|&(mut r, mut c)| {
        if flip { c = -c; }
        for _ in 0..rot { let nr = c; c = -r; r = nr; }
        (r, c)
    }).collect();
    if !tr.is_empty() {
        let mr = tr.iter().map(|&(r, _)| r).min().unwrap();
        let mc = tr.iter().map(|&(_, c)| c).min().unwrap();
        for p in &mut tr { p.0 -= mr; p.1 -= mc; }
        tr.sort_unstable();
    }
    tr
}

fn d4_canonical(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mut best: Option<Vec<Cell>> = None;
    for flip in [false, true] {
        for rot in 0..4 {
            let tr = d4_transform(cells, flip, rot);
            if best.as_ref().map_or(true, |b| &tr < b) {
                best = Some(tr);
            }
        }
    }
    best.unwrap()
}

fn step_b3s23(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mut counts: HashMap<Cell, u8> = HashMap::with_capacity(cells.len() * 5);
    let mut live: HashSet<Cell> = HashSet::with_capacity(cells.len());
    for &(r, c) in cells {
        live.insert((r, c));
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr != 0 || dc != 0 {
                    *counts.entry((r + dr, c + dc)).or_insert(0) += 1;
                }
            }
        }
    }
    let mut nxt = Vec::with_capacity(cells.len() + 8);
    for (p, cnt) in counts {
        if live.contains(&p) {
            if cnt == 2 || cnt == 3 { nxt.push(p); }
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

fn get_period_phases_ship(cells: &[Cell], max_p: usize) -> Option<(usize, Vec<Vec<Cell>>, bool)> {
    let mut seen: HashMap<Vec<Cell>, (usize, Cell)> = HashMap::new();
    let mut cur = cells.to_vec();
    let mut phases = Vec::new();
    for t in 0..=max_p {
        if cur.is_empty() { return Some((0, Vec::new(), false)); }
        let nc = norm_cells(&cur);
        let mr = cur.iter().map(|&(r, _)| r).min().unwrap();
        let mc = cur.iter().map(|&(_, c)| c).min().unwrap();
        if let Some(&(t0, (r0, c0))) = seen.get(&nc) {
            let is_ship = (mr - r0) != 0 || (mc - c0) != 0;
            return Some((t - t0, phases[t0..t].to_vec(), is_ship));
        }
        seen.insert(nc, (t, (mr, mc)));
        phases.push(cur.clone());
        cur = step_b3s23(&cur);
    }
    None
}

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct ObjKey {
    tag: String, // "still", "oscP", "shipP"
    canon: Vec<Cell>,
}

fn canonical_obj_key(cells: &[Cell], max_p: usize) -> Option<(ObjKey, usize, Vec<Vec<Cell>>, bool)> {
    if cells.is_empty() { return None; }
    let (p, phases, is_ship) = get_period_phases_ship(cells, max_p)?;
    if p == 0 { return None; }
    let best = phases.iter().map(|ph| d4_canonical(ph)).min().unwrap();
    let tag = if is_ship {
        format!("ship{}", p)
    } else if p == 1 {
        "still".to_string()
    } else {
        format!("osc{}", p)
    };
    Some((ObjKey { tag, canon: best }, p, phases, is_ship))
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
        if union_vec != jc { return false; }
    }
    true
}

fn to_ascii(cells: &[Cell]) -> String {
    if cells.is_empty() { return String::new(); }
    let nc = norm_cells(cells);
    let mr = nc.iter().map(|&(r, _)| r).max().unwrap();
    let mc = nc.iter().map(|&(_, c)| c).max().unwrap();
    let set: HashSet<Cell> = nc.into_iter().collect();
    let mut rows = Vec::new();
    for r in 0..=mr {
        let mut row = String::new();
        for c in 0..=mc {
            row.push(if set.contains(&(r, c)) { 'O' } else { '.' });
        }
        rows.push(row);
    }
    rows.join("\\n")
}

// ============================================================================
// PART 1: 20,000 NATURAL SOUPS ON 256x256 BITBOARD WITH RIM ESCAPE STRIPPING
// ============================================================================

#[inline]
fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[inline]
fn b3s23_step_256(cur: &[[u64; 4]; 256], nxt: &mut [[u64; 4]; 256]) {
    // Open-zero boundary on 256x256 (rim-stripping removes any approaching gliders before wall)
    let mut row_h0 = [[0u64; 4]; 256];
    let mut row_h1 = [[0u64; 4]; 256];
    for r in 0..256 {
        let w = cur[r];
        for k in 0..4 {
            let left = (w[k] >> 1) | if k > 0 { w[k - 1] << 63 } else { 0 };
            let right = (w[k] << 1) | if k < 3 { w[k + 1] >> 63 } else { 0 };
            let s0 = left ^ right;
            let c0 = left & right;
            let s1 = s0 ^ w[k];
            let c1 = c0 | (s0 & w[k]);
            row_h0[r][k] = s1;
            row_h1[r][k] = c1;
        }
    }
    for r in 0..256 {
        let rp = if r > 0 { r - 1 } else { 0 };
        let rn = if r < 255 { r + 1 } else { 255 };
        for k in 0..4 {
            let a0 = if r > 0 { row_h0[rp][k] } else { 0 };
            let a1 = if r > 0 { row_h1[rp][k] } else { 0 };
            let c0 = if r < 255 { row_h0[rn][k] } else { 0 };
            let c1 = if r < 255 { row_h1[rn][k] } else { 0 };
            // Mid row excludes center bit: left ^ right
            let w = cur[r];
            let left = (w[k] >> 1) | if k > 0 { w[k - 1] << 63 } else { 0 };
            let right = (w[k] << 1) | if k < 3 { w[k + 1] >> 63 } else { 0 };
            let b0 = left ^ right;
            let b1 = left & right;

            // Bit 0 sum: a0 ^ b0 ^ c0
            let s0 = a0 ^ b0 ^ c0;
            let carry0 = (a0 & b0) | (a0 & c0) | (b0 & c0);
            // Bit 1 sum: a1 ^ b1 ^ c1 ^ carry0
            let s1 = a1 ^ b1 ^ c1 ^ carry0;
            // Bit 2 carry: maj(a1,b1,c1) + carry0*(...)
            // Full 4-input bit-1 sum:
            let t0 = a1 ^ b1;
            let g0 = a1 & b1;
            let t1 = c1 ^ carry0;
            let g1 = c1 & carry0;
            let s1_check = t0 ^ t1;
            let _ = s1_check;
            let c_out2 = g0 | g1 | (t0 & t1);
            // Wait: bit 2 can also get carry from bit 1, and bit 3 if >=8, so let's do exact 3-row sum:
            // (a1, a0) + (b1, b0) + (c1, c0) <= 2+2+2+2 = 8:
            let sum_bits_ge4 = c_out2; // true iff total >= 4!
            // If >=4, dead! Otherwise total in 0..=3, exact count is (s1 << 1) | s0!
            let eq3 = !sum_bits_ge4 & s1 & s0;
            let eq2 = !sum_bits_ge4 & s1 & !s0;
            nxt[r][k] = eq3 | (w[k] & eq2);
        }
    }
}

fn board_to_cells(b: &[[u64; 4]; 256]) -> Vec<Cell> {
    let mut cells = Vec::new();
    for r in 0..256 {
        for k in 0..4 {
            let mut w = b[r][k];
            while w != 0 {
                let bit = w.trailing_zeros() as usize;
                let c = k * 64 + bit;
                cells.push((r as i16, c as i16));
                w &= w - 1;
            }
        }
    }
    cells
}

fn clear_rim_escapers(b: &mut [[u64; 4]; 256], escaped: &mut Vec<ObjKey>) {
    // Check if any live cell is in the outer rim [0..14) or [242..256)
    let mut has_rim = false;
    for r in 0..256 {
        if r < 14 || r >= 242 {
            if b[r] != [0; 4] { has_rim = true; break; }
        } else if (b[r][0] & 0x3FFF) != 0 || (b[r][3] & (!0u64 << 50)) != 0 {
            has_rim = true;
            break;
        }
    }
    if !has_rim { return; }

    // Extract all cells in outer 24-cell margin [0..24) or [232..256)
    let mut rim_cells = Vec::new();
    for r in 0..256 {
        for k in 0..4 {
            let mut w = b[r][k];
            while w != 0 {
                let bit = w.trailing_zeros() as usize;
                let c = k * 64 + bit;
                if r < 24 || r >= 232 || c < 24 || c >= 232 {
                    rim_cells.push((r as i16, c as i16));
                }
                w &= w - 1;
            }
        }
    }
    if rim_cells.is_empty() { return; }
    let comps = split_components(&rim_cells, 2);
    for cp in comps {
        // Only remove if it touches the outer 14-cell rim and is isolated from inner core (no cells in [14..242]x[14..242] or whole component is in [0..24] rim)
        let touches_outer14 = cp.iter().any(|&(r, c)| r < 14 || r >= 242 || c < 14 || c >= 242);
        let touches_inner22 = cp.iter().any(|&(r, c)| r >= 22 && r < 234 && c >= 22 && c < 234);
        if touches_outer14 && !touches_inner22 {
            if let Some((key, _, _, true)) = canonical_obj_key(&cp, 12) {
                escaped.push(key);
            }
            for (r, c) in cp {
                b[r as usize][c as usize / 64] &= !(1u64 << (c as usize % 64));
            }
        }
    }
}

fn known_name_map() -> HashMap<ObjKey, &'static str> {
    let raw: &[(&str, &[&str])] = &[
        ("block", &["OO", "OO"]),
        ("beehive", &[".OO.", "O..O", ".OO."]),
        ("loaf", &[".OO.", "O..O", ".O.O", "..O."]),
        ("boat", &["OO.", "O.O", ".O."]),
        ("tub", &[".O.", "O.O", ".O."]),
        ("ship", &["OO.", "O.O", ".OO"]),
        ("pond", &[".OO.", "O..O", "O..O", ".OO."]),
        ("barge", &[".O..", "O.O.", ".O.O", "..O."]),
        ("long_boat", &["OO..", "O.O.", ".O.O", "..O."]),
        ("long_ship", &["OO..", "O.O.", ".O.O", "..OO"]),
        ("eater1", &["OO..", "O.O.", "..O.", "..OO"]),
        ("mango", &[".OO..", "O..O.", ".O..O", "..OO."]),
        ("snake", &["OO.O", "O.OO"]),
        ("aircraft_carrier", &["OO..", "O..O", "..OO"]),
        ("canoe", &["OO...", "O.O..", "...O.", "....O", "...OO"]),
        ("shillelagh", &["OO...", "O..O.", ".OO.O", "....O"]),
        ("long_barge", &[".O...", "O.O..", ".O.O.", "..O.O", "...O."]),
        ("integral", &[".OO..", "O.O..", "..O..", "..O.O", "..OO."]),
        ("hook_with_tail", &["OO...", "O..O.", ".O.O.", "..O..", "..OO."]),
        ("blinker", &["OOO"]),
        ("toad", &[".OOO", "OOO."]),
        ("beacon", &["OO..", "O...", "...O", "..OO"]),
        ("clock", &[".O..", "..OO", "OO..", "..O."]),
        ("glider", &[".O.", "..O", "OOO"]),
        ("lwss", &[".O..O", "O....", "O...O", "OOOO."]),
        ("mwss", &["...O..", ".O...O", "O.....", "O....O", "OOOOO."]),
    ];
    let mut map = HashMap::new();
    for &(name, art) in raw {
        let mut cells = Vec::new();
        for (r, line) in art.iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                if ch == 'O' { cells.push((r as i16, c as i16)); }
            }
        }
        if let Some((key, _, _, _)) = canonical_obj_key(&cells, 16) {
            map.insert(key, name);
        }
    }
    map
}

fn run_soup_census(n_soups: usize) -> (HashMap<ObjKey, usize>, usize, usize) {
    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let next_idx = Arc::new(Mutex::new(0usize));
    let merged = Arc::new(Mutex::new((HashMap::<ObjKey, usize>::new(), 0usize, 0usize)));

    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let idx_ref = Arc::clone(&next_idx);
        let m_ref = Arc::clone(&merged);
        handles.push(thread::spawn(move || {
            let mut local_counts: HashMap<ObjKey, usize> = HashMap::new();
            let mut local_settled = 0usize;
            let mut local_unsettled = 0usize;
            let mut b1 = [[0u64; 4]; 256];
            let mut b2 = [[0u64; 4]; 256];

            loop {
                let soup_id = {
                    let mut g = idx_ref.lock().unwrap();
                    if *g >= n_soups { break; }
                    let c = *g;
                    *g += 1;
                    c
                };
                b1 = [[0u64; 4]; 256];
                let mut rng = (soup_id as u64).wrapping_add(1).wrapping_mul(0x9e3779b97f4a7c15);
                for r in 120..136 {
                    let mut w = 0u64;
                    for c in 0..16 {
                        if (splitmix64(&mut rng) >> 11) < ((0.375 * ((1u64 << 53) as f64)) as u64) {
                            w |= 1u64 << (56 + c - 64); // c in 120..136 -> word 1 (bits 56..63) & word 2 (bits 0..7)
                        }
                    }
                    let _ = w;
                }
                // Clean placement at r in 120..136, c in 120..136
                let mut rng = (soup_id as u64).wrapping_add(1234567);
                for r in 120..136 {
                    for c in 120..136 {
                        // p = 0.375 = 3/8
                        if (splitmix64(&mut rng) & 7) < 3 {
                            b1[r][c / 64] |= 1u64 << (c % 64);
                        }
                    }
                }

                let mut escaped = Vec::new();
                let mut stable_hash_prev = 0u64;
                let mut same_pop_streak = 0usize;
                let mut prev_pop = 0usize;
                let mut settled = false;

                for t in 0..1500 {
                    b3s23_step_256(&b1, &mut b2);
                    b1 = b2;
                    if t >= 80 && t % 8 == 0 {
                        clear_rim_escapers(&mut b1, &mut escaped);
                    }
                    if t >= 100 && t % 12 == 0 {
                        let pop: usize = b1.iter().map(|row| row.iter().map(|w| w.count_ones() as usize).sum::<usize>()).sum();
                        if pop == 0 {
                            settled = true;
                            break;
                        }
                        if pop == prev_pop {
                            same_pop_streak += 1;
                            // Check exact period <= 12
                            if same_pop_streak >= 3 {
                                let cells = board_to_cells(&b1);
                                let comps = split_components(&cells, 1);
                                let mut all_ok = true;
                                for cp in &comps {
                                    if get_period_phases_ship(cp, 12).is_none() {
                                        all_ok = false;
                                        break;
                                    }
                                }
                                if all_ok && verify_non_interacting(&cells, &comps, 12) {
                                    for cp in comps {
                                        if let Some((key, _, _, _)) = canonical_obj_key(&cp, 12) {
                                            *local_counts.entry(key).or_insert(0) += 1;
                                        }
                                    }
                                    settled = true;
                                    break;
                                }
                            }
                        } else {
                            same_pop_streak = 0;
                            prev_pop = pop;
                        }
                    }
                    let _ = stable_hash_prev;
                }
                for ek in escaped {
                    *local_counts.entry(ek).or_insert(0) += 1;
                }
                if settled { local_settled += 1; } else { local_unsettled += 1; }
            }

            let mut mg = m_ref.lock().unwrap();
            for (k, v) in local_counts {
                *mg.0.entry(k).or_insert(0) += v;
            }
            mg.1 += local_settled;
            mg.2 += local_unsettled;
        }));
    }
    for h in handles { h.join().unwrap(); }
    Arc::try_unwrap(merged).ok().unwrap().into_inner().unwrap()
}

// ============================================================================
// PART 2 & 3: EXACT UNIMOLECULAR PERTURBATIONS & BIMOLECULAR GLIDER COLLISIONS
// ============================================================================

fn relax_and_decompose(
    cells: &[Cell],
    key_to_idx: &HashMap<ObjKey, usize>,
    max_steps: usize,
    max_pop: usize,
) -> (Vec<usize>, usize, usize, usize, bool) {
    // Returns (counts_per_species_len_N, n_other_stat, n_other_ship, tau, is_huge)
    let n_sp = key_to_idx.len();
    let mut counts = vec![0usize; n_sp];
    if cells.is_empty() {
        return (counts, 0, 0, 0, false);
    }
    let mut seen: HashMap<Vec<Cell>, usize> = HashMap::new();
    let mut cur = cells.to_vec();

    let decompose = |pts: &[Cell]| -> Option<(Vec<usize>, usize, usize)> {
        let mut cvec = vec![0usize; n_sp];
        let mut o_stat = 0usize;
        let mut o_ship = 0usize;
        for gap in [1i16, 2i16] {
            let comps = split_components(pts, gap);
            if comps.len() <= 1 && gap == 1 { continue; }
            let mut ok = true;
            let mut temp = Vec::new();
            for cp in &comps {
                match canonical_obj_key(cp, 12) {
                    Some((k, p, _, is_ship)) if p > 0 => {
                        temp.push((k, is_ship));
                    }
                    _ => { ok = false; break; }
                }
            }
            if ok && (comps.len() == 1 || verify_non_interacting(pts, &comps, 14)) {
                for (k, is_ship) in temp {
                    if let Some(&idx) = key_to_idx.get(&k) {
                        cvec[idx] += 1;
                    } else if is_ship {
                        o_ship += 1;
                    } else {
                        o_stat += 1;
                    }
                }
                return Some((cvec, o_stat, o_ship));
            }
        }
        None
    };

    for t in 0..=max_steps {
        if cur.is_empty() {
            return (counts, 0, 0, t, false);
        }
        if cur.len() > max_pop {
            return (counts, 0, 0, t, true);
        }
        let nc = norm_cells(&cur);
        if let Some(&t0) = seen.get(&nc) {
            if let Some((cv, os, osh)) = decompose(&cur) {
                return (cv, os, osh, t0, false);
            }
            if let Some((k, p, _, is_ship)) = canonical_obj_key(&cur, 16) {
                if p > 0 {
                    if let Some(&idx) = key_to_idx.get(&k) { counts[idx] += 1; }
                    else if is_ship { return (counts, 0, 1, t0, false); }
                    else { return (counts, 1, 0, t0, false); }
                    return (counts, 0, 0, t0, false);
                }
            }
            return (counts, 1, 0, t0, false);
        }
        seen.insert(nc, t);

        if t >= 30 && t % 30 == 0 && cur.len() <= 350 {
            if let Some((cv, os, osh)) = decompose(&cur) {
                // If any spaceship is present, wait until t >= 120 so escaping ships don't re-collide
                let has_ship = osh > 0 || cv.iter().enumerate().any(|(i, &c)| c > 0 && false);
                let _ = has_ship;
                if t >= 120 || osh == 0 {
                    // Check if any known ship is in cv
                    return (cv, os, osh, t, false);
                }
            }
        }
        cur = step_b3s23(&cur);
    }
    (counts, 0, 0, max_steps, true)
}

fn eval_unimolecular_species(
    sp_idx: usize,
    phases: &[Vec<Cell>],
    key_to_idx: &HashMap<ObjKey, usize>,
) -> (Vec<f64>, f64, f64, f64, f64, f64, f64) {
    // Returns (M_row, n_eff, p_homeo, p_ext, p_glider, mean_tau, huge_rate)
    let p_len = phases.len() as f64;
    let n_sp = key_to_idx.len();
    let mut m_row = vec![0.0f64; n_sp];
    let mut n_eff = 0.0f64;
    let mut r_homeo = 0.0f64;
    let mut r_ext = 0.0f64;
    let mut r_glider = 0.0f64;
    let mut r_huge = 0.0f64;
    let mut tau_sum = 0.0f64;

    let glider_key = canonical_obj_key(&[(0,1),(1,2),(2,0),(2,1),(2,2)], 8).unwrap().0;
    let glider_idx = key_to_idx.get(&glider_key).copied();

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
        let base_next = step_b3s23(ph);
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
                if !d1 && step_b3s23(&v) == base_next {
                    continue;
                }
                v
            };

            n_eff += 1.0 / p_len;
            let (cv, _os, _osh, tau, is_huge) = relax_and_decompose(&pert, key_to_idx, 1800, 700);
            tau_sum += (tau as f64) / p_len;
            if is_huge {
                r_huge += 1.0 / p_len;
                continue;
            }
            let tot_out: usize = cv.iter().sum::<usize>() + _os + _osh;
            if tot_out == 0 {
                r_ext += 1.0 / p_len;
            } else {
                if tot_out == 1 && cv[sp_idx] == 1 {
                    r_homeo += 1.0 / p_len;
                }
                if let Some(gi) = glider_idx {
                    if cv[gi] > 0 {
                        r_glider += 1.0 / p_len;
                    }
                }
                for j in 0..n_sp {
                    m_row[j] += (cv[j] as f64) / p_len;
                }
            }
        }
    }

    // Normalize M_row to expected offspring per non-trivial flip (so M_XY = E[copies of Y | flip(X)])
    // Also return n_eff so Q_XY = M_XY * 1 (rate per unit time = sum over flips!)
    let mut m_prob = vec![0.0f64; n_sp];
    if n_eff > 0.0 {
        for j in 0..n_sp {
            m_prob[j] = m_row[j] / n_eff;
        }
    }
    (
        m_prob,
        n_eff,
        if n_eff > 0.0 { r_homeo / n_eff } else { 0.0 },
        if n_eff > 0.0 { r_ext / n_eff } else { 0.0 },
        if n_eff > 0.0 { r_glider / n_eff } else { 0.0 },
        if n_eff > 0.0 { tau_sum / n_eff } else { 0.0 },
        if n_eff > 0.0 { r_huge / n_eff } else { 0.0 },
    )
}

fn eval_glider_cross_section(
    sp_idx: usize,
    base_cells: &[Cell],
    key_to_idx: &HashMap<ObjKey, usize>,
) -> (f64, f64, f64, f64, Vec<f64>) {
    // Returns (W_inel, frac_absorb_self, frac_annihilate, mean_out_gliders, K_row)
    let (_, p_x, _, _) = canonical_obj_key(base_cells, 12).unwrap();
    let glider_raw: [Vec<Cell>; 4] = [
        vec![(0,1),(1,2),(2,0),(2,1),(2,2)],
        step_b3s23(&[(0,1),(1,2),(2,0),(2,1),(2,2)]),
        step_b3s23(&step_b3s23(&[(0,1),(1,2),(2,0),(2,1),(2,2)])),
        step_b3s23(&step_b3s23(&step_b3s23(&[(0,1),(1,2),(2,0),(2,1),(2,2)]))),
    ];
    let glider_key = canonical_obj_key(&glider_raw[0], 8).unwrap().0;
    let glider_idx = key_to_idx.get(&glider_key).copied();
    let n_sp = key_to_idx.len();

    let mut total_inel = 0.0f64;
    let mut absorb_self = 0.0f64;
    let mut annihilate = 0.0f64;
    let mut out_gliders = 0.0f64;
    let mut k_sum = vec![0.0f64; n_sp];

    let weight = 1.0 / (8.0 * (p_x as f64) * 4.0);

    for flip in [false, true] {
        for rot in 0..4 {
            let mut x_tr = d4_transform(base_cells, flip, rot);
            // Center x_tr around (0,0)
            let mr = x_tr.iter().map(|&(r, _)| r).max().unwrap() / 2;
            let mc = x_tr.iter().map(|&(_, c)| c).max().unwrap() / 2;
            for p in &mut x_tr { p.0 -= mr; p.1 -= mc; }

            let mut x_phases = Vec::with_capacity(p_x);
            let mut cur_x = x_tr.clone();
            let mut min_diag = i16::MAX;
            let mut max_diag = i16::MIN;
            let mut max_r_x = i16::MIN;
            for _ in 0..p_x {
                for &(r, c) in &cur_x {
                    min_diag = min_diag.min(c - r);
                    max_diag = max_diag.max(c - r);
                    max_r_x = max_r_x.max(r);
                }
                x_phases.push(cur_x.clone());
                cur_x = step_b3s23(&cur_x);
            }

            for xp in 0..p_x {
                for gp in 0..4 {
                    for delta in (min_diag - 6)..=(max_diag + 6) {
                        // Start glider at (-24, -24 + delta) moving SE (+1, +1) every 4 steps
                        let g_init: Vec<Cell> = glider_raw[gp].iter().map(|&(r, c)| (r - 24, c - 24 + delta)).collect();
                        let mut joint: Vec<Cell> = x_phases[xp].clone();
                        joint.extend_from_slice(&g_init);
                        joint.sort_unstable();
                        joint.dedup();

                        let mut g_only = g_init;
                        let mut x_only = x_phases[xp].clone();
                        let mut interacted = false;

                        // Step until glider clears x_phases (+12 cells past max_r_x, ~130 steps max)
                        for _t in 0..140 {
                            joint = step_b3s23(&joint);
                            g_only = step_b3s23(&g_only);
                            x_only = step_b3s23(&x_only);
                            let mut union_ind = x_only.clone();
                            union_ind.extend_from_slice(&g_only);
                            union_ind.sort_unstable();
                            union_ind.dedup();
                            if joint != union_ind {
                                interacted = true;
                                break;
                            }
                            let g_min_r = g_only.iter().map(|&(r, _)| r).min().unwrap_or(100);
                            if g_min_r > max_r_x + 8 {
                                break;
                            }
                        }

                        if !interacted { continue; }
                        total_inel += weight;
                        let (cv, os, osh, _tau, is_huge) = relax_and_decompose(&joint, key_to_idx, 1200, 600);
                        if is_huge { continue; }
                        let tot_out: usize = cv.iter().sum::<usize>() + os + osh;
                        if tot_out == 0 {
                            annihilate += weight;
                        } else {
                            let ng = glider_idx.map_or(0, |gi| cv[gi]);
                            out_gliders += (ng as f64) * weight;
                            if tot_out == 1 && cv[sp_idx] == 1 && ng == 0 {
                                absorb_self += weight;
                            }
                            for j in 0..n_sp {
                                k_sum[j] += (cv[j] as f64) * weight;
                            }
                        }
                    }
                }
            }
        }
    }

    let mut k_prob = vec![0.0f64; n_sp];
    if total_inel > 0.0 {
        for j in 0..n_sp {
            k_prob[j] = k_sum[j] / total_inel;
        }
    }
    (
        total_inel,
        if total_inel > 0.0 { absorb_self / total_inel } else { 0.0 },
        if total_inel > 0.0 { annihilate / total_inel } else { 0.0 },
        if total_inel > 0.0 { out_gliders / total_inel } else { 0.0 },
        k_prob,
    )
}

fn main() {
    let t_start = Instant::now();
    println!("=== [1] 20,000 NATURAL SOUPS CONDENSATION CENSUS ===");
    let (soup_counts, settled, unsettled) = run_soup_census(20000);
    println!("  Settled: {}, Unsettled: {}, Distinct species: {} [{:.2}s]",
             settled, unsettled, soup_counts.len(), t_start.elapsed().as_secs_f64());

    let name_map = known_name_map();
    let mut ranked: Vec<(ObjKey, usize)> = soup_counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));

    let top_n = 50.min(ranked.len());
    let mut species_names = Vec::with_capacity(top_n);
    let mut species_phases = Vec::with_capacity(top_n);
    let mut species_counts = Vec::with_capacity(top_n);
    let mut species_is_ship = Vec::with_capacity(top_n);
    let mut species_ascii = Vec::with_capacity(top_n);
    let mut key_to_idx = HashMap::new();

    for i in 0..top_n {
        let (key, cnt) = ranked[i].clone();
        let (_, p, phases, is_ship) = canonical_obj_key(&key.canon, 16).unwrap();
        let name = if let Some(&nm) = name_map.get(&key) {
            nm.to_string()
        } else {
            format!("{}_{}_r{}", key.tag, key.canon.len(), i + 1)
        };
        key_to_idx.insert(key.clone(), i);
        species_names.push(name);
        species_phases.push(phases);
        species_counts.push(cnt);
        species_is_ship.push(is_ship);
        species_ascii.push(to_ascii(&key.canon));
        if i < 25 {
            println!("  #{:2}: {:18} count={:6} (pop={:2}, P={:2}, ship={})",
                     i + 1, species_names[i], cnt, key.canon.len(), p, is_ship);
        }
    }

    println!("\n=== [2] EXACT UNIMOLECULAR 1-BIT PERTURBATION NETWORK (TOP {}) ===", top_n);
    let t_uni = Instant::now();
    let uni_res: Vec<_> = {
        let next_i = Arc::new(Mutex::new(0usize));
        let out_vec = Arc::new(Mutex::new(vec![None; top_n]));
        let ph_arc = Arc::new(species_phases.clone());
        let kt_arc = Arc::new(key_to_idx.clone());
        let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
        let mut handles = Vec::new();
        for _ in 0..n_threads {
            let ni = Arc::clone(&next_i);
            let ov = Arc::clone(&out_vec);
            let pa = Arc::clone(&ph_arc);
            let ka = Arc::clone(&kt_arc);
            handles.push(thread::spawn(move || {
                loop {
                    let i = {
                        let mut g = ni.lock().unwrap();
                        if *g >= pa.len() { break; }
                        let c = *g; *g += 1; c
                    };
                    let res = eval_unimolecular_species(i, &pa[i], &ka);
                    ov.lock().unwrap()[i] = Some(res);
                }
            }));
        }
        for h in handles { h.join().unwrap(); }
        Arc::try_unwrap(out_vec).ok().unwrap().into_inner().unwrap()
            .into_iter().map(|x| x.unwrap()).collect()
    };
    println!("  Unimolecular network finished in {:.2}s", t_uni.elapsed().as_secs_f64());

    for i in 0..15.min(top_n) {
        let (ref m_row, n_eff, ph, pe, pg, tau, hug) = uni_res[i];
        let r0: f64 = m_row.iter().sum();
        println!("  {:18} n_eff={:5.1} M_xx={:5.3} R0={:5.3} H={:5.1}% Ext={:5.1}% Gld={:5.1}% Hug={:4.1}% tau={:6.1}",
                 species_names[i], n_eff, m_row[i], r0, 100.0*ph, 100.0*pe, 100.0*pg, 100.0*hug, tau);
    }

    println!("\n=== [3] EXACT BIMOLECULAR GLIDER + ASH CROSS-SECTIONS (TOP 25 STATIONARY) ===");
    let t_bi = Instant::now();
    let stat_indices: Vec<usize> = (0..top_n).filter(|&i| !species_is_ship[i]).take(25).collect();
    let bi_res: Vec<_> = {
        let next_i = Arc::new(Mutex::new(0usize));
        let out_vec = Arc::new(Mutex::new(vec![None; stat_indices.len()]));
        let si_arc = Arc::new(stat_indices.clone());
        let ph_arc = Arc::new(species_phases.clone());
        let kt_arc = Arc::new(key_to_idx.clone());
        let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
        let mut handles = Vec::new();
        for _ in 0..n_threads {
            let ni = Arc::clone(&next_i);
            let ov = Arc::clone(&out_vec);
            let sa = Arc::clone(&si_arc);
            let pa = Arc::clone(&ph_arc);
            let ka = Arc::clone(&kt_arc);
            handles.push(thread::spawn(move || {
                loop {
                    let k = {
                        let mut g = ni.lock().unwrap();
                        if *g >= sa.len() { break; }
                        let c = *g; *g += 1; c
                    };
                    let sp_i = sa[k];
                    let res = eval_glider_cross_section(sp_i, &pa[sp_i][0], &ka);
                    ov.lock().unwrap()[k] = Some(res);
                }
            }));
        }
        for h in handles { h.join().unwrap(); }
        Arc::try_unwrap(out_vec).ok().unwrap().into_inner().unwrap()
            .into_iter().map(|x| x.unwrap()).collect()
    };
    println!("  Bimolecular cross-sections finished in {:.2}s", t_bi.elapsed().as_secs_f64());

    for (k, &sp_i) in stat_indices.iter().enumerate() {
        let (w_inel, abs_s, ann, out_g, _) = &bi_res[k];
        println!("  {:18} W_inel={:5.2}  AbsorbSelf={:5.1}%  Annih={:5.1}%  OutGld={:5.3}",
                 species_names[sp_i], w_inel, 100.0*abs_s, 100.0*ann, out_g);
    }

    // Save JSON
    let out_path = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6\scratch\monograph\pillar2_results.json";
    let mut f = File::create(out_path).unwrap();
    let mut sp_json = Vec::new();
    for i in 0..top_n {
        let (ref m_row, n_eff, ph, pe, pg, tau, hug) = uni_res[i];
        let m_str: Vec<String> = m_row.iter().map(|v| format!("{:.6}", v)).collect();
        sp_json.push(format!(
            "{{\"name\":\"{}\",\"pop\":{},\"period\":{},\"is_ship\":{},\"soup_count\":{},\"ascii\":\"{}\",\"n_eff\":{:.3},\"p_homeo\":{:.6},\"p_ext\":{:.6},\"p_glider\":{:.6},\"p_huge\":{:.6},\"mean_tau\":{:.3},\"M_row\":[{}]}}",
            species_names[i], species_phases[i][0].len(), species_phases[i].len(), species_is_ship[i],
            species_counts[i], species_ascii[i], n_eff, ph, pe, pg, hug, tau, m_str.join(",")
        ));
    }
    let mut bi_json = Vec::new();
    for (k, &sp_i) in stat_indices.iter().enumerate() {
        let (w_inel, abs_s, ann, out_g, ref k_row) = bi_res[k];
        let k_str: Vec<String> = k_row.iter().map(|v| format!("{:.6}", v)).collect();
        bi_json.push(format!(
            "{{\"sp_idx\":{},\"name\":\"{}\",\"W_inel\":{:.5},\"frac_absorb_self\":{:.5},\"frac_annihilate\":{:.5},\"mean_out_gliders\":{:.5},\"K_row\":[{}]}}",
            sp_i, species_names[sp_i], w_inel, abs_s, ann, out_g, k_str.join(",")
        ));
    }
    write!(
        f,
        "{{\n  \"soups_settled\": {},\n  \"soups_unsettled\": {},\n  \"species\": [{}],\n  \"glider_cross_sections\": [{}]\n}}\n",
        settled, unsettled, sp_json.join(", "), bi_json.join(", ")
    ).unwrap();
    println!("\nSaved Pillar 2 results to {} (total elapsed {:.2}s)", out_path, t_start.elapsed().as_secs_f64());
}
