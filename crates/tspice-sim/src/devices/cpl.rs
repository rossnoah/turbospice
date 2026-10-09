//! `P` element: KSPICE coupled lossy lines (`.model cpl`).
//!
//! LTspice's CPL is the KSPICE algorithm (black-box comparison with
//! ngspice's copy of the same code: the transients of the coverage cases
//! agree to about 1e-3 of their range, including the algorithm's own DC
//! offsets). The line is split into modes by Jacobi diagonalizations of the
//! L, C, R, G matrices at eight frequencies; the characteristic admittance
//! and the propagation function of every mode are fitted with three-pole
//! Pade approximations and their convolutions carried as recursive state,
//! like the single-conductor TXL (`txl.rs`). In DC each conductor is just
//! its resistance R_ii*length, without coupling.
//!
//! Ported from ngspice `src/spicelib/devices/cpl/cplsetup.c` and
//! `cplload.c` (Copyright 1992 Regents of the University of California,
//! author Charles Hough; the diagonalization by Shen Lin, 1991; distributed
//! under the modified BSD license of Berkeley SPICE3). Times are kept in
//! integer picoseconds as in the original. Missing matrix entries read as
//! zero; resistances are raised to at least 1e-4 ohm/m as in the original.

use std::collections::VecDeque;

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};

use super::{DeviceGroup, mp};
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, States, UnknownAlloc};

const MAX_DIM: usize = 16;
/// Maximum number of conductors (`MAX_CP_TX_LINES`).
const MAX_LINES: usize = 8;
const LEFT_DEG: usize = 7;
const MAX_DEG: usize = 8;

type Mat = [[f64; MAX_DIM]; MAX_DIM];

// ------------------------------------------------------------- setup

#[derive(Debug, Clone, Copy, Default)]
struct Tm {
    c: f64,
    x: f64,
}

/// One rational term set (`TMS`): three poles, possibly a complex pair.
#[derive(Debug, Clone, Copy, Default)]
struct Tms {
    img: bool,
    aten: f64,
    tm: [Tm; 3],
}

impl Tms {
    fn sum_c(&self) -> f64 {
        if self.img {
            self.tm[0].c + 2.0 * self.tm[1].c
        } else {
            self.tm[0].c + self.tm[1].c + self.tm[2].c
        }
    }
}

/// Pade output: (c1, c2, c3, x1, x2, x3, rtv), rtv 2 for a complex pair.
type Pade = [f64; 7];

struct Setup {
    dim: usize,
    zy: Mat,
    sv: Mat,
    d: [f64; MAX_DIM],
    y5: Mat,
    y5_1: Mat,
    sv_1: Mat,
    r: Mat,
    g: Mat,
    l: Mat,
    c: Mat,
    length: f64,
    tau: [f64; MAX_DIM],
    a: [[f64; 2 * MAX_DIM + 1]; MAX_DIM],
    freq: [f64; MAX_DEG],
    si: Mat,
    si_1: Mat,
    sisv_1: Vec<Vec<f64>>,
    sip: Vec<Vec<f64>>,
    si_1p: Vec<Vec<f64>>,
    sv_1p: Vec<Vec<f64>>,
    w: Vec<Vec<f64>>,
    scaling_f: f64,
    scaling_f2: f64,
}

fn err(msg: &str) -> String {
    format!("CPL: {msg}")
}

impl Setup {
    fn new(dim: usize, r: Mat, g: Mat, l: Mat, c: Mat, length: f64) -> Self {
        let n = LEFT_DEG + 1;
        Setup {
            dim,
            zy: [[0.0; MAX_DIM]; MAX_DIM],
            sv: [[0.0; MAX_DIM]; MAX_DIM],
            d: [0.0; MAX_DIM],
            y5: [[0.0; MAX_DIM]; MAX_DIM],
            y5_1: [[0.0; MAX_DIM]; MAX_DIM],
            sv_1: [[0.0; MAX_DIM]; MAX_DIM],
            r,
            g,
            l,
            c,
            length,
            tau: [0.0; MAX_DIM],
            a: [[0.0; 2 * MAX_DIM + 1]; MAX_DIM],
            freq: [0.0; MAX_DEG],
            si: [[0.0; MAX_DIM]; MAX_DIM],
            si_1: [[0.0; MAX_DIM]; MAX_DIM],
            sisv_1: vec![vec![0.0; n]; dim * dim],
            sip: vec![vec![0.0; n]; dim * dim],
            si_1p: vec![vec![0.0; n]; dim * dim],
            sv_1p: vec![vec![0.0; n]; dim * dim],
            w: vec![vec![0.0; MAX_DEG]; dim],
            scaling_f: 1.0,
            scaling_f2: 1.0,
        }
    }

    /// `Gaussian_Elimination2(dims, -1)`: invert the left half of `a`.
    fn gauss_inverse(&mut self) -> Result<(), String> {
        let dims = self.dim;
        let dim = 2 * dims;
        for i in 0..dims {
            let mut imax = i;
            let mut max = self.a[i][i].abs();
            for j in i + 1..dims {
                if self.a[j][i].abs() > max {
                    imax = j;
                    max = self.a[j][i].abs();
                }
            }
            if max < 1.0e-88 {
                return Err(err(
                    "Gaussian elimination fails during setup (cannot choose a pivot)",
                ));
            }
            if imax != i {
                self.a.swap(i, imax);
            }
            let f = 1.0 / self.a[i][i];
            self.a[i][i] = 1.0;
            for j in i + 1..=dim {
                self.a[i][j] *= f;
            }
            for j in 0..dims {
                if i == j {
                    continue;
                }
                let f = self.a[j][i];
                self.a[j][i] = 0.0;
                for k in i + 1..=dim {
                    self.a[j][k] -= f * self.a[i][k];
                }
            }
        }
        Ok(())
    }

    fn eval_si_si_1(&mut self, y: f64) -> Result<(), String> {
        let dim = self.dim;
        for i in 0..dim {
            for j in 0..dim {
                let mut s = 0.0;
                for k in 0..dim {
                    s += self.sv_1[i][k] * (y * self.r[k][j] + self.scaling_f * self.l[k][j]);
                }
                self.si_1[i][j] = s;
            }
        }
        for i in 0..dim {
            let sd = self.d[i].sqrt();
            for j in 0..dim {
                self.si_1[i][j] /= sd;
            }
        }
        for i in 0..dim {
            for j in 0..dim {
                self.a[i][j] = self.si_1[i][j];
            }
            for j in dim..2 * dim {
                self.a[i][j] = 0.0;
            }
            self.a[i][i + dim] = 1.0;
        }
        self.gauss_inverse()?;
        for i in 0..dim {
            for j in 0..dim {
                self.si[i][j] = self.a[i][j + dim];
            }
        }
        Ok(())
    }

