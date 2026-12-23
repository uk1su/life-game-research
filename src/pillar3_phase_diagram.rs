use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

// ============================================================================
// FAST 256x256 TOROIDAL BITBOARD + GEOMETRIC-SKIP XOSHIRO256** NOISE
// ============================================================================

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
        // (0, 1) strictly positive
        let u = (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64));
        if u <= 1e-16 { 1e-16 } else { u }
    }
}

#[inline]
fn step_torus_256(cur: &[[u64; 4]; 256], nxt: &mut [[u64; 4]; 256]) {
    let mut row_h0 = [[0u64; 4]; 256];
    let mut row_h1 = [[0u64; 4]; 256];
    for r in 0..256 {
        let w = cur[r];
        for k in 0..4 {
            let km = (k + 3) & 3;
            let kp = (k + 1) & 3;
            let left = (w[k] >> 1) | (w[km] << 63);
            let right = (w[k] << 1) | (w[kp] >> 63);
            let s0 = left ^ right;
            let c0 = left & right;
            row_h0[r][k] = s0 ^ w[k];
            row_h1[r][k] = c0 | (s0 & w[k]);
        }
    }
    for r in 0..256 {
        let rp = (r + 255) & 255;
        let rn = (r + 1) & 255;
        let w = cur[r];
        for k in 0..4 {
            let km = (k + 3) & 3;
            let kp = (k + 1) & 3;
            let left = (w[k] >> 1) | (w[km] << 63);
            let right = (w[k] << 1) | (w[kp] >> 63);
            let a0 = row_h0[rp][k];
            let a1 = row_h1[rp][k];
            let b0 = left ^ right;
            let b1 = left & right;
            let c0 = row_h0[rn][k];
            let c1 = row_h1[rn][k];

            let s0 = a0 ^ b0 ^ c0;
            let carry0 = (a0 & b0) | (a0 & c0) | (b0 & c0);
            let s1 = a1 ^ b1 ^ c1 ^ carry0;
            let t0 = a1 ^ b1;
            let g0 = a1 & b1;
            let t1 = c1 ^ carry0;
            let g1 = c1 & carry0;
            let ge4 = g0 | g1 | (t0 & t1);

            let eq3 = !ge4 & s1 & s0;
            let eq2 = !ge4 & s1 & !s0;
            nxt[r][k] = eq3 | (w[k] & eq2);
        }
    }
}

#[inline]
fn inject_noise_256(b: &mut [[u64; 4]; 256], inv_ln_1mp: f64, rng: &mut Rng) {
    let mut pos: isize = -1;
    loop {
        let skip = (rng.next_f64().ln() * inv_ln_1mp).floor() as isize;
        pos += 1 + skip;
        if pos >= 65536 {
            break;
        }
        let p = pos as usize;
        let r = p >> 8;
        let c = p & 255;
        b[r][c >> 6] ^= 1u64 << (c & 63);
    }
}

fn pop_256(b: &[[u64; 4]; 256]) -> usize {
    b.iter().map(|row| row.iter().map(|w| w.count_ones() as usize).sum::<usize>()).sum()
}

fn diff_256(a: &[[u64; 4]; 256], b: &[[u64; 4]; 256]) -> usize {
    let mut d = 0usize;
    for r in 0..256 {
        for k in 0..4 {
            d += (a[r][k] ^ b[r][k]).count_ones() as usize;
        }
    }
    d
}

fn accum_block_hist_256(b: &[[u64; 4]; 256], hist: &mut [u64; 512]) {
    // Accumulate all 65,536 overlapping 3x3 blocks on the 256x256 torus
    for r in 0..256 {
        let rp = (r + 255) & 255;
        let rn = (r + 1) & 255;
        for k in 0..4 {
            let km = (k + 3) & 3;
            let kp = (k + 1) & 3;
            // Construct 3-bit shifted words for each row
            let get3 = |row: &[u64; 4]| -> (u64, u64, u64) {
                let l = (row[k] << 1) | (row[km] >> 63);
                let m = row[k];
                let rt = (row[k] >> 1) | (row[kp] << 63);
                (l, m, rt)
            };
            let (al, am, ar) = get3(&b[rp]);
            let (bl, bm, br) = get3(&b[r]);
            let (cl, cm, cr) = get3(&b[rn]);
            for bit in 0..64 {
                let code = (((al >> bit) & 1) << 8)
                    | (((am >> bit) & 1) << 7)
                    | (((ar >> bit) & 1) << 6)
                    | (((bl >> bit) & 1) << 5)
                    | (((bm >> bit) & 1) << 4)
                    | (((br >> bit) & 1) << 3)
                    | (((cl >> bit) & 1) << 2)
                    | (((cm >> bit) & 1) << 1)
                    | ((cr >> bit) & 1);
                hist[code as usize] += 1;
            }
        }
    }
}

