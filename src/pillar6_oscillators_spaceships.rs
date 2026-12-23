use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

type Cell = (i16, i16);

fn parse_ascii(lines: &[&str]) -> Vec<Cell> {
    let mut v = Vec::new();
    for (r, line) in lines.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if ch == 'O' { v.push((r as i16, c as i16)); }
        }
    }
    v.sort_unstable();
    v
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

fn get_period_info(cells: &[Cell], max_p: usize) -> Option<(usize, Vec<Vec<Cell>>, bool, Cell)> {
    let mut seen: HashMap<Vec<Cell>, (usize, Cell)> = HashMap::new();
    let mut cur = cells.to_vec();
    let mut phases = Vec::new();
    for t in 0..=max_p {
        if cur.is_empty() { return Some((0, Vec::new(), false, (0, 0))); }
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
        cur = step_b3s23(&cur);
    }
    None
}

fn verify_non_interacting(joint: &[Cell], comps: &[Vec<Cell>], steps: usize) -> bool {
    let mut jc = joint.to_vec();
    let mut cs: Vec<Vec<Cell>> = comps.to_vec();
    for _ in 0..steps {
        jc = step_b3s23(&jc);
        let mut u = Vec::new();
        for c in &mut cs {
            *c = step_b3s23(c);
            u.extend_from_slice(c);
        }
        u.sort_unstable();
        u.dedup();
        if u != jc { return false; }
    }
    true
}

fn centroid(cells: &[Cell]) -> (f64, f64) {
    let n = cells.len() as f64;
    let sr: f64 = cells.iter().map(|&(r, _)| r as f64).sum();
    let sc: f64 = cells.iter().map(|&(_, c)| c as f64).sum();
    (sr / n, sc / n)
}

#[derive(Clone)]
struct PeriodicObj {
    name: &'static str,
    period: usize,
    is_ship: bool,
    vel: Cell,
    phases: Vec<Vec<Cell>>,       // exact coordinates starting from phase 0
    phase_d4_keys: Vec<Vec<Cell>>, // d4_canonical of each phase
    phase_norm_keys: Vec<Vec<Cell>>, // norm_cells of each phase
    obj_key: Vec<Cell>,           // min over phases of d4_canonical
}

