//! `.net`: network parameters of a 1- or 2-port during `.ac`.
//!
//! The ports are the input source's terminals and the output node pair (or
//! the terminals of the output resistor). The port devices themselves (the
//! input source with its `Rser`, the output resistor) are not part of the
//! network. Two excitations of the linearized circuit (the input source
//! driven alone, then a unit current into the output port) give the port
//! voltages and the currents into the network, from which the admittance
//! matrix `Y = I V^-1` follows; Z, H and S are derived from it in the usual
//! way (S with power waves on real reference impedances Rin/Rout:
//! `S = R^-1/2 (1 - R Y)(1 + R Y)^-1 R^1/2`).
//!
//! Vector names and order match LTspice (oracle, conformance/circuits/net):
//! `S11 S21 S12 S22 Z11 Z21 Z12 Z22 Y11 Y21 Y12 Y22 H11 H21 H12 H22 Zout
//! Yout Zin Yin`, each suffixed with `(<input source>)`; a 1-port only has
//! `S11 Zin Yin`. They precede the ordinary `.ac` vectors.

use num_complex::Complex64;
use tspice_netlist::circuit::{ElementKind, FlatCircuit, NetSpec, OutputVar};
use tspice_sparse::LuSolver;
use tspice_wave::dataset::{VarKind, Variable};

use crate::SimError;
use crate::engine::Engine;
use crate::output::OutPlan;

type C = Complex64;

enum InPort {
    /// Voltage source: branch unknown, terminals.
    Vsrc { br: usize, p: usize, m: usize },
    /// Current source: terminals (the port's + terminal is the one the
    /// source pushes current into, `n-`).
    Isrc { p: usize, m: usize },
}

struct OutPort {
    p: usize,
    m: usize,
    /// The output resistor's current (`I(Rout)`), when the port is a resistor.
    res: Option<OutPlan>,
}

pub(crate) struct NetPlan {
    input: InPort,
    out: Option<OutPort>,
    rin: f64,
    rout: f64,
    name: String,
}

fn elem<'a>(ckt: &'a FlatCircuit, name: &str) -> Option<&'a tspice_netlist::circuit::Element> {
    ckt.elements
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case(name))
}

impl NetPlan {
    pub(crate) fn new(ckt: &FlatCircuit, eng: &Engine, spec: &NetSpec) -> Result<Self, SimError> {
        let src = elem(ckt, &spec.input_source).ok_or_else(|| {
            SimError::Setup(format!(".net: unknown input source {}", spec.input_source))
        })?;
        let (p, m) = (src.nodes[0] as usize, src.nodes[1] as usize);
        let name = ckt
            .display_names
            .get(&src.name)
            .cloned()
            .unwrap_or_else(|| src.name.clone());
        let (input, rin_dev) = match src.kind {
            ElementKind::VoltageSource => {
                let br = eng
                    .branch_of(&src.name)
                    .ok_or_else(|| SimError::Setup(format!(".net: no branch for {}", src.name)))?;
                let rser = src.params.get("rser").copied().filter(|r| *r > 0.0);
                (InPort::Vsrc { br, p, m }, rser)
            }
            ElementKind::CurrentSource => (InPort::Isrc { p, m }, None),
            _ => {
                return Err(SimError::Setup(format!(
                    ".net: {} is not an independent source",
                    src.name
                )));
            }
        };
        let mut rout_dev = None;
        let out = match &spec.output {
            None => None,
            Some(OutputVar::Voltage(a, b)) => Some(OutPort {
                p: *a as usize,
                m: *b as usize,
                res: None,
            }),
            Some(OutputVar::Current(r)) => {
                let e = elem(ckt, r)
                    .filter(|e| e.kind == ElementKind::Resistor)
                    .ok_or_else(|| {
                        SimError::Setup(format!(".net: output I({r}) must be a resistor"))
                    })?;
                rout_dev = e.params.get("r").copied().filter(|r| *r != 0.0);
                let disp = ckt
                    .display_names
                    .get(&e.name)
                    .cloned()
                    .unwrap_or_else(|| e.name.clone());
                let plan = OutPlan::new(eng, &[format!("I({disp})")]);
                if plan.vars.len() != 1 {
                    return Err(SimError::Setup(format!(
                        ".net: no current for resistor {disp}"
                    )));
                }
                Some(OutPort {
                    p: e.nodes[0] as usize,
                    m: e.nodes[1] as usize,
                    res: Some(plan),
                })
            }
        };
        Ok(NetPlan {
            input,
            out,
            rin: spec.rin.or(rin_dev).unwrap_or(1.0),
            rout: spec.rout.or(rout_dev).unwrap_or(1.0),
            name,
        })
    }

    pub(crate) fn vars(&self) -> Vec<Variable> {
        let names: &[&str] = if self.out.is_some() {
            &[
                "S11", "S21", "S12", "S22", "Z11", "Z21", "Z12", "Z22", "Y11", "Y21", "Y12", "Y22",
                "H11", "H21", "H12", "H22", "Zout", "Yout", "Zin", "Yin",
            ]
        } else {
            &["S11", "Zin", "Yin"]
        };
        names
            .iter()
            .map(|n| Variable {
                name: format!("{n}({})", self.name),
                kind: match *n {
                    "S11" | "S21" | "S12" | "S22" => VarKind::SParam,
                    "H21" | "H12" => VarKind::HParam,
                    n if n.starts_with('Z') || n == "H11" => VarKind::Impedance,
                    _ => VarKind::Admittance,
                },
            })
            .collect()
    }

