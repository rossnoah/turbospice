//! Laplace-domain controlled sources: `E n+ n- nc+ nc- Laplace=<H(s)>` and
//! the same for `G`.
//!
//! * `.ac`: exact — `H(jw)` is evaluated from the expression in complex
//!   arithmetic, so any expression (delays, square roots, ...) works.
//! * DC / OP: `H(0)`.
//! * `.tran`: `H(s)` is reduced symbolically to `exp(-sT)·N(s)/D(s)` (sums,
//!   products, quotients and integer powers of polynomials in `s`, plus
//!   `exp(-s·T)` delay factors). The proper rational part is realized as a
//!   frequency-scaled controllable-canonical state-space model whose states
//!   are extra MNA unknowns integrated by the circuit's own integrator; the
//!   delay is applied to the controlling voltage from its stored history.
//!   Other expressions (`sqrt(s)`, ...) use an impulse response computed
//!   like LTspice's (help text): the frequency response is sampled at
//!   k/window, k < nfft/2, and inverse-FFT'd; the output is the convolution
//!   of the response with the controlling-voltage history (the voltage
//!   before t=0 is its operating-point value), done exactly for the
//!   piecewise-linear input. The window is where the step response settles
//!   (searched up to 4·Tstop, never shorter than `window=`); the time step
//!   is limited to window/nfft like LTspice's.

use num_complex::Complex64;
use tspice_expr::{BinaryOp, Expr, UnaryOp};
use tspice_netlist::circuit::{Element, ElementKind};
use tspice_wave::dataset::VarKind;

use super::DeviceGroup;
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, OutVar, States, TruncCtx, UnknownAlloc, dev_display,
};

// ------------------------------------------------------------ complex eval

/// Evaluate a Laplace expression at complex frequency `s`.
pub fn eval_c(e: &Expr, s: Complex64) -> Result<Complex64, String> {
    let c = |v: f64| Complex64::new(v, 0.0);
    Ok(match e {
        Expr::Num(v) => c(*v),
        Expr::Ident(n) => match n.as_str() {
            "s" => s,
            "pi" => c(std::f64::consts::PI),
            "e" => c(std::f64::consts::E),
            other => return Err(format!("unknown name '{other}' in Laplace expression")),
        },
        Expr::Unary(op, a) => {
            let a = eval_c(a, s)?;
            match op {
                UnaryOp::Neg => -a,
                UnaryOp::Plus => a,
                UnaryOp::Not => return Err("'!' in Laplace expression".into()),
            }
        }
        Expr::Binary(op, a, b) => {
            let (x, y) = (eval_c(a, s)?, eval_c(b, s)?);
            match op {
                BinaryOp::Add => x + y,
                BinaryOp::Sub => x - y,
                BinaryOp::Mul => x * y,
                BinaryOp::Div => x / y,
                BinaryOp::Pow | BinaryOp::Xor => {
                    if y.im == 0.0 && y.re.fract() == 0.0 && y.re.abs() < 64.0 {
                        x.powi(y.re as i32)
                    } else {
                        x.powc(y)
                    }
                }
                _ => return Err("comparison/logic operator in Laplace expression".into()),
            }
        }
        Expr::Call(name, args) => {
            let v: Vec<Complex64> = args
                .iter()
                .map(|a| eval_c(a, s))
                .collect::<Result<_, _>>()?;
            let a0 = *v.first().ok_or("function without arguments")?;
            match name.to_ascii_lowercase().as_str() {
                "exp" => a0.exp(),
                "sqrt" => a0.sqrt(),
                "ln" | "log" => a0.ln(),
                "log10" => a0.ln() / std::f64::consts::LN_10,
                "sin" => a0.sin(),
                "cos" => a0.cos(),
                "tan" => a0.tan(),
                "sinh" => a0.sinh(),
                "cosh" => a0.cosh(),
                "tanh" => a0.tanh(),
                "abs" => c(a0.norm()),
                "pow" | "pwr" => {
                    let b = *v.get(1).ok_or("pow() needs 2 arguments")?;
                    a0.powc(b)
                }
                other => return Err(format!("function {other}() in Laplace expression")),
            }
        }
        _ => return Err("unsupported term in Laplace expression".into()),
    })
}

// ------------------------------------------------------------ rational form

/// Polynomial in s, ascending coefficients.
type Poly = Vec<f64>;

fn pmul(a: &Poly, b: &Poly) -> Poly {
    let mut r = vec![0.0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] += x * y;
        }
    }
    r
}

fn padd(a: &Poly, b: &Poly, sb: f64) -> Poly {
    let mut r = vec![0.0; a.len().max(b.len())];
    for (i, x) in a.iter().enumerate() {
        r[i] += x;
    }
    for (i, y) in b.iter().enumerate() {
        r[i] += sb * y;
    }
    r
}

