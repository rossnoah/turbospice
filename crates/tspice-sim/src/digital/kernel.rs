//! The event-driven digital kernel: 4-state nets, drivers, processes
//! (built-in primitives), and an event queue ordered by (time, delta).
//!
//! This is the classical discrete-event scheme of logic simulators
//! (e.g. Ulrich's event-driven simulation, the IEEE 1364 scheduling model):
//! an event sets a driver's value; the nets whose resolved value changes
//! wake the processes that read them; the processes compute new output
//! values and schedule them after their delays. Zero-delay events form
//! further *delta cycles* at the same time.
//!
//! Output scheduling is *inertial*: a process that schedules a new value
//! for an output cancels the value still pending on it, so a pulse shorter
//! than the gate delay never appears. Bridges (analog-to-digital) post
//! their events directly (transport).
//!
//! The kernel only advances in [`Kernel::run_until`]; the mixed-signal
//! group (`super::DigitalGroup`) calls it at accepted analog time points
//! only, so it never sees a rejected trial point.

use std::collections::BTreeMap;

use tspice_wave::dataset::Logic;

use super::prims::{EvalCtx, Prim};

pub type NetId = u32;
pub type DrvId = u32;
pub type ProcId = u32;

/// Delta cycles allowed at one time before the kernel gives up (a
/// zero-delay loop that never settles).
pub const DELTA_LIMIT: u32 = 10_000;

/// Resolved value of several drivers on one net.
pub fn resolve(vals: impl Iterator<Item = Logic>) -> Logic {
    let mut r = Logic::Z;
    for v in vals {
        r = match (r, v) {
            (Logic::Z, v) => v,
            (r, Logic::Z) => r,
            (a, b) if a == b => a,
            _ => Logic::X,
        };
    }
    r
}

/// Static description of a process (pins, delays).
#[derive(Debug, Clone)]
pub struct ProcDef {
    pub name: String,
    /// Input nets, in the primitive's pin order (buses least significant
    /// bit first).
    pub ins: Vec<NetId>,
    /// Output drivers, same convention.
    pub outs: Vec<DrvId>,
    /// Delay to a 1 / to a 0 (X and Z use the smaller).
    pub tplh: f64,
    pub tphl: f64,
    /// Analog node sampled by the process (clocked ADC).
    pub node: Option<usize>,
}

/// The static netlist of the kernel.
#[derive(Debug, Clone, Default)]
pub struct Topo {
    pub net_names: Vec<String>,
    pub net_drivers: Vec<Vec<DrvId>>,
    pub net_fanout: Vec<Vec<ProcId>>,
    pub drv_net: Vec<NetId>,
    pub procs: Vec<ProcDef>,
}

impl Topo {
    pub fn net(&mut self, name: &str, ids: &mut std::collections::HashMap<String, NetId>) -> NetId {
        if let Some(&id) = ids.get(name) {
            return id;
        }
        let id = self.net_names.len() as NetId;
        self.net_names.push(name.to_string());
        self.net_drivers.push(Vec::new());
        self.net_fanout.push(Vec::new());
        ids.insert(name.to_string(), id);
        id
    }

    pub fn driver(&mut self, net: NetId) -> DrvId {
        let id = self.drv_net.len() as DrvId;
        self.drv_net.push(net);
        self.net_drivers[net as usize].push(id);
        id
    }
}

#[derive(Debug, Clone, Copy)]
enum Ev {
    Drive { drv: DrvId, val: Logic, epoch: u32 },
    Wake { proc: ProcId },
}

/// Order key of an event: time (as ordered bits of a non-negative f64)
/// then insertion order.
type Key = (u64, u64);

fn key_time(k: Key) -> f64 {
    f64::from_bits(k.0)
}

/// Dynamic state of the kernel (cheap to clone for lookahead).
#[derive(Debug, Clone)]
pub struct Kernel {
    pub net: Vec<Logic>,
    pub drv: Vec<Logic>,
    /// Value pending (scheduled, not yet applied) on a process output.
    pending: Vec<Option<Logic>>,
    epoch: Vec<u32>,
    pub procs: Vec<Prim>,
    queue: BTreeMap<Key, Ev>,
    seq: u64,
    /// Time of the last processed event.
    pub now: f64,
    /// Outputs are applied without their delays (operating point).
    init_mode: bool,
}