fn build_library() -> Vec<PeriodicObj> {
    let raw: &[(&str, &[&str])] = &[
        ("blinker", &["OOO"]),
        ("toad", &[".OOO", "OOO."]),
        ("beacon", &["OO..", "O...", "...O", "..OO"]),
        ("clock", &[".O..", "..OO", "OO..", "..O."]),
        ("bipole", &["OO...", "O.O..", ".....", "..O.O", "...OO"]),
        ("tripole", &["OO....", "O.O...", "......", "..O.O.", "......", "...O.O", "....OO"]),
        ("quadpole", &["OO.....", "O.O....", ".......", "..O.O..", ".......", "....O.O", ".....OO"]),
        ("pulsar", &[
            "..OOO...OOO..",
            ".............",
            "O....O.O....O",
            "O....O.O....O",
            "O....O.O....O",
            "..OOO...OOO..",
            ".............",
            "..OOO...OOO..",
            "O....O.O....O",
            "O....O.O....O",
            "O....O.O....O",
            ".............",
            "..OOO...OOO..",
        ]),
        ("jam", &[
            "...OO..",
            "..O..O.",
            ".O..O..",
            "O..O...",
            "O......",
            ".O...OO",
            "..OO...",
        ]),
        ("caterer", &[
            "..O.....",
            "O....OOO",
            "O...O...",
            "O.......",
            "...O....",
            ".OO.....",
        ]),
        ("mold", &[
            "...OO.",
            "..O..O",
            ".O.O.O",
            "O...O.",
            "O.O...",
            ".O....",
        ]),
        ("mazing", &[
            "...OO..",
            ".O.O...",
            "O.....O",
            ".O...OO",
            ".......",
            "..O.O..",
            "...O...",
        ]),
        ("octagon_2", &[
            "...OO...",
            "..O..O..",
            ".O....O.",
            "O......O",
            "O......O",
            ".O....O.",
            "..O..O..",
            "...OO...",
        ]),
        ("fumarole", &[
            "..OO..",
            "O....O",
            "O....O",
            ".O..O.",
            ".O..O.",
            "O....O",
            "OO..OO",
        ]),
        ("unix", &[
            ".OO.....",
            ".OO.....",
            "........",
            "OO......",
            "O..O....",
            "....O...",
            "....O.OO",
            "......OO",
        ]),
        ("figure_eight", &[
            "OOO...",
            "OOO...",
            "OOO...",
            "...OOO",
            "...OOO",
            "...OOO",
        ]),
        ("kok_galaxy", &[
            "OOOOOO.OO",
            "OOOOOO.OO",
            ".......OO",
            "OO.....OO",
            "OO.....OO",
            "OO.....OO",
            "OO.......",
            "OO.OOOOOO",
            "OO.OOOOOO",
        ]),
        ("tumbler", &[
            ".OO.OO.",
            ".OO.OO.",
            "..O.O..",
            "O.O.O.O",
            "O.O.O.O",
            "OO...OO",
        ]),
        ("pentadecathlon", &[
            "..O....O..",
            "OO.OOOO.OO",
            "..O....O..",
        ]),
        ("glider", &[".O.", "..O", "OOO"]),
        ("lwss", &[".O..O", "O....", "O...O", "OOOO."]),
        ("mwss", &["...O..", ".O...O", "O.....", "O....O", "OOOOO."]),
        ("hwss", &["...OO..", ".O....O", "O......", "O.....O", "OOOOOO."]),
    ];

    let mut lib = Vec::new();
    for &(name, art) in raw {
        let cells = parse_ascii(art);
        if let Some((p, phases, is_ship, vel)) = get_period_info(&cells, 30) {
            if p >= 2 && phases.len() == p {
                // Verify phase 0 == cells? Actually phases starts at t0
                let phase_d4_keys: Vec<Vec<Cell>> = phases.iter().map(|ph| d4_canonical(ph)).collect();
                let phase_norm_keys: Vec<Vec<Cell>> = phases.iter().map(|ph| norm_cells(ph)).collect();
                let obj_key = phase_d4_keys.iter().min().unwrap().clone();
                lib.push(PeriodicObj {
                    name, period: p, is_ship, vel, phases, phase_d4_keys, phase_norm_keys, obj_key,
                });
                println!("  Verified {:15}: P={:2}, pop={:2}, ship={}", name, p, cells.len(), is_ship);
            } else {
                println!("  SKIPPED {:15}: p={}", name, p);
            }
        } else {
            println!("  SKIPPED {:15}: non-periodic <=30", name);
        }
    }
    lib
}

struct HighlightTraj {
    name: &'static str,
    phi: usize,
    flip: String,
    pure: bool,
    delta_phi: usize,
    rotated: bool,
    tau_heal: usize,
    recoil_r: f64,
    recoil_c: f64,
    cells_t0: Vec<Cell>,
}

struct ObjEval {
    name: &'static str,
    period: usize,
    pop: usize,
    is_ship: bool,
    n_eff: f64,
    p_pure: f64,
    p_assisted: f64,
    p_ext: f64,
    p_nonzero_dphi: f64,
    p_rotated: f64,
    mean_tau_heal: f64,
    phase_vuln: Vec<f64>,       // recovery rate per phase phi
    prc_hist: Vec<f64>,         // distribution over delta_phi in 0..P
    highlights: Vec<HighlightTraj>,
}