fn trim(mut p: Poly) -> Poly {
    let scale = p.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    while p.len() > 1 && p[p.len() - 1].abs() <= scale * 1e-300 {
        p.pop();
    }
    p
}

/// `exp(-s*T) * N(s) / D(s)`.
#[derive(Debug, Clone)]
struct Rational {
    n: Poly,
    d: Poly,
    delay: f64,
}

fn rational(e: &Expr) -> Option<Rational> {
    let num = |v: f64| Rational {
        n: vec![v],
        d: vec![1.0],
        delay: 0.0,
    };
    Some(match e {
        Expr::Num(v) => num(*v),
        Expr::Ident(n) if n == "s" => Rational {
            n: vec![0.0, 1.0],
            d: vec![1.0],
            delay: 0.0,
        },
        Expr::Ident(n) if n == "pi" => num(std::f64::consts::PI),
        Expr::Unary(UnaryOp::Neg, a) => {
            let mut r = rational(a)?;
            r.n.iter_mut().for_each(|v| *v = -*v);
            r
        }
        Expr::Unary(UnaryOp::Plus, a) => rational(a)?,
        Expr::Binary(op, a, b) => {
            let (x, y) = (rational(a)?, rational(b)?);
            match op {
                BinaryOp::Add | BinaryOp::Sub => {
                    if (x.delay - y.delay).abs() > 0.0 {
                        return None;
                    }
                    let sg = if *op == BinaryOp::Add { 1.0 } else { -1.0 };
                    Rational {
                        n: trim(padd(&pmul(&x.n, &y.d), &pmul(&y.n, &x.d), sg)),
                        d: trim(pmul(&x.d, &y.d)),
                        delay: x.delay,
                    }
                }
                BinaryOp::Mul => Rational {
                    n: trim(pmul(&x.n, &y.n)),
                    d: trim(pmul(&x.d, &y.d)),
                    delay: x.delay + y.delay,
                },
                BinaryOp::Div => Rational {
                    n: trim(pmul(&x.n, &y.d)),
                    d: trim(pmul(&x.d, &y.n)),
                    delay: x.delay - y.delay,
                },
                BinaryOp::Pow | BinaryOp::Xor => {
                    // integer constant exponent only
                    if y.n.len() != 1 || y.d.len() != 1 || y.delay != 0.0 {
                        return None;
                    }
                    let p = y.n[0] / y.d[0];
                    if p.fract() != 0.0 || p.abs() > 32.0 {
                        return None;
                    }
                    let k = p.abs() as usize;
                    let (mut n, mut d) = (vec![1.0], vec![1.0]);
                    for _ in 0..k {
                        n = pmul(&n, &x.n);
                        d = pmul(&d, &x.d);
                    }
                    if p < 0.0 {
                        std::mem::swap(&mut n, &mut d);
                    }
                    Rational {
                        n: trim(n),
                        d: trim(d),
                        delay: x.delay * p,
                    }
                }
                _ => return None,
            }
        }
        Expr::Call(name, args) if name.eq_ignore_ascii_case("exp") && args.len() == 1 => {
            let a = rational(&args[0])?;
            // exp(c - T*s) with a polynomial argument of degree <= 1
            if a.d.len() != 1 || a.n.len() > 2 || a.delay != 0.0 {
                return None;
            }
            let c0 = a.n[0] / a.d[0];
            let c1 = a.n.get(1).copied().unwrap_or(0.0) / a.d[0];
            if c1 > 0.0 {
                return None; // a prediction, exp(+sT)
            }
            Rational {
                n: vec![c0.exp()],
                d: vec![1.0],
                delay: -c1,
            }
        }
        _ => return None,
    })
}

/// State-space realization of a proper rational part.
#[derive(Debug, Clone, Default)]
struct StateSpace {
    /// Frequency scale: d/dt = w0 d/dtau.
    w0: f64,
    /// Monic scaled denominator coefficients d̂_0..d̂_{n-1}.
    dh: Vec<f64>,
    /// Scaled output coefficients ĉ_0..ĉ_{n-1}.
    ch: Vec<f64>,
    /// Direct feed-through.
    dd: f64,
}

