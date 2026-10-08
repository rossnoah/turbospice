//! Spectra of waveforms: windowed FFT of any length (via `rustfft`), plus the
//! `.four` Fourier-component analysis and its LTspice log format.

use crate::cfmt;
use crate::interp::{linspace, resample};
use num_complex::Complex64;
use rustfft::FftPlanner;
use std::f64::consts::PI;

/// FFT window functions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Window {
    Rectangular,
    Hann,
    Hamming,
    Blackman,
    BlackmanHarris,
    FlatTop,
    Bartlett,
    /// Kaiser window with shape parameter beta.
    Kaiser(f64),
    BartlettHann,
    BlackmanNuttall,
    Nuttall,
    Bohman,
    /// Sine window, `sin(pi x)`.
    Cosine,
    /// Dolph-Chebyshev window with the given side-lobe attenuation in dB.
    DolphChebyshev(f64),
    /// Gaussian window with standard deviation `sigma` (relative to the half width).
    Gaussian(f64),
    /// Hann window times a two-sided exponential with decay `alpha`.
    HannPoisson(f64),
    /// `sinc` window.
    Lanczos,
    /// Sine window sampled at the bin centres (modulated lapped transform).
    MltSine,
    Parzen,
    /// Two-sided exponential window with decay `alpha`.
    Poisson(f64),
    /// Tapered cosine window; `alpha` is the tapered fraction (0 = rectangular, 1 = Hann).
    Tukey(f64),
    Welch,
}

impl Window {
    /// Window coefficients for `n` points (symmetric for n = 1).
    pub fn coefficients(self, n: usize) -> Vec<f64> {
        if n <= 1 {
            return vec![1.0; n];
        }
        if let Window::DolphChebyshev(atten) = self {
            return dolph_chebyshev(n, atten);
        }
        // periodic (DFT-even) windows: better for spectral analysis
        let m = n as f64;
        (0..n)
            .map(|i| {
                let x = i as f64 / m; // 0 .. 1
                let c = |k: f64| (2.0 * PI * k * x).cos();
                match self {
                    Window::Rectangular => 1.0,
                    Window::Hann => 0.5 - 0.5 * c(1.0),
                    Window::Hamming => 0.54 - 0.46 * c(1.0),
                    Window::Blackman => 0.42 - 0.5 * c(1.0) + 0.08 * c(2.0),
                    Window::BlackmanHarris => {
                        0.35875 - 0.48829 * c(1.0) + 0.14128 * c(2.0) - 0.01168 * c(3.0)
                    }
                    Window::FlatTop => {
                        0.21557895 - 0.41663158 * c(1.0) + 0.277263158 * c(2.0)
                            - 0.083578947 * c(3.0)
                            + 0.006947368 * c(4.0)
                    }
                    Window::Bartlett => 1.0 - (2.0 * x - 1.0).abs(),
                    Window::Kaiser(beta) => {
                        let r = 2.0 * x - 1.0;
                        bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / bessel_i0(beta)
                    }
                    Window::BartlettHann => 0.62 - 0.48 * (x - 0.5).abs() - 0.38 * c(1.0),
                    Window::BlackmanNuttall => {
                        0.3635819 - 0.4891775 * c(1.0) + 0.1365995 * c(2.0) - 0.0106411 * c(3.0)
                    }
                    Window::Nuttall => {
                        0.355768 - 0.487396 * c(1.0) + 0.144232 * c(2.0) - 0.012604 * c(3.0)
                    }
                    Window::Bohman => {
                        let a = (2.0 * x - 1.0).abs();
                        (1.0 - a) * (PI * a).cos() + (PI * a).sin() / PI
                    }
                    Window::Cosine => (PI * x).sin(),
                    // handled above
                    Window::DolphChebyshev(_) => 1.0,
                    Window::Gaussian(sigma) => {
                        let u = (2.0 * x - 1.0) / sigma.max(1e-6);
                        (-0.5 * u * u).exp()
                    }
                    Window::HannPoisson(alpha) => {
                        (0.5 - 0.5 * c(1.0)) * (-alpha * (2.0 * x - 1.0).abs()).exp()
                    }
                    Window::Lanczos => {
                        let u = 2.0 * x - 1.0;
                        if u == 0.0 {
                            1.0
                        } else {
                            (PI * u).sin() / (PI * u)
                        }
                    }
                    Window::MltSine => (PI * (i as f64 + 0.5) / m).sin(),
                    Window::Parzen => {
                        let a = (2.0 * x - 1.0).abs();
                        if a <= 0.5 {
                            1.0 - 6.0 * a * a * (1.0 - a)
                        } else {
                            2.0 * (1.0 - a).powi(3)
                        }
                    }
                    Window::Poisson(alpha) => (-alpha * (2.0 * x - 1.0).abs()).exp(),
                    Window::Tukey(alpha) => {
                        let a = alpha.clamp(0.0, 1.0);
                        if a == 0.0 {
                            1.0
                        } else if x < a / 2.0 {
                            0.5 * (1.0 - (2.0 * PI * x / a).cos())
                        } else if x > 1.0 - a / 2.0 {
                            0.5 * (1.0 - (2.0 * PI * (1.0 - x) / a).cos())
                        } else {
                            1.0
                        }
                    }
                    Window::Welch => {
                        let u = 2.0 * x - 1.0;
                        1.0 - u * u
                    }
                }
            })
            .collect()
    }