// ============================================================================
// QUENCH ASH DECOMPOSITION ON 256x256 TORUS
// ============================================================================

type Cell = (i16, i16);

fn d4_canonical(cells: &[Cell]) -> Vec<Cell> {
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

fn step_sparse(cells: &[Cell]) -> Vec<Cell> {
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
    let mut nxt = Vec::new();
    for (p, cnt) in counts {
        if live.contains(&p) {
            if cnt == 2 || cnt == 3 { nxt.push(p); }
        } else if cnt == 3 { nxt.push(p); }
    }
    nxt.sort_unstable();
    nxt
}

fn top12_canon_map() -> (Vec<&'static str>, HashMap<Vec<Cell>, usize>) {
    let raw: &[(&str, &[&str])] = &[
        ("block", &["OO", "OO"]),
        ("blinker", &["OOO"]),
        ("beehive", &[".OO.", "O..O", ".OO."]),
        ("glider", &[".O.", "..O", "OOO"]),
        ("loaf", &[".OO.", "O..O", ".O.O", "..O."]),
        ("boat", &["OO.", "O.O", ".O."]),
        ("ship", &["OO.", "O.O", ".OO"]),
        ("tub", &[".O.", "O.O", ".O."]),
        ("pond", &[".OO.", "O..O", "O..O", ".OO."]),
        ("long_boat", &["OO..", "O.O.", ".O.O", "..O."]),
        ("toad", &[".OOO", "OOO."]),
        ("beacon", &["OO..", "O...", "...O", "..OO"]),
    ];
    let mut names = Vec::new();
    let mut map = HashMap::new();
    for (idx, &(nm, art)) in raw.iter().enumerate() {
        names.push(nm);
        let mut cells = Vec::new();
        for (r, line) in art.iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                if ch == 'O' { cells.push((r as i16, c as i16)); }
            }
        }
        // Register all phases
        let mut cur = cells;
        for _ in 0..8 {
            map.insert(d4_canonical(&cur), idx);
            cur = step_sparse(&cur);
        }
    }
    (names, map)
}

fn quench_and_count(
    board: &[[u64; 4]; 256],
    canon_map: &HashMap<Vec<Cell>, usize>,
    n_species: usize,
) -> Vec<usize> {
    let mut b1 = *board;
    let mut b2 = [[0u64; 4]; 256];
    for _ in 0..600 {
        step_torus_256(&b1, &mut b2);
        b1 = b2;
    }
    let mut live_set: HashSet<(i16, i16)> = HashSet::new();
    for r in 0..256 {
        for k in 0..4 {
            let mut w = b1[r][k];
            while w != 0 {
                let bit = w.trailing_zeros() as usize;
                live_set.insert((r as i16, (k * 64 + bit) as i16));
                w &= w - 1;
            }
        }
    }
    let mut counts = vec![0usize; n_species + 1]; // last is "other"
    let mut q = VecDeque::new();
    while let Some(&start) = live_set.iter().next() {
        live_set.remove(&start);
        q.push_back(start);
        // Unwrap relative coordinates via BFS on torus
        let mut comp = vec![(0i16, 0i16)];
        let mut q_rel = VecDeque::new();
        q_rel.push_back((start, (0i16, 0i16)));
        while let Some(((r, c), (rr, rc))) = q_rel.pop_front() {
            for dr in -1i16..=1 {
                for dc in -1i16..=1 {
                    let nr = (r + dr).rem_euclid(256);
                    let nc = (c + dc).rem_euclid(256);
                    if live_set.remove(&(nr, nc)) {
                        comp.push((rr + dr, rc + dc));
                        q_rel.push_back(((nr, nc), (rr + dr, rc + dc)));
                    }
                }
            }
        }
        if comp.len() <= 20 {
            let ck = d4_canonical(&comp);
            if let Some(&idx) = canon_map.get(&ck) {
                counts[idx] += 1;
            } else {
                counts[n_species] += 1;
            }
        } else {
            counts[n_species] += 1;
        }
    }
    counts
}

