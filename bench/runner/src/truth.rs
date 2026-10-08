//! Analytic references written by `bench/gen/truth.py`.
//!
//! - `modes`:    y(t) = offset + sum_j scale_j * M_mj(t - t_j),
//!   M(x) = a0 + a1 x + sum_k Re(r_k e^{p_k x}) for x >= 0, else 0.
//! - `rational`: H(z) = N(z)/D(z), z = j 2 pi f / w0 (ascending coefficients).
//! - `noise`:    S(f) = sqrt(sum_k c_k |N_k(z)/D_k(z)|^2).
//! - `samples`:  tabulated (x, y), linearly interpolated (log-x when `logx`).
//! - `op`:       node values at the operating point.

use crate::wave::Wave;
use num_complex::Complex64;
use serde_json::Value;

fn arr(v: &Value) -> Vec<f64> {
    v.as_array()
        .map(|a| a.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}

fn pairs(v: &Value) -> Vec<Complex64> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|p| {
                    let q = arr(p);
                    Complex64::new(q[0], q[1])
                })
                .collect()
        })
        .unwrap_or_default()
}

pub struct Mode {
    a0: f64,
    a1: f64,
    poles: Vec<Complex64>,
    res: Vec<Complex64>,
}

impl Mode {
    fn eval(&self, x: f64) -> f64 {
        if x < 0.0 {
            return 0.0;
        }
        let mut y = self.a0 + self.a1 * x;
        for (p, r) in self.poles.iter().zip(&self.res) {
            y += (r * (p * x).exp()).re;
        }
        y
    }
}

fn poly(c: &[f64], z: Complex64) -> Complex64 {
    c.iter()
        .rev()
        .fold(Complex64::new(0.0, 0.0), |acc, &k| acc * z + k)
}

/// A truth object that can be evaluated at any x.
pub enum Truth {
    Modes {
        offset: f64,
        modes: Vec<Mode>,
        terms: Vec<(f64, f64, usize)>,
    },
    Rational {
        w0: f64,
        num: Vec<f64>,
        den: Vec<f64>,
    },
    Noise {
        terms: Vec<(f64, f64, Vec<f64>, Vec<f64>)>,
    },
    Samples(Wave, bool),
    Op(Vec<(String, f64)>),
}

impl Truth {
    pub fn parse(v: &Value) -> Option<Truth> {
        let kind = v.get("kind")?.as_str()?;
        Some(match kind {
            "modes" => Truth::Modes {
                offset: v.get("offset")?.as_f64()?,
                modes: v
                    .get("modes")?
                    .as_array()?
                    .iter()
                    .map(|m| Mode {
                        a0: m["a0"].as_f64().unwrap_or(0.0),
                        a1: m["a1"].as_f64().unwrap_or(0.0),
                        poles: pairs(&m["poles"]),
                        res: pairs(&m["res"]),
                    })
                    .collect(),
                terms: v
                    .get("terms")?
                    .as_array()?
                    .iter()
                    .map(|t| {
                        let a = arr(t);
                        (a[0], a[1], a[2] as usize)
                    })
                    .collect(),
            },
            "rational" => Truth::Rational {
                w0: v.get("w0")?.as_f64()?,
                num: arr(v.get("num")?),
                den: arr(v.get("den")?),
            },
            "noise" => Truth::Noise {
                terms: v
                    .get("terms")?
                    .as_array()?
                    .iter()
                    .map(|t| {
                        (
                            t["c"].as_f64().unwrap_or(0.0),
                            t["w0"].as_f64().unwrap_or(1.0),
                            arr(&t["num"]),
                            arr(&t["den"]),
                        )
                    })
                    .collect(),
            },
            "samples" => Truth::Samples(
                Wave {
                    x: arr(v.get("x")?),
                    re: arr(v.get("y")?),
                    im: vec![],
                },
                v.get("logx").and_then(Value::as_bool).unwrap_or(false),
            ),
            "op" => Truth::Op(
                v.get("values")?
                    .as_object()?
                    .iter()
                    .filter_map(|(k, x)| Some((k.to_ascii_lowercase(), x.as_f64()?)))
                    .collect(),
            ),
            _ => return None,
        })
    }

    /// Value at x (time, frequency or sweep value). Complex for `rational`.
    pub fn eval(&self, x: f64) -> Complex64 {
        match self {
            Truth::Modes {
                offset,
                modes,
                terms,
            } => {
                let mut y = *offset;
                for &(t0, sc, mi) in terms {
                    y += sc * modes[mi].eval(x - t0);
                }
                Complex64::new(y, 0.0)
            }
            Truth::Rational { w0, num, den } => {
                let z = Complex64::new(0.0, 2.0 * std::f64::consts::PI * x / w0);
                poly(num, z) / poly(den, z)
            }
            Truth::Noise { terms } => {
                let mut s = 0.0;
                for (c, w0, n, d) in terms {
                    let z = Complex64::new(0.0, 2.0 * std::f64::consts::PI * x / w0);
                    s += c * (poly(n, z) / poly(d, z)).norm_sqr();
                }
                Complex64::new(s.sqrt(), 0.0)
            }
            Truth::Samples(w, logx) => w.at(x, *logx),
            Truth::Op(_) => Complex64::new(f64::NAN, 0.0),
        }
    }

    /// Sample this truth on `xs` as a waveform (complex for AC).
    pub fn sample(&self, xs: &[f64], complex: bool) -> Wave {
        let vals: Vec<Complex64> = xs.iter().map(|&x| self.eval(x)).collect();
        Wave {
            x: xs.to_vec(),
            re: vals.iter().map(|c| c.re).collect(),
            im: if complex {
                vals.iter().map(|c| c.im).collect()
            } else {
                vec![]
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc_step_modes() {
        // G(x) = L^-1{1/((1+s) s^2)} = x - 1 + e^-x; unit ramp from 0 to 1 over 1 s
        let v = serde_json::json!({"kind": "modes", "offset": 0.0,
            "modes": [{"a0": -1.0, "a1": 1.0, "poles": [[-1.0, 0.0]], "res": [[1.0, 0.0]]}],
            "terms": [[0.0, 1.0, 0], [1.0, -1.0, 0]]});
        let t = Truth::parse(&v).unwrap();
        assert!(t.eval(0.0).re.abs() < 1e-15);
        let y10 = t.eval(10.0).re;
        let exact = 1.0 - ((1.0f64).exp() - 1.0) * (-10.0f64).exp();
        assert!((y10 - exact).abs() < 1e-12, "{y10} {exact}");
    }

    #[test]
    fn rational_lowpass() {
        let v = serde_json::json!({"kind": "rational", "w0": 1.0, "num": [1.0], "den": [1.0, 1.0]});
        let t = Truth::parse(&v).unwrap();
        let h = t.eval(1.0 / (2.0 * std::f64::consts::PI));
        assert!((h.norm() - 0.5f64.sqrt()).abs() < 1e-12);
    }
}