    /// Every window in display order, each with its default parameter.
    pub fn all() -> Vec<Window> {
        vec![
            Window::Rectangular,
            Window::Bartlett,
            Window::BartlettHann,
            Window::Blackman,
            Window::BlackmanHarris,
            Window::BlackmanNuttall,
            Window::Bohman,
            Window::Cosine,
            Window::DolphChebyshev(100.0),
            Window::FlatTop,
            Window::Gaussian(0.4),
            Window::Hamming,
            Window::Hann,
            Window::HannPoisson(2.0),
            Window::Kaiser(8.0),
            Window::Lanczos,
            Window::MltSine,
            Window::Nuttall,
            Window::Parzen,
            Window::Poisson(2.0),
            Window::Tukey(0.5),
            Window::Welch,
        ]
    }

    /// Stable identifier (`"hann"`, `"kaiser"`, ...), used by the app.
    pub fn id(self) -> &'static str {
        match self {
            Window::Rectangular => "none",
            Window::Hann => "hann",
            Window::Hamming => "hamming",
            Window::Blackman => "blackman",
            Window::BlackmanHarris => "blackman-harris",
            Window::FlatTop => "flat-top",
            Window::Bartlett => "bartlett",
            Window::Kaiser(_) => "kaiser",
            Window::BartlettHann => "bartlett-hann",
            Window::BlackmanNuttall => "blackman-nuttall",
            Window::Nuttall => "nuttall",
            Window::Bohman => "bohman",
            Window::Cosine => "cosine",
            Window::DolphChebyshev(_) => "dolph-chebyshev",
            Window::Gaussian(_) => "gaussian",
            Window::HannPoisson(_) => "hann-poisson",
            Window::Lanczos => "lanczos",
            Window::MltSine => "mlt-sine",
            Window::Parzen => "parzen",
            Window::Poisson(_) => "poisson",
            Window::Tukey(_) => "tukey",
            Window::Welch => "welch",
        }
    }

    /// The window's shape parameter, if it has one.
    pub fn param(self) -> Option<f64> {
        match self {
            Window::Kaiser(p)
            | Window::DolphChebyshev(p)
            | Window::Gaussian(p)
            | Window::HannPoisson(p)
            | Window::Poisson(p)
            | Window::Tukey(p) => Some(p),
            _ => None,
        }
    }

    /// Window by [`Window::id`]; `param` overrides the default shape parameter.
    pub fn from_id(id: &str, param: Option<f64>) -> Option<Window> {
        let w = Window::all().into_iter().find(|w| w.id() == id)?;
        Some(match (w, param) {
            (Window::Kaiser(_), Some(p)) => Window::Kaiser(p),
            (Window::DolphChebyshev(_), Some(p)) => Window::DolphChebyshev(p),
            (Window::Gaussian(_), Some(p)) => Window::Gaussian(p),
            (Window::HannPoisson(_), Some(p)) => Window::HannPoisson(p),
            (Window::Poisson(_), Some(p)) => Window::Poisson(p),
            (Window::Tukey(_), Some(p)) => Window::Tukey(p),
            (w, _) => w,
        })
    }
}

/// Chebyshev polynomial `T_m(x)` for any real `x`.
fn cheb(m: f64, x: f64) -> f64 {
    if x.abs() <= 1.0 {
        (m * x.acos()).cos()
    } else if x > 1.0 {
        (m * x.acosh()).cosh()
    } else {
        let s = if (m as i64) % 2 == 0 { 1.0 } else { -1.0 };
        s * (m * (-x).acosh()).cosh()
    }
}