/// What a run of the kernel reports.
pub struct RunIo<'a> {
    /// Net value changes `(net, time, new value)` in the order they
    /// happened (`None`: don't record).
    pub changes: Option<&'a mut Vec<(NetId, f64, Logic)>>,
    /// Stop (before the change takes effect elsewhere) as soon as one of
    /// these nets changes, or a process with an analog `node` is woken:
    /// lookahead for the next instant the analog side must see.
    pub stop_nets: Option<&'a [bool]>,
    /// Analog voltage of a node at a time within the run.
    pub sample: &'a dyn Fn(usize, f64) -> f64,
    /// Give up after this many events (lookahead).
    pub max_events: u64,
    /// Per process: evaluate it (`None`: all). The lookahead skips the
    /// processes that cannot reach the analog side, so an idle clock with
    /// no D->A fan-out does not keep it running.
    pub active: Option<&'a [bool]>,
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RunEnd {
    /// Every event up to the end time was processed.
    Done,
    /// A watched net changed (or a sampling process woke) at this time.
    Stopped(f64),
    /// The event budget ran out at this time.
    Budget(f64),
    /// A zero-delay loop did not settle at this time.
    DeltaOverflow(f64),
}

impl Kernel {
    pub fn new(topo: &Topo, procs: Vec<Prim>) -> Self {
        let nd = topo.drv_net.len();
        Kernel {
            net: vec![Logic::Z; topo.net_names.len()],
            drv: vec![Logic::X; nd],
            pending: vec![None; nd],
            epoch: vec![0; nd],
            procs,
            queue: BTreeMap::new(),
            seq: 0,
            now: 0.0,
            init_mode: false,
        }
    }

    fn push(&mut self, t: f64, ev: Ev) {
        let t = t.max(0.0) + 0.0;
        self.seq += 1;
        self.queue.insert((t.to_bits(), self.seq), ev);
    }

    /// Time of the first queued event (stale ones included), if any.
    pub fn next_time(&self) -> Option<f64> {
        self.queue.keys().next().map(|k| key_time(*k))
    }

    /// Post a bridge (transport) event: driver `d` takes `v` at `t`.
    pub fn post(&mut self, d: DrvId, v: Logic, t: f64) {
        let epoch = self.epoch[d as usize];
        self.push(
            t,
            Ev::Drive {
                drv: d,
                val: v,
                epoch,
            },
        );
    }

    /// Set a driver at once (operating point initialisation).
    pub fn force(&mut self, d: DrvId, v: Logic) {
        self.drv[d as usize] = v;
    }

    /// Wake every process now (operating point initialisation).
    fn wake_all(&mut self, topo: &Topo) {
        for p in 0..topo.procs.len() {
            self.push(self.now, Ev::Wake { proc: p as ProcId });
        }
    }

    /// Settle the circuit at the current time with all output delays
    /// collapsed (the DC operating point of the logic); sequential
    /// primitives keep their initial state (no edges at initialisation).
    pub fn init(&mut self, topo: &Topo, io: &mut RunIo) -> RunEnd {
        for (n, drv) in topo.net_drivers.iter().enumerate() {
            self.net[n] = resolve(drv.iter().map(|&d| self.drv[d as usize]));
        }
        self.init_mode = true;
        self.wake_all(topo);
        let end = self.run_until(topo, self.now, io);
        self.init_mode = false;
        end
    }