fn realize(r: &Rational) -> Result<StateSpace, String> {
    let d = trim(r.d.clone());
    let mut nn = trim(r.n.clone());
    let n = d.len() - 1;
    if nn.len() - 1 > n {
        return Err("improper Laplace transfer function (numerator degree > denominator)".into());
    }
    let lead = d[n];
    if lead == 0.0 {
        return Err("zero Laplace denominator".into());
    }
    let dm: Vec<f64> = d.iter().map(|v| v / lead).collect();
    nn.resize(n + 1, 0.0);
    let nm: Vec<f64> = nn.iter().map(|v| v / lead).collect();
    let dd = nm[n];
    if n == 0 {
        return Ok(StateSpace {
            w0: 1.0,
            dh: vec![],
            ch: vec![],
            dd,
        });
    }
    // remainder Ñ = N - dd*D (degree < n)
    let rem: Vec<f64> = (0..n).map(|i| nm[i] - dd * dm[i]).collect();
    // frequency scale from the lowest non-zero denominator coefficient
    let k = (0..n).find(|&i| dm[i] != 0.0).unwrap_or(n);
    let w0 = if k < n {
        dm[k].abs().powf(1.0 / (n - k) as f64)
    } else {
        1.0
    };
    let w0 = if w0.is_finite() && w0 > 0.0 { w0 } else { 1.0 };
    let dh = (0..n).map(|i| dm[i] / w0.powi((n - i) as i32)).collect();
    let ch = (0..n).map(|i| rem[i] / w0.powi((n - i) as i32)).collect();
    Ok(StateSpace { w0, dh, ch, dd })
}

/// Window over which the impulse response settles: the step response is
/// computed over `tmax` and the window is twice the time after which it
/// stays within 1e-6 (relative) of its final value.
fn settle_window(h: &dyn Fn(f64) -> Complex64, tmax: f64) -> f64 {
    let f = Fir::build(h, tmax, FIR_N, tmax);
    let fin = *f.s.last().unwrap_or(&0.0);
    let scale = f.s.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-300);
    let k =
        f.s.iter()
            .rposition(|v| (v - fin).abs() > 1e-6 * scale)
            .unwrap_or(0);
    let t = (k + 1) as f64 * f.dt;
    (2.0 * t).clamp(tmax * 1e-6, tmax)
}

/// FFT size for a window `tw`: Nyquist-sample the band where |H - H(∞)| is
/// above 1e-3 of its peak, between 2^10 and 2^17 points. (Oracle: for
/// Educational/HalfSlope.asc LTspice chose nfft=16384 for a ~29 µs window,
/// which this rule reproduces.)
fn auto_nfft(h: &dyn Fn(f64) -> Complex64, tw: f64) -> usize {
    let hinf = h(1e15);
    let mut peak = 0.0f64;
    let mut pts = Vec::new();
    let mut f = 0.1 / tw;
    while f < 1e13 {
        let v = (h(f) - hinf).norm();
        if v.is_finite() {
            peak = peak.max(v);
            pts.push((f, v));
        }
        f *= 1.25;
    }
    let fbw = pts
        .iter()
        .rev()
        .find(|(_, v)| *v > 1e-3 * peak)
        .map(|p| p.0)
        .unwrap_or(1.0 / tw);
    let n = (2.0 * fbw * tw).ceil().max(1024.0).min((1u64 << 17) as f64) as usize;
    n.next_power_of_two().min(1 << 17)
}

// ------------------------------------------------------------------ device

#[derive(Debug, Clone)]
struct Lap {
    name: String,
    is_e: bool,
    a: usize,
    b: usize,
    cp: usize,
    cn: usize,
    expr: Expr,
    /// None when the expression has no rational form (AC only).
    tran: Result<(StateSpace, f64), String>,
    /// DC gain H(0).
    h0: f64,
    br: usize,
    /// First state unknown.
    x0: usize,
    st: usize,
    // handles
    hkcl: [usize; 4],
    hu: [usize; 2],
    hx: Vec<usize>,
    hrows: Vec<[usize; 3]>,
    hn_u: [usize; 2],
    hout: Vec<[usize; 2]>,
    /// Controlling-voltage history for the delay: (t, u).
    hist: Vec<(f64, f64)>,
    last_y: f64,
    /// Impulse response for non-rational expressions (built per .tran).
    fir: Option<Fir>,
    window: Option<f64>,
    nfft: Option<usize>,
    /// FIR linearization at the last load: y = g_u*u + y_c.
    fir_g: f64,
    fir_c: f64,
}