/// Periodic Dolph-Chebyshev window: the inverse DFT of a Chebyshev polynomial
/// sampled around the unit circle, scaled to a peak of 1.
fn dolph_chebyshev(n: usize, atten_db: f64) -> Vec<f64> {
    let m = n as f64;
    let r = 10f64.powf(atten_db.abs().max(1.0) / 20.0);
    let order = m - 1.0;
    let x0 = (r.acosh() / order).cosh();
    let spec: Vec<Complex64> = (0..n)
        .map(|k| {
            let v = cheb(order, x0 * (PI * k as f64 / m).cos());
            // linear phase centres the window at n/2
            Complex64::from_polar(v, -PI * k as f64 * order / m)
        })
        .collect();
    let w: Vec<f64> = ifft(&spec).iter().map(|z| z.re).collect();
    let mx = w.iter().cloned().fold(f64::MIN, f64::max);
    w.into_iter().map(|v| v / mx).collect()
}

/// Modified Bessel function of the first kind, order 0 (power series).
fn bessel_i0(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    let q = x * x / 4.0;
    for k in 1..200 {
        term *= q / (k as f64 * k as f64);
        sum += term;
        if term < 1e-17 * sum {
            break;
        }
    }
    sum
}

/// Forward DFT of any length (no scaling).
pub fn fft(input: &[Complex64]) -> Vec<Complex64> {
    let mut buf = input.to_vec();
    if buf.is_empty() {
        return buf;
    }
    let mut planner = FftPlanner::<f64>::new();
    planner.plan_fft_forward(buf.len()).process(&mut buf);
    buf
}

/// Inverse DFT of any length, scaled by 1/N.
pub fn ifft(input: &[Complex64]) -> Vec<Complex64> {
    let mut buf = input.to_vec();
    if buf.is_empty() {
        return buf;
    }
    let n = buf.len() as f64;
    let mut planner = FftPlanner::<f64>::new();
    planner.plan_fft_inverse(buf.len()).process(&mut buf);
    buf.iter_mut().for_each(|z| *z /= n);
    buf
}

/// A one-sided amplitude spectrum.
#[derive(Debug, Clone, PartialEq)]
pub struct Spectrum {
    pub freq: Vec<f64>,
    /// Peak amplitude of each sinusoidal component (window gain corrected).
    pub mag: Vec<f64>,
    pub phase_deg: Vec<f64>,
}

impl Spectrum {
    pub fn mag_db(&self) -> Vec<f64> {
        self.mag
            .iter()
            .map(|m| 20.0 * m.max(1e-300).log10())
            .collect()
    }
}

/// Spectrum of `y(t)` over `[t0, t1)`, resampled to `n` uniform points
/// (any `n`, not just powers of two) and windowed.
pub fn spectrum(t: &[f64], y: &[f64], t0: f64, t1: f64, n: usize, window: Window) -> Spectrum {
    if n == 0 || t1 <= t0 {
        return Spectrum {
            freq: vec![],
            mag: vec![],
            phase_deg: vec![],
        };
    }
    let dt = (t1 - t0) / n as f64;
    let grid: Vec<f64> = (0..n).map(|i| t0 + i as f64 * dt).collect();
    let ys = resample(t, y, &grid);
    spectrum_uniform(&ys, dt, window)
}

/// Spectrum of uniformly sampled data with sample spacing `dt`.
pub fn spectrum_uniform(y: &[f64], dt: f64, window: Window) -> Spectrum {
    let n = y.len();
    let w = window.coefficients(n);
    let gain: f64 = w.iter().sum::<f64>() / n.max(1) as f64;
    let data: Vec<Complex64> = y
        .iter()
        .zip(&w)
        .map(|(v, w)| Complex64::new(v * w, 0.0))
        .collect();
    let spec = fft(&data);
    let half = n / 2 + 1;
    let df = 1.0 / (n as f64 * dt);
    let mut freq = Vec::with_capacity(half);
    let mut mag = Vec::with_capacity(half);
    let mut phase = Vec::with_capacity(half);
    for (k, z) in spec.iter().take(half).enumerate() {
        let scale = if k == 0 || (n.is_multiple_of(2) && k == n / 2) {
            1.0
        } else {
            2.0
        };
        freq.push(k as f64 * df);
        mag.push(z.norm() * scale / (n as f64 * gain));
        phase.push(z.arg().to_degrees());
    }
    Spectrum {
        freq,
        mag,
        phase_deg: phase,
    }
}

/// Options of the waveform viewer's FFT (View › FFT).
#[derive(Debug, Clone, PartialEq)]
pub struct FftOptions {
    /// Time range to transform.
    pub t0: f64,
    pub t1: f64,
    /// Number of uniform samples the data is resampled to (any count).
    pub n: usize,
    pub window: Window,
    /// Passes of 3-point binomial smoothing (1-2-1) applied before windowing.
    pub smooth: usize,
    /// Subtract the mean before windowing (it is reported in bin 0).
    pub remove_dc: bool,
}