fn eval_periodic_obj(obj: &PeriodicObj) -> ObjEval {
    let p_len = obj.period;
    let p_f = p_len as f64;
    let mut n_eff = 0.0;
    let mut r_pure = 0.0;
    let mut r_assisted = 0.0;
    let mut r_ext = 0.0;
    let mut r_nz_dphi = 0.0;
    let mut r_rot = 0.0;
    let mut tau_heal_sum = 0.0;
    let mut tau_heal_cnt = 0usize;
    let mut phase_vuln = vec![0.0f64; p_len];
    let mut prc_hist = vec![0.0f64; p_len];
    let mut highlights = Vec::new();

    for (phi, ph) in obj.phases.iter().enumerate() {
        let live: HashSet<Cell> = ph.iter().copied().collect();
        let mut supp = HashSet::new();
        for &(r, c) in ph {
            for dr in -2..=2 { for dc in -2..=2 { supp.insert((r + dr, c + dc)); } }
        }
        let mut supp_vec: Vec<Cell> = supp.into_iter().collect();
        supp_vec.sort_unstable();
        let base_next = step_b3s23(ph);

        let mut ph_eff = 0.0;
        let mut ph_rec = 0.0;

        for cell in supp_vec {
            let is_del = live.contains(&cell);
            let pert: Vec<Cell> = if is_del {
                ph.iter().copied().filter(|&p| p != cell).collect()
            } else {
                let mut d1 = false;
                for dr in -1..=1 { for dc in -1..=1 { if live.contains(&(cell.0 + dr, cell.1 + dc)) { d1 = true; break; } } if d1 { break; } }
                let mut v = ph.clone();
                v.push(cell);
                v.sort_unstable();
                if !d1 && step_b3s23(&v) == base_next { continue; }
                v
            };

            ph_eff += 1.0;
            n_eff += 1.0 / p_f;

            // Evolve up to T=900
            let mut cur = pert.clone();
            let mut seen: HashMap<Vec<Cell>, usize> = HashMap::new();
            let mut recovered_comp: Option<(Vec<Cell>, usize, bool)> = None; // (comp_at_t, t_heal, pure)
            let mut is_ext = false;

            for t in 0..=900 {
                if cur.is_empty() {
                    is_ext = true;
                    break;
                }
                if cur.len() > 450 {
                    break;
                }
                let nc = norm_cells(&cur);
                if let Some(&t0) = seen.get(&nc) {
                    // Whole configuration periodic
                    let comps = split_components(&cur, 2);
                    if comps.len() == 1 {
                        if let Some((cp, _, _, _)) = get_period_info(&cur, p_len + 2) {
                            let _ = cp;
                            let d4c = d4_canonical(&cur);
                            if obj.phase_d4_keys.contains(&d4c) {
                                recovered_comp = Some((cur.clone(), t0, true));
                            }
                        }
                    } else if verify_non_interacting(&cur, &comps, 12) {
                        for cp in comps {
                            if cp.len() >= obj.phases[0].len() / 2 {
                                let d4c = d4_canonical(&cp);
                                if obj.phase_d4_keys.contains(&d4c) {
                                    recovered_comp = Some((cp, t0, false));
                                    break;
                                }
                            }
                        }
                    }
                    break;
                }
                seen.insert(nc, t);

                if t >= 30 && t % 25 == 0 && cur.len() <= 250 {
                    let comps = split_components(&cur, 2);
                    if comps.len() > 1 {
                        let mut all_ok = true;
                        let mut match_cp: Option<Vec<Cell>> = None;
                        for cp in &comps {
                            match get_period_info(cp, 16) {
                                Some((p, _, _, _)) if p > 0 => {
                                    if match_cp.is_none() && obj.phase_d4_keys.contains(&d4_canonical(cp)) {
                                        match_cp = Some(cp.clone());
                                    }
                                }
                                _ => { all_ok = false; break; }
                            }
                        }
                        if all_ok && (!obj.is_ship || t >= 120) && verify_non_interacting(&cur, &comps, 12) {
                            if let Some(mc) = match_cp {
                                recovered_comp = Some((mc, t, false));
                            }
                            break;
                        }
                    }
                }
                cur = step_b3s23(&cur);
            }

            if is_ext {
                r_ext += 1.0 / p_f;
            } else if let Some((comp_t, t_heal, pure)) = recovered_comp {
                // Determine exact asymptotic phase shift delta_phi at time t_heal!
                // Note: comp_t was captured at `t` inside the loop; let's re-align at step `t_heal`
                let mut check_c = pert.clone();
                // Actually step `t_heal` times? If `pure`, cur at `t` was `comp_t`, so just advance `comp_t`?
                // Wait: if `pure` and `seen.get(&nc)` hit at `t`, `t - t0` is the period; we can simply find which phase
                // `psi` of `obj` matches `d4_canonical(&comp_t)`!
                // Wait: at time `t_check`, the unperturbed phase is `(phi + t_check) % P`.
                // Let's find exact `t_check`: for `seen` hit, `t_check = t` (which is `t0 + P` or `t0 + k*P`).
                // To be 100% exact, simply evolve `pert` to `t_heal` (or use `t` where `comp_t` was captured):
                // Wait: in the `seen` branch, `cur` is at `t = t0 + P`; in the `t % 25 == 0` branch, `comp_t` is at `t`!
                // Wait: let's just match `comp_t` against `obj.phase_d4_keys`? No, we need `t`!
                // Easier: evolve `comp_t`? No, `comp_t` is ALREADY at `t` if we re-run or capture `t`!
                // Let's re-evolve `pert` for `t_heal` steps only when recovered (tiny cost!) OR pass `t` out!
                let mut c_at_t = pert.clone();
                for _ in 0..t_heal {
                    c_at_t = step_b3s23(&c_at_t);
                }
                // Extract matching component at t_heal
                let comp_final = if pure {
                    c_at_t
                } else {
                    let comps = split_components(&c_at_t, 2);
                    comps.into_iter().find(|cp| obj.phase_d4_keys.contains(&d4_canonical(cp))).unwrap_or(comp_t)
                };

                let d4k = d4_canonical(&comp_final);
                let nrmk = norm_cells(&comp_final);
                // Find phase index `psi` matching d4k
                let mut psi_opt = obj.phase_d4_keys.iter().position(|k| *k == d4k);
                let mut rotated = false;
                if let Some(psi_exact) = obj.phase_norm_keys.iter().position(|k| *k == nrmk) {
                    psi_opt = Some(psi_exact);
                } else if psi_opt.is_some() {
                    rotated = true;
                }

                if let Some(psi) = psi_opt {
                    let unpert_psi = (phi + t_heal) % p_len;
                    let delta_phi = (psi + p_len - unpert_psi) % p_len;

                    // Compute spatial recoil relative to unperturbed reference at t_heal
                    let (cr, cc) = centroid(&comp_final);
                    let (ur0, uc0) = centroid(&obj.phases[unpert_psi]);
                    let cycles = t_heal / p_len;
                    let ur = ur0 + (cycles as f64) * (obj.vel.0 as f64);
                    let uc = uc0 + (cycles as f64) * (obj.vel.1 as f64);
                    let dr_rec = cr - ur;
                    let dc_rec = cc - uc;

                    ph_rec += 1.0;
                    if pure { r_pure += 1.0 / p_f; } else { r_assisted += 1.0 / p_f; }
                    prc_hist[delta_phi] += 1.0 / p_f;
                    if delta_phi != 0 { r_nz_dphi += 1.0 / p_f; }
                    if rotated { r_rot += 1.0 / p_f; }
                    tau_heal_sum += t_heal as f64;
                    tau_heal_cnt += 1;

                    if (delta_phi != 0 || rotated || obj.is_ship) && highlights.len() < 6 {
                        highlights.push(HighlightTraj {
                            name: obj.name,
                            phi,
                            flip: format!("{}({},{})", if is_del { "del" } else { "ins" }, cell.0, cell.1),
                            pure,
                            delta_phi,
                            rotated,
                            tau_heal: t_heal,
                            recoil_r: dr_rec,
                            recoil_c: dc_rec,
                            cells_t0: pert,
                        });
                    }
                }
            }
        }
        phase_vuln[phi] = if ph_eff > 0.0 { ph_rec / ph_eff } else { 0.0 };
    }

    let tot_prc: f64 = prc_hist.iter().sum();
    if tot_prc > 0.0 {
        for v in &mut prc_hist { *v /= tot_prc; }
    }

    ObjEval {
        name: obj.name,
        period: obj.period,
        pop: obj.phases[0].len(),
        is_ship: obj.is_ship,
        n_eff,
        p_pure: if n_eff > 0.0 { r_pure / n_eff } else { 0.0 },
        p_assisted: if n_eff > 0.0 { r_assisted / n_eff } else { 0.0 },
        p_ext: if n_eff > 0.0 { r_ext / n_eff } else { 0.0 },
        p_nonzero_dphi: if n_eff > 0.0 { r_nz_dphi / n_eff } else { 0.0 },
        p_rotated: if n_eff > 0.0 { r_rot / n_eff } else { 0.0 },
        mean_tau_heal: if tau_heal_cnt > 0 { tau_heal_sum / tau_heal_cnt as f64 } else { 0.0 },
        phase_vuln,
        prc_hist,
        highlights,
    }
}