    fn loop_zy(&mut self, y: f64) -> Result<(), String> {
        let dim = self.dim;
        for i in 0..dim {
            for j in 0..dim {
                self.zy[i][j] = self.scaling_f * self.c[i][j] + self.g[i][j] * y;
            }
        }
        self.diag();
        let mut fmin = self.d[0];
        for i in 1..dim {
            if self.d[i] < fmin {
                fmin = self.d[i];
            }
        }
        if fmin < 0.0 {
            return Err(err(
                "the capacitance matrix of the multiconductor system is not positive definite",
            ));
        }
        let fmin = fmin.sqrt();
        let fmin1 = 1.0 / fmin;
        for i in 0..dim {
            self.d[i] = self.d[i].sqrt();
        }
        for i in 0..dim {
            for j in 0..dim {
                self.y5[i][j] = self.d[i] * self.sv[j][i];
                self.y5_1[i][j] = self.sv[j][i] / self.d[i];
            }
        }
        let mut t = [[0.0; MAX_DIM]; MAX_DIM];
        for i in 0..dim {
            for j in 0..dim {
                t[i][j] = (0..dim).map(|k| self.sv[i][k] * self.y5[k][j]).sum();
            }
        }
        self.y5 = t;
        for i in 0..dim {
            for j in 0..dim {
                t[i][j] = (0..dim).map(|k| self.sv[i][k] * self.y5_1[k][j]).sum();
            }
        }
        self.y5_1 = t;
        for i in 0..dim {
            for j in 0..dim {
                self.zy[i][j] = (0..dim)
                    .map(|k| (self.scaling_f * self.l[i][k] + self.r[i][k] * y) * self.y5[k][j])
                    .sum();
            }
        }
        for i in 0..dim {
            for j in 0..dim {
                t[i][j] = (0..dim).map(|k| self.y5[i][k] * self.zy[k][j]).sum();
            }
        }
        self.zy = t;
        self.diag();
        for i in 0..dim {
            for j in 0..dim {
                let s: f64 = (0..dim).map(|k| self.sv[k][i] * self.y5[k][j]).sum();
                self.sv_1[i][j] = s * fmin1;
            }
        }
        for i in 0..dim {
            for j in 0..dim {
                let s: f64 = (0..dim).map(|k| self.y5_1[i][k] * self.sv[k][j]).sum();
                t[i][j] = s * fmin;
            }
        }
        for i in 0..dim {
            for j in 0..dim {
                self.sv[i][j] = t[i][j];
            }
        }
        self.zy = t;
        Ok(())
    }

    fn eval_frequency(&mut self) -> Result<(), String> {
        let dim = self.dim;
        let mut min = self.d[0];
        for i in 1..dim {
            if self.d[i] < min {
                min = self.d[i];
            }
        }
        if min <= 0.0 {
            return Err(err("a mode frequency is not positive"));
        }
        self.scaling_f2 = 1.0 / min;
        self.scaling_f = self.scaling_f2.sqrt();
        let step = self.length * 8.0;
        self.freq[0] = 0.0;
        for i in 1..=LEFT_DEG {
            self.freq[i] = self.freq[i - 1] + step;
        }
        for i in 0..dim {
            self.d[i] *= self.scaling_f2;
        }
        Ok(())
    }

    fn store(&mut self, ind: usize) {
        let dim = self.dim;
        for i in 0..dim {
            for j in 0..dim {
                self.sip[i * dim + j][ind] = self.si[i][j];
                self.si_1p[i * dim + j][ind] = self.si_1[i][j];
                self.sv_1p[i * dim + j][ind] = self.sv_1[i][j];
            }
            self.w[i][ind] = self.d[i];
        }
    }

    fn store_sisv_1(&mut self, ind: usize) {
        let dim = self.dim;
        for i in 0..dim {
            for j in 0..dim {
                let t: f64 = (0..dim).map(|k| self.si[i][k] * self.sv_1[k][j]).sum();
                self.sisv_1[i * dim + j][ind] = t;
            }
        }
    }

    // ---- Jacobi diagonalization of the (upper triangle of) `zy`

    fn diag(&mut self) {
        let dim = self.dim;
        let mut fmin = self.zy[0][0].abs();
        let mut fmax = fmin;
        for i in 0..dim {
            for j in i..dim {
                let v = self.zy[i][j].abs();
                if v > fmax {
                    fmax = v;
                } else if v < fmin {
                    fmin = v;
                }
            }
        }
        let fmin = 2.0 / (fmin + fmax);
        for i in 0..dim {
            for j in i..dim {
                self.zy[i][j] *= fmin;
            }
        }
        for i in 0..dim {
            for j in 0..dim {
                self.sv[i][j] = if i == j { 1.0 } else { 0.0 };
            }
        }
        // rows' largest off-diagonal entries, sorted by decreasing value
        let mut list: Vec<(usize, usize, f64)> = Vec::new();
        let insert = |list: &mut Vec<(usize, usize, f64)>, r: usize, c: usize, v: f64| {
            let pos = list.iter().position(|e| e.2 < v).unwrap_or(list.len());
            list.insert(pos, (r, c, v));
        };
        let row_max = |zy: &Mat, p: usize| -> (usize, f64) {
            let mut m = p + 1;
            let mut mv = zy[p][m].abs();
            for j in m + 1..dim {
                if ((zy[p][j].abs() * 1e7) as i32) > ((1e7 * mv) as i32) {
                    mv = zy[p][j].abs();
                    m = j;
                }
            }
            (m, mv)
        };
        for i in 0..dim.saturating_sub(1) {
            let (m, mv) = row_max(&self.zy, i);
            insert(&mut list, i, m, mv);
        }
        let mut guard = 0usize;
        while let Some(&(p, q, v)) = list.first() {
            if v <= 1.0e-8 || guard > 100_000 {
                break;
            }
            guard += 1;
            self.rotate(p, q);
            // reordering(p, q)
            let (m, mv) = row_max(&self.zy, p);
            if let Some(ix) = list.iter().position(|e| e.0 == p) {
                list.remove(ix);
            }
            insert(&mut list, p, m, mv);
            if q + 1 != dim {
                let (m, mv) = row_max(&self.zy, q);
                if let Some(ix) = list.iter().position(|e| e.0 == q) {
                    list.remove(ix);
                }
                insert(&mut list, q, m, mv);
            }
        }
        for i in 0..dim {
            self.d[i] = self.zy[i][i] / fmin;
        }
    }

    fn rotate(&mut self, p: usize, q: usize) {
        let dim = self.dim;
        let zy = &mut self.zy;
        let ld = -zy[p][q];
        let mu = 0.5 * (zy[p][p] - zy[q][q]);
        let ve = (ld * ld + mu * mu).sqrt();
        let co = ((ve + mu.abs()) / (2.0 * ve)).sqrt();
        let si = 1.0f64.copysign(mu) * ld / (2.0 * ve * co);
        let mut t = [0.0; MAX_DIM];
        t[(p + 1)..dim].copy_from_slice(&zy[p][(p + 1)..dim]);
        for j in 0..p {
            t[j] = zy[j][p];
        }
        for j in p + 1..dim {
            if j == q {
                continue;
            }
            if j > q {
                zy[p][j] = t[j] * co - zy[q][j] * si;
            } else {
                zy[p][j] = t[j] * co - zy[j][q] * si;
            }
        }
        for j in q + 1..dim {
            if j == p {
                continue;
            }
            zy[q][j] = t[j] * si + zy[q][j] * co;
        }
        for j in 0..p {
            if j == q {
                continue;
            }
            zy[j][p] = t[j] * co - zy[j][q] * si;
        }
        for j in 0..q {
            if j == p {
                continue;
            }
            zy[j][q] = t[j] * si + zy[j][q] * co;
        }
        let tpp = zy[p][p];
        zy[p][p] = tpp * co * co + zy[q][q] * si * si - 2.0 * zy[p][q] * si * co;
        zy[q][q] = tpp * si * si + zy[q][q] * co * co + 2.0 * zy[p][q] * si * co;
        zy[p][q] = 0.0;
        let mut r = [0.0; MAX_DIM];
        for j in 0..dim {
            t[j] = self.sv[j][p];
            r[j] = self.sv[j][q];
        }
        for j in 0..dim {
            self.sv[j][p] = t[j] * co - r[j] * si;
            self.sv[j][q] = t[j] * si + r[j] * co;
        }
    }