    /// Process every event with time <= `t_end`, in time and delta order.
    pub fn run_until(&mut self, topo: &Topo, t_end: f64, io: &mut RunIo) -> RunEnd {
        let mut events = 0u64;
        let mut batch: Vec<Ev> = Vec::new();
        let mut touched: Vec<NetId> = Vec::new();
        let mut dirty: Vec<ProcId> = Vec::new();
        let mut is_dirty = vec![false; topo.procs.len()];
        let mut woken = vec![false; topo.procs.len()];
        let mut outs: Vec<Logic> = Vec::new();
        let mut ins: Vec<Logic> = Vec::new();
        while let Some((&k, _)) = self.queue.iter().next() {
            let t = key_time(k);
            if t > t_end {
                break;
            }
            self.now = t;
            let mut deltas = 0u32;
            loop {
                // one delta: every event queued for time t right now
                batch.clear();
                while let Some(entry) = self.queue.first_entry() {
                    if entry.key().0 != k.0 {
                        break;
                    }
                    batch.push(entry.remove());
                }
                if batch.is_empty() {
                    break;
                }
                deltas += 1;
                if deltas > DELTA_LIMIT {
                    // drop the rest of this instant
                    while let Some(entry) = self.queue.first_entry() {
                        if entry.key().0 != k.0 {
                            break;
                        }
                        entry.remove();
                    }
                    return RunEnd::DeltaOverflow(t);
                }
                events += batch.len() as u64;
                touched.clear();
                for ev in &batch {
                    match *ev {
                        Ev::Drive { drv, val, epoch } => {
                            let d = drv as usize;
                            if epoch != self.epoch[d] {
                                continue; // cancelled
                            }
                            self.pending[d] = None;
                            if self.drv[d] != val {
                                self.drv[d] = val;
                                touched.push(topo.drv_net[d]);
                            }
                        }
                        Ev::Wake { proc } => {
                            if io.stop_nets.is_some() && topo.procs[proc as usize].node.is_some() {
                                // a sampling process: the analog side must
                                // be at this instant
                                return RunEnd::Stopped(t);
                            }
                            woken[proc as usize] = true;
                            if !is_dirty[proc as usize] {
                                is_dirty[proc as usize] = true;
                                dirty.push(proc);
                            }
                        }
                    }
                }
                touched.sort_unstable();
                touched.dedup();
                for &n in &touched {
                    let nu = n as usize;
                    let v = resolve(topo.net_drivers[nu].iter().map(|&d| self.drv[d as usize]));
                    if v == self.net[nu] {
                        continue;
                    }
                    if let Some(stop) = io.stop_nets
                        && stop[nu]
                    {
                        return RunEnd::Stopped(t);
                    }
                    self.net[nu] = v;
                    if let Some(ch) = io.changes.as_deref_mut() {
                        ch.push((n, t, v));
                    }
                    for &p in &topo.net_fanout[nu] {
                        if io.stop_nets.is_some() && topo.procs[p as usize].node.is_some() {
                            // a sampling process reads its inputs at this
                            // instant: the analog side must be there
                            return RunEnd::Stopped(t);
                        }
                        if !is_dirty[p as usize] {
                            is_dirty[p as usize] = true;
                            dirty.push(p);
                        }
                    }
                }
                // evaluate the processes woken in this delta
                let procs = std::mem::take(&mut dirty);
                for &p in &procs {
                    let pu = p as usize;
                    is_dirty[pu] = false;
                    if let Some(a) = io.active
                        && !a[pu]
                    {
                        woken[pu] = false;
                        continue;
                    }
                    let def = &topo.procs[pu];
                    ins.clear();
                    ins.extend(def.ins.iter().map(|&n| self.net[n as usize]));
                    outs.clear();
                    outs.extend(
                        def.outs
                            .iter()
                            .map(|&d| self.pending[d as usize].unwrap_or(self.drv[d as usize])),
                    );
                    let mut cx = EvalCtx {
                        t,
                        init: self.init_mode,
                        woken: std::mem::take(&mut woken[pu]),
                        analog: def.node.map(|n| (io.sample)(n, t)),
                        wake_at: None,
                        delays: Vec::new(),
                    };
                    self.procs[pu].eval(&ins, &mut outs, &mut cx);
                    if let Some(w) = cx.wake_at {
                        self.push(w, Ev::Wake { proc: p });
                    }
                    for (k, &want) in outs.iter().enumerate() {
                        let delay = cx.delays.get(k).copied().filter(|d| !d.is_nan());
                        self.schedule(def, def.outs[k], want, t, delay);
                    }
                }
                dirty = procs;
                dirty.clear();
                if io.max_events > 0 && events > io.max_events {
                    return RunEnd::Budget(t);
                }
            }
        }
        RunEnd::Done
    }