/// Impulse-response model of a non-rational transfer function.
///
/// The response is obtained by inverse FFT of `H(j2πk/window)` on a fine
/// grid and integrated twice: `S` (step response) and `R` (ramp response).
/// The controlling voltage is piecewise linear between accepted time points
/// (and its operating-point value before t = 0), so the convolution is
/// exact for that input: `y = D·u + (H0−D)·u0 + Σ k_i·[R(t−t_i) − R(t−t_{i+1})]`
/// over the input segments with slopes `k_i`; segments older than the
/// window contribute `S(T)·Δu`.
#[derive(Debug, Clone)]
struct Fir {
    /// Grid step of `s`/`r`.
    dt: f64,
    /// Step response S(m·dt) of H − D (S(0) holds the band-limiting mass at t ≤ 0).
    s: Vec<f64>,
    /// Ramp response R(m·dt) = ∫ S.
    r: Vec<f64>,
    /// Direct feed-through D = H(∞).
    d: f64,
    /// DC gain H(0).
    h0: f64,
    /// Suggested maximum time step.
    hmax: f64,
    /// Operating-point controlling voltage.
    u0: f64,
    /// Accepted (t, u) history (t ascending).
    hist: Vec<(f64, f64)>,
    /// Last evaluation: (t, history length, g, constant).
    cache: Option<(f64, usize, f64, f64)>,
}

const FIR_N: usize = 1 << 17;

impl Fir {
    /// Build from `h(f)` = H(j2πf) for a window `tw` and FFT size `n`.
    fn build(h: &dyn Fn(f64) -> Complex64, tw: f64, n: usize, hmax: f64) -> Fir {
        let fin = |z: Complex64| {
            if z.re.is_finite() && z.im.is_finite() {
                z
            } else {
                Complex64::new(0.0, 0.0)
            }
        };
        // direct feed-through: the response at a very high frequency when it
        // has settled there (not for delays, whose response keeps turning)
        let (a, b) = (fin(h(1e15)), fin(h(3e15)));
        let d = if (a - b).norm() <= 1e-9 * a.norm().max(1e-300) {
            a.re
        } else {
            0.0
        };
        let h0 = {
            let z = fin(h(0.0));
            if z.norm() > 0.0 {
                z.re
            } else {
                fin(h(1e-3 / tw)).re
            }
        };
        let half = n / 2;
        let mut spec = vec![Complex64::new(0.0, 0.0); n];
        let taper_from = (half as f64 * 0.875) as usize;
        for k in 0..=half {
            let mut v = if k == 0 {
                Complex64::new(h0 - d, 0.0)
            } else {
                fin(h(k as f64 / tw)) - d
            };
            if k > taper_from {
                // raised-cosine taper over the top of the band
                let x = (k - taper_from) as f64 / (half - taper_from).max(1) as f64;
                v *= 0.5 * (1.0 + (std::f64::consts::PI * x).cos());
            }
            if k == half {
                v = Complex64::new(v.re, 0.0);
            }
            spec[k] = v;
            if k > 0 && k < half {
                spec[n - k] = v.conj();
            }
        }
        let t = tspice_wave::fft::ifft(&spec);
        let dt = tw / n as f64;
        // re(ifft)_m = h(m·dt)·dt. Band-limiting rings slightly into t < 0
        // (the end of the array): that mass acts at t = 0.
        let tail = 16.min(n / 4);
        let neg: f64 = t[n - tail..].iter().map(|z| z.re).sum();
        let keep = n - tail;
        let mut s = Vec::with_capacity(keep + 1);
        let mut r = Vec::with_capacity(keep + 1);
        let mut acc = neg;
        let mut racc = 0.0;
        s.push(acc);
        r.push(0.0);
        for z in &t[..keep] {
            let prev = acc;
            acc += z.re;
            racc += 0.5 * (prev + acc) * dt;
            s.push(acc);
            r.push(racc);
        }
        Fir {
            dt,
            s,
            r,
            d,
            h0,
            hmax,
            u0: 0.0,
            hist: Vec::new(),
            cache: None,
        }
    }

    /// Ramp response R(τ) (linear interpolation; constant S beyond the grid).
    fn ramp(&self, tau: f64) -> f64 {
        if tau <= 0.0 {
            return 0.0;
        }
        let x = tau / self.dt;
        let i = x.floor() as usize;
        let last = self.r.len() - 1;
        if i >= last {
            return self.r[last] + self.s[last] * (tau - last as f64 * self.dt);
        }
        // R is the integral of the piecewise-linear S: quadratic in the cell
        let f = x - i as f64;
        let (s0, s1) = (self.s[i], self.s[i + 1]);
        self.r[i] + self.dt * (s0 * f + 0.5 * (s1 - s0) * f * f)
    }

    /// End of the stored response (older input segments contribute S(T)·Δu).
    fn span(&self) -> f64 {
        (self.s.len() - 1) as f64 * self.dt
    }

    fn eval(&mut self, t: f64) -> (f64, f64) {
        // the history part does not change between Newton iterations
        if let Some((ct, cn, g, c)) = self.cache
            && ct == t
            && cn == self.hist.len()
        {
            return (g, c);
        }
        let r = self.convolve(t);
        self.cache = Some((t, self.hist.len(), r.0, r.1));
        r
    }