    /// `coupled()`: the modal fits. Returns (taul in ps, h1t, h2t, h3t).
    #[allow(clippy::type_complexity)]
    fn coupled(
        &mut self,
    ) -> Result<
        (
            Vec<f64>,
            Vec<Option<Tms>>,
            Vec<Option<Tms>>,
            Vec<Option<Tms>>,
        ),
        String,
    > {
        let dim = self.dim;
        self.scaling_f = 1.0;
        self.scaling_f2 = 1.0;
        self.loop_zy(0.0)?;
        self.eval_frequency()?;
        self.eval_si_si_1(0.0)?;
        self.store_sisv_1(0);
        self.store(0);
        for i in 1..=LEFT_DEG {
            let f = self.freq[i];
            self.loop_zy(f)?;
            self.eval_si_si_1(f)?;
            self.store_sisv_1(i);
            self.store(i);
        }
        let freq = self.freq;
        for v in self
            .sip
            .iter_mut()
            .chain(&mut self.si_1p)
            .chain(&mut self.sv_1p)
        {
            let ya = v.clone();
            matchp(LEFT_DEG, v, &freq, &ya)?;
        }
        // poly_W
        for i in 0..dim {
            let ya = self.w[i].clone();
            matchp(LEFT_DEG, &mut self.w[i], &freq, &ya)?;
            self.tau[i] = approx_mode(&mut self.w[i], self.length, self.scaling_f);
        }
        let iwi = matrix_p_mult(&self.sip, &self.w, &self.si_1p, dim);
        let iwv = matrix_p_mult(&self.sip, &self.w, &self.sv_1p, dim);
        for v in self.sisv_1.iter_mut() {
            let ya = v.clone();
            matchp(LEFT_DEG, v, &freq, &ya)?;
        }
        // generate_out
        let mut h1t = vec![None; dim * dim];
        for i in 0..dim {
            for j in 0..dim {
                let p = &mut self.sisv_1[i * dim + j];
                let c = p[0];
                if c == 0.0 {
                    continue;
                }
                for x in p.iter_mut() {
                    *x /= c;
                }
                let ab = if i == j {
                    (self.g[i][i] / self.r[i][i]).sqrt() / c
                } else {
                    0.0
                };
                let out = pade_apx(ab, p)?;
                h1t[i * dim + j] = Some(tms(c, &out));
            }
        }
        let mut h2t = vec![None; dim * dim * dim];
        let mut h3t = vec![None; dim * dim * dim];
        for (which, x) in [(0, &iwi), (1, &iwv)] {
            for i in 0..dim {
                for j in 0..dim {
                    for k in 0..dim {
                        let (c, p) = &x[(i * dim + j) * dim + k];
                        let c = *c;
                        if c == 0.0 {
                            continue;
                        }
                        let ab = if i == j && k == i {
                            let gr = (self.g[i][i] * self.r[i][i]).sqrt();
                            let e = (-gr * self.length).exp();
                            if which == 0 {
                                e / c
                            } else {
                                (self.g[i][i] / self.r[i][i]).sqrt() * e / c
                            }
                        } else {
                            0.0
                        };
                        let out = pade_apx(ab, p)?;
                        let t = Some(tms(c, &out));
                        if which == 0 {
                            h2t[(i * dim + j) * dim + k] = t;
                        } else {
                            h3t[(i * dim + j) * dim + k] = t;
                        }
                    }
                }
            }
        }
        let taul = (0..dim).map(|i| self.tau[i] * 1.0e12).collect();
        Ok((taul, h1t, h2t, h3t))
    }
}

fn tms(aten: f64, p: &Pade) -> Tms {
    Tms {
        img: p[6] - 1.0 != 0.0,
        aten,
        tm: [
            Tm {
                c: p[0] * aten,
                x: p[3],
            },
            Tm {
                c: p[1] * aten,
                x: p[4],
            },
            Tm {
                c: p[2] * aten,
                x: p[5],
            },
        ],
    }
}

/// Neville interpolation at `x` of the points (`xa[i]`, `ya[i]`), i < n
/// (`polint`, 0-based here).
fn polint(xa: &[f64], ya: &[f64], n: usize, x: f64) -> Result<f64, String> {
    // 1-based work arrays as in the original
    let mut c = vec![0.0; n + 1];
    let mut d = vec![0.0; n + 1];
    let xa1 = |i: usize| xa[i - 1];
    let mut ns = 1usize;
    let mut dif = (x - xa1(1)).abs();
    for i in 1..=n {
        let dift = (x - xa1(i)).abs();
        if dift < dif {
            ns = i;
            dif = dift;
        }
        c[i] = ya[i - 1];
        d[i] = ya[i - 1];
    }
    let mut y = ya[ns - 1];
    let mut ns = ns as isize - 1;
    for m in 1..n {
        for i in 1..=n - m {
            let ho = xa1(i) - x;
            let hp = xa1(i + m) - x;
            let w = c[i + 1] - d[i];
            let den = ho - hp;
            if den == 0.0 {
                return Err(err("error in routine POLINT"));
            }
            let den = w / den;
            d[i] = hp * den;
            c[i] = ho * den;
        }
        let dy = if 2 * ns < (n - m) as isize {
            c[(ns + 1) as usize]
        } else {
            let v = d[ns as usize];
            ns -= 1;
            v
        };
        y += dy;
    }
    Ok(y)
}

/// `match()`: coefficients `cof[0..=n]` of the polynomial through the n+1
/// points (`xa`, `ya`).
fn matchp(n: usize, cof: &mut [f64], xa: &[f64], ya: &[f64]) -> Result<(), String> {
    let mut x: Vec<f64> = xa[..=n].to_vec();
    let mut y: Vec<f64> = ya[..=n].to_vec();
    for j in 0..=n {
        cof[j] = polint(&x, &y, n + 1 - j, 0.0)?;
        let mut xmin = 1.0e38;
        let mut k: isize = -1;
        for i in 0..=n - j {
            if x[i].abs() < xmin {
                xmin = x[i].abs();
                k = i as isize;
            }
            if x[i] != 0.0 {
                y[i] = (y[i] - cof[j]) / x[i];
            }
        }
        for i in (k + 1) as usize..=n - j {
            y[i - 1] = y[i];
            x[i - 1] = x[i];
        }
    }
    Ok(())
}

/// `approx_mode()`: the delay of a mode; rewrites `x[0..6]` with the
/// attenuated propagation series.
fn approx_mode(x: &mut [f64], length: f64, scaling_f: f64) -> f64 {
    let w0 = x[0];
    let w1 = x[1] / w0;
    let w2 = x[2] / w0;
    let w3 = x[3] / w0;
    let w4 = x[4] / w0;
    let w5 = x[5] / w0;
    let y1 = 0.5 * w1;
    let y2 = w2 - y1 * y1;
    let y3 = 3.0 * w3 - 3.0 * y1 * y2;
    let y4 = 12.0 * w4 - 3.0 * y2 * y2 - 4.0 * y1 * y3;
    let y5 = 60.0 * w5 - 5.0 * y1 * y4 - 10.0 * y2 * y3;
    let y6 = -10.0 * y3 * y3 - 15.0 * y2 * y4 - 6.0 * y1 * y5;
    let delay = w0.sqrt() * length / scaling_f;
    let atten = (-delay * y1).exp();
    let mut a = [0.0; 6];
    a[1] = -delay * y2 / 2.0;
    a[2] = -delay * y3 / 6.0;
    a[3] = -delay * y4 / 24.0;
    a[4] = -delay * y5 / 120.0;
    a[5] = -delay * y6 / 720.0;
    let mut b = [0.0; 6];
    b[0] = 1.0;
    b[1] = a[1];
    for i in 2..=5 {
        let mut s = 0.0;
        for j in 1..=i {
            s += j as f64 * a[j] * b[i - j];
        }
        b[i] = s / i as f64;
    }
    for i in 0..=5 {
        x[i] = b[i] * atten;
    }
    delay
}

/// `mult_p`: p3 = p1 * p2 truncated to degree d3.
fn mult_p(p1: &[f64], p2: &[f64], d1: usize, d2: usize, d3: usize) -> Vec<f64> {
    let mut p3 = vec![0.0; d3 + 1];
    for i in 0..=d1 {
        for k in 0..=d2 {
            let j = i + k;
            if j > d3 {
                break;
            }
            p3[j] += p1[i] * p2[k];
        }
    }
    p3
}

