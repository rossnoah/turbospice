//! Independent voltage and current sources.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, SourceSpec};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, States, TruncCtx,
    UnknownAlloc, dev_display,
};
use crate::waveform::Waveform;

fn ac_phasor(e: &Element) -> Complex64 {
    match &e.ac {
        Some(ac) => Complex64::from_polar(ac.mag, ac.phase_deg.to_radians()),
        None => match param(e, &["acmag", "ac"]) {
            Some(m) => Complex64::from_polar(m, param(e, &["acphase"]).unwrap_or(0.0).to_radians()),
            None => Complex64::new(0.0, 0.0),
        },
    }
}

fn waveform_of(e: &Element) -> Result<Waveform, SimError> {
    let spec = match &e.source {
        Some(s) => s.clone(),
        None => SourceSpec::Dc(param(e, &["dc", "value", "v", "i"]).unwrap_or(0.0)),
    };
    Waveform::from_spec(&spec).map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))
}

#[derive(Debug, Clone)]
struct VSource {
    name: String,
    a: usize,
    b: usize,
    br: usize,
    wave: Waveform,
    dc_override: Option<f64>,
    ac: Complex64,
    rser: f64,
    cpar: f64,
    qpar: usize,
    hkcl: [usize; 4],
    hbb: usize,
    hab: [usize; 4],
}

#[derive(Debug, Default)]
pub struct VSourceGroup {
    devs: Vec<VSource>,
}

impl VSourceGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        self.devs.push(VSource {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            br: 0,
            wave: waveform_of(e)?,
            dc_override: None,
            ac: ac_phasor(e),
            rser: param(e, &["rser"]).unwrap_or(0.0),
            cpar: param(e, &["cpar"]).unwrap_or(0.0),
            qpar: 0,
            hkcl: [0; 4],
            hbb: 0,
            hab: [0; 4],
        });
        Ok(())
    }
}

impl VSource {
    fn value(&self, c: &LoadCtx) -> f64 {
        let v = if c.is_tran() {
            self.wave.value(c.time)
        } else {
            self.dc_override.unwrap_or_else(|| self.wave.dc_value())
        };
        v * c.src_factor
    }
}