    /// Which nets cannot change and which processes cannot change their
    /// outputs from the present state on, unless something outside the
    /// kernel posts an event (an analog-to-digital bridge). A net is quiet
    /// when none of its drivers has an event queued and every process
    /// driving it is quiet: it has no timer wake-up queued and either all
    /// its inputs are quiet or it is [frozen](Prim::frozen) by quiet
    /// inputs. This is the least fixed point, computed by iteration (any
    /// iterate is sound: it only ever marks what it has proved quiet).
    pub fn quiet(&self, topo: &Topo) -> (Vec<bool>, Vec<bool>) {
        let nn = topo.net_names.len();
        let np = topo.procs.len();
        let mut busy_drv = vec![false; topo.drv_net.len()];
        let mut timed = vec![false; np];
        for ev in self.queue.values() {
            match *ev {
                Ev::Drive { drv, epoch, .. } if epoch == self.epoch[drv as usize] => {
                    busy_drv[drv as usize] = true
                }
                Ev::Wake { proc } => timed[proc as usize] = true,
                _ => {}
            }
        }
        let mut drv_proc: Vec<Option<usize>> = vec![None; topo.drv_net.len()];
        for (p, def) in topo.procs.iter().enumerate() {
            for &d in &def.outs {
                drv_proc[d as usize] = Some(p);
            }
        }
        let mut quiet_net = vec![false; nn];
        let mut quiet_proc = vec![false; np];
        let mut ins: Vec<Logic> = Vec::new();
        for _ in 0..64 {
            let mut changed = false;
            for (p, def) in topo.procs.iter().enumerate() {
                if quiet_proc[p] || timed[p] || def.node.is_some() {
                    continue;
                }
                let q = |i: usize| quiet_net[def.ins[i] as usize];
                let ok = (0..def.ins.len()).all(q) || {
                    ins.clear();
                    ins.extend(def.ins.iter().map(|&n| self.net[n as usize]));
                    self.procs[p].frozen(&ins, &q)
                };
                if ok {
                    quiet_proc[p] = true;
                    changed = true;
                }
            }
            for n in 0..nn {
                if quiet_net[n] {
                    continue;
                }
                let ok = topo.net_drivers[n].iter().all(|&d| {
                    !busy_drv[d as usize]
                        && match drv_proc[d as usize] {
                            Some(p) => quiet_proc[p],
                            // a bridge's driver: only posted events move it
                            None => true,
                        }
                });
                if ok {
                    quiet_net[n] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        (quiet_net, quiet_proc)
    }

    /// Inertial scheduling of `want` on a process output.
    fn schedule(&mut self, def: &ProcDef, d: DrvId, want: Logic, t: f64, delay: Option<f64>) {
        let du = d as usize;
        let cur = self.drv[du];
        let proj = self.pending[du].unwrap_or(cur);
        if want == proj {
            return;
        }
        // cancel what is pending
        self.epoch[du] = self.epoch[du].wrapping_add(1);
        self.pending[du] = None;
        if want == cur {
            return;
        }
        let delay = if self.init_mode {
            0.0
        } else if let Some(d) = delay {
            d
        } else {
            match want {
                Logic::One => def.tplh,
                Logic::Zero => def.tphl,
                _ => def.tplh.min(def.tphl),
            }
        };
        let epoch = self.epoch[du];
        self.push(
            t + delay,
            Ev::Drive {
                drv: d,
                val: want,
                epoch,
            },
        );
        self.pending[du] = Some(want);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution() {
        use Logic::*;
        assert_eq!(resolve([Z, One].into_iter()), One);
        assert_eq!(resolve([Zero, One].into_iter()), X);
        assert_eq!(resolve([Zero, Z, Zero].into_iter()), Zero);
        assert_eq!(resolve(std::iter::empty()), Z);
        assert_eq!(resolve([X, Z].into_iter()), X);
    }
}