    /// Port voltages and currents into the network for one solution `x`.
    fn port1(&self, x: &[C], excited: bool) -> (C, C) {
        match self.input {
            InPort::Vsrc { br, p, m } => (x[p] - x[m], -x[br]),
            InPort::Isrc { p, m } => (
                x[m] - x[p],
                if excited {
                    C::new(1.0, 0.0)
                } else {
                    C::default()
                },
            ),
        }
    }

    fn port2(&self, eng: &Engine, x: &[C], omega: f64, injected: f64) -> (C, C) {
        let o = self.out.as_ref().expect("2-port");
        let mut i = C::new(injected, 0.0);
        if let Some(plan) = &o.res {
            let mut v = Vec::new();
            plan.values_ac(eng, x, omega, &mut v);
            i -= v[0];
        }
        (x[o.p] - x[o.m], i)
    }

    /// Network parameters at one frequency, with `lu` holding the factored
    /// AC matrix. `rhs` is scratch space of the system size.
    pub(crate) fn compute(
        &self,
        eng: &Engine,
        lu: &mut LuSolver<C>,
        rhs: &mut [C],
        omega: f64,
    ) -> Vec<C> {
        let zero = C::default();
        let one = C::new(1.0, 0.0);
        // excitation 1: the input source alone
        rhs.iter_mut().for_each(|v| *v = zero);
        match self.input {
            InPort::Vsrc { br, .. } => rhs[br] = one,
            InPort::Isrc { p, m } => {
                rhs[p] -= one;
                rhs[m] += one;
            }
        }
        rhs[0] = zero;
        lu.solve(&mut rhs[1..]);
        rhs[0] = zero;
        let (v1a, i1a) = self.port1(rhs, true);
        let Some(o) = &self.out else {
            let y = i1a / v1a;
            let z = one / y;
            let s = (one - y * self.rin) / (one + y * self.rin);
            return vec![s, z, y];
        };
        let (v2a, i2a) = self.port2(eng, rhs, omega, 0.0);
        // excitation 2: unit current into the output port
        rhs.iter_mut().for_each(|v| *v = zero);
        rhs[o.p] += one;
        rhs[o.m] -= one;
        rhs[0] = zero;
        lu.solve(&mut rhs[1..]);
        rhs[0] = zero;
        let (v1b, i1b) = self.port1(rhs, false);
        let (v2b, i2b) = self.port2(eng, rhs, omega, 1.0);
        // Y = I * V^-1
        let vi = inv2([[v1a, v1b], [v2a, v2b]]);
        let y = mul2([[i1a, i1b], [i2a, i2b]], vi);
        let z = inv2(y);
        let dy = y[0][0] * y[1][1] - y[0][1] * y[1][0];
        let h = [
            [one / y[0][0], -y[0][1] / y[0][0]],
            [y[1][0] / y[0][0], dy / y[0][0]],
        ];
        // S = R^-1/2 (1 - R Y)(1 + R Y)^-1 R^1/2
        let r = [self.rin, self.rout];
        let ry = [
            [y[0][0] * r[0], y[0][1] * r[0]],
            [y[1][0] * r[1], y[1][1] * r[1]],
        ];
        let a = [[one - ry[0][0], -ry[0][1]], [-ry[1][0], one - ry[1][1]]];
        let b = inv2([[one + ry[0][0], ry[0][1]], [ry[1][0], one + ry[1][1]]]);
        let sab = mul2(a, b);
        let sq = [r[0].sqrt(), r[1].sqrt()];
        let mut s = [[zero; 2]; 2];
        for i in 0..2 {
            for j in 0..2 {
                s[i][j] = sab[i][j] * sq[j] / sq[i];
            }
        }
        let yin = y[0][0] - y[0][1] * y[1][0] / (y[1][1] + 1.0 / self.rout);
        let yout = y[1][1] - y[0][1] * y[1][0] / (y[0][0] + 1.0 / self.rin);
        vec![
            s[0][0],
            s[1][0],
            s[0][1],
            s[1][1],
            z[0][0],
            z[1][0],
            z[0][1],
            z[1][1],
            y[0][0],
            y[1][0],
            y[0][1],
            y[1][1],
            h[0][0],
            h[1][0],
            h[0][1],
            h[1][1],
            one / yout,
            yout,
            one / yin,
            yin,
        ]
    }
}

fn inv2(m: [[C; 2]; 2]) -> [[C; 2]; 2] {
    let d = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    [[m[1][1] / d, -m[0][1] / d], [-m[1][0] / d, m[0][0] / d]]
}

fn mul2(a: [[C; 2]; 2], b: [[C; 2]; 2]) -> [[C; 2]; 2] {
    let mut o = [[C::default(); 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            o[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j];
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_by_two_algebra() {
        let m = [
            [C::new(2.0, 1.0), C::new(0.5, 0.0)],
            [C::new(-1.0, 0.0), C::new(3.0, -2.0)],
        ];
        let p = mul2(m, inv2(m));
        assert!((p[0][0] - 1.0).norm() < 1e-12 && p[0][1].norm() < 1e-12);
        assert!((p[1][1] - 1.0).norm() < 1e-12 && p[1][0].norm() < 1e-12);
    }
}