struct TaskRes {
    p_idx: usize,
    mean_rho: f64,
    chi_rho: f64,
    mean_act: f64,
    hist: [u64; 512],
    quench_counts: Vec<usize>,
}

fn main() {
    let t0 = Instant::now();
    let p_vals: Vec<f64> = (0..24)
        .map(|i| 10f64.powf(-6.0 + 5.0 * (i as f64) / 23.0))
        .collect();
    let quench_p_indices: HashSet<usize> = [0usize, 2, 5, 7, 9].iter().copied().collect();
    let n_seeds = 4usize;

    let (sp_names, canon_map) = top12_canon_map();
    let n_sp = sp_names.len();

    let mut tasks = Vec::new();
    for (pi, &p) in p_vals.iter().enumerate() {
        for seed in 0..n_seeds {
            tasks.push((pi, p, seed, quench_p_indices.contains(&pi)));
        }
    }

    let tasks_arc = Arc::new(tasks);
    let next_idx = Arc::new(Mutex::new(0usize));
    let out_arc = Arc::new(Mutex::new(Vec::<TaskRes>::new()));
    let cmap_arc = Arc::new(canon_map);

    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let mut handles = Vec::new();
    for _ in 0..n_threads {
        let ta = Arc::clone(&tasks_arc);
        let ni = Arc::clone(&next_idx);
        let oa = Arc::clone(&out_arc);
        let ca = Arc::clone(&cmap_arc);
        handles.push(thread::spawn(move || {
            let mut local = Vec::new();
            let mut b1 = [[0u64; 4]; 256];
            let mut b2 = [[0u64; 4]; 256];
            loop {
                let idx = {
                    let mut g = ni.lock().unwrap();
                    if *g >= ta.len() { break; }
                    let c = *g; *g += 1; c
                };
                let (pi, p, seed, do_quench) = ta[idx];
                let mut rng = Rng::new(((pi as u64) * 100 + (seed as u64) + 1) * 0x9e3779b97f4a7c15);
                for r in 0..256 {
                    for k in 0..4 {
                        let mut w = 0u64;
                        for bit in 0..64 {
                            if (rng.next_u64() & 7) < 3 { w |= 1u64 << bit; }
                        }
                        b1[r][k] = w;
                    }
                }
                let inv_ln_1mp = 1.0 / (1.0 - p).ln();

                // Burn-in 12,000 steps
                for _ in 0..12000 {
                    step_torus_256(&b1, &mut b2);
                    inject_noise_256(&mut b2, inv_ln_1mp, &mut rng);
                    b1 = b2;
                }

                // Measure 8,000 steps sampled every 50 steps (160 samples)
                let mut rho_sum = 0.0;
                let mut rho2_sum = 0.0;
                let mut act_sum = 0.0;
                let mut hist = [0u64; 512];
                let mut q_counts = vec![0usize; n_sp + 1];
                let n_samp = 160usize;

                for s in 0..n_samp {
                    for _ in 0..49 {
                        step_torus_256(&b1, &mut b2);
                        inject_noise_256(&mut b2, inv_ln_1mp, &mut rng);
                        b1 = b2;
                    }
                    step_torus_256(&b1, &mut b2);
                    inject_noise_256(&mut b2, inv_ln_1mp, &mut rng);
                    let act = (diff_256(&b1, &b2) as f64) / 65536.0;
                    b1 = b2;
                    let rho = (pop_256(&b1) as f64) / 65536.0;
                    rho_sum += rho;
                    rho2_sum += rho * rho;
                    act_sum += act;
                    accum_block_hist_256(&b1, &mut hist);

                    if do_quench && s % 20 == 0 {
                        let qc = quench_and_count(&b1, &ca, n_sp);
                        for j in 0..=n_sp { q_counts[j] += qc[j]; }
                    }
                }

                let m_rho = rho_sum / (n_samp as f64);
                let var_rho = (rho2_sum / (n_samp as f64) - m_rho * m_rho).max(0.0);
                local.push(TaskRes {
                    p_idx: pi,
                    mean_rho: m_rho,
                    chi_rho: 65536.0 * var_rho,
                    mean_act: act_sum / (n_samp as f64),
                    hist,
                    quench_counts: q_counts,
                });
            }
            oa.lock().unwrap().extend(local);
        }));
    }
    for h in handles { h.join().unwrap(); }

    let all_res = Arc::try_unwrap(out_arc).ok().unwrap().into_inner().unwrap();

    // Exact LMC Q_0 for N = 512 states (in base-e)
    let n512 = 512.0f64;
    let q0_inv = -0.5 * (
        ((n512 + 1.0) / n512) * (n512 + 1.0).ln()
        - 2.0 * (2.0 * n512).ln()
        + n512.ln()
    );
    let q0 = 1.0 / q0_inv;

    println!("=== [PILLAR 3] 256x256 PERTURBED B3/S23 PHASE DIAGRAM (24 noise rates x 4 seeds) ===");
    println!("  p           rho*       chi_rho     act       H_3x3     C_JS");
    println!("  -----------------------------------------------------------------");

    let mut json_rows = Vec::new();
    let mut quench_rows = Vec::new();

    for (pi, &p) in p_vals.iter().enumerate() {
        let grp: Vec<&TaskRes> = all_res.iter().filter(|r| r.p_idx == pi).collect();
        let m_rho = grp.iter().map(|r| r.mean_rho).sum::<f64>() / (grp.len() as f64);
        let m_chi = grp.iter().map(|r| r.chi_rho).sum::<f64>() / (grp.len() as f64);
        let m_act = grp.iter().map(|r| r.mean_act).sum::<f64>() / (grp.len() as f64);

        let mut pooled = [0u64; 512];
        for r in &grp {
            for b in 0..512 { pooled[b] += r.hist[b]; }
        }
        let tot: f64 = pooled.iter().sum::<u64>() as f64;
        let u = 1.0 / 512.0;
        let mut s_p = 0.0;
        let mut s_m = 0.0;
        for b in 0..512 {
            let pb = (pooled[b] as f64) / tot;
            let mb = 0.5 * (pb + u);
            if pb > 0.0 { s_p -= pb * pb.ln(); }
            if mb > 0.0 { s_m -= mb * mb.ln(); }
        }
        let h_norm = s_p / (512.0f64.ln());
        let d_js = (s_m - 0.5 * s_p - 0.5 * 512.0f64.ln()).max(0.0);
        let c_js = q0 * h_norm * d_js;

        println!("  {:9.3e}  {:8.5}  {:9.3}  {:8.5}  {:8.5}  {:8.5}",
                 p, m_rho, m_chi, m_act, h_norm, c_js);

        json_rows.push(format!(
            "{{\"p\":{:.8e},\"rho\":{:.6},\"chi_rho\":{:.4},\"activity\":{:.6},\"H_3x3\":{:.6},\"C_JS\":{:.6}}}",
            p, m_rho, m_chi, m_act, h_norm, c_js
        ));

        if quench_p_indices.contains(&pi) {
            let mut q_tot = vec![0usize; n_sp + 1];
            for r in &grp {
                for j in 0..=n_sp { q_tot[j] += r.quench_counts[j]; }
            }
            let q_str: Vec<String> = q_tot.iter().map(|v| v.to_string()).collect();
            quench_rows.push(format!("{{\"p\":{:.8e},\"counts\":[{}]}}", p, q_str.join(",")));
        }
    }

    let out_path = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6\scratch\monograph\pillar3_results.json";
    let mut f = File::create(out_path).unwrap();
    let sp_q: Vec<String> = sp_names.iter().map(|s| format!("\"{}\"", s)).collect();
    write!(
        f,
        "{{\n  \"species_order\": [{}, \"other\"],\n  \"phase_curve\": [{}],\n  \"quench_abundances\": [{}]\n}}\n",
        sp_q.join(","), json_rows.join(", "), quench_rows.join(", ")
    ).unwrap();
    println!("\nSaved Pillar 3 results to {} (elapsed {:.2}s)", out_path, t0.elapsed().as_secs_f64());
}