/// `matrix_p_mult`: X = A D B with D diagonal; entry (i, j, k) is the
/// normalized polynomial of mode k and its constant.
fn matrix_p_mult(
    a: &[Vec<f64>],
    d: &[Vec<f64>],
    b: &[Vec<f64>],
    dim: usize,
) -> Vec<(f64, Vec<f64>)> {
    let deg = LEFT_DEG;
    let mut t = vec![Vec::new(); dim * dim];
    for i in 0..dim {
        for j in 0..dim {
            t[i * dim + j] = mult_p(&b[i * dim + j], &d[i], deg, deg, deg);
        }
    }
    let mut x = Vec::with_capacity(dim * dim * dim);
    for i in 0..dim {
        for j in 0..dim {
            for k in 0..dim {
                let mut p = mult_p(&a[i * dim + k], &t[k * dim + j], deg, deg, deg);
                let t1 = p[0];
                if t1 != 0.0 {
                    p[0] = 1.0;
                    for v in p.iter_mut().skip(1) {
                        *v /= t1;
                    }
                }
                x.push((t1, p));
            }
        }
    }
    x
}

fn eval2(a: f64, b: f64, c: f64, x: f64) -> f64 {
    a * x * x + b * x + c
}

fn get_c(q1: f64, q2: f64, q3: f64, p1: f64, p2: f64, a: f64, b: f64) -> (f64, f64) {
    let u = 3.0 * (a * a - b * b) + 2.0 * p1 * a + p2;
    let v = 6.0 * a * b + 2.0 * p1 * b;
    let d = u * u + v * v;
    let w = q1 * (a * a - b * b) + q2 * a + q3;
    let z = 2.0 * q1 * a * b + q2 * b;
    let ci = (-w * v + z * u) / d;
    let cr = (u * w + v * z) / d;
    (cr, ci)
}

fn root3(a1: f64, a2: f64, a3: f64, x: f64) -> f64 {
    let t1 = x * (x * (x + a1) + a2) + a3;
    let t2 = x * (2.0 * a1 + 3.0 * x) + a2;
    x - t1 / t2
}

/// Roots of `x^3 + a1 x^2 + a2 x + a3`; `true` with (x1, re, im) for a
/// complex pair.
fn find_roots(a1: f64, a2: f64, a3: f64) -> (bool, f64, f64, f64) {
    let q = (a1 * a1 - 3.0 * a2) / 9.0;
    let p = (2.0 * a1 * a1 * a1 - 9.0 * a1 * a2 + 27.0 * a3) / 54.0;
    let t = q * q * q - p * p;
    let mut x = if t >= 0.0 {
        let t = (p / (q * q.sqrt())).acos();
        -2.0 * q.sqrt() * (t / 3.0).cos() - a1 / 3.0
    } else if p > 0.0 {
        let t = ((-t).sqrt() + p).powf(1.0 / 3.0);
        -(t + q / t) - a1 / 3.0
    } else if p == 0.0 {
        -a1 / 3.0
    } else {
        let t = ((-t).sqrt() - p).powf(1.0 / 3.0);
        (t + q / t) - a1 / 3.0
    };
    let backup = x;
    let mut i = 0;
    loop {
        let t = root3(a1, a2, a3, x);
        if (t - x).abs() <= 5.0e-4 {
            break;
        }
        i += 1;
        if i == 32 {
            x = backup;
            break;
        }
        x = t;
    }
    let b1 = a1 + x;
    let b2 = -a3 / x;
    let t = b1 * b1 - 4.0 * b2;
    if t < 0.0 {
        (true, x, -0.5 * b1, 0.5 * (-t).sqrt())
    } else {
        let t = t.sqrt();
        let x2 = if b1 >= 0.0 {
            -0.5 * (b1 + t)
        } else {
            -0.5 * (b1 - t)
        };
        (false, x, x2, b2 / x2)
    }
}

/// `Pade_apx`: three-pole fit of the series `b[0..6]` (b[0] = 1).
fn pade_apx(a_b: f64, b: &[f64]) -> Result<Pade, String> {
    let mut at = [
        [1.0 - a_b, b[1], b[2], -b[3]],
        [b[1], b[2], b[3], -b[4]],
        [b[2], b[3], b[4], -b[5]],
    ];
    // Gaussian_Elimination(3)
    for i in 0..3 {
        let mut imax = i;
        let mut max = at[i][i].abs();
        for (j, row) in at.iter().enumerate().skip(i + 1) {
            if row[i].abs() > max {
                imax = j;
                max = row[i].abs();
            }
        }
        if max < 1e-28 {
            return Err(err(
                "Gaussian elimination fails during setup (cannot choose a pivot); check the model parameters",
            ));
        }
        if imax != i {
            at.swap(i, imax);
        }
        let f = 1.0 / at[i][i];
        at[i][i] = 1.0;
        for j in i + 1..=3 {
            at[i][j] *= f;
        }
        for j in 0..3 {
            if i == j {
                continue;
            }
            let f = at[j][i];
            at[j][i] = 0.0;
            for k in i + 1..=3 {
                at[j][k] -= f * at[i][k];
            }
        }
    }
    let p3 = at[0][3];
    let p2 = at[1][3];
    let p1 = at[2][3];
    let q1 = p1 + b[1];
    let q2 = b[1] * p1 + p2 + b[2];
    let q3 = p3 * a_b;
    let (img, x1, x2, x3) = find_roots(p1, p2, p3);
    let cc = |x: f64| eval2(q1 - p1, q2 - p2, q3 - p3, x) / eval2(3.0, 2.0 * p1, p2, x);
    if img {
        let c1 = cc(x1);
        let (c2, c3) = get_c(q1 - p1, q2 - p2, q3 - p3, p1, p2, x2, x3);
        Ok([c1, c2, c3, x1, x2, x3, 2.0])
    } else {
        Ok([cc(x1), cc(x2), cc(x3), x1, x2, x3, 1.0])
    }
}

// ------------------------------------------------------------- transient

#[derive(Debug, Clone, Copy, Default)]
struct Cnv {
    i: [f64; 3],
    o: [f64; 3],
}

/// The per-copy part of `CPLine` (committed `cp` and trial `cp2`).
#[derive(Debug, Clone)]
struct State {
    h1: Vec<Cnv>,
    h2: Vec<Cnv>,
    h3: Vec<Cnv>,
    h1e: Vec<[f64; 3]>,
    ratio: Vec<f64>,
    ext: bool,
    /// Absolute index of `vi_head`.
    head: usize,
}

#[derive(Debug, Clone)]
struct Vi {
    time: i64,
    v_i: Vec<f64>,
    v_o: Vec<f64>,
    i_i: Vec<f64>,
    i_o: Vec<f64>,
}

#[derive(Debug, Clone)]
struct Cpl {
    name: String,
    n: usize,
    pos: Vec<usize>,
    neg: Vec<usize>,
    br1: Vec<usize>,
    br2: Vec<usize>,
    /// DC resistance R_ii * length of every conductor.
    rdc: Vec<f64>,
    taul: Vec<f64>,
    h1t: Vec<Tms>,
    h2t: Vec<Option<Tms>>,
    h3t: Vec<Option<Tms>>,
    h1c: Vec<f64>,
    h2c: Vec<f64>,
    h3c: Vec<f64>,
    cp: State,
    cp2: State,
    vi: VecDeque<Vi>,
    base: usize,
    dc_given: bool,
    dc1: Vec<f64>,
    dc2: Vec<f64>,
    /// Node values (`NODE.V`, `NODE.dv`) of the inputs and outputs.
    in_v: Vec<f64>,
    in_dv: Vec<f64>,
    out_v: Vec<f64>,
    out_dv: Vec<f64>,
    /// Port values of the last accepted point (v_i, v_o, i_i, i_o).
    accepted: Option<Vi>,
    // matrix handles
    h_br1br1: Vec<usize>,
    h_br2br2: Vec<usize>,
    h_posbr1: Vec<usize>,
    h_negbr2: Vec<usize>,
    h_pospos: Vec<usize>,
    h_negneg: Vec<usize>,
    h_negpos: Vec<usize>,
    h_posneg: Vec<usize>,
    h_br1pos: Vec<usize>,
    h_br2neg: Vec<usize>,
    h_br1neg: Vec<usize>,
    h_br2pos: Vec<usize>,
    h_br1br2: Vec<usize>,
    h_br2br1: Vec<usize>,
}

