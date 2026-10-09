//! Transient solver of the `Y` (KSPICE TXL) lossy line.
//!
//! LTspice's TXL is the KSPICE algorithm: the characteristic admittance
//! `Y(s)` and the propagation function `exp(-gamma l)` are replaced by
//! third-order Pade approximations (three poles each, plus the delay
//! `tau*l`), and the convolutions with their impulse responses are carried
//! as recursive (exponential) state updated once per time point. Its
//! waveforms differ by a few percent from the exact LTRA convolution; the
//! black-box comparison with ngspice's copy of the same code agrees with
//! LTspice to 0.2% (oracle: ltra/txl_rlc).
//!
//! Ported from ngspice `src/spicelib/devices/txl/txlsetup.c` and
//! `txlload.c` (Copyright 1992 Regents of the University of California,
//! author Charles Hough; distributed under the modified BSD license of
//! Berkeley SPICE3). Times are kept in integer picoseconds as in the
//! original.

use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, Default)]
struct Term {
    c: f64,
    x: f64,
    cnv_i: f64,
    cnv_o: f64,
}

/// The per-copy part of the original `TXLine` (KSPICE keeps a committed
/// copy and a trial copy).
#[derive(Debug, Clone, Default)]
struct State {
    ext: bool,
    ratio: f64,
    h1e: [f64; 3],
    h1: [Term; 3],
    h2: [Term; 3],
    h3: [Term; 6],
    /// Absolute index of the first history record still needed.
    head: usize,
}

#[derive(Debug, Clone, Copy)]
struct Vi {
    time: i64,
    v_i: f64,
    v_o: f64,
    i_i: f64,
    i_o: f64,
}

#[derive(Debug, Clone)]
pub struct Ktxl {
    lsl: bool,
    /// Delay in picoseconds.
    taul: f64,
    sqt_cdl: f64,
    h2_aten: f64,
    h3_aten: f64,
    h1c: f64,
    if_img: bool,
    tx: State,
    tx2: State,
    vi: VecDeque<Vi>,
    /// Absolute index of `vi[0]`.
    base: usize,
    dc_given: bool,
    dc1: f64,
    dc2: f64,
    in_v: f64,
    in_dv: f64,
    out_v: f64,
    out_dv: f64,
    /// `ratio[0]` of the original (a static that keeps its last value).
    ratio0: f64,
    /// Port values (v1, v2, i1, i2) of the last accepted time point.
    accepted: Option<(f64, f64, f64, f64)>,
}

/// Matrix coefficients of one transient load:
/// `-i1 + y0 v1 - f3 v2 - f2 i2 = ff`, `-i2 + y0 v2 - f3 v1 - f2 i1 = gg`.
#[derive(Debug, Clone, Copy)]
pub struct Stamp {
    pub y0: f64,
    pub f3: f64,
    pub f2: f64,
    pub ff: f64,
    pub gg: f64,
}

/// Scratch values of the Pade fits (statics of the original).
#[derive(Default)]
struct Fit {
    if_img: bool,
}

impl Ktxl {
    /// Errors: zero length, or a Pade fit whose elimination finds no pivot
    /// (LTspice: "TXL: can not choose a pivot").
    pub fn new(r: f64, l: f64, g: f64, c: f64, len: f64) -> Result<Ktxl, String> {
        if len == 0.0 {
            return Err("transmission line of zero length".into());
        }
        let l = l.max(1e-12);
        let mut k = Ktxl {
            lsl: false,
            taul: 0.0,
            sqt_cdl: 0.0,
            h2_aten: 0.0,
            h3_aten: 0.0,
            h1c: 0.0,
            if_img: false,
            tx: State::default(),
            tx2: State::default(),
            vi: VecDeque::new(),
            base: 0,
            dc_given: false,
            dc1: 0.0,
            dc2: 0.0,
            in_v: 0.0,
            in_dv: 0.0,
            out_v: 0.0,
            out_dv: 0.0,
            ratio0: 0.0,
            accepted: None,
        };
        if r / l < 5.0e5 && g < 1.0e-2 {
            // lossless line
            k.lsl = true;
            k.taul = (c * l).sqrt() * len * 1.0e12;
            k.sqt_cdl = (c / l).sqrt();
            k.h3_aten = k.sqt_cdl;
            k.h2_aten = 1.0;
            k.h1c = 0.0;
        } else if !k.main_pade(r, l, g, c, len) {
            return Err("TXL: can not choose a pivot".into());
        }
        Ok(k)
    }

