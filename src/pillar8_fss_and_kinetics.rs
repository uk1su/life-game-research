use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

struct Rng {
    s: [u64; 4],
}

impl Rng {
    fn new(seed: u64) -> Self {
        let mut x = seed;
        let mut sm = || {
            x = x.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^ (z >> 31)
        };
        Rng { s: [sm(), sm(), sm(), sm()] }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let res = (self.s[1].wrapping_mul(5)).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        res
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        let u = (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64));
        if u <= 1e-16 { 1e-16 } else { u }
    }
}

fn step_torus_dyn(l: usize, w_words: usize, cur: &[u64], nxt: &mut [u64], rh0: &mut [u64], rh1: &mut [u64]) {
    for r in 0..l {
        let base = r * w_words;
        for k in 0..w_words {
            let km = if k == 0 { w_words - 1 } else { k - 1 };
            let kp = if k + 1 == w_words { 0 } else { k + 1 };
            let w = cur[base + k];
            let left = (w >> 1) | (cur[base + km] << 63);
            let right = (w << 1) | (cur[base + kp] >> 63);
            let s0 = left ^ right;
            let c0 = left & right;
            rh0[base + k] = s0 ^ w;
            rh1[base + k] = c0 | (s0 & w);
        }
    }
    for r in 0..l {
        let rp = if r == 0 { l - 1 } else { r - 1 };
        let rn = if r + 1 == l { 0 } else { r + 1 };
        let base = r * w_words;
        let bp = rp * w_words;
        let bn = rn * w_words;
        for k in 0..w_words {
            let km = if k == 0 { w_words - 1 } else { k - 1 };
            let kp = if k + 1 == w_words { 0 } else { k + 1 };
            let w = cur[base + k];
            let left = (w >> 1) | (cur[base + km] << 63);
            let right = (w << 1) | (cur[base + kp] >> 63);
            let a0 = rh0[bp + k]; let a1 = rh1[bp + k];
            let b0 = left ^ right; let b1 = left & right;
            let c0 = rh0[bn + k]; let c1 = rh1[bn + k];

            let s0 = a0 ^ b0 ^ c0;
            let carry0 = (a0 & b0) | (a0 & c0) | (b0 & c0);
            let s1 = a1 ^ b1 ^ c1 ^ carry0;
            let t0 = a1 ^ b1; let g0 = a1 & b1;
            let t1 = c1 ^ carry0; let g1 = c1 & carry0;
            let ge4 = g0 | g1 | (t0 & t1);

            let eq3 = !ge4 & s1 & s0;
            let eq2 = !ge4 & s1 & !s0;
            nxt[base + k] = eq3 | (w & eq2);
        }
    }
}

#[inline]
fn inject_noise_dyn(l: usize, w_words: usize, b: &mut [u64], inv_ln_1mp: f64, rng: &mut Rng) {
    let n_cells = (l * l) as isize;
    let mut pos: isize = -1;
    loop {
        let skip = (rng.next_f64().ln() * inv_ln_1mp).floor() as isize;
        pos += 1 + skip;
        if pos >= n_cells { break; }
        let p = pos as usize;
        let r = p / l;
        let c = p % l;
        b[r * w_words + (c >> 6)] ^= 1u64 << (c & 63);
    }
}