    /// Output at time `t` as `g·u + c` in the current input `u`.
    fn convolve(&self, t: f64) -> (f64, f64) {
        let (tp, up) = self.hist.last().copied().unwrap_or((0.0, self.u0));
        let h = t - tp;
        let mut c = (self.h0 - self.d) * self.u0;
        let mut g = self.d;
        // current segment (tp, t): slope (u - up)/h
        if h > 0.0 {
            let rh = self.ramp(h) / h;
            g += rh;
            c -= rh * up;
        }
        // accepted segments, newest first
        let span = self.span();
        let mut i = self.hist.len();
        while i >= 2 {
            let (t1, u1) = self.hist[i - 1];
            let (t0, u0) = self.hist[i - 2];
            if t - t1 >= span {
                // fully decayed: the rest telescopes to S(T)·(u(t1) - u0)
                c += self.s[self.s.len() - 1] * (u1 - self.u0);
                return (g, c);
            }
            if t1 > t0 {
                let k = (u1 - u0) / (t1 - t0);
                c += k * (self.ramp(t - t0) - self.ramp(t - t1));
            }
            i -= 1;
        }
        (g, c)
    }
}

#[derive(Debug, Default)]
pub struct LaplaceGroup {
    devs: Vec<Lap>,
}

impl LaplaceGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let expr = e
            .exprs
            .get("laplace")
            .cloned()
            .ok_or_else(|| SimError::Setup(format!("{}: missing Laplace=", e.name)))?;
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!(
                "{}: Laplace= needs 4 nodes",
                e.name
            )));
        }
        let mut h0 = eval_c(&expr, Complex64::new(0.0, 0.0))
            .map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))?;
        if !h0.re.is_finite() {
            h0 = eval_c(&expr, Complex64::new(1e-9, 0.0)).unwrap_or(h0);
        }
        let tran = match rational(&expr) {
            Some(r) => realize(&r).map(|ss| (ss, r.delay)),
            None => Err("Laplace expression has no rational form".into()),
        };
        self.devs.push(Lap {
            name: e.name.clone(),
            is_e: e.kind == ElementKind::Vcvs,
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            cp: e.nodes[2] as usize,
            cn: e.nodes[3] as usize,
            expr,
            tran,
            h0: h0.re,
            br: 0,
            x0: 0,
            st: 0,
            hkcl: [0; 4],
            hu: [0; 2],
            hx: Vec::new(),
            hrows: Vec::new(),
            hn_u: [0; 2],
            hout: Vec::new(),
            hist: Vec::new(),
            last_y: 0.0,
            fir: None,
            window: super::param(e, &["window"]).filter(|w| *w > 0.0),
            nfft: super::param(e, &["nfft"])
                .filter(|n| *n >= 16.0)
                .map(|n| n as usize),
            fir_g: 0.0,
            fir_c: 0.0,
        });
        Ok(())
    }
}

impl Lap {
    fn order(&self) -> usize {
        self.tran.as_ref().map(|(ss, _)| ss.dh.len()).unwrap_or(0)
    }
    fn delay(&self) -> f64 {
        self.tran.as_ref().map(|(_, t)| *t).unwrap_or(0.0)
    }
    /// Delayed controlling voltage from the history.
    fn u_delayed(&self, t: f64) -> f64 {
        let td = t - self.delay();
        let h = &self.hist;
        if h.is_empty() {
            return 0.0;
        }
        if td <= h[0].0 {
            return h[0].1;
        }
        let k = h.partition_point(|p| p.0 <= td);
        if k >= h.len() {
            return h[h.len() - 1].1;
        }
        let (t0, u0) = h[k - 1];
        let (t1, u1) = h[k];
        if t1 <= t0 {
            u1
        } else {
            u0 + (u1 - u0) * (td - t0) / (t1 - t0)
        }
    }
}