impl Default for FftOptions {
    fn default() -> Self {
        FftOptions {
            t0: 0.0,
            t1: 0.0,
            n: 65536,
            window: Window::Rectangular,
            smooth: 0,
            remove_dc: true,
        }
    }
}

/// A one-sided complex spectrum. Each component is scaled so its magnitude
/// is the RMS amplitude of that sinusoid (bin 0: the mean).
#[derive(Debug, Clone, PartialEq)]
pub struct FftView {
    pub freq: Vec<f64>,
    pub re: Vec<f64>,
    pub im: Vec<f64>,
}

impl FftView {
    pub fn mag(&self) -> Vec<f64> {
        self.re
            .iter()
            .zip(&self.im)
            .map(|(r, i)| r.hypot(*i))
            .collect()
    }
}

/// One pass of 1-2-1 binomial smoothing (ends held).
pub fn binomial_smooth(y: &mut [f64]) {
    let n = y.len();
    if n < 3 {
        return;
    }
    let mut prev = y[0];
    for i in 1..n - 1 {
        let cur = y[i];
        y[i] = 0.25 * prev + 0.5 * cur + 0.25 * y[i + 1];
        prev = cur;
    }
}

/// Spectrum of `y(t)` for the waveform viewer: resample `[t0, t1)` to `n`
/// uniform points, smooth, remove DC, window (normalised to unit mean), FFT.
pub fn fft_view(t: &[f64], y: &[f64], o: &FftOptions) -> FftView {
    let n = o.n;
    if n < 2 || o.t1 <= o.t0 || t.is_empty() {
        return FftView {
            freq: vec![],
            re: vec![],
            im: vec![],
        };
    }
    let dt = (o.t1 - o.t0) / n as f64;
    let grid: Vec<f64> = (0..n).map(|i| o.t0 + i as f64 * dt).collect();
    let mut ys = resample(t, y, &grid);
    for _ in 0..o.smooth {
        binomial_smooth(&mut ys);
    }
    let mean = ys.iter().sum::<f64>() / n as f64;
    if o.remove_dc {
        ys.iter_mut().for_each(|v| *v -= mean);
    }
    let w = o.window.coefficients(n);
    let gain = (w.iter().sum::<f64>() / n as f64).max(1e-300);
    let data: Vec<Complex64> = ys
        .iter()
        .zip(&w)
        .map(|(v, w)| Complex64::new(v * w, 0.0))
        .collect();
    let spec = fft(&data);
    let half = n / 2 + 1;
    let df = 1.0 / (n as f64 * dt);
    let mut out = FftView {
        freq: Vec::with_capacity(half),
        re: Vec::with_capacity(half),
        im: Vec::with_capacity(half),
    };
    for (k, z) in spec.iter().take(half).enumerate() {
        let edge = k == 0 || (n.is_multiple_of(2) && k == n / 2);
        let scale = if edge { 1.0 } else { std::f64::consts::SQRT_2 } / (n as f64 * gain);
        let mut v = z * scale;
        if k == 0 && o.remove_dc {
            v = Complex64::new(mean, 0.0);
        }
        out.freq.push(k as f64 * df);
        out.re.push(v.re);
        out.im.push(v.im);
    }
    out
}

/// Result of a `.four` analysis of one trace.
#[derive(Debug, Clone, PartialEq)]
pub struct Fourier {
    pub trace: String,
    pub fundamental: f64,
    /// Number of periods analysed (the `N-Period=` value).
    pub periods: f64,
    /// `periods` was computed from the data span (`Nperiods=-1`): printed as `N-Period=5.00`, else `N-Period=2`.
    pub periods_from_data: bool,
    pub dc: f64,
    /// Per harmonic (1-based in order): amplitude and phase in degrees.
    pub harmonics: Vec<(f64, f64)>,
    /// THD over the requested harmonics, percent.
    pub partial_thd: f64,
    /// THD from the total signal power minus DC and fundamental, percent.
    pub total_thd: f64,
}

/// Points per period used to resample the waveform for `.four`.
const FOUR_POINTS_PER_PERIOD: usize = 4096;

/// `.four f0 [nharm [nperiods]] trace`: Fourier components of the last
/// `nperiods` periods ending at the last sample (`nperiods <= 0`: all data).
pub fn fourier(
    t: &[f64],
    y: &[f64],
    trace: &str,
    f0: f64,
    nharm: usize,
    nperiods: Option<f64>,
) -> Option<Fourier> {
    fourier_from(t, y, trace, f0, nharm, nperiods, t.first().copied()?)
}

