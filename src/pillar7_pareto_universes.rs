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
            if best.as_ref().map_or(true, |b| &tr < b) { best = Some(tr); }
        }
    }
    best.unwrap()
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

fn get_period_info_bs(cells: &[Cell], b_mask: u16, s_mask: u16, max_p: usize) -> Option<(usize, Vec<Vec<Cell>>, bool, Cell)> {
    let mut seen: HashMap<Vec<Cell>, (usize, Cell)> = HashMap::new();
    let mut cur = cells.to_vec();
    let mut phases = Vec::new();
    for t in 0..=max_p {
        if cur.is_empty() { return Some((0, Vec::new(), false, (0, 0))); }
        if cur.len() > 250 { return None; }
        let nc = norm_cells(&cur);
        let mr = cur.iter().map(|&(r, _)| r).min().unwrap();
        let mc = cur.iter().map(|&(_, c)| c).min().unwrap();
        if let Some(&(t0, (r0, c0))) = seen.get(&nc) {
            let dr = mr - r0;
            let dc = mc - c0;
            return Some((t - t0, phases[t0..t].to_vec(), dr != 0 || dc != 0, (dr, dc)));
        }
        seen.insert(nc, (t, (mr, mc)));
        phases.push(cur.clone());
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

fn to_rle_body(cells: &[Cell]) -> (usize, usize, String) {
    let nc = norm_cells(cells);
    if nc.is_empty() { return (0, 0, "!".to_string()); }
    let mr = nc.iter().map(|&(r, _)| r).max().unwrap() as usize;
    let mc = nc.iter().map(|&(_, c)| c).max().unwrap() as usize;
    let set: HashSet<Cell> = nc.into_iter().collect();
    let mut body = String::new();
    for r in 0..=mr {
        let mut run_ch = if set.contains(&(r as i16, 0)) { 'o' } else { 'b' };
        let mut run_len = 0usize;
        for c in 0..=mc {
            let ch = if set.contains(&(r as i16, c as i16)) { 'o' } else { 'b' };
            if ch == run_ch {
                run_len += 1;
            } else {
                if !(run_ch == 'b' && c == mc + 1) {
                    if run_len > 1 { body.push_str(&run_len.to_string()); }
                    body.push(run_ch);
                }
                run_ch = ch;
                run_len = 1;
            }
        }
        if run_ch == 'o' {
            if run_len > 1 { body.push_str(&run_len.to_string()); }
            body.push('o');
        }
        body.push(if r == mr { '!' } else { '$' });
    }
    (mc + 1, mr + 1, body)
}

// ============================================================================
// 192x192 ARBITRARY B/S BITBOARD ENGINE WITH RIM-ESCAPER EXTRACTION
// ============================================================================

#[inline]
fn step_bs_192(cur: &[[u64; 3]; 192], nxt: &mut [[u64; 3]; 192], b_mask: u16, s_mask: u16) {
    let mut row_h0 = [[0u64; 3]; 192];
    let mut row_h1 = [[0u64; 3]; 192];
    for r in 0..192 {
        let w = cur[r];
        for k in 0..3 {
            let left = (w[k] >> 1) | if k > 0 { w[k - 1] << 63 } else { 0 };
            let right = (w[k] << 1) | if k < 2 { w[k + 1] >> 63 } else { 0 };
            let s0 = left ^ right;
            let c0 = left & right;
            row_h0[r][k] = s0 ^ w[k];
            row_h1[r][k] = c0 | (s0 & w[k]);
        }
    }
    for r in 0..192 {
        let w = cur[r];
        for k in 0..3 {
            let left = (w[k] >> 1) | if k > 0 { w[k - 1] << 63 } else { 0 };
            let right = (w[k] << 1) | if k < 2 { w[k + 1] >> 63 } else { 0 };
            let a0 = if r > 0 { row_h0[r - 1][k] } else { 0 };
            let a1 = if r > 0 { row_h1[r - 1][k] } else { 0 };
            let b0 = left ^ right;
            let b1 = left & right;
            let c0 = if r < 191 { row_h0[r + 1][k] } else { 0 };
            let c1 = if r < 191 { row_h1[r + 1][k] } else { 0 };

            let bit0 = a0 ^ b0 ^ c0;
            let carry0 = (a0 & b0) | (a0 & c0) | (b0 & c0);
            let t0 = a1 ^ b1;
            let g0 = a1 & b1;
            let t1 = c1 ^ carry0;
            let g1 = c1 & carry0;
            let bit1 = t0 ^ t1;
            let bit2 = g0 ^ g1 ^ (t0 & t1);
            let bit3 = (g0 & g1) | (g0 & (t0 & t1)) | (g1 & (t0 & t1));

            let nb3 = !bit3; let nb2 = !bit2; let nb1 = !bit1; let nb0 = !bit0;
            let eq = [
                nb3 & nb2 & nb1 & nb0, nb3 & nb2 & nb1 & bit0,
                nb3 & nb2 & bit1 & nb0, nb3 & nb2 & bit1 & bit0,
                nb3 & bit2 & nb1 & nb0, nb3 & bit2 & nb1 & bit0,
                nb3 & bit2 & bit1 & nb0, nb3 & bit2 & bit1 & bit0,
                bit3,
            ];
            let mut bh = 0u64; let mut sh = 0u64;
            for m in 0..9 {
                if (b_mask >> m) & 1 != 0 { bh |= eq[m]; }
                if (s_mask >> m) & 1 != 0 { sh |= eq[m]; }
            }
            nxt[r][k] = (w[k] & sh) | (!w[k] & bh);
        }
    }
}

fn pop_192(b: &[[u64; 3]; 192]) -> usize {
    b.iter().map(|r| r.iter().map(|w| w.count_ones() as usize).sum::<usize>()).sum()
}

fn board_to_cells_192(b: &[[u64; 3]; 192]) -> Vec<Cell> {
    let mut v = Vec::new();
    for r in 0..192 {
        for k in 0..3 {
            let mut w = b[r][k];
            while w != 0 {
                let bit = w.trailing_zeros() as usize;
                v.push((r as i16, (k * 64 + bit) as i16));
                w &= w - 1;
            }
        }
    }
    v
}

#[derive(Clone)]
struct DiscoveredObj {
    canon: Vec<Cell>,
    raw_phase0: Vec<Cell>,
    period: usize,
    is_ship: bool,
    vel: Cell,
    pop: usize,
    count: usize,
}

fn clear_rim_192(
    b: &mut [[u64; 3]; 192],
    b_mask: u16,
    s_mask: u16,
    found: &mut HashMap<(bool, usize, Vec<Cell>), DiscoveredObj>,
) {
    let mut has_rim = false;
    for r in 0..192 {
        if r < 14 || r >= 178 {
            if b[r] != [0; 3] { has_rim = true; break; }
        } else if (b[r][0] & 0x3FFF) != 0 || (b[r][2] & (!0u64 << 50)) != 0 {
            has_rim = true; break;
        }
    }
    if !has_rim { return; }

    let mut rim_cells = Vec::new();
    for r in 0..192 {
        for k in 0..3 {
            let mut w = b[r][k];
            while w != 0 {
                let bit = w.trailing_zeros() as usize;
                let c = k * 64 + bit;
                if r < 24 || r >= 168 || c < 24 || c >= 168 {
                    rim_cells.push((r as i16, c as i16));
                }
                w &= w - 1;
            }
        }
    }
    if rim_cells.is_empty() { return; }
    for cp in split_components(&rim_cells, 2) {
        let touches_outer = cp.iter().any(|&(r, c)| r < 14 || r >= 178 || c < 14 || c >= 178);
        let touches_inner = cp.iter().any(|&(r, c)| (22..170).contains(&r) && (22..170).contains(&c));
        if touches_outer && !touches_inner {
            if cp.len() <= 80 {
                if let Some((p, phases, true, vel)) = get_period_info_bs(&cp, b_mask, s_mask, 32) {
                    let best = phases.iter().map(|ph| d4_canonical(ph)).min().unwrap();
                    let key = (true, p, best.clone());
                    let entry = found.entry(key).or_insert_with(|| DiscoveredObj {
                        canon: best, raw_phase0: norm_cells(&phases[0]),
                        period: p, is_ship: true, vel, pop: phases[0].len(), count: 0,
                    });
                    entry.count += 1;
                }
            }
            for (r, c) in cp {
                b[r as usize][c as usize / 64] &= !(1u64 << (c as usize % 64));
            }
        }
    }
}

fn parse_rule(rule_str: &str) -> (u16, u16) {
    let parts: Vec<&str> = rule_str.split('/').collect();
    let mut bm = 0u16;
    let mut sm = 0u16;
    for ch in parts[0].chars() {
        if let Some(d) = ch.to_digit(10) { bm |= 1u16 << d; }
    }
    for ch in parts[1].chars() {
        if let Some(d) = ch.to_digit(10) { sm |= 1u16 << d; }
    }
    (bm, sm)
}

fn discover_rule_objects(rule_str: &str, n_soups16: usize, n_seeds6: usize) -> (Vec<DiscoveredObj>, usize) {
    let (b_mask, s_mask) = parse_rule(rule_str);
    let total_runs = n_soups16 + n_seeds6;
    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let next_i = Arc::new(Mutex::new(0usize));
    let merged = Arc::new(Mutex::new((HashMap::<(bool, usize, Vec<Cell>), DiscoveredObj>::new(), 0usize)));

    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let ni = Arc::clone(&next_i);
        let mg = Arc::clone(&merged);
        handles.push(thread::spawn(move || {
            let mut local_map: HashMap<(bool, usize, Vec<Cell>), DiscoveredObj> = HashMap::new();
            let mut local_settled = 0usize;
            let mut b1 = [[0u64; 3]; 192];
            let mut b2 = [[0u64; 3]; 192];

            loop {
                let id = { let mut g = ni.lock().unwrap(); if *g >= total_runs { break; } let c = *g; *g += 1; c };
                b1 = [[0u64; 3]; 192];
                let mut rng = (id as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15) ^ (b_mask as u64 * 1009 + s_mask as u64);
                if id < n_soups16 {
                    for r in 88..104 {
                        for c in 88..104 {
                            if (splitmix64(&mut rng) & 7) < 3 { b1[r][c / 64] |= 1u64 << (c % 64); }
                        }
                    }
                } else {
                    for r in 93..99 {
                        for c in 93..99 {
                            if (splitmix64(&mut rng) & 1) == 1 { b1[r][c / 64] |= 1u64 << (c % 64); }
                        }
                    }
                }

                let max_t = if id < n_soups16 { 600 } else { 350 };
                let mut prev_pop = 0usize;
                let mut same_streak = 0usize;
                for t in 0..max_t {
                    step_bs_192(&b1, &mut b2, b_mask, s_mask);
                    b1 = b2;
                    if t >= 40 && t % 8 == 0 {
                        clear_rim_192(&mut b1, b_mask, s_mask, &mut local_map);
                    }
                    if t >= 50 && t % 15 == 0 {
                        let pop = pop_192(&b1);
                        if pop == 0 { local_settled += 1; break; }
                        if pop > 2500 { break; }
                        if pop == prev_pop {
                            same_streak += 1;
                            if same_streak >= 3 && pop <= 300 {
                                let cells = board_to_cells_192(&b1);
                                let comps = split_components(&cells, 2);
                                if comps.len() <= 20 && verify_non_interacting_bs(&cells, &comps, b_mask, s_mask, 12) {
                                    for cp in comps {
                                        if cp.len() <= 60 {
                                            if let Some((p, phases, is_ship, vel)) = get_period_info_bs(&cp, b_mask, s_mask, 32) {
                                                if p > 0 {
                                                    let best = phases.iter().map(|ph| d4_canonical(ph)).min().unwrap();
                                                    let key = (is_ship, p, best.clone());
                                                    let entry = local_map.entry(key).or_insert_with(|| DiscoveredObj {
                                                        canon: best, raw_phase0: norm_cells(&phases[0]),
                                                        period: p, is_ship, vel, pop: phases[0].len(), count: 0,
                                                    });
                                                    entry.count += 1;
                                                }
                                            }
                                        }
                                    }
                                    local_settled += 1;
                                    break;
                                }
                            }
                        } else {
                            same_streak = 0;
                            prev_pop = pop;
                        }
                    }
                }
            }

            let mut m = mg.lock().unwrap();
            for (k, v) in local_map {
                let e = m.0.entry(k).or_insert_with(|| DiscoveredObj {
                    canon: v.canon.clone(), raw_phase0: v.raw_phase0.clone(),
                    period: v.period, is_ship: v.is_ship, vel: v.vel, pop: v.pop, count: 0,
                });
                e.count += v.count;
            }
            m.1 += local_settled;
        }));
    }
    for h in handles { h.join().unwrap(); }
    let (map, settled) = Arc::try_unwrap(merged).ok().unwrap().into_inner().unwrap();
    let mut objs: Vec<DiscoveredObj> = map.into_values().collect();
    objs.sort_by(|a, b| b.count.cmp(&a.count));
    (objs, settled)
}

struct GateHit {
    kind: String, // "eater", "reflector", "multiplier", "annihilation"
    target_desc: String,
    out_ships: usize,
    out_stat: usize,
    rle_w: usize,
    rle_h: usize,
    rle_body: String,
}

fn search_collision_gates(rule_str: &str, ship: &DiscoveredObj, targets: &[DiscoveredObj]) -> Vec<GateHit> {
    let (b_mask, s_mask) = parse_rule(rule_str);
    let (_, ship_phases, _, svel) = match get_period_info_bs(&ship.raw_phase0, b_mask, s_mask, 32) {
        Some(x) => x,
        None => return Vec::new(),
    };
    let sp_len = ship_phases.len();
    let mut gates = Vec::new();
    let mut seen_kinds: HashSet<String> = HashSet::new();

    // Collide ship against top targets + another rotated copy of ship
    let mut target_list: Vec<(String, Vec<Cell>, Cell, bool)> = Vec::new();
    for (ti, tgt) in targets.iter().take(6).enumerate() {
        target_list.push((format!("ash_{}_p{}_pop{}", ti + 1, tgt.period, tgt.pop), tgt.raw_phase0.clone(), (0, 0), false));
    }
    // 90-degree rotated ship heading perpendicular!
    let rot_ship = d4_transform(&ship.raw_phase0, false, 1);
    if let Some((_, _, true, rvel)) = get_period_info_bs(&rot_ship, b_mask, s_mask, 32) {
        target_list.push(("ship_90deg".to_string(), rot_ship, rvel, true));
    }

    // Determine launch offset opposite to svel
    let norm_v = (svel.0.signum(), svel.1.signum());
    for (t_name, t_cells, _tvel, t_is_ship) in target_list {
        for delta in -12i16..=12i16 {
            if gates.len() >= 10 { break; }
            for gp in 0..sp_len.min(4) {
                // Place ship upstream at -20 * norm_v + perpendicular * delta
                let perp = (-norm_v.1, norm_v.0);
                let off_r = -20 * norm_v.0 + delta * perp.0;
                let off_c = -20 * norm_v.1 + delta * perp.1;
                let s_init: Vec<Cell> = ship_phases[gp].iter().map(|&(r, c)| (r + off_r, c + off_c)).collect();

                let mut joint = t_cells.clone();
                joint.extend_from_slice(&s_init);
                joint.sort_unstable();
                joint.dedup();
                let init_snapshot = joint.clone();

                let mut s_only = s_init;
                let mut t_only = t_cells.clone();
                let mut interacted = false;
                for _t in 0..140 {
                    joint = step_sparse_bs(&joint, b_mask, s_mask);
                    s_only = step_sparse_bs(&s_only, b_mask, s_mask);
                    t_only = step_sparse_bs(&t_only, b_mask, s_mask);
                    let mut u = t_only.clone();
                    u.extend_from_slice(&s_only);
                    u.sort_unstable();
                    u.dedup();
                    if u != joint { interacted = true; break; }
                    if joint.len() > 250 { break; }
                }
                if !interacted { continue; }

                // Evolve interacting system up to 400 steps
                let mut cur = init_snapshot.clone();
                let mut settled_comps = None;
                for t in 0..=400 {
                    if cur.is_empty() {
                        settled_comps = Some(Vec::new());
                        break;
                    }
                    if cur.len() > 220 { break; }
                    if t >= 100 && t % 25 == 0 {
                        let comps = split_components(&cur, 2);
                        if comps.len() <= 8 {
                            let mut ok = true;
                            let mut info = Vec::new();
                            for cp in &comps {
                                if let Some((p, _, is_sh, vel)) = get_period_info_bs(cp, b_mask, s_mask, 24) {
                                    if p > 0 { info.push((cp.clone(), p, is_sh, vel)); }
                                    else { ok = false; break; }
                                } else { ok = false; break; }
                            }
                            if ok && verify_non_interacting_bs(&cur, &comps, b_mask, s_mask, 14) {
                                settled_comps = Some(info);
                                break;
                            }
                        }
                    }
                    cur = step_sparse_bs(&cur, b_mask, s_mask);
                }

                if let Some(info) = settled_comps {
                    let n_sh = info.iter().filter(|x| x.2).count();
                    let n_st = info.len() - n_sh;
                    let kind = if info.is_empty() && t_is_ship {
                        "annihilation"
                    } else if !t_is_ship && n_sh == 0 && n_st == 1 && d4_canonical(&info[0].0) == d4_canonical(&t_cells) {
                        "eater"
                    } else if n_sh == 1 && n_st <= 2 {
                        let out_vel = info.iter().find(|x| x.2).unwrap().3;
                        if out_vel != svel { "reflector" } else { continue; }
                    } else if n_sh >= 2 && n_st <= 2 {
                        "multiplier"
                    } else {
                        continue;
                    };
                    let key_k = format!("{}_{}", kind, t_name);
                    if !seen_kinds.contains(&key_k) {
                        seen_kinds.insert(key_k);
                        let (rw, rh, rbody) = to_rle_body(&init_snapshot);
                        gates.push(GateHit {
                            kind: kind.to_string(),
                            target_desc: t_name.clone(),
                            out_ships: n_sh,
                            out_stat: n_st,
                            rle_w: rw,
                            rle_h: rh,
                            rle_body: rbody,
                        });
                    }
                }
            }
        }
    }
    gates
}

fn main() {
    let t0 = Instant::now();
    let targets = [
        ("B378/S134",     true),
        ("B36/S245",      true),
        ("B3578/S12678",  true),
        ("B34578/S056",   true),
        ("B358/S1267",    true),
        ("B34578/S0568",  true),
        ("B38/S2378",     false),
        ("B3/S238",       false),
        ("B36/S237",      false),
        ("B37/S23",       false),
    ];

    println!("=== [PILLAR 7] AUTOMATED ALIEN SPACESHIP & GATE DISCOVERY ===");
    let mut rule_json = Vec::new();
    for &(rname, is_alien) in &targets {
        let rt = Instant::now();
        let n16 = 25000usize;
        let n6 = if is_alien { 20000usize } else { 5000usize };
        let (objs, settled) = discover_rule_objects(rname, n16, n6);
        let ships: Vec<&DiscoveredObj> = objs.iter().filter(|o| o.is_ship).collect();
        let oscs: Vec<&DiscoveredObj> = objs.iter().filter(|o| !o.is_ship && o.period > 1).collect();
        let stills: Vec<&DiscoveredObj> = objs.iter().filter(|o| !o.is_ship && o.period == 1).collect();

        let stat_targets: Vec<DiscoveredObj> = objs.iter().filter(|o| !o.is_ship).take(6).cloned().collect();
        let gates = if let Some(primary_ship) = ships.iter().min_by_key(|s| s.pop) {
            search_collision_gates(rname, primary_ship, &stat_targets)
        } else {
            Vec::new()
        };

        let max_osc_p = oscs.iter().map(|o| o.period).max().unwrap_or(1);
        println!("  {:14} ({}) settled={:5} ships={:2} oscs={:3} (maxP={:2}) stills={:3} gates={:2} [{:.1}s]",
                 rname, if is_alien { "ALIEN " } else { "PARETO" }, settled, ships.len(),
                 oscs.len(), max_osc_p, stills.len(), gates.len(), rt.elapsed().as_secs_f64());
        for s in ships.iter().take(4) {
            let (rw, rh, rb) = to_rle_body(&s.raw_phase0);
            println!("    SHIP: P={:2} vel=({},{}) pop={:2} count={:5} RLE=({}x{}) {}",
                     s.period, s.vel.0, s.vel.1, s.pop, s.count, rw, rh, rb);
        }
        for g in gates.iter().take(4) {
            println!("    GATE [{}] vs {}: out_ships={}, out_stat={}, RLE=({}x{})",
                     g.kind, g.target_desc, g.out_ships, g.out_stat, g.rle_w, g.rle_h);
        }

        let ships_j: Vec<String> = ships.iter().take(10).map(|s| {
            let (rw, rh, rb) = to_rle_body(&s.raw_phase0);
            format!(
                "{{\"period\":{},\"vel\":[{},{}],\"pop\":{},\"count\":{},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                s.period, s.vel.0, s.vel.1, s.pop, s.count, rw, rh, rb
            )
        }).collect();
        let oscs_j: Vec<String> = oscs.iter().take(8).map(|o| {
            let (rw, rh, rb) = to_rle_body(&o.raw_phase0);
            format!(
                "{{\"period\":{},\"pop\":{},\"count\":{},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                o.period, o.pop, o.count, rw, rh, rb
            )
        }).collect();
        let gates_j: Vec<String> = gates.iter().map(|g| {
            format!(
                "{{\"kind\":\"{}\",\"target\":\"{}\",\"out_ships\":{},\"out_stat\":{},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                g.kind, g.target_desc, g.out_ships, g.out_stat, g.rle_w, g.rle_h, g.rle_body
            )
        }).collect();

        rule_json.push(format!(
            "{{\"rule\":\"{}\",\"is_alien\":{},\"settled\":{},\"n_ships\":{},\"n_oscs\":{},\"n_stills\":{},\"max_osc_p\":{},\"ships\":[{}],\"oscs\":[{}],\"gates\":[{}]}}",
            rname, is_alien, settled, ships.len(), oscs.len(), stills.len(), max_osc_p,
            ships_j.join(","), oscs_j.join(","), gates_j.join(",")
        ));
    }

    let out_path = r"C:\Users\koto\.gemini\antigravity\scratch\life-game-research\data\pillar7_results.json";
    let mut f = File::create(out_path).unwrap();
    write!(f, "{{\n  \"rules\": [{}]\n}}\n", rule_json.join(", ")).unwrap();
    println!("\nSaved Pillar 7 results to {} (total elapsed {:.2}s)", out_path, t0.elapsed().as_secs_f64());
}