impl DeviceGroup for LaplaceGroup {
    fn kind(&self) -> &'static str {
        "Laplace"
    }
    fn save_extra(&self) -> Vec<f64> {
        // per device: last output, history length, then (t, u) pairs
        let mut v = Vec::new();
        for d in &self.devs {
            v.push(d.last_y);
            v.push(d.hist.len() as f64);
            for h in &d.hist {
                v.extend_from_slice(&[h.0, h.1]);
            }
        }
        v
    }
    fn load_extra(&mut self, data: &[f64]) {
        let mut k = 0;
        for d in &mut self.devs {
            let (Some(&y), Some(&n)) = (data.get(k), data.get(k + 1)) else {
                return;
            };
            k += 2;
            d.last_y = y;
            d.hist.clear();
            for _ in 0..n as usize {
                let Some(r) = data.get(k..k + 2) else { return };
                d.hist.push((r[0], r[1]));
                k += 2;
            }
        }
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.is_e {
                d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
            }
            let n = d.order();
            for i in 0..n {
                let u = a.internal_node(format!("{}#x{}", d.name, i + 1));
                if i == 0 {
                    d.x0 = u;
                }
            }
            d.st = a.states(2 * n.max(1));
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let n = d.order();
            // output rows: E -> its branch row, G -> KCL rows a/b
            if d.is_e {
                d.hkcl = [
                    m.entry(d.a, d.br),
                    m.entry(d.b, d.br),
                    m.entry(d.br, d.a),
                    m.entry(d.br, d.b),
                ];
                d.hn_u = [m.entry(d.br, d.cp), m.entry(d.br, d.cn)];
                d.hout = (0..n).map(|i| [m.entry(d.br, d.x0 + i), 0]).collect();
            } else {
                let v = m.vccs(d.a, d.b, d.cp, d.cn);
                d.hkcl = v;
                d.hout = (0..n)
                    .map(|i| [m.entry(d.a, d.x0 + i), m.entry(d.b, d.x0 + i)])
                    .collect();
            }
            // state rows: [self, next (or last row: all), u]
            d.hx = (0..n).map(|i| m.entry(d.x0 + i, d.x0 + i)).collect();
            d.hrows = (0..n)
                .map(|i| {
                    let next = if i + 1 < n {
                        m.entry(d.x0 + i, d.x0 + i + 1)
                    } else {
                        0
                    };
                    [next, 0, 0]
                })
                .collect();
            if n > 0 {
                let last = d.x0 + n - 1;
                for j in 0..n {
                    // last row couples to every state
                    let h = m.entry(last, d.x0 + j);
                    d.hrows[j][1] = h;
                }
                d.hu = [m.entry(last, d.cp), m.entry(last, d.cn)];
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            if let Some(fir) = &mut d.fir {
                let u = c.x[d.cp] - c.x[d.cn];
                if !c.is_tran() {
                    // the operating point is the history before t = 0
                    fir.u0 = u;
                    fir.hist.clear();
                    fir.hist.push((0.0, u));
                    fir.cache = None;
                } else {
                    let (g, cst) = fir.eval(c.time);
                    d.fir_g = g;
                    d.fir_c = cst;
                    if d.is_e {
                        c.add(d.hkcl[0], 1.0);
                        c.add(d.hkcl[1], -1.0);
                        c.add(d.hkcl[2], 1.0);
                        c.add(d.hkcl[3], -1.0);
                        c.add(d.hn_u[0], -g);
                        c.add(d.hn_u[1], g);
                        c.rhs[d.br] += cst;
                    } else {
                        c.stamp_vccs(&d.hkcl, g);
                        c.stamp_i(d.a, d.b, cst);
                    }
                    continue;
                }
            }
            let n = d.order();
            let delayed = d.delay() > 0.0 && c.is_tran();
            let u_now = c.x[d.cp] - c.x[d.cn];
            let (ss, _) = match &d.tran {
                Ok(t) => t.clone(),
                Err(_) => {
                    // DC gain only (non-rational; .tran rejected up front)
                    (
                        StateSpace {
                            w0: 1.0,
                            dh: vec![],
                            ch: vec![],
                            dd: d.h0,
                        },
                        0.0,
                    )
                }
            };
            if delayed && d.hist.is_empty() {
                // the controlling voltage before t=0 is its OP value
                d.hist.push((0.0, u_now));
            }
            let u_del = if delayed { d.u_delayed(c.time) } else { 0.0 };
            // output equation
            if d.is_e {
                c.add(d.hkcl[0], 1.0);
                c.add(d.hkcl[1], -1.0);
                c.add(d.hkcl[2], 1.0);
                c.add(d.hkcl[3], -1.0);
                if delayed {
                    c.rhs[d.br] += ss.dd * u_del;
                } else {
                    c.add(d.hn_u[0], -ss.dd);
                    c.add(d.hn_u[1], ss.dd);
                }
                for i in 0..n {
                    c.add(d.hout[i][0], -ss.ch[i]);
                }
            } else {
                if delayed {
                    c.stamp_i(d.a, d.b, ss.dd * u_del);
                } else {
                    c.stamp_vccs(&d.hkcl, ss.dd);
                }
                for i in 0..n {
                    c.add(d.hout[i][0], ss.ch[i]);
                    c.add(d.hout[i][1], -ss.ch[i]);
                }
            }
            // state equations: (1/w0) dx_i/dt - x_{i+1} = 0,
            // (1/w0) dx_n/dt + sum d̂_j x_j - u = 0
            for i in 0..n {
                let xi = c.x[d.x0 + i];
                let q = d.st + 2 * i;
                c.st.s[0][q] = xi / ss.w0;
                let ag0 = c.integrate(q);
                if ag0 != 0.0 {
                    let iq = c.st.s[0][q + 1];
                    c.add(d.hx[i], ag0 / ss.w0);
                    c.rhs[d.x0 + i] -= iq - ag0 / ss.w0 * xi;
                }
                if i + 1 < n {
                    c.add(d.hrows[i][0], -1.0);
                }
            }
            if n > 0 {
                let last = d.x0 + n - 1;
                for j in 0..n {
                    c.add(d.hrows[j][1], ss.dh[j]);
                }
                if delayed {
                    c.rhs[last] += u_del;
                } else {
                    c.add(d.hu[0], -1.0);
                    c.add(d.hu[1], 1.0);
                }
            }
        }
    }
    fn accept(&mut self, x: &[f64], _st: &States, time: f64) {
        for d in &mut self.devs {
            if let Some(fir) = &mut d.fir {
                fir.hist.push((time, x[d.cp] - x[d.cn]));
            }
            if d.delay() > 0.0 {
                let u = x[d.cp] - x[d.cn];
                if d.hist.is_empty() {
                    d.hist.push((0.0, u));
                }
                d.hist.push((time, u));
                // keep what the delay can still reach
                let keep_from = time - 2.0 * d.delay();
                let k = d.hist.partition_point(|p| p.0 < keep_from);
                if k > 1 {
                    d.hist.drain(..k - 1);
                }
            }
            d.last_y = 0.0;
        }
    }
    fn init_uic(&mut self, _x: &[f64], st: &mut States) {
        for d in &self.devs {
            for i in 0..d.order() {
                st.s[0][d.st + 2 * i] = 0.0;
                st.s[0][d.st + 2 * i + 1] = 0.0;
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        let s = Complex64::new(0.0, c.omega);
        for d in &self.devs {
            let h = eval_c(&d.expr, s).unwrap_or(Complex64::new(d.h0, 0.0));
            let h = if h.re.is_finite() && h.im.is_finite() {
                h
            } else {
                Complex64::new(0.0, 0.0)
            };
            if d.is_e {
                c.add_re(d.hkcl[0], 1.0);
                c.add_re(d.hkcl[1], -1.0);
                c.add_re(d.hkcl[2], 1.0);
                c.add_re(d.hkcl[3], -1.0);
                c.add(d.hn_u[0], -h);
                c.add(d.hn_u[1], h);
            } else {
                c.stamp_vccs(&d.hkcl, h);
            }
            // states are not used in AC: x = 0
            for i in 0..d.order() {
                c.add_re(d.hx[i], 1.0);
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            for i in 0..d.order() {
                dt = dt.min(c.charge_step(d.st + 2 * i));
            }
        }
        dt
    }
    fn time_hints(&self) -> (f64, f64) {
        let mut m = f64::INFINITY;
        for d in &self.devs {
            // the impulse-response grid limits the step (LTspice does the same)
            if let Some(f) = &d.fir {
                m = m.min(f.hmax);
            }
            let t = d.delay();
            if t > 0.0 {
                m = m.min(t);
            }
        }
        (f64::INFINITY, m)
    }
    fn check_tran(&self) -> Result<(), SimError> {
        for d in &self.devs {
            if let Err(m) = &d.tran {
                // the impulse-response path needs H(jω) at real frequencies
                let ok = eval_c(&d.expr, Complex64::new(0.0, 1.0)).is_ok();
                if !ok {
                    return Err(SimError::Unsupported(format!(
                        "{}: {m} (transient)",
                        d.name
                    )));
                }
            }
        }
        Ok(())
    }
    fn resolve_tran(&mut self, _tstep: f64, tstop: f64) {
        for d in &mut self.devs {
            if d.tran.is_ok() {
                continue;
            }
            let expr = d.expr.clone();
            let h = move |f: f64| {
                eval_c(&expr, Complex64::new(0.0, 2.0 * std::f64::consts::PI * f))
                    .unwrap_or(Complex64::new(0.0, 0.0))
            };
            // window: long enough for the response to settle (at least the
            // given one: a short window aliases slowly settling responses)
            let tw = settle_window(&h, 4.0 * tstop).max(d.window.unwrap_or(0.0));
            let tw_user = d.window.unwrap_or(tw);
            // step limit like LTspice: window/nfft (help: "nfft/window =
            // highest frequency considered")
            let hmax = match d.nfft {
                Some(n) => tw_user / n as f64,
                None => tw / auto_nfft(&h, tw) as f64,
            };
            d.fir = Some(Fir::build(&h, tw, FIR_N, hmax));
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            if d.is_e {
                out.push(x[d.br]);
            } else {
                let n = d.order();
                let mut y = 0.0;
                if d.fir.is_some() && d.fir_g != 0.0 {
                    out.push(d.fir_g * (x[d.cp] - x[d.cn]) + d.fir_c);
                    continue;
                }
                if let Ok((ss, delay)) = &d.tran {
                    for i in 0..n {
                        y += ss.ch[i] * x[d.x0 + i];
                    }
                    let u = if *delay > 0.0 {
                        d.hist.last().map(|p| p.1).unwrap_or(0.0)
                    } else {
                        x[d.cp] - x[d.cn]
                    };
                    y += ss.dd * u;
                } else {
                    y = d.h0 * (x[d.cp] - x[d.cn]);
                }
                out.push(y);
            }
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        let s = Complex64::new(0.0, omega);
        for d in &self.devs {
            if d.is_e {
                out.push(x[d.br]);
            } else {
                let h = eval_c(&d.expr, s).unwrap_or(Complex64::new(d.h0, 0.0));
                out.push(h * (x[d.cp] - x[d.cn]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Expr {
        tspice_expr::parse(s, tspice_expr::Profile::BEHAVIORAL).unwrap()
    }

    #[test]
    fn rational_forms() {
        let r = rational(&parse("1/(1+s/1000)")).unwrap();
        let ss = realize(&r).unwrap();
        assert_eq!(ss.dh.len(), 1);
        assert!((ss.w0 - 1000.0).abs() < 1e-9);
        let r = rational(&parse("2*exp(-s*1u)*(1+s/1e5)/(1+s/1e3)")).unwrap();
        assert!((r.delay - 1e-6).abs() < 1e-18);
        let ss = realize(&r).unwrap();
        // H(0) = 2
        let h0 = ss.dd + ss.ch[0] / ss.dh[0];
        assert!((h0 - 2.0).abs() < 1e-12, "{h0}");
        assert!(rational(&parse("sqrt(s)")).is_none());
        let h = eval_c(&parse("1/(1+s)"), Complex64::new(0.0, 1.0)).unwrap();
        assert!((h - Complex64::new(0.5, -0.5)).norm() < 1e-12);
    }
}

#[cfg(test)]
mod fir_tests {
    use super::*;

    #[test]
    fn fir_step_and_ramp_response() {
        // (1+sqrt(s*1u))/(1+s*2u)^2: step response by direct numerical
        // integration of the inverse transform (python, 2e5 points)
        let e = tspice_expr::parse(
            "(1+sqrt(s*1u))/(1+s*2u)**2",
            tspice_expr::Profile::BEHAVIORAL,
        )
        .unwrap();
        let h = |f: f64| eval_c(&e, Complex64::new(0.0, 2.0 * std::f64::consts::PI * f)).unwrap();
        let tw = settle_window(&h, 120e-6);
        let mut fir = Fir::build(&h, tw, FIR_N, 1e-6);
        let step = |t: f64| fir.d + fir.s[(t / fir.dt).round() as usize];
        for (t, want) in [
            (0.6034e-6, 0.10670832964555305),
            (1.2138e-6, 0.2803218583730746),
            (4.2655e-6, 0.9693761486068675),
        ] {
            let got = step(t);
            // the slow t^-1/2 settling of the sqrt term leaves a small
            // periodization error (LTspice: ~1e-3 with a 110 µs window)
            assert!((got - want).abs() < 4e-3, "t={t} got={got} want={want}");
        }
        // a unit ramp from 0 to 1 over [0, 1 µs]: y = R(t)/1µs - R(t-1µs)/1µs
        fir.u0 = 0.0;
        fir.hist = vec![(0.0, 0.0), (1e-6, 1.0)];
        let (g, c) = fir.eval(3e-6);
        let y = g * 1.0 + c;
        let want = (fir.ramp(3e-6) - fir.ramp(2e-6)) / 1e-6 + fir.d;
        assert!((y - want).abs() < 1e-9, "{y} {want}");
        assert!((fir.h0 - 1.0).abs() < 1e-12);
    }

    #[test]
    fn fir_rational_step() {
        let e = tspice_expr::parse("1/(1+s*2u)**2", tspice_expr::Profile::BEHAVIORAL).unwrap();
        let h = |f: f64| eval_c(&e, Complex64::new(0.0, 2.0 * std::f64::consts::PI * f)).unwrap();
        let fir = Fir::build(&h, 60e-6, FIR_N, 1e-6);
        for t in [0.6e-6, 1.2e-6, 4e-6] {
            let got = fir.d + fir.s[(t / fir.dt).round() as usize];
            let a = 2e-6;
            let want = 1.0 - (-t / a).exp() * (1.0 + t / a);
            assert!((got - want).abs() < 2e-4, "t={t} got={got} want={want}");
        }
    }
}