    /// Delay in seconds.
    pub fn delay(&self) -> f64 {
        self.taul * 1e-12
    }

    /// The original lowers the maximum step to 0.9 tau once a step exceeds
    /// tau on a lossy line.
    pub fn max_step(&self) -> f64 {
        if self.lsl {
            f64::INFINITY
        } else {
            0.9 * self.delay()
        }
    }

    pub fn reset(&mut self) {
        self.dc_given = false;
        self.vi.clear();
        self.base = 0;
        self.accepted = None;
        self.tx.head = 0;
        self.tx2.head = 0;
    }

    fn main_pade(&mut self, r: f64, l: f64, g: f64, c: f64, len: f64) -> bool {
        let mut st = State::default();
        let mut fit = Fit::default();
        if !self.y_pade(r, l, g, c, &mut st) || !self.exp_pade(r, l, g, c, len, &mut st, &mut fit) {
            return false;
        }
        self.if_img = fit.if_img;
        self.get_h3(&mut st);
        self.taul *= 1.0e12;
        // update_h1C_c
        let mut d = 0.0;
        for t in &mut st.h1 {
            t.c *= self.sqt_cdl;
            d += t.c;
        }
        self.h1c = d;
        for t in &mut st.h2 {
            t.c *= self.h2_aten;
        }
        for t in &mut st.h3 {
            t.c *= self.h3_aten;
        }
        self.tx = st.clone();
        self.tx2 = st;
        true
    }