/// [`fourier`] for a transient whose simulation started at `t_origin`
/// (time 0) while the data start later (`.tran` Tstart). LTspice's
/// `Nperiods=-1` then counts periods from `t_origin` and normalizes the
/// harmonics by that whole span although only the saved data is integrated
/// (oracle, analysis/four_stepped: `N-Period=3.00` for 2 ms of data from
/// Tstart=1m to 3m, amplitudes x2/3); the DC component is the data mean.
pub fn fourier_from(
    t: &[f64],
    y: &[f64],
    trace: &str,
    f0: f64,
    nharm: usize,
    nperiods: Option<f64>,
    t_origin: f64,
) -> Option<Fourier> {
    if t.len() < 2 || f0 <= 0.0 {
        return None;
    }
    let tend = t[t.len() - 1];
    let period = 1.0 / f0;
    let origin = t_origin.min(t[0]);
    let (periods, explicit) = match nperiods {
        Some(p) if p > 0.0 => (p, false),
        Some(_) => ((tend - origin) / period, true),
        None => (1.0, false),
    };
    let span = periods * period;
    let t0 = (tend - span).max(t[0]);
    let n = ((FOUR_POINTS_PER_PERIOD as f64 * periods).round() as usize).max(16);
    let dt = (tend - t0) / n as f64;
    let grid: Vec<f64> = (0..n).map(|i| t0 + (i as f64 + 0.5) * dt).collect();
    // midpoint rule on the piecewise-linear waveform
    let ys = resample(t, y, &grid);
    let dc = ys.iter().sum::<f64>() / n as f64;
    // periods requested beyond the data (see `fourier_from`)
    let scale = if span > 0.0 { (tend - t0) / span } else { 1.0 };
    let mut harmonics = Vec::with_capacity(nharm);
    for k in 1..=nharm {
        let w = 2.0 * PI * k as f64 * f0;
        let (mut a, mut b) = (0.0, 0.0);
        for (ti, yi) in grid.iter().zip(&ys) {
            a += yi * (w * ti).cos();
            b += yi * (w * ti).sin();
        }
        a *= 2.0 / n as f64 * scale;
        b *= 2.0 / n as f64 * scale;
        harmonics.push(((a * a + b * b).sqrt(), b.atan2(a).to_degrees()));
    }
    let a1 = harmonics.first().map_or(0.0, |h| h.0);
    let partial = harmonics
        .iter()
        .skip(1)
        .map(|h| h.0 * h.0)
        .sum::<f64>()
        .sqrt();
    let var = ys.iter().map(|v| (v - dc) * (v - dc)).sum::<f64>() / n as f64;
    let total = (2.0 * var - a1 * a1).max(0.0).sqrt();
    let pct = |x: f64| if a1 > 0.0 { 100.0 * x / a1 } else { 0.0 };
    Some(Fourier {
        trace: trace.to_string(),
        fundamental: f0,
        periods,
        periods_from_data: explicit,
        dc,
        harmonics,
        partial_thd: pct(partial),
        total_thd: pct(total),
    })
}

impl Fourier {
    /// The block LTspice writes to the `.log` (LF line ends, `°` as U+00B0).
    pub fn log_text(&self) -> String {
        format!("Fourier components of {}\n{}", self.trace, self.log_body())
    }

    /// The block after the `Fourier components of` line (LTspice prints
    /// that line once per trace and then one `step k` block per step).
    pub fn log_body(&self) -> String {
        let mut s = String::new();
        if self.periods_from_data {
            s += &format!("N-Period={:.2}\n", self.periods);
        } else {
            s += &format!("N-Period={}\n", cfmt::g(self.periods, 6));
        }
        s += &format!("DC component:{}\n\n", cfmt::g(self.dc, 6));
        s += "Harmonic\tFrequency\t Fourier \tNormalized\t Phase  \tNormalized\n";
        s += " Number \t  [Hz]   \tComponent\t Component\t[degree]\tPhase [deg]\n";
        let (a1, p1) = self.harmonics.first().copied().unwrap_or((1.0, 0.0));
        for (k, (a, p)) in self.harmonics.iter().enumerate() {
            let norm = if a1 != 0.0 { a / a1 } else { 0.0 };
            s += &format!(
                "{:5}   \t{}\t{}\t{}\t{:8.2}\u{b0}\t{:8.2}\u{b0}\n",
                k + 1,
                cfmt::exp_width(self.fundamental * (k + 1) as f64, 10, 3),
                cfmt::exp_width(*a, 10, 3),
                cfmt::exp_width(norm, 10, 3),
                p,
                p - p1
            );
        }
        s += &format!("Partial Harmonic Distortion: {:.6}%\n", self.partial_thd);
        s += &format!("Total Harmonic Distortion:   {:.6}%\n\n", self.total_thd);
        s
    }
}