/// Delayed port values per mode l and conductor k (`[l * n + k]`).
struct Pvs {
    v1_i: Vec<f64>,
    v2_i: Vec<f64>,
    i1_i: Vec<f64>,
    i2_i: Vec<f64>,
    v1_o: Vec<f64>,
    v2_o: Vec<f64>,
    i1_o: Vec<f64>,
    i2_o: Vec<f64>,
}

/// Time in whole picoseconds, truncated as KSPICE does, but proof against
/// round-off just below an integer (1019.9999999 ps is 1020; oracle: with
/// plain truncation a line driven on a 20 ps grid keeps a residual after
/// each edge where LTspice settles to 1e-15 V, and rounding instead
/// misplaces the first sub-ps steps, coverage p_cpl).
fn ps(t: f64) -> i64 {
    (t * 1e12 + 1e-6).floor() as i64
}

fn mult_c(ar: f64, ai: f64, br: f64, bi: f64) -> (f64, f64) {
    (ar * br - ai * bi, ar * bi + ai * br)
}

fn exp_c(ar: f64, ai: f64, h: f64) -> (f64, f64) {
    let e = (ar * h).exp();
    (e * (ai * h).cos(), e * (ai * h).sin())
}

fn div_c(ar: f64, ai: f64, br: f64, bi: f64) -> (f64, f64) {
    let t = br * br + bi * bi;
    ((ar * br + ai * bi) / t, (ai * br - ar * bi) / t)
}

impl Cpl {
    fn new(name: &str, nodes: &[usize], m: &Model, len_inst: Option<f64>) -> Result<Cpl, String> {
        let n = (nodes.len() - 2) / 2;
        if n == 0 || n > MAX_LINES {
            return Err(format!(
                "{name}: Maximum number of KSPICE cpl lines exceeded"
            ));
        }
        let pos = nodes[..n].to_vec();
        let neg = nodes[n + 1..2 * n + 1].to_vec();
        let get = |key: &str, idx: usize| -> f64 {
            let k = if idx == 0 {
                key.to_string()
            } else {
                format!("{key}#{idx}")
            };
            m.params.get(&k).copied().unwrap_or(0.0)
        };
        let mut r = [[0.0; MAX_DIM]; MAX_DIM];
        let mut g = [[0.0; MAX_DIM]; MAX_DIM];
        let mut l = [[0.0; MAX_DIM]; MAX_DIM];
        let mut c = [[0.0; MAX_DIM]; MAX_DIM];
        let mut counter = 0;
        for i in 0..n {
            for j in i..n {
                r[i][j] = get("r", counter).max(1.0e-4);
                g[i][j] = get("g", counter);
                l[i][j] = get("l", counter);
                c[i][j] = get("c", counter);
                r[j][i] = r[i][j];
                g[j][i] = g[i][j];
                l[j][i] = l[i][j];
                c[j][i] = c[i][j];
                counter += 1;
            }
        }
        let length = len_inst.unwrap_or_else(|| mp(Some(m), "length", 0.0));
        if length <= 0.0 {
            return Err(format!("{name}: lossy line length must be given"));
        }
        let rdc = (0..n).map(|i| r[i][i] * length).collect();
        let mut s = Setup::new(n, r, g, l, c, length);
        let (taul, h1t, h2t, h3t) = s.coupled().map_err(|e| format!("{name}: {e}"))?;
        let forbidden = || format!("{name}: Forbidden combination of model parameters");
        let h1t: Vec<Tms> = h1t
            .into_iter()
            .map(|t| t.ok_or_else(forbidden))
            .collect::<Result<_, _>>()?;
        if h2t.iter().chain(&h3t).any(|t| t.is_none()) {
            return Err(forbidden());
        }
        let h1c = h1t.iter().map(Tms::sum_c).collect();
        let h2c = h2t.iter().map(|t| t.map_or(0.0, |t| t.sum_c())).collect();
        let h3c = h3t.iter().map(|t| t.map_or(0.0, |t| t.sum_c())).collect();
        let st = State {
            h1: vec![Cnv::default(); n * n],
            h2: vec![Cnv::default(); n * n * n],
            h3: vec![Cnv::default(); n * n * n],
            h1e: vec![[0.0; 3]; n * n],
            ratio: vec![0.0; n],
            ext: false,
            head: 0,
        };
        Ok(Cpl {
            name: name.to_string(),
            n,
            pos,
            neg,
            br1: vec![0; n],
            br2: vec![0; n],
            rdc,
            taul,
            h1t,
            h2t,
            h3t,
            h1c,
            h2c,
            h3c,
            cp: st.clone(),
            cp2: st,
            vi: VecDeque::new(),
            base: 0,
            dc_given: false,
            dc1: vec![0.0; n],
            dc2: vec![0.0; n],
            in_v: vec![0.0; n],
            in_dv: vec![0.0; n],
            out_v: vec![0.0; n],
            out_dv: vec![0.0; n],
            accepted: None,
            h_br1br1: vec![],
            h_br2br2: vec![],
            h_posbr1: vec![],
            h_negbr2: vec![],
            h_pospos: vec![],
            h_negneg: vec![],
            h_negpos: vec![],
            h_posneg: vec![],
            h_br1pos: vec![],
            h_br2neg: vec![],
            h_br1neg: vec![],
            h_br2pos: vec![],
            h_br1br2: vec![],
            h_br2br1: vec![],
        })
    }

    fn reset(&mut self) {
        self.dc_given = false;
        self.vi.clear();
        self.base = 0;
        self.accepted = None;
        self.cp.head = 0;
        self.cp2.head = 0;
        self.cp.ext = false;
        self.cp2.ext = false;
        self.cp.ratio.iter_mut().for_each(|r| *r = 0.0);
        self.cp2.ratio.iter_mut().for_each(|r| *r = 0.0);
        self.in_dv.iter_mut().for_each(|r| *r = 0.0);
        self.out_dv.iter_mut().for_each(|r| *r = 0.0);
    }

    fn min_tau(&self) -> f64 {
        self.taul
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
            .floor()
            .max(1.0)
            * 1e-12
    }

    fn at(&self, abs: usize) -> &Vi {
        &self.vi[abs - self.base]
    }

    fn last_abs(&self) -> usize {
        self.base + self.vi.len() - 1
    }

    /// `copy_cp(cp, cp2)`: commit the trial state (history before its head
    /// is released).
    fn commit(&mut self) {
        let head = self.cp.head.max(self.cp2.head);
        self.cp = self.cp2.clone();
        self.cp.head = head;
        while self.base < head && self.vi.len() > 1 {
            self.vi.pop_front();
            self.base += 1;
        }
    }

    /// `copy_cp(cp2, cp)`.
    fn trial_from_committed(&mut self) {
        let head = self.cp2.head.max(self.cp.head);
        self.cp2 = self.cp.clone();
        self.cp2.head = head;
    }

    fn update_cnv(&mut self, h: f64) {
        let n = self.n;
        for j in 0..n {
            for k in 0..n {
                let ai = self.in_v[k];
                let ao = self.out_v[k];
                let mut bi = self.in_dv[k];
                let mut bo = self.out_dv[k];
                let jk = j * n + k;
                let tms = self.h1t[jk];
                let e3 = self.cp.h1e[jk];
                let cv = &mut self.cp.h1[jk];
                if tms.img {
                    let tm = tms.tm[0];
                    let e = e3[0];
                    let t = tm.c / tm.x;
                    // update_cnv_a
                    {
                        let hh = h * 0.5e-12;
                        let (bi_a, bo_a) = (ai - bi * h, ao - bo * h);
                        let (a1, b1) = mult_c(tms.tm[1].c, tms.tm[2].c, e3[1], e3[2]);
                        let (a, b) = mult_c(cv.i[1], cv.i[2], e3[1], e3[2]);
                        cv.i[1] = a + hh * (a1 * bi_a + ai * tms.tm[1].c);
                        cv.i[2] = b + hh * (b1 * bi_a + ai * tms.tm[2].c);
                        let (a, b) = mult_c(cv.o[1], cv.o[2], e3[1], e3[2]);
                        cv.o[1] = a + hh * (a1 * bo_a + ao * tms.tm[1].c);
                        cv.o[2] = b + hh * (b1 * bo_a + ao * tms.tm[2].c);
                    }
                    bi *= t;
                    bo *= t;
                    cv.i[0] = (cv.i[0] - bi * h) * e + (e - 1.0) * (ai * t + 1.0e12 * bi / tm.x);
                    cv.o[0] = (cv.o[0] - bo * h) * e + (e - 1.0) * (ao * t + 1.0e12 * bo / tm.x);
                } else {
                    for i in 0..3 {
                        let tm = tms.tm[i];
                        let e = e3[i];
                        let t = tm.c / tm.x;
                        bi *= t;
                        bo *= t;
                        cv.i[i] =
                            (cv.i[i] - bi * h) * e + (e - 1.0) * (ai * t + 1.0e12 * bi / tm.x);
                        cv.o[i] =
                            (cv.o[i] - bo * h) * e + (e - 1.0) * (ao * t + 1.0e12 * bo / tm.x);
                    }
                }
            }
        }
    }

