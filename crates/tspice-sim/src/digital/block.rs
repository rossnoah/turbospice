//! User blocks: the host side of the block interface (milestone 2 of
//! docs/ideas/MIXED-SIGNAL.md), behind the `blocks` cargo feature.
//!
//! **Scaffold.** A block is a process of the digital kernel with typed
//! ports, written against the [`Block`] trait. Its outputs carry their own
//! delays and it can ask to be woken at a time of its choosing, so its
//! timing is exact against the analog side (the kernel's lookahead turns its
//! output changes into breakpoints like any primitive's). The only blocks so
//! far are built in ([`registry`]). Still to do: the WebAssembly host
//! (wasmtime) that implements [`Block`] for a sandboxed `.wasm` module, the
//! WIT interface and SDKs, generated symbols and the MCP `block_*` tools.
//!
//! A block never sees a rejected time point and never rolls back: the kernel
//! runs only at accepted points; lookahead and operating-point rounds run on
//! copies made with [`Block::snapshot`] (for a WASM instance, a copy of its
//! linear memory).

use std::collections::BTreeMap;

use tspice_wave::dataset::{Logic, LogicWord};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortDir {
    In,
    Out,
}

/// A port: a bit (`width` 1) or a bus, least significant bit first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortDesc {
    pub name: String,
    pub dir: PortDir,
    pub width: u32,
}

/// What an evaluation returns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EvalResult {
    /// Output changes: (output index among the output ports, value, delay
    /// from now). Delays are ignored at the operating point.
    pub outputs: Vec<(usize, LogicWord, f64)>,
    /// Absolute time at which to be evaluated again even if no input
    /// changes (timers).
    pub wake_at: Option<f64>,
}

/// A user block instance.
pub trait Block: Send {
    /// Ports in pin order (outputs and inputs in any order).
    fn ports(&self) -> Vec<PortDesc>;

    /// Evaluate at time `t` with the present input values (one word per
    /// input port, in port order). `init`: operating-point initialisation
    /// (no history; settle to a consistent state).
    fn eval(&mut self, t: f64, inputs: &[LogicWord], init: bool) -> EvalResult;

    /// An independent copy of the instance and its state.
    fn snapshot(&self) -> Box<dyn Block>;
}

/// Builds an instance from its numeric parameters.
pub type Factory = fn(&BTreeMap<String, f64>) -> Result<Box<dyn Block>, String>;

/// Built-in blocks by type name.
pub fn registry() -> &'static [(&'static str, Factory)] {
    &[("pwm", Pwm::create)]
}

pub fn create(kind: &str, params: &BTreeMap<String, f64>) -> Result<Box<dyn Block>, String> {
    registry()
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(kind))
        .map(|(_, f)| f(params))
        .unwrap_or_else(|| Err(format!("unknown block type `{kind}`")))
}

/// A boxed block that the kernel can clone (lookahead).
pub struct BlockBox(pub Box<dyn Block>);

impl Clone for BlockBox {
    fn clone(&self) -> Self {
        BlockBox(self.0.snapshot())
    }
}

impl std::fmt::Debug for BlockBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BlockBox")
    }
}

/// Example block: a PWM generator. Ports: `out` (bit), `duty` (`bits`
/// wide). The output is high for duty / 2^bits of every `period`; the duty
/// cycle is read at the start of each period. Every edge is a timer
/// wake-up, so its time is exact.
#[derive(Debug, Clone)]
struct Pwm {
    period: f64,
    bits: u32,
    /// Index of the next period start.
    n: u64,
    fall_at: f64,
    high: bool,
}

impl Pwm {
    fn create(p: &BTreeMap<String, f64>) -> Result<Box<dyn Block>, String> {
        let period = p.get("period").copied().unwrap_or(0.0);
        if period <= 0.0 || !period.is_finite() {
            return Err("pwm: period must be > 0".into());
        }
        let bits = p.get("bits").copied().unwrap_or(8.0) as u32;
        if !(1..=32).contains(&bits) {
            return Err("pwm: bits must be 1..32".into());
        }
        Ok(Box::new(Pwm {
            period,
            bits,
            n: 0,
            fall_at: 0.0,
            high: false,
        }))
    }
}

impl Block for Pwm {
    fn ports(&self) -> Vec<PortDesc> {
        vec![
            PortDesc {
                name: "out".into(),
                dir: PortDir::Out,
                width: 1,
            },
            PortDesc {
                name: "duty".into(),
                dir: PortDir::In,
                width: self.bits,
            },
        ]
    }

    fn eval(&mut self, t: f64, inputs: &[LogicWord], init: bool) -> EvalResult {
        let start = |n: u64| n as f64 * self.period;
        if init {
            self.n = 0;
        }
        let mut out = None;
        // a period starts: latch the duty cycle
        while start(self.n) <= t {
            let duty = inputs[0].value(self.bits);
            let full = (1u64 << self.bits) as f64;
            match duty {
                Some(d) => {
                    self.fall_at = start(self.n) + d as f64 / full * self.period;
                    self.high = d > 0;
                    out = Some(if self.high { Logic::One } else { Logic::Zero });
                }
                None => {
                    self.fall_at = start(self.n);
                    self.high = false;
                    out = Some(Logic::X);
                }
            }
            self.n += 1;
        }
        if self.high && self.fall_at <= t {
            self.high = false;
            out = Some(Logic::Zero);
        }
        let next = if self.high {
            self.fall_at
        } else {
            start(self.n)
        };
        EvalResult {
            outputs: out
                .map(|v| vec![(0, LogicWord::from_bits([v]), 0.0)])
                .unwrap_or_default(),
            wake_at: Some(next),
        }
    }

    fn snapshot(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pwm_block_timing() {
        let mut p = BTreeMap::new();
        p.insert("period".to_string(), 10.0);
        p.insert("bits".to_string(), 2.0);
        let mut b = create("pwm", &p).unwrap();
        let duty = |d: u64| {
            [LogicWord::from_bits(
                (0..2).map(|i| crate::digital::prims::bit((d >> i) & 1 == 1)),
            )]
        };
        let r = b.eval(0.0, &duty(1), true);
        assert_eq!(r.outputs[0].1.bit(0), Logic::One);
        assert_eq!(r.wake_at, Some(2.5));
        let r = b.eval(2.5, &duty(3), false);
        assert_eq!(r.outputs[0].1.bit(0), Logic::Zero);
        assert_eq!(r.wake_at, Some(10.0));
        // the new duty cycle applies from the next period
        let r = b.eval(10.0, &duty(3), false);
        assert_eq!(r.outputs[0].1.bit(0), Logic::One);
        assert_eq!(r.wake_at, Some(17.5));
        assert!(create("nope", &p).is_err());
    }
}
