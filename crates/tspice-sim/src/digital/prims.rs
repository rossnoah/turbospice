//! Built-in digital primitives (gates, flip-flops, latches, counters, shift
//! registers, multiplexers, comparators, RAM/ROM, clocks, clocked ADCs).
//!
//! 4-state semantics follow the usual HDL conventions (IEEE 1364 truth
//! tables): a Z input reads as X; a controlling value decides a gate even
//! when other inputs are X (0 for AND, 1 for OR); X anywhere else gives X.
//! A clock edge is a 0 -> 1 change; 0 -> X and X -> 1 are "maybe" edges,
//! after which a flip-flop whose next value differs from its present one
//! becomes X.

use tspice_wave::dataset::Logic;
#[cfg(feature = "blocks")]
use tspice_wave::dataset::LogicWord;

/// What a process sees when it is evaluated.
pub struct EvalCtx {
    pub t: f64,
    /// Operating-point initialisation: no clock edges, initial states.
    pub init: bool,
    /// Woken by its own timer (not by an input change).
    pub woken: bool,
    /// Voltage of the sampled analog node (clocked ADC).
    pub analog: Option<f64>,
    /// Set to ask for a wake-up at that time.
    pub wake_at: Option<f64>,
    /// Per-output delays overriding the process's `tplh`/`tphl` (NaN: no
    /// override); empty for the built-in primitives.
    pub delays: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateOp {
    Buf,
    Inv,
    And,
    Nand,
    Or,
    Nor,
    Xor,
    Xnor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Lt,
    Le,
    Eq,
    Ne,
    Gt,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FfKind {
    D,
    Jk,
    T,
}

/// Which optional pins a sequential primitive has.
#[derive(Debug, Clone, Copy, Default)]
pub struct Opt {
    pub rst: bool,
    pub set: bool,
}

#[derive(Debug, Clone)]
pub enum Prim {
    Gate(GateOp),
    /// ins: a, en; out: y (Z when en = 0).
    Tbuf,
    /// ins: sel (nsel bits), then 2^nsel data words of `w` bits.
    Mux {
        w: usize,
        nsel: usize,
    },
    /// Edge-triggered flip-flop. ins: data pins (d | j k | t), clk,
    /// [rst], [set]; outs: q, qb.
    Ff {
        kind: FfKind,
        opt: Opt,
        q: Logic,
        ic: Logic,
        prev_clk: Logic,
    },
    /// Transparent-high D latch. ins: d, en, [rst], [set]; outs: q, qb.
    Latch {
        opt: Opt,
        q: Logic,
        ic: Logic,
    },
    /// Binary counter. ins: clk, [rst], [en], [up]; outs: w bits.
    Counter {
        w: usize,
        modulus: u64,
        count: Option<u64>,
        ic: Option<u64>,
        prev_clk: Logic,
        has_rst: bool,
        has_en: bool,
        has_up: bool,
    },
    /// Shift register: on a clock edge bit 0 takes d, bit i takes bit i-1.
    /// ins: clk, d, [rst]; outs: w bits.
    Shift {
        bits: Vec<Logic>,
        ic: Vec<Logic>,
        prev_clk: Logic,
        has_rst: bool,
    },
    /// Unsigned magnitude comparator. ins: a (wa bits), b (wb bits).
    Cmp {
        op: CmpOp,
        wa: usize,
    },
    /// Constant outputs.
    Const(Vec<Logic>),
    /// Synchronous-write, asynchronous-read RAM. ins: addr (aw bits),
    /// din (w bits), we, clk; outs: dout (w bits).
    Ram {
        aw: usize,
        w: usize,
        mem: Vec<Option<u64>>,
        prev_clk: Logic,
    },
    /// ROM. ins: addr (aw bits); outs: w bits.
    Rom {
        mem: Vec<u64>,
    },
    /// Clock: low until `delay`, then high for duty*period at the start of
    /// every period.
    Clock {
        period: f64,
        duty: f64,
        delay: f64,
        /// Index of the next toggle (even: rising).
        n: u64,
    },
    /// Clocked ADC: samples its analog node on a rising clock edge.
    /// ins: clk; outs: code bits.
    Adc {
        q: Quant,
        prev_clk: Logic,
    },
    /// A user block (`blocks` feature). ins/outs: the input/output ports'
    /// bits, port after port, least significant first.
    #[cfg(feature = "blocks")]
    Block {
        b: super::block::BlockBox,
        in_widths: Vec<u32>,
        out_widths: Vec<u32>,
    },
}

/// ADC quantizer: `code = round((v - voffset) / vlsb)`, saturated.
#[derive(Debug, Clone, Copy)]
pub struct Quant {
    pub bits: u32,
    pub vlsb: f64,
    pub voffset: f64,
    pub signed: bool,
}

impl Quant {
    pub fn min(&self) -> i64 {
        if self.signed {
            -(1i64 << (self.bits - 1))
        } else {
            0
        }
    }
    pub fn max(&self) -> i64 {
        if self.signed {
            (1i64 << (self.bits - 1)) - 1
        } else {
            ((1u128 << self.bits) - 1).min(i64::MAX as u128) as i64
        }
    }
    pub fn code(&self, v: f64) -> i64 {
        let c = ((v - self.voffset) / self.vlsb).round();
        if c.is_nan() {
            return self.min();
        }
        (c.max(self.min() as f64).min(self.max() as f64)) as i64
    }
    /// Boundary between `c` and `c+1`.
    pub fn up_edge(&self, c: i64) -> f64 {
        self.voffset + (c as f64 + 0.5) * self.vlsb
    }
    /// Two's complement (or plain binary) bits, least significant first.
    pub fn bits_of(&self, c: i64) -> impl Iterator<Item = Logic> + '_ {
        let u = c as u64;
        (0..self.bits).map(move |i| bit((u >> i) & 1 == 1))
    }
}

pub fn bit(b: bool) -> Logic {
    if b { Logic::One } else { Logic::Zero }
}

/// Input read: Z reads as X.
fn rd(v: Logic) -> Logic {
    if v == Logic::Z { Logic::X } else { v }
}

fn not(v: Logic) -> Logic {
    match rd(v) {
        Logic::Zero => Logic::One,
        Logic::One => Logic::Zero,
        _ => Logic::X,
    }
}

/// Unsigned value of bits (least significant first); `None` if any is X/Z.
pub fn word(bits: &[Logic]) -> Option<u64> {
    let mut v = 0u64;
    for (i, b) in bits.iter().enumerate().take(64) {
        match b {
            Logic::Zero => {}
            Logic::One => v |= 1 << i,
            _ => return None,
        }
    }
    Some(v)
}

fn put_word(out: &mut [Logic], v: Option<u64>) {
    for (i, o) in out.iter_mut().enumerate() {
        *o = match v {
            Some(v) => bit(i < 64 && (v >> i) & 1 == 1),
            None => Logic::X,
        };
    }
}

#[derive(PartialEq)]
enum Edge {
    Rise,
    Maybe,
    No,
}

fn edge(prev: Logic, now: Logic) -> Edge {
    match (rd(prev), rd(now)) {
        (Logic::Zero, Logic::One) => Edge::Rise,
        (Logic::Zero, Logic::X) | (Logic::X, Logic::One) => Edge::Maybe,
        _ => Edge::No,
    }
}

pub fn gate(op: GateOp, ins: &[Logic]) -> Logic {
    let all = |want: Logic| ins.iter().all(|&v| rd(v) == want);
    let any = |want: Logic| ins.iter().any(|&v| rd(v) == want);
    match op {
        GateOp::Buf => rd(ins[0]),
        GateOp::Inv => not(ins[0]),
        GateOp::And | GateOp::Nand => {
            let v = if any(Logic::Zero) {
                Logic::Zero
            } else if all(Logic::One) {
                Logic::One
            } else {
                Logic::X
            };
            if op == GateOp::Nand { not(v) } else { v }
        }
        GateOp::Or | GateOp::Nor => {
            let v = if any(Logic::One) {
                Logic::One
            } else if all(Logic::Zero) {
                Logic::Zero
            } else {
                Logic::X
            };
            if op == GateOp::Nor { not(v) } else { v }
        }
        GateOp::Xor | GateOp::Xnor => {
            let v = if any(Logic::X) {
                Logic::X
            } else {
                bit(ins.iter().filter(|&&v| v == Logic::One).count() % 2 == 1)
            };
            if op == GateOp::Xnor { not(v) } else { v }
        }
    }
}

/// Asynchronous set/reset: Some(new q) if one applies.
fn async_sr(opt: Opt, rst: Logic, set: Logic, q: Logic) -> Option<Logic> {
    let (rst, set) = (
        if opt.rst { rd(rst) } else { Logic::Zero },
        if opt.set { rd(set) } else { Logic::Zero },
    );
    match (rst, set) {
        // both active, or one active and the other unknown
        (Logic::One, Logic::One | Logic::X) | (Logic::X, Logic::One) => Some(Logic::X),
        (Logic::One, _) => Some(Logic::Zero),
        (_, Logic::One) => Some(Logic::One),
        (Logic::Zero, Logic::Zero) => None,
        // a reset or set at X: X unless it would not change q
        (Logic::X, _) if q == Logic::Zero => None,
        (_, Logic::X) if q == Logic::One => None,
        _ => Some(Logic::X),
    }
}

/// The value a synchronous update `next` may take while a reset or set is
/// X (and [`async_sr`] let q hold): X unless that reset or set would give
/// the same value.
fn sr_guard(opt: Opt, rst: Logic, set: Logic, next: Logic) -> Logic {
    let rst_x = opt.rst && rd(rst) == Logic::X;
    let set_x = opt.set && rd(set) == Logic::X;
    if (rst_x && next != Logic::Zero) || (set_x && next != Logic::One) {
        Logic::X
    } else {
        next
    }
}

impl Prim {
    /// True if the outputs cannot change while the inputs for which
    /// `quiet(i)` holds keep their present values `ins`, whatever the other
    /// inputs do: an AND with a steady 0 input, a tri-state buffer with a
    /// steady low enable, a flip-flop whose clock and asynchronous inputs
    /// are steady. (A process with every input quiet is handled by the
    /// caller.) Used by the lookahead to skip logic that is blocked.
    pub fn frozen(&self, ins: &[Logic], quiet: &dyn Fn(usize) -> bool) -> bool {
        let steady = |i: usize, v: Logic| quiet(i) && rd(ins[i]) == v;
        match self {
            Prim::Gate(GateOp::And | GateOp::Nand) => {
                (0..ins.len()).any(|i| steady(i, Logic::Zero))
            }
            Prim::Gate(GateOp::Or | GateOp::Nor) => (0..ins.len()).any(|i| steady(i, Logic::One)),
            Prim::Tbuf => steady(1, Logic::Zero),
            &Prim::Mux { w, nsel } => {
                (0..nsel).all(quiet)
                    && word(&ins[..nsel]).is_some_and(|s| {
                        let s = s as usize;
                        (nsel + s * w..nsel + (s + 1) * w).all(quiet)
                    })
            }
            Prim::Ff { kind, prev_clk, .. } => {
                let nd = match kind {
                    FfKind::D | FfKind::T => 1,
                    FfKind::Jk => 2,
                };
                // the clock and the asynchronous inputs after it
                *prev_clk == ins[nd] && (nd..ins.len()).all(quiet)
            }
            Prim::Latch { .. } => steady(1, Logic::Zero) && (2..ins.len()).all(quiet),
            Prim::Counter {
                prev_clk, has_rst, ..
            } => *prev_clk == ins[0] && quiet(0) && (!*has_rst || quiet(1)),
            Prim::Shift {
                prev_clk, has_rst, ..
            } => *prev_clk == ins[0] && quiet(0) && (!*has_rst || quiet(2)),
            _ => false,
        }
    }