/// Parse the `.four` blocks out of an LTspice log (for conformance
/// comparisons). Stepped runs print the `Fourier components of` line once,
/// followed by `step k` blocks: each block is one result.
pub fn parse_four_log(log: &str) -> Vec<Fourier> {
    let mut out: Vec<Fourier> = Vec::new();
    let mut trace: Option<String> = None;
    let mut cur: Option<Fourier> = None;
    for line in log.lines() {
        let l = line.trim_end();
        if let Some(t) = l.strip_prefix("Fourier components of ") {
            out.extend(cur.take());
            trace = Some(t.trim().to_string());
            continue;
        }
        let Some(tr) = &trace else { continue };
        if let Some(v) = l.strip_prefix("N-Period=") {
            out.extend(cur.take());
            cur = Some(Fourier {
                trace: tr.clone(),
                fundamental: 0.0,
                periods: v.trim().parse().unwrap_or(1.0),
                periods_from_data: v.contains('.'),
                dc: 0.0,
                harmonics: vec![],
                partial_thd: 0.0,
                total_thd: 0.0,
            });
            continue;
        }
        let Some(f) = cur.as_mut() else { continue };
        if let Some(v) = l.strip_prefix("DC component:") {
            f.dc = v.trim().parse().unwrap_or(0.0);
        } else if let Some(v) = l.strip_prefix("Partial Harmonic Distortion:") {
            f.partial_thd = v.trim().trim_end_matches('%').parse().unwrap_or(0.0);
        } else if let Some(v) = l.strip_prefix("Total Harmonic Distortion:") {
            f.total_thd = v.trim().trim_end_matches('%').parse().unwrap_or(0.0);
            out.extend(cur.take());
        } else {
            let cols: Vec<&str> = l
                .split('\t')
                .map(|c| c.trim().trim_end_matches('\u{b0}'))
                .collect();
            if cols.len() >= 5
                && let (Ok(_k), Ok(freq), Ok(a), Ok(p)) = (
                    cols[0].parse::<u32>(),
                    cols[1].parse::<f64>(),
                    cols[2].parse::<f64>(),
                    cols[4].parse::<f64>(),
                )
            {
                if f.harmonics.is_empty() {
                    f.fundamental = freq;
                }
                f.harmonics.push((a, p));
            }
        }
    }
    out.extend(cur);
    out
}

