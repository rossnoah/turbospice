//! Linear controlled sources E (VCVS), F (CCCS), G (VCCS), H (CCVS).

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, ElementKind};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, OutVar, States, UnknownAlloc, dev_display};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    E,
    F,
    G,
    H,
}

#[derive(Debug, Clone)]
struct Ctl {
    name: String,
    kind: Kind,
    a: usize,
    b: usize,
    /// Controlling nodes (E/G).
    cp: usize,
    cn: usize,
    /// Controlling source name (F/H) and its branch.
    ctl_name: String,
    cbr: usize,
    gain: f64,
    /// Own branch (E/H).
    br: usize,
    h: [usize; 6],
}

#[derive(Debug, Default)]
pub struct ControlledGroup {
    devs: Vec<Ctl>,
}

impl ControlledGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let kind = match e.kind {
            ElementKind::Vcvs => Kind::E,
            ElementKind::Cccs => Kind::F,
            ElementKind::Vccs => Kind::G,
            ElementKind::Ccvs => Kind::H,
            _ => unreachable!(),
        };
        let gain = param(
            e,
            &[
                "gain",
                "value",
                "e",
                "f",
                "g",
                "h",
                "transconductance",
                "transresistance",
            ],
        )
        .ok_or_else(|| SimError::Setup(format!("{}: missing gain", e.name)))?;
        let (cp, cn, ctl_name) = match kind {
            Kind::E | Kind::G => {
                if e.nodes.len() < 4 {
                    return Err(SimError::Setup(format!("{}: expected 4 nodes", e.name)));
                }
                (e.nodes[2] as usize, e.nodes[3] as usize, String::new())
            }
            Kind::F | Kind::H => {
                let c = e
                    .control
                    .clone()
                    .or_else(|| e.extra.first().cloned())
                    .ok_or_else(|| {
                        SimError::Setup(format!("{}: missing controlling source", e.name))
                    })?;
                (0, 0, c)
            }
        };
        self.devs.push(Ctl {
            name: e.name.clone(),
            kind,
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            cp,
            cn,
            ctl_name,
            cbr: 0,
            gain,
            br: 0,
            h: [0; 6],
        });
        Ok(())
    }
}

impl DeviceGroup for ControlledGroup {
    fn kind(&self) -> &'static str {
        "EFGH"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if matches!(d.kind, Kind::E | Kind::H) {
                d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if matches!(d.kind, Kind::F | Kind::H) {
                d.cbr = m.branch_of(&d.ctl_name).ok_or_else(|| {
                    SimError::Setup(format!(
                        "{}: unknown controlling source {}",
                        d.name, d.ctl_name
                    ))
                })?;
            }
            d.h = match d.kind {
                Kind::E => [
                    m.entry(d.a, d.br),
                    m.entry(d.b, d.br),
                    m.entry(d.br, d.a),
                    m.entry(d.br, d.b),
                    m.entry(d.br, d.cp),
                    m.entry(d.br, d.cn),
                ],
                Kind::G => {
                    let v = m.vccs(d.a, d.b, d.cp, d.cn);
                    [v[0], v[1], v[2], v[3], 0, 0]
                }
                Kind::F => [m.entry(d.a, d.cbr), m.entry(d.b, d.cbr), 0, 0, 0, 0],
                Kind::H => [
                    m.entry(d.a, d.br),
                    m.entry(d.b, d.br),
                    m.entry(d.br, d.a),
                    m.entry(d.br, d.b),
                    m.entry(d.br, d.cbr),
                    0,
                ],
            };
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &self.devs {
            let h = &d.h;
            match d.kind {
                Kind::E => {
                    c.add(h[0], 1.0);
                    c.add(h[1], -1.0);
                    c.add(h[2], 1.0);
                    c.add(h[3], -1.0);
                    c.add(h[4], -d.gain);
                    c.add(h[5], d.gain);
                }
                Kind::G => c.stamp_vccs(&[h[0], h[1], h[2], h[3]], d.gain),
                Kind::F => {
                    c.add(h[0], d.gain);
                    c.add(h[1], -d.gain);
                }
                Kind::H => {
                    c.add(h[0], 1.0);
                    c.add(h[1], -1.0);
                    c.add(h[2], 1.0);
                    c.add(h[3], -1.0);
                    c.add(h[4], -d.gain);
                }
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            let h = &d.h;
            match d.kind {
                Kind::E => {
                    c.add_re(h[0], 1.0);
                    c.add_re(h[1], -1.0);
                    c.add_re(h[2], 1.0);
                    c.add_re(h[3], -1.0);
                    c.add_re(h[4], -d.gain);
                    c.add_re(h[5], d.gain);
                }
                Kind::G => c.stamp_vccs(&[h[0], h[1], h[2], h[3]], Complex64::new(d.gain, 0.0)),
                Kind::F => {
                    c.add_re(h[0], d.gain);
                    c.add_re(h[1], -d.gain);
                }
                Kind::H => {
                    c.add_re(h[0], 1.0);
                    c.add_re(h[1], -1.0);
                    c.add_re(h[2], 1.0);
                    c.add_re(h[3], -1.0);
                    c.add_re(h[4], -d.gain);
                }
            }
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
            out.push(match d.kind {
                Kind::E | Kind::H => x[d.br],
                Kind::G => d.gain * (x[d.cp] - x[d.cn]),
                Kind::F => d.gain * x[d.cbr],
            });
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push(match d.kind {
                Kind::E | Kind::H => x[d.br],
                Kind::G => (x[d.cp] - x[d.cn]) * d.gain,
                Kind::F => x[d.cbr] * d.gain,
            });
        }
    }
}