    pub fn eval(&mut self, ins: &[Logic], outs: &mut [Logic], cx: &mut EvalCtx) {
        match self {
            Prim::Gate(op) => outs[0] = gate(*op, ins),
            Prim::Tbuf => {
                outs[0] = match rd(ins[1]) {
                    Logic::One => rd(ins[0]),
                    Logic::Zero => Logic::Z,
                    _ => Logic::X,
                }
            }
            &mut Prim::Mux { w, nsel } => {
                let sel = &ins[..nsel];
                let data = |k: usize| &ins[nsel + k * w..nsel + (k + 1) * w];
                match word(sel) {
                    Some(s) => {
                        for (o, &d) in outs.iter_mut().zip(data(s as usize)) {
                            *o = rd(d);
                        }
                    }
                    None => {
                        // unknown select: a bit is known only if every
                        // data word agrees on it
                        let n = 1usize << nsel;
                        for (i, o) in outs.iter_mut().enumerate() {
                            let first = rd(data(0)[i]);
                            *o = if (1..n).all(|k| rd(data(k)[i]) == first) {
                                first
                            } else {
                                Logic::X
                            };
                        }
                    }
                }
            }
            Prim::Ff {
                kind,
                opt,
                q,
                ic,
                prev_clk,
            } => {
                let nd = match kind {
                    FfKind::D | FfKind::T => 1,
                    FfKind::Jk => 2,
                };
                let clk = ins[nd];
                let mut k = nd + 1;
                let rst = if opt.rst {
                    k += 1;
                    ins[k - 1]
                } else {
                    Logic::Zero
                };
                let set = if opt.set { ins[k] } else { Logic::Zero };
                let e = edge(*prev_clk, clk);
                *prev_clk = clk;
                if cx.init {
                    *q = *ic;
                }
                if let Some(v) = async_sr(*opt, rst, set, *q) {
                    *q = v;
                } else if !cx.init && e != Edge::No {
                    let next = match kind {
                        FfKind::D => rd(ins[0]),
                        FfKind::T => match rd(ins[0]) {
                            Logic::Zero => *q,
                            Logic::One => not(*q),
                            _ => Logic::X,
                        },
                        FfKind::Jk => match (rd(ins[0]), rd(ins[1])) {
                            (Logic::Zero, Logic::Zero) => *q,
                            (Logic::Zero, Logic::One) => Logic::Zero,
                            (Logic::One, Logic::Zero) => Logic::One,
                            (Logic::One, Logic::One) => not(*q),
                            _ => Logic::X,
                        },
                    };
                    let next = if e == Edge::Rise || next == *q {
                        next
                    } else {
                        Logic::X
                    };
                    *q = sr_guard(*opt, rst, set, next);
                }
                outs[0] = *q;
                outs[1] = not(*q);
            }
            Prim::Latch { opt, q, ic } => {
                let (d, en) = (rd(ins[0]), rd(ins[1]));
                let mut k = 2;
                let rst = if opt.rst {
                    k += 1;
                    ins[k - 1]
                } else {
                    Logic::Zero
                };
                let set = if opt.set { ins[k] } else { Logic::Zero };
                if cx.init {
                    *q = *ic;
                }
                if let Some(v) = async_sr(*opt, rst, set, *q) {
                    *q = v;
                } else {
                    match en {
                        Logic::One => *q = sr_guard(*opt, rst, set, d),
                        Logic::Zero => {}
                        _ => {
                            if d != *q {
                                *q = Logic::X
                            }
                        }
                    }
                }
                outs[0] = *q;
                outs[1] = not(*q);
            }
            Prim::Counter {
                w: _,
                modulus,
                count,
                ic,
                prev_clk,
                has_rst,
                has_en,
                has_up,
            } => {
                let clk = ins[0];
                let mut k = 1;
                let mut pin = |has: bool, dflt: Logic| {
                    if has {
                        k += 1;
                        rd(ins[k - 1])
                    } else {
                        dflt
                    }
                };
                let rst = pin(*has_rst, Logic::Zero);
                let en = pin(*has_en, Logic::One);
                let up = pin(*has_up, Logic::One);
                let e = edge(*prev_clk, clk);
                *prev_clk = clk;
                if cx.init {
                    *count = *ic;
                }
                match rst {
                    Logic::One => *count = Some(0),
                    Logic::X if *count != Some(0) => *count = None,
                    _ if cx.init || e == Edge::No || en == Logic::Zero => {}
                    _ => {
                        let next = match (*count, en, up) {
                            (Some(c), Logic::One, Logic::One) => Some((c + 1) % *modulus),
                            (Some(c), Logic::One, Logic::Zero) => {
                                Some((c + *modulus - 1) % *modulus)
                            }
                            _ => None,
                        };
                        *count = if (e == Edge::Rise || next == *count)
                            && (rst != Logic::X || next == Some(0))
                        {
                            next
                        } else {
                            None
                        };
                    }
                }
                put_word(outs, *count);
            }
            Prim::Shift {
                bits,
                ic,
                prev_clk,
                has_rst,
            } => {
                let (clk, d) = (ins[0], rd(ins[1]));
                let rst = if *has_rst { rd(ins[2]) } else { Logic::Zero };
                let e = edge(*prev_clk, clk);
                *prev_clk = clk;
                if cx.init {
                    bits.clone_from(ic);
                }
                match rst {
                    Logic::One => bits.iter_mut().for_each(|b| *b = Logic::Zero),
                    Logic::X => bits.iter_mut().for_each(|b| {
                        if *b != Logic::Zero {
                            *b = Logic::X
                        }
                    }),
                    _ if cx.init || e == Edge::No => {}
                    _ => {
                        let mut next = bits.clone();
                        next.rotate_right(1);
                        next[0] = d;
                        for (b, n) in bits.iter_mut().zip(next) {
                            *b = if e == Edge::Rise || n == *b {
                                n
                            } else {
                                Logic::X
                            };
                        }
                    }
                }
                outs.copy_from_slice(bits);
            }
            &mut Prim::Cmp { op, wa } => {
                outs[0] = match (word(&ins[..wa]), word(&ins[wa..])) {
                    (Some(a), Some(b)) => bit(match op {
                        CmpOp::Lt => a < b,
                        CmpOp::Le => a <= b,
                        CmpOp::Eq => a == b,
                        CmpOp::Ne => a != b,
                        CmpOp::Gt => a > b,
                        CmpOp::Ge => a >= b,
                    }),
                    _ => Logic::X,
                };
            }
            Prim::Const(v) => outs.copy_from_slice(v),
            Prim::Ram {
                aw,
                w,
                mem,
                prev_clk,
            } => {
                let (aw, w) = (*aw, *w);
                let addr = word(&ins[..aw]);
                let din = word(&ins[aw..aw + w]);
                let we = rd(ins[aw + w]);
                let clk = ins[aw + w + 1];
                let e = edge(*prev_clk, clk);
                *prev_clk = clk;
                if !cx.init && e != Edge::No && we != Logic::Zero {
                    let val = if we == Logic::One && e == Edge::Rise {
                        din
                    } else {
                        None
                    };
                    match addr {
                        Some(a) => mem[a as usize] = val,
                        // unknown address: every word may have been written
                        None => mem.iter_mut().for_each(|m| *m = None),
                    }
                }
                put_word(outs, addr.and_then(|a| mem[a as usize]));
            }
            Prim::Rom { mem } => {
                let v = word(ins).map(|a| mem.get(a as usize).copied().unwrap_or(0));
                put_word(outs, v);
            }
            Prim::Clock {
                period,
                duty,
                delay,
                n,
            } => {
                let toggle = |n: u64| -> f64 {
                    let k = (n / 2) as f64;
                    *delay + k * *period + if n % 2 == 1 { *duty * *period } else { 0.0 }
                };
                // apply every toggle due by now (the last one decides)
                let mut v = None;
                while toggle(*n) <= cx.t {
                    v = Some(bit(*n % 2 == 0));
                    *n += 1;
                }
                if let Some(v) = v {
                    outs[0] = v;
                } else if cx.init {
                    outs[0] = Logic::Zero;
                }
                cx.wake_at = Some(toggle(*n));
            }
            #[cfg(feature = "blocks")]
            Prim::Block {
                b,
                in_widths,
                out_widths,
            } => {
                let mut inputs = Vec::with_capacity(in_widths.len());
                let mut k = 0;
                for &w in in_widths.iter() {
                    let w = w as usize;
                    inputs.push(LogicWord::from_bits(ins[k..k + w].iter().copied()));
                    k += w;
                }
                let r = b.0.eval(cx.t, &inputs, cx.init);
                cx.wake_at = r.wake_at;
                cx.delays = vec![f64::NAN; outs.len()];
                for (port, word, delay) in r.outputs {
                    let Some(&w) = out_widths.get(port) else {
                        continue;
                    };
                    let off: usize = out_widths[..port].iter().map(|&w| w as usize).sum();
                    for i in 0..w as usize {
                        outs[off + i] = word.bit(i as u32);
                        cx.delays[off + i] = delay.max(0.0);
                    }
                }
            }
            Prim::Adc { q, prev_clk } => {
                let clk = ins[0];
                let e = edge(*prev_clk, clk);
                *prev_clk = clk;
                if cx.init {
                    // the operating point samples once
                    if let Some(v) = cx.analog {
                        for (o, b) in outs.iter_mut().zip(q.bits_of(q.code(v))) {
                            *o = b;
                        }
                    }
                } else if e == Edge::Rise {
                    if let Some(v) = cx.analog {
                        for (o, b) in outs.iter_mut().zip(q.bits_of(q.code(v))) {
                            *o = b;
                        }
                    }
                } else if e == Edge::Maybe {
                    outs.iter_mut().for_each(|o| *o = Logic::X);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Logic::*;

    fn cx(t: f64, init: bool) -> EvalCtx {
        EvalCtx {
            t,
            init,
            woken: false,
            analog: None,
            wake_at: None,
            delays: Vec::new(),
        }
    }

    #[test]
    fn gate_tables() {
        assert_eq!(gate(GateOp::And, &[Zero, X]), Zero);
        assert_eq!(gate(GateOp::And, &[One, X]), X);
        assert_eq!(gate(GateOp::And, &[One, One, One]), One);
        assert_eq!(gate(GateOp::Nand, &[One, One]), Zero);
        assert_eq!(gate(GateOp::Or, &[One, X]), One);
        assert_eq!(gate(GateOp::Nor, &[Zero, Z]), X);
        assert_eq!(gate(GateOp::Xor, &[One, One, One]), One);
        assert_eq!(gate(GateOp::Xnor, &[One, Zero]), Zero);
        assert_eq!(gate(GateOp::Inv, &[Z]), X);
    }

    #[test]
    fn dff_edges_and_reset() {
        let mut p = Prim::Ff {
            kind: FfKind::D,
            opt: Opt {
                rst: true,
                set: false,
            },
            q: X,
            ic: Zero,
            prev_clk: X,
        };
        let mut out = [X, X];
        p.eval(&[One, Zero, Zero], &mut out, &mut cx(0.0, true));
        assert_eq!(out, [Zero, One]);
        p.eval(&[One, One, Zero], &mut out, &mut cx(1.0, false));
        assert_eq!(out, [One, Zero]);
        // falling edge: hold
        p.eval(&[Zero, Zero, Zero], &mut out, &mut cx(2.0, false));
        assert_eq!(out, [One, Zero]);
        // maybe-edge with a different d: X
        p.eval(&[Zero, X, Zero], &mut out, &mut cx(3.0, false));
        assert_eq!(out, [X, X]);
        // async reset
        p.eval(&[Zero, X, One], &mut out, &mut cx(4.0, false));
        assert_eq!(out, [Zero, One]);
    }

    #[test]
    fn unknown_reset_or_set_is_pessimistic() {
        let ff = |rst: bool, set: bool| Prim::Ff {
            kind: FfKind::D,
            opt: Opt { rst, set },
            q: X,
            ic: Zero,
            prev_clk: X,
        };
        // rst = X, q = 0: holds, but a rising edge with d = 1 gives X
        let mut p = ff(true, false);
        let mut out = [X, X];
        p.eval(&[One, Zero, X], &mut out, &mut cx(0.0, true));
        assert_eq!(out, [Zero, One]);
        p.eval(&[One, One, X], &mut out, &mut cx(1.0, false));
        assert_eq!(out, [X, X]);
        // d = 0 agrees with the reset: stays 0
        let mut p = ff(true, false);
        p.eval(&[Zero, Zero, X], &mut out, &mut cx(0.0, true));
        p.eval(&[Zero, One, X], &mut out, &mut cx(1.0, false));
        assert_eq!(out, [Zero, One]);
        // rst = X with set = 1 is the (1, 1) conflict at best: X
        let mut p = ff(true, true);
        p.eval(&[Zero, Zero, X, One], &mut out, &mut cx(0.0, true));
        assert_eq!(out, [X, X]);
        // counter with rst = X: counting away from 0 gives X
        let mut c = Prim::Counter {
            w: 2,
            modulus: 4,
            count: None,
            ic: Some(0),
            prev_clk: X,
            has_rst: true,
            has_en: false,
            has_up: false,
        };
        let mut out = [X, X];
        c.eval(&[Zero, X], &mut out, &mut cx(0.0, true));
        assert_eq!(word(&out), Some(0));
        c.eval(&[One, X], &mut out, &mut cx(1.0, false));
        assert_eq!(word(&out), None);
    }

    #[test]
    fn counter_counts_and_wraps() {
        let mut p = Prim::Counter {
            w: 2,
            modulus: 3,
            count: None,
            ic: Some(0),
            prev_clk: X,
            has_rst: false,
            has_en: false,
            has_up: true,
        };
        let mut out = [X, X];
        p.eval(&[Zero, One], &mut out, &mut cx(0.0, true));
        assert_eq!(out, [Zero, Zero]);
        let mut vals = Vec::new();
        for i in 0..4 {
            p.eval(&[One, One], &mut out, &mut cx(i as f64, false));
            vals.push(word(&out));
            p.eval(&[Zero, One], &mut out, &mut cx(i as f64 + 0.5, false));
        }
        assert_eq!(vals, vec![Some(1), Some(2), Some(0), Some(1)]);
        // count down
        p.eval(&[One, Zero], &mut out, &mut cx(9.0, false));
        assert_eq!(word(&out), Some(0));
    }

    #[test]
    fn clock_toggles_exactly() {
        let mut p = Prim::Clock {
            period: 1e-6,
            duty: 0.25,
            delay: 2e-6,
            n: 0,
        };
        let mut out = [X];
        let mut c = cx(0.0, true);
        p.eval(&[], &mut out, &mut c);
        assert_eq!(out[0], Zero);
        assert_eq!(c.wake_at, Some(2e-6));
        let mut c = cx(2e-6, false);
        p.eval(&[], &mut out, &mut c);
        assert_eq!(out[0], One);
        assert_eq!(c.wake_at, Some(2.25e-6));
        let mut c = cx(2.25e-6, false);
        p.eval(&[], &mut out, &mut c);
        assert_eq!(out[0], Zero);
        assert_eq!(c.wake_at, Some(3e-6));
    }

    #[test]
    fn quantizer() {
        let q = Quant {
            bits: 4,
            vlsb: 0.1,
            voffset: 0.0,
            signed: false,
        };
        assert_eq!(q.code(0.34), 3);
        assert_eq!(q.code(-1.0), 0);
        assert_eq!(q.code(9.0), 15);
        assert!((q.up_edge(3) - 0.35).abs() < 1e-15);
        let s = Quant { signed: true, ..q };
        assert_eq!(s.code(-0.3), -3);
        assert_eq!(s.min(), -8);
        let bits: Vec<Logic> = s.bits_of(-3).collect();
        assert_eq!(word(&bits), Some(0b1101));
    }

    #[test]
    fn mux_and_ram() {
        let mut m = Prim::Mux { w: 1, nsel: 1 };
        let mut out = [X];
        m.eval(&[One, Zero, One], &mut out, &mut cx(0.0, false));
        assert_eq!(out[0], One);
        m.eval(&[X, One, One], &mut out, &mut cx(0.0, false));
        assert_eq!(out[0], One);
        m.eval(&[X, Zero, One], &mut out, &mut cx(0.0, false));
        assert_eq!(out[0], X);
        let mut r = Prim::Ram {
            aw: 1,
            w: 2,
            mem: vec![Some(0); 2],
            prev_clk: Zero,
        };
        let mut out = [X, X];
        // write 3 at address 1
        r.eval(&[One, One, One, One, One], &mut out, &mut cx(1.0, false));
        assert_eq!(word(&out), Some(3));
        r.eval(&[Zero, One, One, Zero, Zero], &mut out, &mut cx(2.0, false));
        assert_eq!(word(&out), Some(0));
    }
}
