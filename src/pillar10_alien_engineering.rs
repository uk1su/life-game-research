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
        for dr in -1..=1 { for dc in -1..=1 { if dr != 0 || dc != 0 { *counts.entry((r + dr, c + dc)).or_insert(0) += 1; } } }
    }
    let mut nxt = Vec::with_capacity(cells.len() + 8);
    for &p in &live {
        let cnt = counts.get(&p).copied().unwrap_or(0);
        if (s_mask >> cnt) & 1 != 0 { nxt.push(p); }
    }
    for (p, cnt) in counts {
        if !live.contains(&p) && ((b_mask >> cnt) & 1 != 0) { nxt.push(p); }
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
                    if remaining.remove(&nb) { comp.push(nb); q.push_back(nb); }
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
        for c in &mut cs { *c = step_sparse_bs(c, b_mask, s_mask); u.extend_from_slice(c); }
        u.sort_unstable(); u.dedup();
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
        let mut row_s = String::new();
        for c in 0..=mc { row_s.push(if set.contains(&(r as i16, c as i16)) { 'o' } else { 'b' }); }
        let trimmed = row_s.trim_end_matches('b');
        if trimmed.is_empty() { body.push(if r == mr { '!' } else { '$' }); continue; }
        let mut cur = trimmed.chars().next().unwrap();
        let mut cnt = 0usize;
        for ch in trimmed.chars() {
            if ch == cur { cnt += 1; }
            else { if cnt > 1 { body.push_str(&cnt.to_string()); } body.push(cur); cur = ch; cnt = 1; }
        }
        if cnt > 1 { body.push_str(&cnt.to_string()); }
        body.push(cur);
        body.push(if r == mr { '!' } else { '$' });
    }
    (mc + 1, mr + 1, body)
}