/// Uniform grid helper re-exported for callers building their own FFT input.
pub fn uniform_grid(t0: f64, t1: f64, n: usize) -> Vec<f64> {
    linspace(t0, t1, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arbitrary_length_fft_matches_dft() {
        for n in [1usize, 7, 12, 97, 1000] {
            let x: Vec<Complex64> = (0..n)
                .map(|i| Complex64::new((i as f64 * 0.37).sin(), (i as f64).cos()))
                .collect();
            let f = fft(&x);
            for k in [0, n / 3, n - 1] {
                let mut s = Complex64::new(0.0, 0.0);
                for (j, v) in x.iter().enumerate() {
                    s += v * Complex64::from_polar(1.0, -2.0 * PI * (j * k) as f64 / n as f64);
                }
                assert!((s - f[k]).norm() < 1e-9 * n as f64);
            }
            let back = ifft(&f);
            assert!(back.iter().zip(&x).all(|(a, b)| (a - b).norm() < 1e-12));
        }
    }

    #[test]
    fn spectrum_amplitude_is_window_corrected() {
        // 3 V at bin-centred 50 Hz plus 1 V DC
        let n = 1000;
        let dt = 1e-3;
        let y: Vec<f64> = (0..n)
            .map(|i| 1.0 + 3.0 * (2.0 * PI * 50.0 * i as f64 * dt).sin())
            .collect();
        for w in [
            Window::Rectangular,
            Window::Hann,
            Window::Blackman,
            Window::FlatTop,
            Window::Kaiser(8.0),
        ] {
            let s = spectrum_uniform(&y, dt, w);
            assert!((s.freq[50] - 50.0).abs() < 1e-9);
            assert!((s.mag[50] - 3.0).abs() < 0.02, "{w:?}: {}", s.mag[50]);
            assert!((s.mag[0] - 1.0).abs() < 0.02, "{w:?}");
        }
    }

    #[test]
    fn every_window_is_well_formed() {
        let all = Window::all();
        assert!(all.len() >= 12, "only {} windows", all.len());
        let mut ids: Vec<&str> = all.iter().map(|w| w.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len(), "window ids must be unique");
        for w in all {
            assert_eq!(Window::from_id(w.id(), w.param()), Some(w));
            for n in [8usize, 63, 64, 1000] {
                let c = w.coefficients(n);
                assert_eq!(c.len(), n);
                let peak = c.iter().cloned().fold(f64::MIN, f64::max);
                assert!(c.iter().all(|v| v.is_finite()), "{w:?}");
                // only the flat-top window dips below zero (by design)
                let floor = if w == Window::FlatTop { -0.1 } else { -1e-9 };
                assert!(c.iter().all(|&v| v >= floor), "{w:?} n={n} negative");
                // odd lengths miss the exact centre of sharply peaked windows
                assert!((peak - 1.0).abs() < 0.05, "{w:?} n={n} peak {peak}");
                // peak at (or next to) the centre, and the edges taper (except rect/tukey-ish)
                let imax = c
                    .iter()
                    .cloned()
                    .enumerate()
                    .fold((0, f64::MIN), |a, (i, v)| if v > a.1 { (i, v) } else { a })
                    .0;
                if w != Window::Rectangular && n >= 63 {
                    assert!(
                        (imax as f64 - n as f64 / 2.0).abs() <= 1.0 + n as f64 * 0.01
                            || c[n / 2] > 0.99,
                        "{w:?} n={n} peak at {imax}"
                    );
                    assert!(
                        c[0] < 0.75 * peak || matches!(w, Window::Tukey(_) | Window::Poisson(_)),
                        "{w:?} n={n} doesn't taper: {}",
                        c[0]
                    );
                }
            }
        }
        assert_eq!(
            Window::from_id("kaiser", Some(3.0)),
            Some(Window::Kaiser(3.0))
        );
        assert_eq!(Window::from_id("nope", None), None);
    }

    #[test]
    fn known_window_values() {
        // periodic Hann at n=4: 0, 0.5, 1, 0.5
        let h = Window::Hann.coefficients(4);
        for (a, b) in h.iter().zip([0.0, 0.5, 1.0, 0.5]) {
            assert!((a - b).abs() < 1e-12);
        }
        // Welch and Bartlett at the centre
        assert!((Window::Welch.coefficients(10)[5] - 1.0).abs() < 1e-12);
        assert!((Window::Bartlett.coefficients(10)[5] - 1.0).abs() < 1e-12);
        // Tukey(0) is rectangular; Tukey(1) is Hann
        assert!(
            Window::Tukey(0.0)
                .coefficients(16)
                .iter()
                .all(|&v| v == 1.0)
        );
        for (a, b) in Window::Tukey(1.0)
            .coefficients(16)
            .iter()
            .zip(Window::Hann.coefficients(16))
        {
            assert!((a - b).abs() < 1e-12);
        }
        // Kaiser(0) is rectangular
        assert!(
            Window::Kaiser(0.0)
                .coefficients(16)
                .iter()
                .all(|&v| (v - 1.0).abs() < 1e-12)
        );
    }

    #[test]
    fn dolph_chebyshev_side_lobes() {
        let n = 256;
        let w = Window::DolphChebyshev(60.0).coefficients(n);
        // zero-padded spectrum: side lobes about 60 dB below the main lobe
        let mut buf: Vec<Complex64> = w.iter().map(|&v| Complex64::new(v, 0.0)).collect();
        buf.resize(n * 16, Complex64::new(0.0, 0.0));
        let s: Vec<f64> = fft(&buf).iter().map(|z| z.norm()).collect();
        let main = s[0];
        // past the main lobe (generously, 8 bins of the unpadded length)
        let side = s[8 * 16..s.len() / 2].iter().cloned().fold(0.0, f64::max);
        let db = 20.0 * (side / main).log10();
        assert!(db < -55.0 && db > -65.0, "side lobes at {db} dB");
    }

    #[test]
    fn fft_view_of_1khz_sine_peaks_at_1khz() {
        // non-uniform samples of a 1 V, 1 kHz sine over 10 ms
        let mut t = vec![0.0];
        while *t.last().unwrap() < 10e-3 {
            let k = t.len() as f64;
            t.push(t.last().unwrap() + 2e-6 * (1.0 + 0.5 * (k * 0.37).sin()));
        }
        let y: Vec<f64> = t
            .iter()
            .map(|t| 0.25 + (2.0 * PI * 1e3 * t).sin())
            .collect();
        for (w, n) in [
            (Window::Rectangular, 4096),
            (Window::Hann, 5000),
            (Window::Kaiser(8.0), 3001),
            (Window::FlatTop, 4096),
        ] {
            let o = FftOptions {
                t0: 0.0,
                t1: 10e-3,
                n,
                window: w,
                smooth: 0,
                remove_dc: true,
            };
            let v = fft_view(&t, &y, &o);
            let df = v.freq[1];
            assert!((df - 100.0).abs() < 1e-9);
            let m = v.mag();
            let (k, peak) = m
                .iter()
                .cloned()
                .enumerate()
                .skip(1)
                .fold((0, 0.0), |a, (i, x)| if x > a.1 { (i, x) } else { a });
            assert!(
                (v.freq[k] - 1e3).abs() <= df,
                "{w:?}: peak at {}",
                v.freq[k]
            );
            // RMS amplitude of a 1 V sine
            assert!(
                (peak - std::f64::consts::FRAC_1_SQRT_2).abs() < 0.02,
                "{w:?}: {peak}"
            );
            // the DC is reported in bin 0
            assert!((v.re[0] - 0.25).abs() < 1e-3, "{w:?}: dc {}", v.re[0]);
        }
    }

    #[test]
    fn binomial_smoothing_keeps_constants_and_damps_nyquist() {
        let mut c = vec![2.0; 9];
        binomial_smooth(&mut c);
        assert!(c.iter().all(|&v| (v - 2.0).abs() < 1e-15));
        let mut alt: Vec<f64> = (0..9)
            .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
            .collect();
        binomial_smooth(&mut alt);
        assert!(alt[1..8].iter().all(|v| v.abs() < 1e-15));
    }

    #[test]
    fn fourier_of_sine() {
        let t: Vec<f64> = (0..=5000).map(|i| i as f64 * 1e-6).collect();
        let y: Vec<f64> = t
            .iter()
            .map(|t| 0.5 + (2.0 * PI * 1e3 * t).sin() + 0.1 * (2.0 * PI * 3e3 * t).cos())
            .collect();
        let f = fourier(&t, &y, "V(s)", 1e3, 5, None).unwrap();
        assert!((f.dc - 0.5).abs() < 1e-6);
        assert!((f.harmonics[0].0 - 1.0).abs() < 1e-4);
        assert!((f.harmonics[0].1 - 90.0).abs() < 1e-3); // sine is +90 degrees
        assert!((f.harmonics[2].0 - 0.1).abs() < 1e-4);
        assert!(f.harmonics[2].1.abs() < 1e-3);
        assert!((f.partial_thd - 10.0).abs() < 1e-2);
        let text = f.log_text();
        assert!(
            text.contains(
                "    1   \t 1.000e+03\t 1.000e+00\t 1.000e+00\t   90.00\u{b0}\t    0.00\u{b0}\n"
            ),
            "{text}"
        );
        let back = parse_four_log(&text);
        assert_eq!(back.len(), 1);
        assert!((back[0].harmonics[2].0 - 0.1).abs() < 1e-3);
    }

    #[test]
    fn whole_range_counts_from_the_simulation_origin() {
        // data from 1 ms to 3 ms; Nperiods=-1 spans 0..3 ms like LTspice
        let t: Vec<f64> = (1000..=3000).map(|i| i as f64 * 1e-6).collect();
        let y: Vec<f64> = t.iter().map(|t| (2.0 * PI * 1e3 * t).sin()).collect();
        let f = fourier_from(&t, &y, "V(s)", 1e3, 3, Some(-1.0), 0.0).unwrap();
        assert!((f.periods - 3.0).abs() < 1e-9 && f.periods_from_data);
        assert!((f.harmonics[0].0 - 2.0 / 3.0).abs() < 1e-4);
        let g = fourier(&t, &y, "V(s)", 1e3, 3, Some(-1.0)).unwrap();
        assert!((g.periods - 2.0).abs() < 1e-9);
        assert!((g.harmonics[0].0 - 1.0).abs() < 1e-4);
    }

    #[test]
    fn stepped_four_log_blocks() {
        let t: Vec<f64> = (0..=2000).map(|i| i as f64 * 1e-6).collect();
        let y: Vec<f64> = t.iter().map(|t| (2.0 * PI * 1e3 * t).sin()).collect();
        let f = fourier(&t, &y, "V(s)", 1e3, 3, None).unwrap();
        let log = format!(
            "Fourier components of V(s)\nstep 1\n{}step 2\n{}",
            f.log_body(),
            f.log_body()
        );
        let back = parse_four_log(&log);
        assert_eq!(back.len(), 2);
        assert!(
            back.iter()
                .all(|b| b.trace == "V(s)" && b.harmonics.len() == 3)
        );
    }
}