fn main() {
    let t0 = Instant::now();
    println!("=== [PILLAR 6] VERIFYING OSCILLATOR & SPACESHIP LIBRARY ===");
    let lib = build_library();
    println!("  Verified {} periodic objects.", lib.len());

    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let lib_arc = Arc::new(lib);
    let next_i = Arc::new(Mutex::new(0usize));
    let init_vec: Vec<Option<ObjEval>> = (0..lib_arc.len()).map(|_| None).collect();
    let out_vec = Arc::new(Mutex::new(init_vec));
    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let la = Arc::clone(&lib_arc);
        let ni = Arc::clone(&next_i);
        let ov = Arc::clone(&out_vec);
        handles.push(thread::spawn(move || {
            loop {
                let i = { let mut g = ni.lock().unwrap(); if *g >= la.len() { break; } let c = *g; *g += 1; c };
                let res = eval_periodic_obj(&la[i]);
                ov.lock().unwrap()[i] = Some(res);
            }
        }));
    }
    for h in handles { h.join().unwrap(); }
    let evals: Vec<ObjEval> = Arc::try_unwrap(out_vec).ok().unwrap().into_inner().unwrap()
        .into_iter().map(|x| x.unwrap()).collect();

    println!("\n  Name             P  Pop   n_eff   Pure%   Asst%  TotRec%  dPhi!=0%   Rot%  tau_heal");
    println!("  ------------------------------------------------------------------------------------");
    let mut json_objs = Vec::new();
    let mut json_hl = Vec::new();

    for e in &evals {
        println!("  {:15} {:2}  {:3}  {:6.1}  {:5.2}%  {:5.2}%   {:5.2}%    {:5.2}%  {:5.2}%   {:6.2}",
                 e.name, e.period, e.pop, e.n_eff, 100.0*e.p_pure, 100.0*e.p_assisted,
                 100.0*(e.p_pure + e.p_assisted), 100.0*e.p_nonzero_dphi, 100.0*e.p_rotated, e.mean_tau_heal);
        let pv_s: Vec<String> = e.phase_vuln.iter().map(|v| format!("{:.5}", v)).collect();
        let pr_s: Vec<String> = e.prc_hist.iter().map(|v| format!("{:.5}", v)).collect();
        json_objs.push(format!(
            "{{\"name\":\"{}\",\"period\":{},\"pop\":{},\"is_ship\":{},\"n_eff\":{:.2},\"p_pure\":{:.6},\"p_assisted\":{:.6},\"p_ext\":{:.6},\"p_nonzero_dphi\":{:.6},\"p_rotated\":{:.6},\"mean_tau_heal\":{:.3},\"phase_vuln\":[{}],\"prc_hist\":[{}]}}",
            e.name, e.period, e.pop, e.is_ship, e.n_eff, e.p_pure, e.p_assisted, e.p_ext,
            e.p_nonzero_dphi, e.p_rotated, e.mean_tau_heal, pv_s.join(","), pr_s.join(",")
        ));
        for h in &e.highlights {
            let cs: Vec<String> = h.cells_t0.iter().map(|&(r, c)| format!("[{},{}]", r, c)).collect();
            json_hl.push(format!(
                "{{\"name\":\"{}\",\"phi\":{},\"flip\":\"{}\",\"pure\":{},\"delta_phi\":{},\"rotated\":{},\"tau_heal\":{},\"recoil_r\":{:.3},\"recoil_c\":{:.3},\"cells_t0\":[{}]}}",
                h.name, h.phi, h.flip, h.pure, h.delta_phi, h.rotated, h.tau_heal, h.recoil_r, h.recoil_c, cs.join(",")
            ));
        }
    }

    let out_path = r"C:\Users\koto\.gemini\antigravity\scratch\life-game-research\data\pillar6_results.json";
    let mut f = File::create(out_path).unwrap();
    write!(f, "{{\n  \"objects\": [{}],\n  \"highlights\": [{}]\n}}\n", json_objs.join(", "), json_hl.join(", ")).unwrap();
    println!("\nSaved Pillar 6 results to {} (elapsed {:.2}s)", out_path, t0.elapsed().as_secs_f64());
}