fn run_single_fss(l: usize, p: f64, seed: u64, burn: usize, meas: usize, stride: usize) -> (f64, f64, f64, f64, f64) {
    let w_words = l / 64;
    let len = l * w_words;
    let mut b1 = vec![0u64; len];
    let mut b2 = vec![0u64; len];
    let mut rh0 = vec![0u64; len];
    let mut rh1 = vec![0u64; len];
    let mut rng = Rng::new(seed);

    for w in &mut b1 {
        let mut val = 0u64;
        for bit in 0..64 {
            if (rng.next_u64() & 7) < 3 { val |= 1u64 << bit; }
        }
        *w = val;
    }
    let inv_ln_1mp = 1.0 / (1.0 - p).ln();

    for _ in 0..burn {
        step_torus_dyn(l, w_words, &b1, &mut b2, &mut rh0, &mut rh1);
        inject_noise_dyn(l, w_words, &mut b2, inv_ln_1mp, &mut rng);
        std::mem::swap(&mut b1, &mut b2);
    }

    let n_samp = meas / stride;
    let n_cells = (l * l) as f64;
    let mut rhos = Vec::with_capacity(n_samp);
    let mut acts = Vec::with_capacity(n_samp);

    for _ in 0..n_samp {
        for _ in 0..(stride - 1) {
            step_torus_dyn(l, w_words, &b1, &mut b2, &mut rh0, &mut rh1);
            inject_noise_dyn(l, w_words, &mut b2, inv_ln_1mp, &mut rng);
            std::mem::swap(&mut b1, &mut b2);
        }
        step_torus_dyn(l, w_words, &b1, &mut b2, &mut rh0, &mut rh1);
        inject_noise_dyn(l, w_words, &mut b2, inv_ln_1mp, &mut rng);

        let mut diff = 0usize;
        let mut pop = 0usize;
        for i in 0..len {
            diff += (b1[i] ^ b2[i]).count_ones() as usize;
            pop += b2[i].count_ones() as usize;
        }
        std::mem::swap(&mut b1, &mut b2);
        rhos.push(pop as f64 / n_cells);
        acts.push(diff as f64 / n_cells);
    }

    let m_rho = rhos.iter().sum::<f64>() / (n_samp as f64);
    let m_act = acts.iter().sum::<f64>() / (n_samp as f64);
    let mut m2 = 0.0;
    let mut m4 = 0.0;
    for &r in &rhos {
        let d = r - m_rho;
        let d2 = d * d;
        m2 += d2;
        m4 += d2 * d2;
    }
    m2 /= n_samp as f64;
    m4 /= n_samp as f64;
    let mut a2 = 0.0;
    for &a in &acts {
        let d = a - m_act;
        a2 += d * d;
    }
    a2 /= n_samp as f64;

    let chi_rho = n_cells * m2;
    let u4 = if m2 > 1e-18 { 1.0 - m4 / (3.0 * m2 * m2) } else { 0.0 };
    let chi_act = n_cells * a2;
    (m_rho, chi_rho, u4, m_act, chi_act)
}

// ============================================================================
// TRANSIENT REACTION FOOTPRINT A_react(X) FOR TOP 25 STATIONARY SPECIES
// ============================================================================

type Cell = (i16, i16);

fn step_b3s23(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mut counts: HashMap<Cell, u8> = HashMap::with_capacity(cells.len() * 5);
    let mut live: HashSet<Cell> = HashSet::with_capacity(cells.len());
    for &(r, c) in cells {
        live.insert((r, c));
        for dr in -1..=1 { for dc in -1..=1 { if dr != 0 || dc != 0 { *counts.entry((r + dr, c + dc)).or_insert(0) += 1; } } }
    }
    let mut nxt = Vec::with_capacity(cells.len() + 8);
    for (p, cnt) in counts {
        if live.contains(&p) { if cnt == 2 || cnt == 3 { nxt.push(p); } }
        else if cnt == 3 { nxt.push(p); }
    }
    nxt.sort_unstable();
    nxt
}

fn norm_cells(cells: &[Cell]) -> Vec<Cell> {
    if cells.is_empty() { return Vec::new(); }
    let mr = cells.iter().map(|&(r, _)| r).min().unwrap();
    let mc = cells.iter().map(|&(_, c)| c).min().unwrap();
    let mut v: Vec<Cell> = cells.iter().map(|&(r, c)| (r - mr, c - mc)).collect();
    v.sort_unstable();
    v
}

fn parse_ascii(art: &[&str]) -> Vec<Cell> {
    let mut v = Vec::new();
    for (r, l) in art.iter().enumerate() {
        for (c, ch) in l.chars().enumerate() {
            if ch == 'O' { v.push((r as i16, c as i16)); }
        }
    }
    v.sort_unstable();
    v
}