#[inline]
fn step_bs_192(cur: &[[u64; 3]; 192], nxt: &mut [[u64; 3]; 192], b_mask: u16, s_mask: u16) {
    let mut row_h0 = [[0u64; 3]; 192];
    let mut row_h1 = [[0u64; 3]; 192];
    for r in 0..192 {
        let w = cur[r];
        for k in 0..3 {
            let left = (w[k] >> 1) | if k > 0 { w[k - 1] << 63 } else { 0 };
            let right = (w[k] << 1) | if k < 2 { w[k + 1] >> 63 } else { 0 };
            let s0 = left ^ right; let c0 = left & right;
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
            let b0 = left ^ right; let b1 = left & right;
            let c0 = if r < 191 { row_h0[r + 1][k] } else { 0 };
            let c1 = if r < 191 { row_h1[r + 1][k] } else { 0 };

            let bit0 = a0 ^ b0 ^ c0;
            let carry0 = (a0 & b0) | (a0 & c0) | (b0 & c0);
            let t0 = a1 ^ b1; let g0 = a1 & b1;
            let t1 = c1 ^ carry0; let g1 = c1 & carry0;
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
struct ObjInfo {
    canon: Vec<Cell>,
    raw_phase0: Vec<Cell>,
    period: usize,
    is_ship: bool,
    vel: Cell,
    pop: usize,
    count: usize,
    sym_found: u8,
}

fn clear_rim_192(
    b: &mut [[u64; 3]; 192],
    b_mask: u16,
    s_mask: u16,
    sym_id: u8,
    found: &mut HashMap<(bool, usize, Vec<Cell>), ObjInfo>,
) -> usize {
    let mut has_rim = false;
    for r in 0..192 {
        if r < 14 || r >= 178 {
            if b[r] != [0; 3] { has_rim = true; break; }
        } else if (b[r][0] & 0x3FFF) != 0 || (b[r][2] & (!0u64 << 50)) != 0 {
            has_rim = true; break;
        }
    }
    if !has_rim { return 0; }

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
    if rim_cells.is_empty() { return 0; }
    let mut n_ships_escaped = 0usize;
    for cp in split_components(&rim_cells, 2) {
        let touches_outer = cp.iter().any(|&(r, c)| r < 14 || r >= 178 || c < 14 || c >= 178);
        let touches_inner = cp.iter().any(|&(r, c)| (22..170).contains(&r) && (22..170).contains(&c));
        if touches_outer && !touches_inner {
            if cp.len() <= 80 {
                if let Some((p, phases, true, vel)) = get_period_info_bs(&cp, b_mask, s_mask, 32) {
                    n_ships_escaped += 1;
                    let best = phases.iter().map(|ph| d4_canonical(ph)).min().unwrap();
                    let key = (true, p, best.clone());
                    let entry = found.entry(key).or_insert_with(|| ObjInfo {
                        canon: best, raw_phase0: norm_cells(&phases[0]),
                        period: p, is_ship: true, vel, pop: phases[0].len(), count: 0, sym_found: sym_id,
                    });
                    entry.count += 1;
                }
            }
            for (r, c) in cp {
                b[r as usize][c as usize / 64] &= !(1u64 << (c as usize % 64));
            }
        }
    }
    n_ships_escaped
}

fn parse_rule(rule_str: &str) -> (u16, u16) {
    let parts: Vec<&str> = rule_str.split('/').collect();
    let mut bm = 0u16; let mut sm = 0u16;
    for ch in parts[0].chars() { if let Some(d) = ch.to_digit(10) { bm |= 1u16 << d; } }
    for ch in parts[1].chars() { if let Some(d) = ch.to_digit(10) { sm |= 1u16 << d; } }
    (bm, sm)
}

fn sym_hunt_rule(rule_str: &str, n_seeds: usize) -> (Vec<ObjInfo>, usize, Vec<(usize, usize, String)>) {
    let (b_mask, s_mask) = parse_rule(rule_str);
    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let next_i = Arc::new(Mutex::new(0usize));
    let merged = Arc::new(Mutex::new((HashMap::<(bool, usize, Vec<Cell>), ObjInfo>::new(), 0usize, Vec::<(usize, usize, String)>::new())));

    let mut hs = Vec::new();
    for _ in 0..n_threads {
        let ni = Arc::clone(&next_i);
        let mg = Arc::clone(&merged);
        hs.push(thread::spawn(move || {
            let mut local_map: HashMap<(bool, usize, Vec<Cell>), ObjInfo> = HashMap::new();
            let mut local_guns: Vec<(usize, usize, String)> = Vec::new();
            let mut local_settled = 0usize;
            let mut b1 = [[0u64; 3]; 192];
            let mut b2 = [[0u64; 3]; 192];

            loop {
                let id = { let mut g = ni.lock().unwrap(); if *g >= n_seeds { break; } let c = *g; *g += 1; c };
                let sym_id = (id % 4) as u8; // 0: D2_+, 1: D2_x, 2: C2, 3: D4
                let mut rng = (id as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15) ^ (b_mask as u64 * 1009 + s_mask as u64);
                b1 = [[0u64; 3]; 192];
                let mut init_cells = Vec::new();
                // 14x14 centered at 89..103
                for dr in 0..7isize {
                    for dc in 0..7isize {
                        let on = (splitmix64(&mut rng) & 7) < 3;
                        if !on { continue; }
                        let mut pts = Vec::new();
                        match sym_id {
                            0 => { // D2_+ horizontal & vertical? Do D2_h mirror across r=95.5, full c in 89..103
                                pts.push((89 + dr, 89 + dc * 2));
                                pts.push((102 - dr, 89 + dc * 2));
                                if (splitmix64(&mut rng) & 7) < 3 {
                                    pts.push((89 + dr, 90 + dc * 2));
                                    pts.push((102 - dr, 90 + dc * 2));
                                }
                            }
                            1 => { // D2_x diagonal mirror
                                pts.push((89 + dr, 89 + dc));
                                pts.push((89 + dc, 89 + dr));
                                pts.push((102 - dr, 102 - dc));
                                pts.push((102 - dc, 102 - dr));
                            }
                            2 => { // C2 180-deg rotation
                                pts.push((89 + dr, 89 + dc));
                                pts.push((102 - dr, 102 - dc));
                                if (splitmix64(&mut rng) & 7) < 3 {
                                    pts.push((89 + dr, 96 + dc));
                                    pts.push((102 - dr, 95 - dc));
                                }
                            }
                            _ => { // D4
                                for (ar, ac) in [(dr, dc), (dc, dr)] {
                                    pts.push((89 + ar, 89 + ac));
                                    pts.push((89 + ar, 102 - ac));
                                    pts.push((102 - ar, 89 + ac));
                                    pts.push((102 - ar, 102 - ac));
                                }
                            }
                        }
                        for (rr, cc) in pts {
                            let r = rr as usize; let c = cc as usize;
                            b1[r][c / 64] |= 1u64 << (c % 64);
                            init_cells.push((r as i16, c as i16));
                        }
                    }
                }

                let mut total_escaped = 0usize;
                let mut prev_pop = 0usize;
                let mut same_streak = 0usize;
                let mut final_pop = 0usize;

                for t in 0..650 {
                    step_bs_192(&b1, &mut b2, b_mask, s_mask);
                    b1 = b2;
                    if t >= 40 && t % 8 == 0 {
                        total_escaped += clear_rim_192(&mut b1, b_mask, s_mask, sym_id, &mut local_map);
                    }
                    if t >= 50 && t % 15 == 0 {
                        let pop = pop_192(&b1);
                        final_pop = pop;
                        if pop == 0 { local_settled += 1; break; }
                        if pop > 2200 { break; }
                        if pop == prev_pop {
                            same_streak += 1;
                            if same_streak >= 3 && pop <= 300 {
                                let cells = board_to_cells_192(&b1);
                                let comps = split_components(&cells, 2);
                                if comps.len() <= 20 && verify_non_interacting_bs(&cells, &comps, b_mask, s_mask, 10) {
                                    for cp in comps {
                                        if cp.len() <= 60 {
                                            if let Some((p, phases, is_ship, vel)) = get_period_info_bs(&cp, b_mask, s_mask, 32) {
                                                if p > 0 {
                                                    let best = phases.iter().map(|ph| d4_canonical(ph)).min().unwrap();
                                                    let key = (is_ship, p, best.clone());
                                                    let entry = local_map.entry(key).or_insert_with(|| ObjInfo {
                                                        canon: best, raw_phase0: norm_cells(&phases[0]),
                                                        period: p, is_ship, vel, pop: phases[0].len(), count: 0, sym_found: sym_id,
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
                if total_escaped >= 4 && final_pop > 0 && final_pop < 700 && local_guns.len() < 4 {
                    init_cells.sort_unstable(); init_cells.dedup();
                    let (rw, rh, rb) = to_rle_body(&init_cells);
                    local_guns.push((total_escaped, final_pop, format!("{}x{}:{}", rw, rh, rb)));
                }
            }

            let mut m = mg.lock().unwrap();
            for (k, v) in local_map {
                let e = m.0.entry(k).or_insert_with(|| ObjInfo {
                    canon: v.canon.clone(), raw_phase0: v.raw_phase0.clone(),
                    period: v.period, is_ship: v.is_ship, vel: v.vel, pop: v.pop, count: 0, sym_found: v.sym_found,
                });
                e.count += v.count;
            }
            m.1 += local_settled;
            m.2.extend(local_guns);
        }));
    }
    for h in hs { h.join().unwrap(); }
    let (map, settled, guns) = Arc::try_unwrap(merged).ok().unwrap().into_inner().unwrap();
    let mut objs: Vec<ObjInfo> = map.into_values().collect();
    objs.sort_by(|a, b| b.count.cmp(&a.count));
    (objs, settled, guns)
}

struct GateHit {
    kind: String, // "catalytic_reflector", "splitter", "two_ship_deflect", "catalytic_eater"
    target: String,
    out_ships: usize,
    out_stat: usize,
    rle_w: usize,
    rle_h: usize,
    rle: String,
}

fn search_logic_gates(rule_str: &str, ship: &ObjInfo, targets: &[ObjInfo]) -> Vec<GateHit> {
    let (b_mask, s_mask) = parse_rule(rule_str);
    let (_, ship_phases, _, svel) = match get_period_info_bs(&ship.raw_phase0, b_mask, s_mask, 32) {
        Some(x) => x,
        None => return Vec::new(),
    };
    let sp_len = ship_phases.len();
    let mut gates = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let mut tgt_list: Vec<(String, Vec<Cell>, bool)> = Vec::new();
    for (ti, tgt) in targets.iter().take(12).enumerate() {
        tgt_list.push((format!("ash{}_p{}_pop{}", ti + 1, tgt.period, tgt.pop), tgt.raw_phase0.clone(), false));
    }
    for rot in [1usize, 2, 3] {
        let rsh = d4_transform(&ship.raw_phase0, false, rot);
        tgt_list.push((format!("ship_rot{}", rot * 90), rsh, true));
    }

    let norm_v = (svel.0.signum(), svel.1.signum());
    let perp = (-norm_v.1, norm_v.0);

    for (t_name, t_cells, t_is_ship) in tgt_list {
        for delta in -16i16..=16i16 {
            for gp in 0..sp_len.min(6) {
                let off_r = -22 * norm_v.0 + delta * perp.0;
                let off_c = -22 * norm_v.1 + delta * perp.1;
                let s_init: Vec<Cell> = ship_phases[gp].iter().map(|&(r, c)| (r + off_r, c + off_c)).collect();

                let mut joint = t_cells.clone();
                joint.extend_from_slice(&s_init);
                joint.sort_unstable(); joint.dedup();
                let init_snap = joint.clone();

                let mut s_only = s_init;
                let mut t_only = t_cells.clone();
                let mut interacted = false;
                for _t in 0..140 {
                    joint = step_sparse_bs(&joint, b_mask, s_mask);
                    s_only = step_sparse_bs(&s_only, b_mask, s_mask);
                    t_only = step_sparse_bs(&t_only, b_mask, s_mask);
                    let mut u = t_only.clone(); u.extend_from_slice(&s_only);
                    u.sort_unstable(); u.dedup();
                    if u != joint { interacted = true; break; }
                    if joint.len() > 260 { break; }
                }
                if !interacted { continue; }

                let mut cur = init_snap.clone();
                let mut settled = None;
                for t in 0..=420 {
                    if cur.is_empty() { settled = Some(Vec::new()); break; }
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
                                settled = Some(info);
                                break;
                            }
                        }
                    }
                    cur = step_sparse_bs(&cur, b_mask, s_mask);
                }

                if let Some(info) = settled {
                    let n_sh = info.iter().filter(|x| x.2).count();
                    let n_st = info.len() - n_sh;
                    let kind = if !t_is_ship && n_sh == 1 && n_st == 1 {
                        let st_cp = &info.iter().find(|x| !x.2).unwrap().0;
                        let sh_vel = info.iter().find(|x| x.2).unwrap().3;
                        if d4_canonical(st_cp) == d4_canonical(&t_cells) && sh_vel != svel {
                            "catalytic_reflector"
                        } else { continue; }
                    } else if n_sh >= 2 && n_st <= 2 {
                        "splitter"
                    } else if t_is_ship && n_sh == 1 && n_st <= 1 {
                        let sh_vel = info.iter().find(|x| x.2).unwrap().3;
                        if sh_vel != svel { "two_ship_deflect" } else { continue; }
                    } else if !t_is_ship && n_sh == 0 && n_st == 1 && d4_canonical(&info[0].0) == d4_canonical(&t_cells) {
                        "catalytic_eater"
                    } else {
                        continue;
                    };
                    let key_k = format!("{}_{}", kind, t_name);
                    if !seen.contains(&key_k) {
                        seen.insert(key_k);
                        let (rw, rh, rb) = to_rle_body(&init_snap);
                        gates.push(GateHit {
                            kind: kind.to_string(), target: t_name.clone(),
                            out_ships: n_sh, out_stat: n_st, rle_w: rw, rle_h: rh, rle: rb,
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
    let rules = ["B378/S134", "B3578/S12678", "B358/S1267", "B38/S2378"];
    println!("=== [PILLAR 10] SYMMETRIC-SEED ALIEN GUN & LOGIC-GATE HUNT ===");
    let mut r_json = Vec::new();
    for rname in rules {
        let rt = Instant::now();
        let (objs, settled, guns) = sym_hunt_rule(rname, 36000);
        let ships: Vec<&ObjInfo> = objs.iter().filter(|o| o.is_ship).collect();
        let oscs: Vec<&ObjInfo> = objs.iter().filter(|o| !o.is_ship && o.period >= 8).collect();
        let stat_tgts: Vec<ObjInfo> = objs.iter().filter(|o| !o.is_ship).take(12).cloned().collect();
        let gates = if let Some(primary) = ships.iter().min_by_key(|s| s.pop) {
            search_logic_gates(rname, primary, &stat_tgts)
        } else {
            Vec::new()
        };

        let max_p = objs.iter().filter(|o| !o.is_ship).map(|o| o.period).max().unwrap_or(1);
        println!("  {:14} settled={:5} ships={:2} highP_oscs={:3} (maxP={:2}) gun_cands={:2} gates={:2} [{:.1}s]",
                 rname, settled, ships.len(), oscs.len(), max_p, guns.len(), gates.len(), rt.elapsed().as_secs_f64());
        for s in ships.iter().take(5) {
            let (rw, rh, rb) = to_rle_body(&s.raw_phase0);
            println!("    SHIP: P={:2} vel=({},{}) pop={:2} count={:5} RLE=({}x{}) {}",
                     s.period, s.vel.0, s.vel.1, s.pop, s.count, rw, rh, rb);
        }
        for g in gates.iter().take(6) {
            println!("    GATE [{}] vs {}: out_ships={}, out_stat={}, RLE=({}x{})",
                     g.kind, g.target, g.out_ships, g.out_stat, g.rle_w, g.rle_h);
        }

        let sj: Vec<String> = ships.iter().take(12).map(|s| {
            let (rw, rh, rb) = to_rle_body(&s.raw_phase0);
            format!("{{\"period\":{},\"vel\":[{},{}],\"pop\":{},\"count\":{},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                    s.period, s.vel.0, s.vel.1, s.pop, s.count, rw, rh, rb)
        }).collect();
        let oj: Vec<String> = oscs.iter().take(8).map(|o| {
            let (rw, rh, rb) = to_rle_body(&o.raw_phase0);
            format!("{{\"period\":{},\"pop\":{},\"count\":{},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                    o.period, o.pop, o.count, rw, rh, rb)
        }).collect();
        let gj: Vec<String> = gates.iter().map(|g| {
            format!("{{\"kind\":\"{}\",\"target\":\"{}\",\"out_ships\":{},\"out_stat\":{},\"rle_w\":{},\"rle_h\":{},\"rle\":\"{}\"}}",
                    g.kind, g.target, g.out_ships, g.out_stat, g.rle_w, g.rle_h, g.rle)
        }).collect();
        let gun_j: Vec<String> = guns.iter().take(4).map(|(esc, pop, rstr)| {
            format!("{{\"escaped_ships\":{},\"final_pop\":{},\"seed\":\"{}\"}}", esc, pop, rstr)
        }).collect();

        r_json.push(format!(
            "{{\"rule\":\"{}\",\"settled\":{},\"max_osc_p\":{},\"ships\":[{}],\"high_oscs\":[{}],\"gates\":[{}],\"gun_candidates\":[{}]}}",
            rname, settled, max_p, sj.join(","), oj.join(","), gj.join(","), gun_j.join(",")
        ));
    }

    let out_path = r"C:\Users\koto\.gemini\antigravity\scratch\life-game-research\data\pillar10_results.json";
    let mut f = File::create(out_path).unwrap();
    write!(f, "{{\n  \"rules\": [{}]\n}}\n", r_json.join(", ")).unwrap();
    println!("\nSaved Pillar 10 results to {} (elapsed {:.2}s)", out_path, t0.elapsed().as_secs_f64());
}