impl DeviceGroup for VSourceGroup {
    fn kind(&self) -> &'static str {
        "V"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
            if d.cpar != 0.0 {
                d.qpar = a.states(2);
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.hkcl = [
                m.entry(d.a, d.br),
                m.entry(d.b, d.br),
                m.entry(d.br, d.a),
                m.entry(d.br, d.b),
            ];
            d.hbb = m.entry(d.br, d.br);
            if d.cpar != 0.0 {
                d.hab = m.conductance(d.a, d.b);
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &self.devs {
            c.add(d.hkcl[0], 1.0);
            c.add(d.hkcl[1], -1.0);
            c.add(d.hkcl[2], 1.0);
            c.add(d.hkcl[3], -1.0);
            if d.rser != 0.0 {
                c.add(d.hbb, -d.rser);
            }
            let v = d.value(c);
            c.rhs[d.br] += v;
            if d.cpar != 0.0 {
                let vab = c.x[d.a] - c.x[d.b];
                c.st.s[0][d.qpar] = d.cpar * vab;
                let ag0 = c.integrate(d.qpar);
                if ag0 != 0.0 {
                    let geq = ag0 * d.cpar;
                    let ceq = c.st.s[0][d.qpar + 1] - geq * vab;
                    c.stamp_g(&d.hab, geq);
                    c.stamp_i(d.a, d.b, ceq);
                }
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.add_re(d.hkcl[0], 1.0);
            c.add_re(d.hkcl[1], -1.0);
            c.add_re(d.hkcl[2], 1.0);
            c.add_re(d.hkcl[3], -1.0);
            if d.rser != 0.0 {
                c.add_re(d.hbb, -d.rser);
            }
            if d.cpar != 0.0 {
                c.stamp_c(&d.hab, d.cpar);
            }
            c.rhs[d.br] += d.ac;
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // Rser is a noisy resistor (oracle: `v(V1)` appears, also for the
        // .noise input source)
        for d in &self.devs {
            if d.rser > 0.0 {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Branch(d.br),
                    psd: 4.0 * c.kt() * d.rser,
                });
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            if d.cpar != 0.0 {
                dt = dt.min(c.charge_step(d.qpar));
            }
        }
        dt
    }
    fn next_breakpoint(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| !d.wave.soft_corners())
            .map(|d| d.wave.next_breakpoint(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn next_corner(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| d.wave.soft_corners())
            .map(|d| d.wave.next_breakpoint(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn time_hints(&self) -> (f64, f64) {
        let mut f = f64::INFINITY;
        let mut m = f64::INFINITY;
        for d in &self.devs {
            f = f.min(d.wave.min_feature());
            m = m.min(d.wave.max_step_hint());
        }
        (f, m)
    }
    fn resolve_tran(&mut self, tstep: f64, tstop: f64) {
        for d in &mut self.devs {
            d.wave.resolve_tran(tstep, tstop);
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
            out.push(x[d.br]);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push(x[d.br]);
        }
    }
    fn set_dc_override(&mut self, name: &str, value: Option<f64>) -> bool {
        for d in &mut self.devs {
            if d.name.eq_ignore_ascii_case(name) {
                d.dc_override = value;
                return true;
            }
        }
        false
    }
    fn dc_value_of(&self, name: &str) -> Option<f64> {
        self.devs
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(name))
            .map(|d| d.dc_override.unwrap_or_else(|| d.wave.dc_value()))
    }
}

// ------------------------------------------------------------ current source

#[derive(Debug, Clone)]
struct ISource {
    name: String,
    a: usize,
    b: usize,
    wave: Waveform,
    dc_override: Option<f64>,
    ac: Complex64,
    /// Last value (for output).
    last: f64,
}

#[derive(Debug, Default)]
pub struct ISourceGroup {
    devs: Vec<ISource>,
}

impl ISourceGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        self.devs.push(ISource {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            wave: waveform_of(e)?,
            dc_override: None,
            ac: ac_phasor(e),
            last: 0.0,
        });
        Ok(())
    }
}

impl DeviceGroup for ISourceGroup {
    fn kind(&self) -> &'static str {
        "I"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_matrix(&mut self, _m: &mut MatrixAlloc) -> Result<(), SimError> {
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            let v = if c.is_tran() {
                d.wave.value(c.time)
            } else {
                d.dc_override.unwrap_or_else(|| d.wave.dc_value())
            };
            d.last = if c.is_tran() { v * c.src_factor } else { v };
            c.stamp_i(d.a, d.b, v * c.src_factor);
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.rhs[d.a] -= d.ac;
            c.rhs[d.b] += d.ac;
        }
    }
    fn next_breakpoint(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| !d.wave.soft_corners())
            .map(|d| d.wave.next_breakpoint(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn next_corner(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| d.wave.soft_corners())
            .map(|d| d.wave.next_breakpoint(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn time_hints(&self) -> (f64, f64) {
        let mut f = f64::INFINITY;
        let mut m = f64::INFINITY;
        for d in &self.devs {
            f = f.min(d.wave.min_feature());
            m = m.min(d.wave.max_step_hint());
        }
        (f, m)
    }
    fn resolve_tran(&mut self, tstep: f64, tstop: f64) {
        for d in &mut self.devs {
            d.wave.resolve_tran(tstep, tstop);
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
    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.push(d.last);
        }
    }
    fn eval_outputs_ac(&self, _x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push(d.ac);
        }
    }
    fn set_dc_override(&mut self, name: &str, value: Option<f64>) -> bool {
        for d in &mut self.devs {
            if d.name.eq_ignore_ascii_case(name) {
                d.dc_override = value;
                return true;
            }
        }
        false
    }
    fn dc_value_of(&self, name: &str) -> Option<f64> {
        self.devs
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(name))
            .map(|d| d.dc_override.unwrap_or_else(|| d.wave.dc_value()))
    }
}