    fn update_delayed_cnv(&mut self, h: f64) {
        let n = self.n;
        let h = h * 0.5e-12;
        let vi = self.vi.back().unwrap().clone();
        for k in 0..n {
            let r = self.cp.ratio[k];
            if r <= 0.0 {
                continue;
            }
            for i in 0..n {
                for j in 0..n {
                    let ix = (i * n + j) * n + k;
                    let Some(t3) = self.h3t[ix] else { continue };
                    let cv = &mut self.cp.h3[ix];
                    let f = h * r * vi.v_i[j];
                    for m in 0..3 {
                        cv.i[m] += f * t3.tm[m].c;
                    }
                    let f = h * r * vi.v_o[j];
                    for m in 0..3 {
                        cv.o[m] += f * t3.tm[m].c;
                    }
                    if let Some(t2) = self.h2t[ix] {
                        let cv = &mut self.cp.h2[ix];
                        let f = h * r * vi.i_i[j];
                        for m in 0..3 {
                            cv.i[m] += f * t2.tm[m].c;
                        }
                        let f = h * r * vi.i_o[j];
                        for m in 0..3 {
                            cv.o[m] += f * t2.tm[m].c;
                        }
                    }
                }
            }
        }
    }

    /// `get_pvs_vi` on the trial state; returns (ext, ratio, values).
    fn get_pvs(&mut self, t1: i64, t2: i64) -> (bool, Vec<f64>, Pvs) {
        let n = self.n;
        let mut p = Pvs {
            v1_i: vec![0.0; n * n],
            v2_i: vec![0.0; n * n],
            i1_i: vec![0.0; n * n],
            i2_i: vec![0.0; n * n],
            v1_o: vec![0.0; n * n],
            v2_o: vec![0.0; n * n],
            i1_o: vec![0.0; n * n],
            i2_o: vec![0.0; n * n],
        };
        let mut ratio = vec![0.0; n];
        let ta: Vec<f64> = self.taul.iter().map(|t| t1 as f64 - t).collect();
        let tb: Vec<f64> = self.taul.iter().map(|t| t2 as f64 - t).collect();
        let mut mini = 0;
        let mut minta = 123456789.0;
        for i in 0..n {
            if ta[i] < minta {
                minta = ta[i];
                mini = i;
            }
        }
        let mut ext = false;
        let head0 = self.cp2.head.max(self.base);
        let last = self.last_abs();
        for i in 0..n {
            let row = i * n;
            if tb[i] <= 0.0 {
                for j in 0..n {
                    p.v1_i[row + j] = self.dc1[j];
                    p.v2_i[row + j] = self.dc1[j];
                    p.v1_o[row + j] = self.dc2[j];
                    p.v2_o[row + j] = self.dc2[j];
                }
                continue;
            }
            // `head0` is the head at the start: every mode starts from it
            // (the original only moves the head for the mode `mini`, after
            // its own scan)
            let mut vi1 = head0;
            let mut vi: Option<usize> = if vi1 < last { Some(vi1 + 1) } else { None };
            if ta[i] <= 0.0 {
                for j in 0..n {
                    p.v1_i[row + j] = self.dc1[j];
                    p.v1_o[row + j] = self.dc2[j];
                }
            } else {
                while let Some(k) = vi {
                    if self.at(k).time as f64 >= ta[i] {
                        break;
                    }
                    vi1 = k;
                    vi = if k < last { Some(k + 1) } else { None };
                }
                let k = vi.unwrap_or(vi1);
                let (p0, p1) = (self.at(vi1), self.at(k));
                let f = if p1.time != p0.time {
                    (ta[i] - p0.time as f64) / (p1.time - p0.time) as f64
                } else {
                    0.0
                };
                for j in 0..n {
                    p.v1_i[row + j] = p0.v_i[j] + f * (p1.v_i[j] - p0.v_i[j]);
                    p.v1_o[row + j] = p0.v_o[j] + f * (p1.v_o[j] - p0.v_o[j]);
                    p.i1_i[row + j] = p0.i_i[j] + f * (p1.i_i[j] - p0.i_i[j]);
                    p.i1_o[row + j] = p0.i_o[j] + f * (p1.i_o[j] - p0.i_o[j]);
                }
                if i == mini {
                    self.cp2.head = vi1;
                }
            }
            if tb[i] > t1 as f64 {
                ext = true;
                let f = (tb[i] - t1 as f64) / (t2 - t1) as f64;
                ratio[i] = f;
                let k = if vi.is_some() { last } else { vi1 };
                let pk = self.at(k);
                let f = 1.0 - f;
                for j in 0..n {
                    p.v2_i[row + j] = pk.v_i[j] * f;
                    p.v2_o[row + j] = pk.v_o[j] * f;
                    p.i2_i[row + j] = pk.i_i[j] * f;
                    p.i2_o[row + j] = pk.i_o[j] * f;
                }
            } else {
                let mut k = vi.unwrap_or(vi1);
                while (self.at(k).time as f64) < tb[i] && k < last {
                    vi1 = k;
                    k += 1;
                }
                let (p0, p1) = (self.at(vi1), self.at(k));
                let f = if p1.time != p0.time {
                    (tb[i] - p0.time as f64) / (p1.time - p0.time) as f64
                } else {
                    0.0
                };
                for j in 0..n {
                    p.v2_i[row + j] = p0.v_i[j] + f * (p1.v_i[j] - p0.v_i[j]);
                    p.v2_o[row + j] = p0.v_o[j] + f * (p1.v_o[j] - p0.v_o[j]);
                    p.i2_i[row + j] = p0.i_i[j] + f * (p1.i_i[j] - p0.i_i[j]);
                    p.i2_o[row + j] = p0.i_o[j] + f * (p1.i_o[j] - p0.i_o[j]);
                }
            }
        }
        (ext, ratio, p)
    }