    fn y_pade(&mut self, r: f64, l: f64, g: f64, c: f64, st: &mut State) -> bool {
        let sqt = (c / l).sqrt();
        let rdl = r / l;
        let gdc = g / c;
        let (b1, b2, b3, b4, b5) = mac(gdc, rdl);
        let mut a = [
            [1.0 - (gdc / rdl).sqrt(), b1, b2, -b3],
            [b1, b2, b3, -b4],
            [b2, b3, b4, -b5],
        ];
        if !gauss(&mut a, 1.0e-16) {
            return false;
        }
        let p3 = a[0][3];
        let p2 = a[1][3];
        let p1 = a[2][3];
        let q1 = p1 + b1;
        let q2 = b1 * p1 + p2 + b2;
        let q3 = p3 * (gdc / rdl).sqrt();
        let (x1, x2, x3) = find_roots(p1, p2, p3);
        let cc = |x: f64| eval2(q1 - p1, q2 - p2, q3 - p3, x) / eval2(3.0, 2.0 * p1, p2, x);
        self.sqt_cdl = sqt;
        st.h1[0].c = cc(x1);
        st.h1[1].c = cc(x2);
        st.h1[2].c = cc(x3);
        st.h1[0].x = x1;
        st.h1[1].x = x2;
        st.h1[2].x = x3;
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn exp_pade(
        &mut self,
        r: f64,
        l: f64,
        g: f64,
        c: f64,
        len: f64,
        st: &mut State,
        fit: &mut Fit,
    ) -> bool {
        let tau = (l * c).sqrt();
        let rdl = r / l;
        let gdc = g / c;
        let rg = r * g;
        let (a, b, t) = (rdl, gdc, tau);
        let y1 = 0.5 * (a + b);
        let y2 = a * b - y1 * y1;
        let y3 = -3.0 * y1 * y2;
        let y4 = -3.0 * y2 * y2 - 4.0 * y1 * y3;
        let y5 = -5.0 * y1 * y4 - 10.0 * y2 * y3;
        let y6 = -10.0 * y3 * y3 - 15.0 * y2 * y4 - 6.0 * y1 * y5;
        let a0 = y1 * t * len;
        let a1 = y2 * t * t / 2.0 * len;
        let a2 = y3 * t * t * t / 6.0 * len;
        let a3 = y4 * t.powi(4) / 24.0 * len;
        let a4 = y5 * t.powi(5) / 120.0 * len;
        let a5 = y6 * t.powi(6) / 720.0 * len;

        // pade()
        let aa = [0.0, -a1, -a2, -a3, -a4, -a5];
        let mut bb = [0.0; 6];
        bb[0] = 1.0;
        bb[1] = aa[1];
        for i in 2..=5 {
            let mut s = 0.0;
            for j in 1..=i {
                s += j as f64 * aa[j] * bb[i - j];
            }
            bb[i] = s / i as f64;
        }
        let e0 = (a0 - len * rg.sqrt()).exp();
        let mut m = [
            [1.0 - e0, bb[1], bb[2], -bb[3]],
            [bb[1], bb[2], bb[3], -bb[4]],
            [bb[2], bb[3], bb[4], -bb[5]],
        ];
        if !gauss(&mut m, 1.0e-28) {
            return false;
        }
        let mut ep3 = m[0][3];
        let mut ep2 = m[1][3];
        let mut ep1 = m[2][3];
        let mut eq1 = ep1 + bb[1];
        let mut eq2 = bb[1] * ep1 + ep2 + bb[2];
        let mut eq3 = ep3 * e0;
        ep3 /= tau * tau * tau;
        ep2 /= tau * tau;
        ep1 /= tau;
        eq3 /= tau * tau * tau;
        eq2 /= tau * tau;
        eq1 /= tau;
        let (ex1, ex2, ex3, img) = exp_find_roots(ep1, ep2, ep3);
        fit.if_img = img;
        let ce = |x: f64| eval2(eq1 - ep1, eq2 - ep2, eq3 - ep3, x) / eval2(3.0, 2.0 * ep1, ep2, x);
        let ec1 = ce(ex1);
        let (ec2, ec3) = if img {
            get_c(eq1 - ep1, eq2 - ep2, eq3 - ep3, ep1, ep2, ex2, ex3)
        } else {
            (ce(ex2), ce(ex3))
        };
        self.taul = tau * len;
        self.h2_aten = (-a0).exp();
        st.h2[0].c = ec1;
        st.h2[1].c = ec2;
        st.h2[2].c = ec3;
        st.h2[0].x = ex1;
        st.h2[1].x = ex2;
        st.h2[2].x = ex3;
        true
    }

    fn get_h3(&mut self, st: &mut State) {
        self.h3_aten = self.h2_aten * self.sqt_cdl;
        let (xx1, xx2, xx3) = (st.h1[0].x, st.h1[1].x, st.h1[2].x);
        let (xx4, xx5, xx6) = (st.h2[0].x, st.h2[1].x, st.h2[2].x);
        for (k, x) in [xx1, xx2, xx3, xx4, xx5, xx6].into_iter().enumerate() {
            st.h3[k].x = x;
        }
        let (cc1, cc2, cc3) = (st.h1[0].c, st.h1[1].c, st.h1[2].c);
        let (cc4, cc5, cc6) = (st.h2[0].c, st.h2[1].c, st.h2[2].c);
        if self.if_img {
            let f = |cc: f64, xx: f64| {
                cc + cc
                    * (cc4 / (xx - xx4)
                        + 2.0 * (cc5 * xx - xx6 * cc6 - xx5 * cc5)
                            / (xx * xx - 2.0 * xx5 * xx + xx5 * xx5 + xx6 * xx6))
            };
            st.h3[0].c = f(cc1, xx1);
            st.h3[1].c = f(cc2, xx2);
            st.h3[2].c = f(cc3, xx3);
            st.h3[3].c = cc4 + cc4 * (cc1 / (xx4 - xx1) + cc2 / (xx4 - xx2) + cc3 / (xx4 - xx3));
            let (mut r4, mut i5) = (cc5, cc6);
            for (cc, xx) in [(cc1, xx1), (cc2, xx2), (cc3, xx3)] {
                let (r, i) = div_c(cc5, cc6, xx5 - xx, xx6);
                r4 += r * cc;
                i5 += i * cc;
            }
            st.h3[4].c = r4;
            st.h3[5].c = i5;
        } else {
            let f = |cc: f64, xx: f64| {
                cc + cc * (cc4 / (xx - xx4) + cc5 / (xx - xx5) + cc6 / (xx - xx6))
            };
            st.h3[0].c = f(cc1, xx1);
            st.h3[1].c = f(cc2, xx2);
            st.h3[2].c = f(cc3, xx3);
            let g = |cc: f64, xx: f64| {
                cc + cc * (cc1 / (xx - xx1) + cc2 / (xx - xx2) + cc3 / (xx - xx3))
            };
            st.h3[3].c = g(cc4, xx4);
            st.h3[4].c = g(cc5, xx5);
            st.h3[5].c = g(cc6, xx6);
        }
    }

    /// Record the port values of an accepted time point.
    pub fn accept(&mut self, v1: f64, v2: f64, i1: f64, i2: f64) {
        self.accepted = Some((v1, v2, i1, i2));
    }

    fn at(&self, abs: usize) -> &Vi {
        &self.vi[abs - self.base]
    }

    fn last_abs(&self) -> usize {
        self.base + self.vi.len() - 1
    }

    /// One transient load at `time` (s) with step `h` (s); `x0` are the port
    /// values (v1, v2, i1, i2) of the present iterate (used once, for the
    /// initial state).
    pub fn load(&mut self, t_now: f64, h: f64, x0: (f64, f64, f64, f64)) -> Stamp {
        let h1 = 0.5 * h;
        // whole picoseconds, truncated with a guard against round-off just
        // below an integer (as for CPL, re/docs/spec/answers.md)
        let ps = |t: f64| (t * 1e12 + 1e-6).floor() as i64;
        let time2 = ps(t_now);
        let mut time = ps(t_now - h);

        // first loop of TXLload: commit the last accepted point
        if self.dc_given {
            let tail = *self.vi.back().unwrap();
            if time < tail.time {
                time = tail.time;
            }
            let before = tail.time;
            if time > tail.time {
                // copy_tx(tx, tx2)
                self.commit();
                let (v1, v2, i1, i2) = self.accepted.unwrap_or(x0);
                self.vi.push_back(Vi {
                    time,
                    v_i: v1,
                    v_o: v2,
                    i_i: i1,
                    i_o: i2,
                });
                let delta = (time - before) as f64;
                let last = *self.vi.back().unwrap();
                self.in_dv = (last.v_i - tail.v_i) / delta;
                self.in_v = last.v_i;
                self.out_dv = (last.v_o - tail.v_o) / delta;
                self.out_v = last.v_o;
                if !self.lsl {
                    self.update_cnv(delta);
                    if self.tx.ext {
                        self.update_delayed_cnv(delta);
                    }
                }
            }
        } else {
            // dc setup
            let (v1, v2, i1, i2) = x0;
            self.dc1 = v1;
            self.dc2 = v2;
            self.in_v = v1;
            self.out_v = v2;
            self.dc_given = true;
            self.vi.clear();
            self.base = 0;
            self.vi.push_back(Vi {
                time: 0,
                v_i: v1,
                v_o: v2,
                i_i: i1,
                i_o: i2,
            });
            for t in &mut self.tx.h1 {
                t.cnv_i = -v1 * t.c / t.x;
                t.cnv_o = -v2 * t.c / t.x;
            }
            for t in &mut self.tx.h2 {
                t.cnv_i = 0.0;
                t.cnv_o = 0.0;
            }
            for t in &mut self.tx.h3 {
                t.cnv_i = -v1 * t.c / t.x;
                t.cnv_o = -v2 * t.c / t.x;
            }
            self.tx.head = 0;
            self.tx2.head = 0;
        }

        // second loop
        let y0 = self.sqt_cdl + h1 * self.h1c;
        // copy_tx(tx2, tx)
        self.tx2 = self.tx.clone();
        let (ext, ff, gg) = self.right_consts(time, time2, h, h1);
        let (mut f3, mut f2) = (0.0, 0.0);
        if ext {
            let ratio = self.ratio0;
            if self.lsl {
                f3 = ratio * self.h3_aten;
                f2 = ratio * self.h2_aten;
            } else {
                self.tx.ext = true;
                self.tx.ratio = ratio;
                if ratio > 0.0 {
                    let s3: f64 = self.tx.h3.iter().map(|t| t.c).sum();
                    let s2: f64 = self.tx.h2.iter().map(|t| t.c).sum();
                    f3 = ratio * (h1 * s3 + self.h3_aten);
                    f2 = ratio * (h1 * s2 + self.h2_aten);
                }
            }
        } else {
            self.tx.ext = false;
        }
        Stamp { y0, f3, f2, ff, gg }
    }

    /// `copy_tx(tx, tx2)`: the trial state of the accepted point becomes the
    /// committed one; history before its head is dropped.
    fn commit(&mut self) {
        let head = self.tx2.head;
        self.tx = self.tx2.clone();
        while self.base < head && self.vi.len() > 1 {
            self.vi.pop_front();
            self.base += 1;
        }
        self.tx.head = self.tx.head.max(self.base);
    }

    fn update_cnv(&mut self, h: f64) {
        let ai = self.in_v;
        let ao = self.out_v;
        let mut bi = self.in_dv;
        let mut bo = self.out_dv;
        for i in 0..3 {
            let e = self.tx.h1e[i];
            let tm = &mut self.tx.h1[i];
            let t = tm.c / tm.x;
            bi *= t;
            bo *= t;
            tm.cnv_i = (tm.cnv_i - bi * h) * e + (e - 1.0) * (ai * t + 1.0e12 * bi / tm.x);
            tm.cnv_o = (tm.cnv_o - bo * h) * e + (e - 1.0) * (ao * t + 1.0e12 * bo / tm.x);
        }
    }

    fn update_delayed_cnv(&mut self, h: f64) {
        let h = h * 0.5e-12;
        let ratio1 = self.tx.ratio;
        let vi = *self.vi.back().unwrap();
        if ratio1 > 0.0 {
            let f = h * ratio1 * vi.v_i;
            for t in &mut self.tx.h3 {
                t.cnv_i += f * t.c;
            }
            let f = h * ratio1 * vi.v_o;
            for t in &mut self.tx.h3 {
                t.cnv_o += f * t.c;
            }
            let f = h * ratio1 * vi.i_i;
            for t in &mut self.tx.h2 {
                t.cnv_i += f * t.c;
            }
            let f = h * ratio1 * vi.i_o;
            for t in &mut self.tx.h2 {
                t.cnv_o += f * t.c;
            }
        }
    }

    /// Delayed port values at `t1 - tau` and `t2 - tau` (get_pvs_vi_txl);
    /// returns (ext, [v1_i, v2_i, i1_i, i2_i, v1_o, v2_o, i1_o, i2_o]).
    fn get_pvs(&mut self, t1: i64, t2: i64) -> (bool, [f64; 8]) {
        let ta = t1 as f64 - self.taul;
        let tb = t2 as f64 - self.taul;
        let mut out = [0.0; 8];
        if tb <= 0.0 {
            out[0] = self.dc1;
            out[1] = self.dc1;
            out[4] = self.dc2;
            out[5] = self.dc2;
            return (false, out);
        }
        let head = self.tx2.head.max(self.base);
        let mut vi1 = head;
        let mut vi;
        if ta <= 0.0 {
            out[0] = self.dc1;
            out[4] = self.dc2;
            vi = Some(vi1 + 1);
        } else {
            vi = Some(vi1 + 1);
            while let Some(k) = vi {
                if k > self.last_abs() || self.at(k).time as f64 >= ta {
                    break;
                }
                vi1 = k;
                vi = Some(k + 1);
            }
            let k = vi.unwrap().min(self.last_abs());
            let (p0, p1) = (*self.at(vi1), *self.at(k));
            let f = if p1.time != p0.time {
                (ta - p0.time as f64) / (p1.time - p0.time) as f64
            } else {
                0.0
            };
            out[0] = p0.v_i + f * (p1.v_i - p0.v_i);
            out[4] = p0.v_o + f * (p1.v_o - p0.v_o);
            out[2] = p0.i_i + f * (p1.i_i - p0.i_i);
            out[6] = p0.i_o + f * (p1.i_o - p0.i_o);
            self.tx2.head = vi1;
        }
        let ext;
        if tb > t1 as f64 {
            ext = true;
            let f = (tb - t1 as f64) / (t2 - t1) as f64;
            self.ratio0 = f;
            // the record at t1 (the tail)
            let mut k = vi.unwrap_or(vi1).min(self.last_abs());
            while k < self.last_abs() && self.at(k).time != t1 {
                k += 1;
            }
            let p = *self.at(k);
            let f = 1.0 - f;
            out[1] = p.v_i * f;
            out[5] = p.v_o * f;
            out[3] = p.i_i * f;
            out[7] = p.i_o * f;
        } else {
            ext = false;
            let mut k = vi.unwrap().min(self.last_abs());
            let mut k1 = if ta <= 0.0 { head } else { vi1 };
            while k < self.last_abs() && (self.at(k).time as f64) < tb {
                k1 = k;
                k += 1;
            }
            let (p0, p1) = (*self.at(k1), *self.at(k));
            let f = if p1.time != p0.time {
                (tb - p0.time as f64) / (p1.time - p0.time) as f64
            } else {
                0.0
            };
            out[1] = p0.v_i + f * (p1.v_i - p0.v_i);
            out[5] = p0.v_o + f * (p1.v_o - p0.v_o);
            out[3] = p0.i_i + f * (p1.i_i - p0.i_i);
            out[7] = p0.i_o + f * (p1.i_o - p0.i_o);
        }
        (ext, out)
    }

    fn right_consts(&mut self, t: i64, time: i64, h: f64, h1: f64) -> (bool, f64, f64) {
        let mut ff = 0.0;
        let mut gg = 0.0;
        if !self.lsl {
            let mut ff1 = 0.0;
            for i in 0..3 {
                let e = (self.tx2.h1[i].x * h).exp();
                self.tx2.h1e[i] = e;
                ff1 -= self.tx2.h1[i].c * e;
                ff -= self.tx2.h1[i].cnv_i * e;
                gg -= self.tx2.h1[i].cnv_o * e;
            }
            ff += ff1 * h1 * self.in_v;
            gg += ff1 * h1 * self.out_v;
        }
        let (ext, p) = self.get_pvs(t, time);
        let [v1_i, v2_i, i1_i, i2_i, v1_o, v2_o, i1_o, i2_o] = p;
        if self.lsl {
            ff = self.h3_aten * v2_o + self.h2_aten * i2_o;
            gg = self.h3_aten * v2_i + self.h2_aten * i2_i;
            return (ext, ff, gg);
        }
        let tx = &mut self.tx2;
        if self.if_img {
            for tm in tx.h3.iter_mut().take(4) {
                let e = (tm.x * h).exp();
                tm.cnv_i = tm.cnv_i * e + h1 * tm.c * (v1_i * e + v2_i);
                tm.cnv_o = tm.cnv_o * e + h1 * tm.c * (v1_o * e + v2_o);
            }
            let (er, ei) = exp_c(tx.h3[4].x, tx.h3[5].x, h);
            let a2 = h1 * tx.h3[4].c;
            let b2 = h1 * tx.h3[5].c;
            let (a, b) = mult_c(tx.h3[4].cnv_i, tx.h3[5].cnv_i, er, ei);
            let (a1, b1) = mult_c(a2, b2, v1_i * er + v2_i, v1_i * ei);
            tx.h3[4].cnv_i = a + a1;
            tx.h3[5].cnv_i = b + b1;
            let (a, b) = mult_c(tx.h3[4].cnv_o, tx.h3[5].cnv_o, er, ei);
            let (a1, b1) = mult_c(a2, b2, v1_o * er + v2_o, v1_o * ei);
            tx.h3[4].cnv_o = a + a1;
            tx.h3[5].cnv_o = b + b1;
            ff += self.h3_aten * v2_o;
            gg += self.h3_aten * v2_i;
            for tm in tx.h3.iter().take(5) {
                ff += tm.cnv_o;
                gg += tm.cnv_i;
            }
            ff += tx.h3[4].cnv_o;
            gg += tx.h3[4].cnv_i;
            {
                let tm = &mut tx.h2[0];
                let e = (tm.x * h).exp();
                tm.cnv_i = tm.cnv_i * e + h1 * tm.c * (i1_i * e + i2_i);
                tm.cnv_o = tm.cnv_o * e + h1 * tm.c * (i1_o * e + i2_o);
            }
            let (er, ei) = exp_c(tx.h2[1].x, tx.h2[2].x, h);
            let a2 = h1 * tx.h2[1].c;
            let b2 = h1 * tx.h2[2].c;
            let (a, b) = mult_c(tx.h2[1].cnv_i, tx.h2[2].cnv_i, er, ei);
            let (a1, b1) = mult_c(a2, b2, i1_i * er + i2_i, i1_i * ei);
            tx.h2[1].cnv_i = a + a1;
            tx.h2[2].cnv_i = b + b1;
            let (a, b) = mult_c(tx.h2[1].cnv_o, tx.h2[2].cnv_o, er, ei);
            let (a1, b1) = mult_c(a2, b2, i1_o * er + i2_o, i1_o * ei);
            tx.h2[1].cnv_o = a + a1;
            tx.h2[2].cnv_o = b + b1;
            ff += self.h2_aten * i2_o + tx.h2[0].cnv_o + 2.0 * tx.h2[1].cnv_o;
            gg += self.h2_aten * i2_i + tx.h2[0].cnv_i + 2.0 * tx.h2[1].cnv_i;
        } else {
            for tm in tx.h3.iter_mut() {
                let e = (tm.x * h).exp();
                tm.cnv_i = tm.cnv_i * e + h1 * tm.c * (v1_i * e + v2_i);
                tm.cnv_o = tm.cnv_o * e + h1 * tm.c * (v1_o * e + v2_o);
            }
            ff += self.h3_aten * v2_o;
            gg += self.h3_aten * v2_i;
            for tm in &tx.h3 {
                ff += tm.cnv_o;
                gg += tm.cnv_i;
            }
            for tm in tx.h2.iter_mut() {
                let e = (tm.x * h).exp();
                tm.cnv_i = tm.cnv_i * e + h1 * tm.c * (i1_i * e + i2_i);
                tm.cnv_o = tm.cnv_o * e + h1 * tm.c * (i1_o * e + i2_o);
            }
            ff += self.h2_aten * i2_o;
            gg += self.h2_aten * i2_i;
            for tm in &tx.h2 {
                ff += tm.cnv_o;
                gg += tm.cnv_i;
            }
        }
        (ext, ff, gg)
    }
}

fn eval2(a: f64, b: f64, c: f64, x: f64) -> f64 {
    a * x * x + b * x + c
}

fn div_c(ar: f64, ai: f64, br: f64, bi: f64) -> (f64, f64) {
    let d = br * br + bi * bi;
    ((ar * br + ai * bi) / d, (-ar * bi + ai * br) / d)
}

fn exp_c(ar: f64, ai: f64, h: f64) -> (f64, f64) {
    let e = (ar * h).exp();
    (e * (ai * h).cos(), e * (ai * h).sin())
}

fn mult_c(ar: f64, ai: f64, br: f64, bi: f64) -> (f64, f64) {
    (ar * br - ai * bi, ar * bi + ai * br)
}

/// Maclaurin coefficients of `sqrt((1+a z)/(1+b z))`.
fn mac(a: f64, b: f64) -> (f64, f64, f64, f64, f64) {
    let y1 = 0.5 * (a - b);
    let k = 0.5 * (3.0 * b * b - 2.0 * a * b - a * a);
    let y2 = k * y1 / (a - b);
    let y3 = ((3.0 * b * b + a * a) * y1 * y1 + k * y2) / (a - b);
    let y4 = ((3.0 * b * b - 3.0 * a * a) * y1 * y1 * y1
        + (9.0 * b * b + 3.0 * a * a) * y1 * y2
        + k * y3)
        / (a - b);
    let y5 = (12.0 * a * a * y1 * y1 * y1 * y1
        + y1 * y1 * y2 * (18.0 * b * b - 18.0 * a * a)
        + (9.0 * b * b + 3.0 * a * a) * (y2 * y2 + y1 * y3)
        + (3.0 * b * b + a * a) * y1 * y3
        + k * y4)
        / (a - b);
    (y1, y2 / 2.0, y3 / 6.0, y4 / 24.0, y5 / 120.0)
}

/// Gauss-Jordan elimination with partial pivoting on a 3x4 system; false
/// if no pivot reaches `eps`.
fn gauss(a: &mut [[f64; 4]; 3], eps: f64) -> bool {
    let dim = 3;
    for i in 0..dim {
        let mut imax = i;
        let mut max = a[i][i].abs();
        for (j, row) in a.iter().enumerate().skip(i + 1) {
            if row[i].abs() > max {
                imax = j;
                max = row[i].abs();
            }
        }
        if max < eps {
            return false;
        }
        if imax != i {
            a.swap(i, imax);
        }
        let f = 1.0 / a[i][i];
        a[i][i] = 1.0;
        for j in i + 1..=dim {
            a[i][j] *= f;
        }
        for j in 0..dim {
            if i == j {
                continue;
            }
            let f = a[j][i];
            a[j][i] = 0.0;
            for k in i + 1..=dim {
                a[j][k] -= f * a[i][k];
            }
        }
    }
    true
}

fn root3(a1: f64, a2: f64, a3: f64, x: f64) -> f64 {
    let t1 = x * x * x + a1 * x * x + a2 * x + a3;
    let t2 = 3.0 * x * x + 2.0 * a1 * x + a2;
    x - t1 / t2
}

/// One real root of `x^3 + a1 x^2 + a2 x + a3` (closed form, polished).
fn cubic_root(a1: f64, a2: f64, a3: f64) -> f64 {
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
    x
}

/// Roots of the characteristic-admittance denominator (all real).
fn find_roots(a1: f64, a2: f64, a3: f64) -> (f64, f64, f64) {
    let x = cubic_root(a1, a2, a3);
    let (a1, a2) = (a1 + x, -a3 / x);
    let t = a1 * a1 - 4.0 * a2;
    let t = (t.max(0.0) * 1.0e-18).sqrt() * 1.0e9;
    let x2 = if a1 >= 0.0 {
        -0.5 * (a1 + t)
    } else {
        -0.5 * (a1 - t)
    };
    (x, x2, a2 / x2)
}

/// Roots of the propagation-function denominator; `true` if two of them
/// are complex (returned as real part, imaginary part).
fn exp_find_roots(a1: f64, a2: f64, a3: f64) -> (f64, f64, f64, bool) {
    let x = cubic_root(a1, a2, a3);
    let (a1, a2) = (a1 + x, -a3 / x);
    let t = a1 * a1 - 4.0 * a2;
    if t < 0.0 {
        (x, -0.5 * a1, 0.5 * (-t).sqrt(), true)
    } else {
        let t = (t * 1.0e-16).sqrt() * 1.0e8;
        let x2 = if a1 >= 0.0 {
            -0.5 * (a1 + t)
        } else {
            -0.5 * (a1 - t)
        };
        (x, x2, a2 / x2, false)
    }
}

fn get_c(eq1: f64, eq2: f64, eq3: f64, ep1: f64, ep2: f64, a: f64, b: f64) -> (f64, f64) {
    let u = 3.0 * (a * a - b * b) + 2.0 * ep1 * a + ep2;
    let v = 6.0 * a * b + 2.0 * ep1 * b;
    let d = u * u + v * v;
    let w = eq1 * (a * a - b * b) + eq2 * a + eq3;
    let z = 2.0 * eq1 * a * b + eq2 * b;
    let ci = (-w * v + z * u) / d;
    let cr = (u * w + v * z) / d;
    (cr, ci)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pade_fit_is_finite() {
        let k = Ktxl::new(12.45, 8.972e-9, 0.0, 0.468e-12, 16.0).unwrap();
        assert!(!k.lsl);
        assert!((k.delay() - (8.972e-9f64 * 0.468e-12).sqrt() * 16.0).abs() < 1e-18);
        for t in k.tx.h1.iter().chain(&k.tx.h2).chain(&k.tx.h3) {
            assert!(t.c.is_finite() && t.x.is_finite() && t.x < 0.0, "{t:?}");
        }
    }

    #[test]
    fn pivot_failure_is_an_error() {
        // oracle: R=5 L=250n G=2m C=100p length=0.3 -> "TXL: can not choose
        // a pivot"; G=0.2m runs
        let e = Ktxl::new(5.0, 250e-9, 2e-3, 100e-12, 0.3).unwrap_err();
        assert_eq!(e, "TXL: can not choose a pivot");
        assert!(Ktxl::new(5.0, 250e-9, 0.2e-3, 100e-12, 0.3).is_ok());
    }

    #[test]
    fn low_loss_line_is_lossless() {
        let k = Ktxl::new(0.1, 1e-6, 0.0, 1e-10, 1.0).unwrap();
        assert!(k.lsl);
        assert!((k.h3_aten - 0.01).abs() < 1e-12);
    }
}