fn measure_reaction_footprint(cells: &[Cell], max_steps: usize) -> f64 {
    // Average across phases (up to P=4)
    let mut seen_p = HashMap::new();
    let mut cur_p = cells.to_vec();
    let mut phases = Vec::new();
    for t in 0..=8 {
        let nc = norm_cells(&cur_p);
        if let Some(&t0) = seen_p.get(&nc) {
            phases = phases[t0..t].to_vec();
            break;
        }
        seen_p.insert(nc, t);
        phases.push(cur_p.clone());
        cur_p = step_b3s23(&cur_p);
    }
    if phases.is_empty() { phases.push(cells.to_vec()); }

    let mut total_area = 0.0;
    let mut n_eff = 0.0;
    let p_f = phases.len() as f64;
    for ph in &phases {
        let live: HashSet<Cell> = ph.iter().copied().collect();
        let mut supp = HashSet::new();
        for &(r, c) in ph {
            for dr in -2..=2 { for dc in -2..=2 { supp.insert((r + dr, c + dc)); } }
        }
        let base_next = step_b3s23(ph);
        for cell in supp {
            let is_del = live.contains(&cell);
            let pert: Vec<Cell> = if is_del {
                ph.iter().copied().filter(|&p| p != cell).collect()
            } else {
                let mut d1 = false;
                for dr in -1..=1 { for dc in -1..=1 { if live.contains(&(cell.0 + dr, cell.1 + dc)) { d1 = true; break; } } if d1 { break; } }
                let mut v = ph.clone(); v.push(cell); v.sort_unstable();
                if !d1 && step_b3s23(&v) == base_next { continue; }
                v
            };
            n_eff += 1.0 / p_f;
            let mut visited: HashSet<Cell> = pert.iter().copied().collect();
            let mut cur = pert;
            let mut seen: HashMap<Vec<Cell>, usize> = HashMap::new();
            for t in 0..=max_steps {
                if cur.is_empty() || cur.len() > 400 { break; }
                let nc = norm_cells(&cur);
                if seen.contains_key(&nc) { break; }
                seen.insert(nc, t);
                cur = step_b3s23(&cur);
                for &p in &cur { visited.insert(p); }
            }
            // Dilate visited by 1 cell to represent interaction footprint
            let mut halo_vis = visited.clone();
            for &(r, c) in &visited {
                for dr in -1..=1 { for dc in -1..=1 { halo_vis.insert((r + dr, c + dc)); } }
            }
            total_area += (halo_vis.len() as f64) / p_f;
        }
    }
    if n_eff > 0.0 { total_area / n_eff } else { 0.0 }
}