    /// `right_consts` on the trial state: (ext, ratio, ff, gg).
    #[allow(clippy::type_complexity)]
    fn right_consts(
        &mut self,
        t: i64,
        time: i64,
        h: f64,
        h1: f64,
    ) -> (bool, Vec<f64>, Vec<f64>, Vec<f64>) {
        let n = self.n;
        let mut ff = vec![0.0; n];
        let mut gg = vec![0.0; n];
        for j in 0..n {
            for k in 0..n {
                let jk = j * n + k;
                let tms = self.h1t[jk];
                let cv = self.cp2.h1[jk];
                if tms.img {
                    let e = (tms.tm[0].x * h).exp();
                    let (er, ei) = exp_c(tms.tm[1].x, tms.tm[2].x, h);
                    self.cp2.h1e[jk] = [e, er, ei];
                    let ff1 = tms.tm[0].c * e * h1;
                    ff[j] -= cv.i[0] * e;
                    gg[j] -= cv.o[0] * e;
                    ff[j] -= ff1 * self.in_v[k];
                    gg[j] -= ff1 * self.out_v[k];
                    let (a1, _b1) = mult_c(tms.tm[1].c, tms.tm[2].c, er, ei);
                    let (a, _b) = mult_c(cv.i[1], cv.i[2], er, ei);
                    ff[j] -= 2.0 * (a1 * h1 * self.in_v[k] + a);
                    let (a, _b) = mult_c(cv.o[1], cv.o[2], er, ei);
                    gg[j] -= 2.0 * (a1 * h1 * self.out_v[k] + a);
                } else {
                    let mut ff1 = 0.0;
                    for i in 0..3 {
                        let e = (tms.tm[i].x * h).exp();
                        self.cp2.h1e[jk][i] = e;
                        ff1 -= tms.tm[i].c * e;
                        ff[j] -= cv.i[i] * e;
                        gg[j] -= cv.o[i] * e;
                    }
                    ff[j] += ff1 * h1 * self.in_v[k];
                    gg[j] += ff1 * h1 * self.out_v[k];
                }
            }
        }
        let (ext, ratio, p) = self.get_pvs(t, time);
        for j in 0..n {
            for (hsel, (x1i, x2i, x1o, x2o)) in [
                (3, (&p.v1_i, &p.v2_i, &p.v1_o, &p.v2_o)),
                (2, (&p.i1_i, &p.i2_i, &p.i1_o, &p.i2_o)),
            ] {
                for k in 0..n {
                    for l in 0..n {
                        let ix = (j * n + k) * n + l;
                        let tms = if hsel == 3 {
                            self.h3t[ix]
                        } else {
                            self.h2t[ix]
                        };
                        let Some(tms) = tms else { continue };
                        let cv = if hsel == 3 {
                            &mut self.cp2.h3[ix]
                        } else {
                            &mut self.cp2.h2[ix]
                        };
                        let lk = l * n + k;
                        let (v1i, v2i, v1o, v2o) = (x1i[lk], x2i[lk], x1o[lk], x2o[lk]);
                        if tms.img {
                            let (er, ei) = exp_c(tms.tm[1].x, tms.tm[2].x, h);
                            let a2 = h1 * tms.tm[1].c;
                            let b2 = h1 * tms.tm[2].c;
                            let (a, b) = mult_c(cv.i[1], cv.i[2], er, ei);
                            let (a1, b1) = mult_c(a2, b2, v1i * er + v2i, v1i * ei);
                            cv.i[1] = a + a1;
                            cv.i[2] = b + b1;
                            let (a, b) = mult_c(cv.o[1], cv.o[2], er, ei);
                            let (a1, b1) = mult_c(a2, b2, v1o * er + v2o, v1o * ei);
                            cv.o[1] = a + a1;
                            cv.o[2] = b + b1;
                            let tm = tms.tm[0];
                            let e = (tm.x * h).exp();
                            cv.i[0] = cv.i[0] * e + h1 * tm.c * (v1i * e + v2i);
                            cv.o[0] = cv.o[0] * e + h1 * tm.c * (v1o * e + v2o);
                            ff[j] += tms.aten * v2o + cv.o[0] + 2.0 * cv.o[1];
                            gg[j] += tms.aten * v2i + cv.i[0] + 2.0 * cv.i[1];
                        } else {
                            for i in 0..3 {
                                let tm = tms.tm[i];
                                let e = (tm.x * h).exp();
                                cv.i[i] = cv.i[i] * e + h1 * tm.c * (v1i * e + v2i);
                                cv.o[i] = cv.o[i] * e + h1 * tm.c * (v1o * e + v2o);
                                ff[j] += cv.o[i];
                                gg[j] += cv.i[i];
                            }
                            ff[j] += tms.aten * v2o;
                            gg[j] += tms.aten * v2i;
                        }
                    }
                }
            }
        }
        (ext, ratio, ff, gg)
    }

    /// The DC setup of the first transient load: the line holds the
    /// operating-point node voltages and no current.
    fn dc_setup(&mut self, x: &[f64]) {
        let n = self.n;
        for i in 0..n {
            self.dc1[i] = x[self.pos[i]];
            self.dc2[i] = x[self.neg[i]];
            self.in_v[i] = self.dc1[i];
            self.out_v[i] = self.dc2[i];
        }
        self.dc_given = true;
        let init = |tms: &Tms, cv: &mut Cnv, d1: f64, d2: f64| {
            if tms.img {
                cv.i[0] = -d1 * tms.tm[0].c / tms.tm[0].x;
                cv.o[0] = -d2 * tms.tm[0].c / tms.tm[0].x;
                let (a, b) = div_c(tms.tm[1].c, tms.tm[2].c, tms.tm[1].x, tms.tm[2].x);
                cv.i[1] = -d1 * a;
                cv.o[1] = -d2 * a;
                cv.i[2] = -d1 * b;
                cv.o[2] = -d2 * b;
            } else {
                for k in 0..3 {
                    cv.i[k] = -d1 * tms.tm[k].c / tms.tm[k].x;
                    cv.o[k] = -d2 * tms.tm[k].c / tms.tm[k].x;
                }
            }
        };
        for i in 0..n {
            for j in 0..n {
                let (d1, d2) = (self.dc1[j], self.dc2[j]);
                let ij = i * n + j;
                init(&self.h1t[ij], &mut self.cp.h1[ij], d1, d2);
                for l in 0..n {
                    let ix = ij * n + l;
                    self.cp.h2[ix] = Cnv::default();
                    if let Some(t3) = self.h3t[ix] {
                        init(&t3, &mut self.cp.h3[ix], d1, d2);
                    }
                }
            }
        }
        self.vi.clear();
        self.base = 0;
        self.vi.push_back(Vi {
            time: 0,
            v_i: self.dc1.clone(),
            v_o: self.dc2.clone(),
            i_i: vec![0.0; n],
            i_o: vec![0.0; n],
        });
        self.cp.head = 0;
        self.cp2.head = 0;
    }
}

#[derive(Debug, Default)]
pub struct CplGroup {
    devs: Vec<Cpl>,
}

impl CplGroup {
    pub fn add(&mut self, e: &Element, m: Option<&Model>) -> Result<(), SimError> {
        let m = m.ok_or_else(|| {
            SimError::Setup(format!("{}: Missing model name in CPL statement", e.name))
        })?;
        if e.nodes.len() < 4 || !e.nodes.len().is_multiple_of(2) {
            return Err(SimError::Setup(format!(
                "{}: Even number of nodes expected",
                e.name
            )));
        }
        let nodes: Vec<usize> = e.nodes.iter().map(|&x| x as usize).collect();
        let len = super::param(e, &["length", "len"]);
        let d = Cpl::new(&e.name, &nodes, m, len).map_err(SimError::Setup)?;
        self.devs.push(d);
        Ok(())
    }
}

