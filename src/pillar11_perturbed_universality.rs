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

#[inline]
fn step_torus_bs_256(cur: &[[u64; 4]; 256], nxt: &mut [[u64; 4]; 256], b_mask: u16, s_mask: u16) {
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
            let a0 = row_h0[rp][k]; let a1 = row_h1[rp][k];
            let b0 = left ^ right; let b1 = left & right;
            let c0 = row_h0[rn][k]; let c1 = row_h1[rn][k];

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

#[inline]
fn inject_noise_256(b: &mut [[u64; 4]; 256], inv_ln_1mp: f64, rng: &mut Rng) {
    let mut pos: isize = -1;
    loop {
        let skip = (rng.next_f64().ln() * inv_ln_1mp).floor() as isize;
        pos += 1 + skip;
        if pos >= 65536 { break; }
        let p = pos as usize;
        b[p >> 8][(p & 255) >> 6] ^= 1u64 << (p & 63);
    }
}

fn pop_256(b: &[[u64; 4]; 256]) -> usize {
    b.iter().map(|row| row.iter().map(|w| w.count_ones() as usize).sum::<usize>()).sum()
}

fn diff_256(a: &[[u64; 4]; 256], b: &[[u64; 4]; 256]) -> usize {
    let mut d = 0usize;
    for r in 0..256 {
        for k in 0..4 { d += (a[r][k] ^ b[r][k]).count_ones() as usize; }
    }
    d
}

fn accum_block_hist_256(b: &[[u64; 4]; 256], hist: &mut [u64; 512]) {
    for r in 0..256 {
        let rp = (r + 255) & 255;
        let rn = (r + 1) & 255;
        for k in 0..4 {
            let km = (k + 3) & 3;
            let kp = (k + 1) & 3;
            let get3 = |row: &[u64; 4]| -> (u64, u64, u64) {
                ((row[k] << 1) | (row[km] >> 63), row[k], (row[k] >> 1) | (row[kp] << 63))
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

fn parse_rule(rule_str: &str) -> (u16, u16) {
    let parts: Vec<&str> = rule_str.split('/').collect();
    let mut bm = 0u16; let mut sm = 0u16;
    for ch in parts[0].chars() { if let Some(d) = ch.to_digit(10) { bm |= 1u16 << d; } }
    for ch in parts[1].chars() { if let Some(d) = ch.to_digit(10) { sm |= 1u16 << d; } }
    (bm, sm)
}

struct RunOut {
    r_idx: usize,
    p_idx: usize,
    rho: f64,
    chi_rho: f64,
    act: f64,
    hist: [u64; 512],
}

fn main() {
    let t0 = Instant::now();
    let rules = [
        ("B3/S23",       "Conway Life (Pareto, Prop)"),
        ("B38/S2378",    "#1 Global Pareto Prop"),
        ("B3/S238",      "EightLife (Pareto, Prop)"),
        ("B36/S23",      "HighLife (Brittle)"),
        ("B37/S23",      "DryLife (Pareto, High-Crit)"),
        ("B378/S134",    "#1 Alien Propagator"),
        ("B3578/S12678", "Alien c/3 Propagator"),
        ("B4/S012347",   "Non-Prop High-H Pareto"),
    ];
    let p_vals: Vec<f64> = (0..20)
        .map(|i| 10f64.powf(-6.0 + 5.0 * (i as f64) / 19.0))
        .collect();
    let n_seeds = 4usize;

    let mut tasks = Vec::new();
    for (ri, &(rname, _)) in rules.iter().enumerate() {
        let (bm, sm) = parse_rule(rname);
        for (pi, &p) in p_vals.iter().enumerate() {
            for s in 0..n_seeds {
                tasks.push((ri, bm, sm, pi, p, s));
            }
        }
    }

    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let ta = Arc::new(tasks);
    let ni = Arc::new(Mutex::new(0usize));
    let out = Arc::new(Mutex::new(Vec::<RunOut>::new()));
    let mut hs = Vec::new();
    for _ in 0..n_threads {
        let ta_r = Arc::clone(&ta); let ni_r = Arc::clone(&ni); let out_r = Arc::clone(&out);
        hs.push(thread::spawn(move || {
            let mut loc = Vec::new();
            let mut b1 = [[0u64; 4]; 256];
            let mut b2 = [[0u64; 4]; 256];
            loop {
                let idx = { let mut g = ni_r.lock().unwrap(); if *g >= ta_r.len() { break; } let c = *g; *g += 1; c };
                let (ri, bm, sm, pi, p, seed) = ta_r[idx];
                let mut rng = Rng::new(((ri as u64) * 10000 + (pi as u64) * 100 + (seed as u64) + 1) * 0x9e3779b97f4a7c15);
                for r in 0..256 {
                    for k in 0..4 {
                        let mut w = 0u64;
                        for bit in 0..64 { if (rng.next_u64() & 7) < 3 { w |= 1u64 << bit; } }
                        b1[r][k] = w;
                    }
                }
                let inv_ln_1mp = 1.0 / (1.0 - p).ln();
                for _ in 0..8000 {
                    step_torus_bs_256(&b1, &mut b2, bm, sm);
                    inject_noise_256(&mut b2, inv_ln_1mp, &mut rng);
                    b1 = b2;
                }
                let n_samp = 120usize;
                let mut rho_sum = 0.0; let mut rho2_sum = 0.0; let mut act_sum = 0.0;
                let mut hist = [0u64; 512];
                for _ in 0..n_samp {
                    for _ in 0..49 {
                        step_torus_bs_256(&b1, &mut b2, bm, sm);
                        inject_noise_256(&mut b2, inv_ln_1mp, &mut rng);
                        b1 = b2;
                    }
                    step_torus_bs_256(&b1, &mut b2, bm, sm);
                    inject_noise_256(&mut b2, inv_ln_1mp, &mut rng);
                    let act = diff_256(&b1, &b2) as f64 / 65536.0;
                    b1 = b2;
                    let rho = pop_256(&b1) as f64 / 65536.0;
                    rho_sum += rho; rho2_sum += rho * rho; act_sum += act;
                    accum_block_hist_256(&b1, &mut hist);
                }
                let mr = rho_sum / n_samp as f64;
                let vr = (rho2_sum / n_samp as f64 - mr * mr).max(0.0);
                loc.push(RunOut {
                    r_idx: ri, p_idx: pi, rho: mr, chi_rho: 65536.0 * vr,
                    act: act_sum / n_samp as f64, hist,
                });
            }
            out_r.lock().unwrap().extend(loc);
        }));
    }
    for h in hs { h.join().unwrap(); }
    let res = Arc::try_unwrap(out).ok().unwrap().into_inner().unwrap();

    let n512 = 512.0f64;
    let q0 = 1.0 / (-0.5 * (((n512 + 1.0) / n512) * (n512 + 1.0).ln() - 2.0 * (2.0 * n512).ln() + n512.ln()));

    println!("=== [PILLAR 11] 8-RULE PERTURBED UNIVERSALITY CLASS (256x256, 640 RUNS) ===");
    println!("  Rule            Class                         max_C_JS   p_opt      max_chi_rho   p_c        dip?");
    println!("  ----------------------------------------------------------------------------------------------------");
    let mut rules_json = Vec::new();
    for (ri, &(rname, desc)) in rules.iter().enumerate() {
        let mut pts_json = Vec::new();
        let mut max_c = (0.0f64, 0.0f64);
        let mut max_chi = (0.0f64, 0.0f64);
        let mut rhos = Vec::new();

        for (pi, &p) in p_vals.iter().enumerate() {
            let grp: Vec<&RunOut> = res.iter().filter(|x| x.r_idx == ri && x.p_idx == pi).collect();
            let mr = grp.iter().map(|x| x.rho).sum::<f64>() / grp.len() as f64;
            let mc = grp.iter().map(|x| x.chi_rho).sum::<f64>() / grp.len() as f64;
            let ma = grp.iter().map(|x| x.act).sum::<f64>() / grp.len() as f64;
            let mut pooled = [0u64; 512];
            for x in &grp { for b in 0..512 { pooled[b] += x.hist[b]; } }
            let tot = pooled.iter().sum::<u64>() as f64;
            let u = 1.0 / 512.0;
            let mut sp = 0.0; let mut sm = 0.0;
            for b in 0..512 {
                let pb = pooled[b] as f64 / tot;
                let mb = 0.5 * (pb + u);
                if pb > 0.0 { sp -= pb * pb.ln(); }
                if mb > 0.0 { sm -= mb * mb.ln(); }
            }
            let h_norm = sp / 512.0f64.ln();
            let d_js = (sm - 0.5 * sp - 0.5 * 512.0f64.ln()).max(0.0);
            let c_js = q0 * h_norm * d_js;
            if c_js > max_c.0 { max_c = (c_js, p); }
            if mc > max_chi.0 { max_chi = (mc, p); }
            rhos.push(mr);
            pts_json.push(format!(
                "{{\"p\":{:.8e},\"rho\":{:.6},\"chi_rho\":{:.4},\"act\":{:.6},\"H_3x3\":{:.6},\"C_JS\":{:.6}}}",
                p, mr, mc, ma, h_norm, c_js
            ));
        }

        // Check if rho(p) has a non-monotonic dip (any local drop > 0.002)
        let mut has_dip = false;
        let mut peak_so_far = 0.0f64;
        for &r in &rhos {
            if r > peak_so_far { peak_so_far = r; }
            else if peak_so_far - r > 0.002 { has_dip = true; break; }
        }
        println!("  {:14}  {:28}  {:.5}   {:.2e}   {:8.3}    {:.2e}   {}",
                 rname, desc, max_c.0, max_c.1, max_chi.0, max_chi.1, has_dip);
        rules_json.push(format!(
            "{{\"rule\":\"{}\",\"desc\":\"{}\",\"max_C_JS\":{:.6},\"p_opt\":{:.8e},\"max_chi_rho\":{:.4},\"p_c\":{:.8e},\"reentrant_dip\":{},\"curve\":[{}]}}",
            rname, desc, max_c.0, max_c.1, max_chi.0, max_chi.1, has_dip, pts_json.join(",")
        ));
    }

    let out_path = r"C:\Users\koto\.gemini\antigravity\scratch\life-game-research\data\pillar11_results.json";
    let mut f = File::create(out_path).unwrap();
    write!(f, "{{\n  \"rules\": [{}]\n}}\n", rules_json.join(", ")).unwrap();
    println!("\nSaved Pillar 11 results to {} (elapsed {:.2}s)", out_path, t0.elapsed().as_secs_f64());
}