fn main() {
    let t0 = Instant::now();
    println!("=== [1] MULTI-LATTICE FINITE-SIZE SCALING (L = 64, 128, 256, 512) ===");
    let lattices = [64usize, 128, 256, 512];
    let p_fss: Vec<f64> = (0..18)
        .map(|i| 10f64.powf(-3.4 + 1.8 * (i as f64) / 17.0)) // 3.98e-4 .. 2.51e-2
        .collect();

    let mut tasks = Vec::new();
    for &l in &lattices {
        let seeds = if l == 512 { 4usize } else { 6usize };
        for (pi, &p) in p_fss.iter().enumerate() {
            for s in 0..seeds {
                tasks.push((0u8, l, pi, p, ((l as u64) * 10000 + (pi as u64) * 100 + (s as u64) + 1) * 0x9e3779b97f4a7c15));
            }
        }
    }
    // Part 2: Ultra-low noise on L = 512
    let p_low = [1e-7, 2.5e-7, 6e-7, 1.5e-6, 4e-6, 1e-5, 3e-5, 1e-4];
    for (pi, &p) in p_low.iter().enumerate() {
        for s in 0..3usize {
            tasks.push((1u8, 512usize, pi, p, (900000u64 + (pi as u64) * 100 + (s as u64) + 1) * 0x9e3779b97f4a7c15));
        }
    }

    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let ta = Arc::new(tasks);
    let ni = Arc::new(Mutex::new(0usize));
    let out = Arc::new(Mutex::new(Vec::new()));
    let mut hs = Vec::new();
    for _ in 0..n_threads {
        let ta_r = Arc::clone(&ta); let ni_r = Arc::clone(&ni); let out_r = Arc::clone(&out);
        hs.push(thread::spawn(move || {
            let mut loc = Vec::new();
            loop {
                let idx = { let mut g = ni_r.lock().unwrap(); if *g >= ta_r.len() { break; } let c = *g; *g += 1; c };
                let (kind, l, pi, p, seed) = ta_r[idx];
                let (burn, meas, stride) = if kind == 0 { (8000, 6000, 40) } else { (20000, 15000, 100) };
                let (mr, cr, u4, ma, ca) = run_single_fss(l, p, seed, burn, meas, stride);
                loc.push((kind, l, pi, p, mr, cr, u4, ma, ca));
            }
            out_r.lock().unwrap().extend(loc);
        }));
    }
    for h in hs { h.join().unwrap(); }
    let res = Arc::try_unwrap(out).ok().unwrap().into_inner().unwrap();
    println!("  FSS + Ultra-low-p sweeps finished in {:.2}s", t0.elapsed().as_secs_f64());

    let mut fss_json = Vec::new();
    for &l in &lattices {
        let mut best_chi = (0.0, 0.0);
        for (pi, &p) in p_fss.iter().enumerate() {
            let grp: Vec<_> = res.iter().filter(|x| x.0 == 0 && x.1 == l && x.2 == pi).collect();
            let mr = grp.iter().map(|x| x.4).sum::<f64>() / grp.len() as f64;
            let cr = grp.iter().map(|x| x.5).sum::<f64>() / grp.len() as f64;
            let u4 = grp.iter().map(|x| x.6).sum::<f64>() / grp.len() as f64;
            let ma = grp.iter().map(|x| x.7).sum::<f64>() / grp.len() as f64;
            let ca = grp.iter().map(|x| x.8).sum::<f64>() / grp.len() as f64;
            if cr > best_chi.1 { best_chi = (p, cr); }
            fss_json.push(format!(
                "{{\"L\":{},\"p\":{:.8e},\"rho\":{:.6},\"chi_rho\":{:.4},\"U4\":{:.6},\"act\":{:.6},\"chi_act\":{:.4}}}",
                l, p, mr, cr, u4, ma, ca
            ));
        }
        println!("  L={:3}: peak chi_rho={:7.3} at p={:.3e}", l, best_chi.1, best_chi.0);
    }

    println!("\n=== [2] ULTRA-LOW-NOISE ASYMPTOTIC SCALING (L=512) ===");
    let mut low_json = Vec::new();
    for (pi, &p) in p_low.iter().enumerate() {
        let grp: Vec<_> = res.iter().filter(|x| x.0 == 1 && x.2 == pi).collect();
        let mr = grp.iter().map(|x| x.4).sum::<f64>() / grp.len() as f64;
        let cr = grp.iter().map(|x| x.5).sum::<f64>() / grp.len() as f64;
        let ma = grp.iter().map(|x| x.7).sum::<f64>() / grp.len() as f64;
        println!("  p={:8.2e}  rho*={:.6}  act*={:.6}  chi_rho={:.3}", p, mr, ma, cr);
        low_json.push(format!("{{\"p\":{:.8e},\"rho\":{:.6},\"act\":{:.6},\"chi_rho\":{:.4}}}", p, mr, ma, cr));
    }

    println!("\n=== [3] TRANSIENT REACTION FOOTPRINT A_react(X) ===");
    let foot_raw: &[(&str, &[&str])] = &[
        ("block", &["OO", "OO"]),
        ("blinker", &["OOO"]),
        ("beehive", &[".OO.", "O..O", ".OO."]),
        ("loaf", &[".OO.", "O..O", ".O.O", "..O."]),
        ("boat", &["OO.", "O.O", ".O."]),
        ("ship", &["OO.", "O.O", ".OO"]),
        ("tub", &[".O.", "O.O", ".O."]),
        ("pond", &[".OO.", "O..O", "O..O", ".OO."]),
        ("long_boat", &["OO..", "O.O.", ".O.O", "..O."]),
        ("toad", &[".OOO", "OOO."]),
        ("barge", &[".O..", "O.O.", ".O.O", "..O."]),
        ("beacon", &["OO..", "O...", "...O", "..OO"]),
        ("mango", &[".OO..", "O..O.", ".O..O", "..OO."]),
        ("eater1", &["OO..", "O.O.", "..O.", "..OO"]),
        ("long_barge", &[".O...", "O.O..", ".O.O.", "..O.O", "...O."]),
        ("long_ship", &["OO..", "O.O.", ".O.O", "..OO"]),
        ("snake", &["OO.O", "O.OO"]),
    ];
    let mut foot_json = Vec::new();
    for &(nm, art) in foot_raw {
        let a_react = measure_reaction_footprint(&parse_ascii(art), 450);
        println!("  {:15} A_react = {:6.2} cells", nm, a_react);
        foot_json.push(format!("{{\"name\":\"{}\",\"A_react\":{:.3}}}", nm, a_react));
    }

    let out_path = r"C:\Users\koto\.gemini\antigravity\scratch\life-game-research\data\pillar8_results.json";
    let mut f = File::create(out_path).unwrap();
    write!(
        f,
        "{{\n  \"fss\": [{}],\n  \"ultra_low_512\": [{}],\n  \"reaction_footprints\": [{}]\n}}\n",
        fss_json.join(", "), low_json.join(", "), foot_json.join(", ")
    ).unwrap();
    println!("\nSaved Pillar 8 results to {} (elapsed {:.2}s)", out_path, t0.elapsed().as_secs_f64());
}