impl DeviceGroup for CplGroup {
    fn kind(&self) -> &'static str {
        "P"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn resolve_tran(&mut self, _tstep: f64, _tstop: f64) {
        for d in &mut self.devs {
            d.reset();
        }
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            for m in 0..d.n {
                d.br1[m] = a.branch(format!("{}#branch1_{m}", d.name), None);
            }
            for m in 0..d.n {
                d.br2[m] = a.branch(format!("{}#branch2_{m}", d.name), None);
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, mx: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let n = d.n;
            d.h_br1br1 = (0..n).map(|m| mx.entry(d.br1[m], d.br1[m])).collect();
            d.h_br2br2 = (0..n).map(|m| mx.entry(d.br2[m], d.br2[m])).collect();
            d.h_posbr1 = (0..n).map(|m| mx.entry(d.pos[m], d.br1[m])).collect();
            d.h_negbr2 = (0..n).map(|m| mx.entry(d.neg[m], d.br2[m])).collect();
            d.h_pospos = (0..n).map(|m| mx.entry(d.pos[m], d.pos[m])).collect();
            d.h_negneg = (0..n).map(|m| mx.entry(d.neg[m], d.neg[m])).collect();
            d.h_negpos = (0..n).map(|m| mx.entry(d.neg[m], d.pos[m])).collect();
            d.h_posneg = (0..n).map(|m| mx.entry(d.pos[m], d.neg[m])).collect();
            let mut mm = |rows: &[usize], cols: &[usize]| -> Vec<usize> {
                let mut v = Vec::with_capacity(n * n);
                for &r in rows {
                    for &c in cols {
                        v.push(mx.entry(r, c));
                    }
                }
                v
            };
            d.h_br1pos = mm(&d.br1, &d.pos);
            d.h_br2neg = mm(&d.br2, &d.neg);
            d.h_br1neg = mm(&d.br1, &d.neg);
            d.h_br2pos = mm(&d.br2, &d.pos);
            d.h_br1br2 = mm(&d.br1, &d.br2);
            d.h_br2br1 = mm(&d.br2, &d.br1);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let gmin = 0.1 * c.p.gmin;
        for d in &mut self.devs {
            let n = d.n;
            for m in 0..n {
                c.add(d.h_pospos[m], gmin);
                c.add(d.h_negneg[m], gmin);
                c.add(d.h_negpos[m], gmin);
                c.add(d.h_posneg[m], gmin);
            }
            let h = c
                .integ
                .map(|ig| ig.h[0])
                .filter(|h| *h > 0.0 && c.is_tran());
            let Some(h) = h else {
                // DC: each conductor is its resistance R_ii * length
                for m in 0..n {
                    c.add(d.h_posbr1[m], 1.0);
                    c.add(d.h_negbr2[m], 1.0);
                    c.add(d.h_br1br1[m], 1.0);
                    c.add(d.h_br1br2[m * n + m], 1.0);
                    c.add(d.h_br2pos[m * n + m], 1.0);
                    c.add(d.h_br2neg[m * n + m], -1.0);
                    c.add(d.h_br2br1[m * n + m], -d.rdc[m]);
                }
                continue;
            };
            let h1 = 0.5 * h;
            let time2 = ps(c.time);
            let mut time = ps(c.time - h);
            if d.dc_given {
                let tail_time = d.vi.back().unwrap().time;
                if tail_time > time {
                    time = tail_time;
                }
                if time > tail_time {
                    d.commit();
                    let before = d.vi.back().unwrap().clone();
                    let mut rec = d.accepted.clone().unwrap_or_else(|| Vi {
                        time,
                        v_i: d.pos.iter().map(|&p| c.x[p]).collect(),
                        v_o: d.neg.iter().map(|&p| c.x[p]).collect(),
                        i_i: d.br1.iter().map(|&p| c.x[p]).collect(),
                        i_o: d.br2.iter().map(|&p| c.x[p]).collect(),
                    });
                    rec.time = time;
                    let delta = (time - before.time) as f64;
                    for m in 0..n {
                        d.in_v[m] = rec.v_i[m];
                        d.in_dv[m] = (rec.v_i[m] - before.v_i[m]) / delta;
                        d.out_v[m] = rec.v_o[m];
                        d.out_dv[m] = (rec.v_o[m] - before.v_o[m]) / delta;
                    }
                    d.vi.push_back(rec);
                    d.update_cnv(delta);
                    if d.cp.ext {
                        d.update_delayed_cnv(delta);
                    }
                }
            } else {
                d.dc_setup(c.x);
            }
            for m in 0..n {
                c.add(d.h_br1br1[m], -1.0);
                c.add(d.h_br2br2[m], -1.0);
                c.add(d.h_posbr1[m], 1.0);
                c.add(d.h_negbr2[m], 1.0);
            }
            for m in 0..n {
                for p in 0..n {
                    let v = d.h1t[m * n + p].aten + h1 * d.h1c[m * n + p];
                    c.add(d.h_br1pos[m * n + p], v);
                    c.add(d.h_br2neg[m * n + p], v);
                }
            }
            d.trial_from_committed();
            let (ext, ratio, ff, gg) = d.right_consts(time, time2, h, h1);
            if ext {
                d.cp2.ext = true;
                // the last mode q with ratio > 0 sets each entry
                let mut e3 = vec![None; n * n];
                let mut e2 = vec![None; n * n];
                for q in 0..n {
                    d.cp.ratio[q] = ratio[q];
                    if ratio[q] > 0.0 {
                        for m in 0..n {
                            for p in 0..n {
                                let ix = (m * n + p) * n + q;
                                if let Some(t3) = d.h3t[ix] {
                                    e3[m * n + p] = Some(ratio[q] * (h1 * d.h3c[ix] + t3.aten));
                                }
                                if let Some(t2) = d.h2t[ix] {
                                    e2[m * n + p] = Some(ratio[q] * (h1 * d.h2c[ix] + t2.aten));
                                }
                            }
                        }
                    }
                }
                for mp_ in 0..n * n {
                    if let Some(f) = e3[mp_] {
                        c.add(d.h_br1neg[mp_], -f);
                        c.add(d.h_br2pos[mp_], -f);
                    }
                    if let Some(f) = e2[mp_] {
                        c.add(d.h_br1br2[mp_], -f);
                        c.add(d.h_br2br1[mp_], -f);
                    }
                }
            } else {
                d.cp.ext = false;
            }
            for m in 0..n {
                c.rhs[d.br1[m]] += ff[m];
                c.rhs[d.br2[m]] += gg[m];
            }
        }
    }
    fn accept(&mut self, x: &[f64], _st: &States, time: f64) {
        for d in &mut self.devs {
            d.accepted = Some(Vi {
                time: ps(time),
                v_i: d.pos.iter().map(|&p| x[p]).collect(),
                v_o: d.neg.iter().map(|&p| x[p]).collect(),
                i_i: d.br1.iter().map(|&p| x[p]).collect(),
                i_o: d.br2.iter().map(|&p| x[p]).collect(),
            });
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        // no small-signal model in KSPICE: the DC resistances
        for d in &self.devs {
            let n = d.n;
            for m in 0..n {
                c.add_re(d.h_posbr1[m], 1.0);
                c.add_re(d.h_negbr2[m], 1.0);
                c.add_re(d.h_br1br1[m], 1.0);
                c.add_re(d.h_br1br2[m * n + m], 1.0);
                c.add_re(d.h_br2pos[m * n + m], 1.0);
                c.add_re(d.h_br2neg[m * n + m], -1.0);
                c.add(d.h_br2br1[m * n + m], Complex64::new(-d.rdc[m], 0.0));
            }
        }
    }
    fn time_hints(&self) -> (f64, f64) {
        let m = self
            .devs
            .iter()
            .map(Cpl::min_tau)
            .fold(f64::INFINITY, f64::min);
        (f64::INFINITY, m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn model(params: &[(&str, f64)]) -> Model {
        Model {
            name: "p".into(),
            kind: "cpl".into(),
            params: params
                .iter()
                .map(|(k, v)| (k.to_string(), *v))
                .collect::<BTreeMap<_, _>>(),
            text: BTreeMap::new(),
        }
    }

    #[test]
    fn symmetric_pair_modes() {
        let m = model(&[
            ("r", 0.2),
            ("r#1", 0.0),
            ("r#2", 0.2),
            ("l", 9e-9),
            ("l#1", 1e-9),
            ("l#2", 9e-9),
            ("g", 0.0),
            ("g#1", 0.0),
            ("g#2", 0.0),
            ("c", 4e-12),
            ("c#1", -1e-12),
            ("c#2", 4e-12),
            ("length", 0.1),
        ]);
        let d = Cpl::new("P1", &[1, 2, 0, 3, 4, 0], &m, None).unwrap();
        let mut t = d.taul.clone();
        t.sort_by(f64::total_cmp);
        // even mode sqrt(10n * 3p) * 0.1, odd mode sqrt(8n * 5p) * 0.1 (ps)
        assert!((t[0] - 17.3205).abs() < 1e-2, "{t:?}");
        assert!((t[1] - 20.0).abs() < 1e-2, "{t:?}");
        for x in d.h1t.iter() {
            assert!(x.aten.is_finite());
        }
    }
}
