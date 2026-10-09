# Digital logic in TurboSpice netlists (`.digital`)

Status: implemented (milestone 1 of [docs/ideas/MIXED-SIGNAL.md](../ideas/MIXED-SIGNAL.md)).
Code: `crates/tspice-netlist/src/elab/digital.rs` (syntax), `crates/tspice-sim/src/digital/`
(kernel, primitives, bridges), tests in `crates/tspice-sim/tests/digital.rs`.

This is a **TurboSpice extension**. LTspice has no `.digital` command, so a netlist that
uses it does not run in LTspice; nothing in LTspice's own dialect changes. It is our own
design, written from the event-driven logic-simulation literature (the IEEE 1364 scheduling
model, Verilog's 4-state truth tables) and the XSPICE / Verilog-AMS idea of analog/digital
bridges. No QSPICE or LTspice code, syntax or file is used.

## 1. Overview

A `.digital` block holds event-driven logic: digital **nets** (4-state: `0`, `1`, `X`, `Z`),
built-in **primitives** (gates, flip-flops, counters, memories, clocks...) and **bridges**
to the analog circuit. Digital nets are a namespace of their own: a digital net called
`clk` is not the analog node `clk`. The analog circuit only sees the bridges:

| bridge | direction | analog side |
|---|---|---|
| `a2d` | analog -> one bit | reads a node voltage against thresholds with hysteresis |
| `adc` | analog -> bus | quantizes a node voltage (continuously, or on a clock edge) |
| `d2a` | one bit -> analog | a Thevenin source: level behind `rout` |
| `dac` | bus -> analog | the same, the level being `code * vlsb + voffset` |

Digital-to-digital connections stay digital: they cost no analog unknowns and no time steps.

```
* a 4-bit ring counter driving an RC
R1 drv rc 1k
C1 rc 0 100p
.digital
uc clock clk period=1u delay=0.5u
ur shift q[3:0] clk q[3] ic=1 tpd=10n
ud d2a drv q[0] rout=1m trise=1n
.enddigital
.tran 9u
```

## 2. Syntax

```
.digital
.model <name> logic [(] <param>=<value> ... [)]
<instance> <primitive> <pin> <pin> ... [<param>=<value> ...]
.enddigital
```

- One statement per line; `+` continuation lines, `*` comment lines and trailing `;`
  comments work as in the rest of the netlist.
- Instance names are free (no element letter). Inside a subcircuit they get the instance
  path (`x1:u3`), as element names do.
- Values take engineering suffixes (`10n`, `1meg`) and `{expressions}` of `.param`s.
  Text values: `ic=x`, `op=ge`, `data=1,2,0x1f`, `model=cmos`.
- **Pins** are positional, outputs first. A pin is a digital net, except the analog side of
  a bridge, which is an analog node.
- **Buses**: `q[3:0]` stands for the bit nets `q[3] q[2] q[1] q[0]` (most significant
  first, as written; `q[0:3]` reverses the order). `q[2]` alone is one bit net. A bus
  pin's width is checked against the primitive.
- **Subcircuits**: a `.digital` block inside `.subckt` is instantiated for every instance.
  Its digital nets are local (`x1:q`) except those named after a port, which connect to the
  digital net of the same name outside (`X1 clk o1 tog` with port `c` makes the block's `c`
  the outer digital net `clk`). The ports still create analog nodes of those names, which
  stay unconnected if only digital nets use them (no "no path to ground" warning for them).
- An analog element on a node that is also named as a digital net (not a bridge's analog
  side), say `R1 clk 0 1k` next to a clock driving the digital net `clk`, is not connected
  to the logic: the run warns, naming the elements and the net, and the results carry the
  net names in the meta entry `MixedNets` (a schematic probe of such a net plots `V(net)`,
  not `D(net)`).
- A digital net that a primitive reads but nothing drives floats (`Z`), so the inputs on it
  read `X`; the run warns, listing those nets.
- `data=` lists: a `;` directly after a list item starts a comment and cuts the list; the
  parser warns (also when the `;` is on a `+` continuation line).
- Several `.digital` blocks are merged; models are global across blocks.

### 2.1 Logic models

`.model <name> logic` sets bridge and timing defaults. An instance uses the model named by
`model=`, else a model called `default` if there is one. Any model parameter can also be given
on the instance, which wins.

| parameter | default | meaning |
|---|---|---|
| `vol`, `voh` | 0, 1 V | output levels of `d2a`; full scale of `adc`/`dac` |
| `vth` | (vol+voh)/2 | input threshold (sets both `vil` and `vih`) |
| `vil`, `vih` | `vth` | hysteresis: a 0 input becomes 1 at `vih`, a 1 becomes 0 at `vil` (with no hysteresis, `vil` = `vih`, a 1 becomes 0 only *below* the threshold, so a node sitting exactly on it reads 1 and stays there) |
| `xband` | 0 | 1: the band between `vil` and `vih` reads as X instead of holding |
| `rout` | 1 Ohm | output resistance of `d2a`/`dac` |
| `rz` | 1 GOhm | output resistance while the input is Z (tri-state) |
| `trise`, `tfall` | 1 ns (`tfall` = `trise`) | output ramp time (0: an ideal step) |
| `ttol` | max(1 ns, Tstop * 1e-6) | how closely an input threshold crossing is located in time |
| `vlsb` | (voh-vol)/2^bits | `adc`/`dac` volts per code |
| `voffset` | `vol` | `adc`/`dac` voltage of code 0 |
| `signed` | 0 | 1: two's complement codes |
| `tpd`, `tplh`, `tphl` | 0 | propagation delay (both edges / to 1 / to 0) |

## 3. Primitives

Pins are listed in order; `[x]` is optional; `w` is a bus width. Every primitive takes
`tpd`/`tplh`/`tphl` (delay of its outputs). Sequential primitives take `ic` (initial state,
default 0; `ic=x` starts unknown) and have optional asynchronous, active-high `rst` (to 0) and
`set` (to 1) pins.

| primitive | pins | notes |
|---|---|---|
| `buf`, `inv` (`not`) | y a | |
| `and`, `nand`, `or`, `nor`, `xor`, `xnor` | y a b ... | any number of inputs; a bus pin adds all its bits |
| `tbuf` | y a en | y = a when en = 1, Z when en = 0, X when en is X |
| `mux` | y[w] sel[k] d0[w] ... d(2^k-1)[w] | y = d[sel] |
| `dff` | q qb d clk [rst] [set] | rising-edge D flip-flop |
| `tff` | q qb t clk [rst] [set] | toggles on a rising edge when t = 1 |
| `jkff` | q qb j k clk [rst] [set] | |
| `dlatch` (`latch`) | q qb d en [rst] [set] | transparent while en = 1 |
| `counter` | q[w] clk [rst] [en] [up] | binary counter; `modulus` (an integer, default 2^w), `ic` (an integer below `modulus`); counts down when up = 0 |
| `shift` | q[w] clk d [rst] | on a rising edge bit 0 takes d and bit i takes bit i-1; `ic` is the initial word |
| `cmp` | y a[w] b[w2] | unsigned compare, `op=lt` (default), `le`, `eq`, `ne`, `gt`, `ge` |
| `const` | y[w] | `value=<integer>`, `value=x`, `value=z` |
| `ram` | dout[w] addr[k] din[w] we clk | write on the rising clock edge while we = 1, read asynchronously; k <= 16; `data=` initial words, `ic=` fill value |
| `rom` | dout[w] addr[k] | `data=w0,w1,...` (decimal, `0x..`, `0b..`; separated by commas or spaces, never `;`, which starts a comment: `data=1;2` warns), `ic=` fill value |
| `clock` | y | `period`, `duty` (0.5), `delay` (0): low until `delay`, then high for duty*period at the start of each period |
| `a2d` | y node | see 4.2 |
| `adc` | q[w] node [clk] | continuous (no clk, crossings located like `a2d`) or sampled on the rising clk edge |
| `d2a` | node a | see 4.3 |
| `dac` | node d[w] | |

## 4. Semantics

### 4.1 The digital kernel

- **4-state values.** Truth tables follow IEEE 1364: a Z input reads as X; a controlling input
  decides a gate even when others are X (0 for AND, 1 for OR); otherwise X propagates. A net
  with several drivers resolves Z + v = v, equal values agree, different values give X.
- **Events and delta cycles.** An event sets a driver's value at a time. All events at one
  instant are applied together, then the primitives reading changed nets are evaluated; their
  zero-delay outputs form the next *delta cycle* at the same instant. More than 10,000 delta
  cycles at one instant (a zero-delay loop) stops that instant with a warning.
- **Inertial delays.** A primitive scheduling a new output value cancels the value still
  pending on that output, so a pulse shorter than the delay is swallowed. Bridges post their
  events as they happen (transport).
- **Clock edges** are 0 -> 1. A 0 -> X or X -> 1 change is a possible edge: a flip-flop whose
  next value differs from its present one becomes X.

### 4.2 Analog to digital

`a2d` compares its node voltage with `vih` (input at 0 or X) or `vil` (input at 1). In a
transient, a time step over which the voltage crosses the active threshold is **rejected**
unless the crossing, located by linear interpolation in the step, lies within `ttol` of the
step's end; the retry aims just past the crossing. The digital event is then posted at the
**interpolated crossing time**, not at the time point, so digital timing does not depend on
the analog step. A continuous `adc` does the same for every code boundary
(`voffset + (code + 1/2) * vlsb`); a clocked `adc` instead samples the node at its clock edge
(see 4.4), with no crossing location.

### 4.3 Digital to analog

`d2a` drives its node through `rout`: `vol` for 0, `voh` for 1, the midpoint for X. Z switches
to `rz` and holds the last level (a tri-state or open-drain output: something else must hold
the node). A change of the input starts a linear ramp from the present level to the new one
over `trise` (rising) or `tfall` (falling). `dac` drives `voffset + code * vlsb` (mid-scale
if any bit is X or Z). The output is a plain Norton stamp; the level is a known function of
time, so Newton iterations never evaluate logic.

### 4.4 Transient: exact edge times

- The kernel advances only at **accepted** time points, processing every event up to that
  time in order. It never sees a rejected trial point, so nothing ever rolls back.
- After each accepted point a copy of the kernel runs ahead to find the next instant at which
  a net read by a `d2a`/`dac` changes, or a clocked `adc` samples. That instant is a
  **breakpoint**: the analog solver lands on it exactly, and the output ramp starts there.
  Digital edges therefore reach the analog side at their exact times however many delays
  are chained (a clock -> counter -> comparator -> gate -> `d2a` path included). A new
  analog-to-digital event invalidates the look-ahead, which is then redone. The look-ahead
  evaluates only the primitives whose outputs can reach a `d2a`/`dac` (or that sample an
  analog node), so a free-running clock with no path to the analog side costs nothing
  there. Logic that is blocked from the present state is skipped as well: a net is
  *quiet* when nothing is scheduled on it and every process driving it is quiet (no timer
  pending, and either all its inputs quiet or its output fixed by quiet inputs: an AND/NAND
  with a steady 0, an OR/NOR with a steady 1, a `tbuf` with a steady low enable, a `mux`
  whose select and selected word are steady, a flip-flop, counter or shift register whose
  clock and reset are steady, a latch with a steady low enable). A clock behind an AND
  with a 0 enable therefore costs the look-ahead nothing; an analog-to-digital event that
  could open the gate redoes the look-ahead. A look-ahead still stops after 50,000 events
  (and asks for a breakpoint where it got to).
- An output change caused by an input crossing cannot start before the time point that
  located the crossing. That point lies after the crossing, by about `ttol`/10 and at most
  `ttol`. So a path from `a2d` to `d2a` whose total delay is shorter than that gap (zero
  delay included) lags the crossing by up to `ttol`. Paths with longer delays are exact.
- Ramp ends are landed on like the corners of a PULSE source.

### 4.5 Operating point, `.dc`, `.ac`

- **Operating point.** The logic is settled with the bridges reading the converged analog
  solution, every output delay collapsed to zero (the steady state of the logic), and
  sequential primitives at their `ic` (no clock edges at initialisation; asynchronous
  `rst`/`set` act). A clock whose first edge is at t = 0 is high at the operating point. An
  input between `vil` and `vih` reads 1 above their midpoint. If a `d2a`/`dac` level changed,
  the analog operating point is solved again; each round restarts the logic from its initial
  state, so no edge seen between rounds leaves state behind. After 20 rounds without a fixed
  point (an oscillator has none) the last state is kept and the log warns.
- **`.dc` sweeps** settle the logic at every point. `a2d` hysteresis carries along the sweep
  in sweep order (a list sweep up and down shows the hysteresis loop); other state is
  re-initialised at each point.
- **`.ac`, `.noise`, `.tf`**: `d2a`/`dac` outputs hold their operating-point level; their
  small-signal model is `rout` to ground. Logic has no small-signal response.
- **`uic`**: the logic settles against the initial conditions.

## 5. Results

- **Change lists.** Each transient run's `Run::digital` (`tspice-wave` `dataset.rs`) holds
  one `DigitalTrace` per digital net (`D(clk)`, `D(q[3])`) and per bus (`D(q)`, its bits most
  significant first): `(time, value)` pairs in time order, values as `LogicWord`s (Verilog
  `aval`/`bval` encoding, up to 64 bits). The first entry is the value at the start of the
  output (`Tstart`). Bit traces keep zero-time glitches; bus traces keep one value per
  instant. Times are exact (crossing times, delays), not analog time points.
- **Analog-equivalent vectors** (`.raw`, `.op.raw`, every analysis): `D(net)` is 0, 1, or 0.5
  for X and Z, and `D(bus)` is the unsigned code (-1 if any bit is X or Z), sampled at the
  analog points and typed `voltage`, so LTspice and other viewers can plot them. At a time
  point where an edge was landed the vector still shows the value before the edge (its left
  limit), so the step is drawn between that point and the next, as the `d2a` drive ramps.
  Subcircuit-internal nets are hidden by default, like internal nodes (`.save D(x1:*)`).
- **`.meas`** can use `D(net)` (and `D(bus)`). `d(expr)` is still the derivative; `d(name)`
  is the digital vector when one exists by that name. A condition comparing a plain
  `D(net)` with a constant (`WHEN D(a)=0.5`, `TRIG D(clk) VAL=0.5 RISE=2`) is evaluated on
  the change list, so its crossings are at the exact change times (a value change is a
  vertical step; X and Z read 0.5, a bus with X or Z bits -1). `FIND D(net)` reads the
  change list too (the value after any change at that instant), and `AVG`/`RMS`/`INTEG`/
  `MAX`/`MIN`/`PP` of a plain `D(net)` integrate the step function exactly (`AVG D(pwm)` is
  the duty cycle; zero-time glitches are not extremes). Any other expression of `D(...)`
  vectors is evaluated on the analog-equivalent vectors, interpolated between time points
  like any trace.

## 6. User blocks (scaffold, `blocks` feature)

Milestone 2 (user blocks, eventually WebAssembly modules) is scaffolded behind the
`tspice-sim` cargo feature `blocks`, off by default:

```
u1 block <pins in port order> type=<block type> [params]
```

A block is a kernel process with typed ports (bits or buses), written against the
`digital::block::Block` trait: `ports()`, `eval(t, inputs, init)` returning output changes
with their own delays and an optional absolute wake-up time, and `snapshot()` (the kernel
copies processes for its lookahead and operating-point rounds, so a block never sees a
rejected point and never rolls back). Its edges are exact against the analog side like any
primitive's. The only blocks are built in: `pwm` (pins `out`, `duty[bits]`; `period`,
`bits` = 8): high for duty/2^bits of each period, the duty cycle latched at the start of
the period. Without the feature, `block` is an error naming it. Not there yet: the wasmtime
host, the WIT interface and SDKs, generated symbols, the MCP `block_*` tools.

## 7. Not supported yet

- `.savestate`/`.loadstate` do not save the logic state.
- The `.tsw` results store carries the change lists (`DIGI` records, printed by
  `tspice query --digital`); the app reads them through the engine call `wave_digital`
  (see section 8). The `.db` export and the MCP tools do not carry them yet; they see the
  `D(...)` vectors.
- No `cout`, no supply-referenced outputs (levels are against ground), no drive strengths.
- No user-defined blocks beyond the scaffold of section 6: the WASM plugin ABI (milestone 2)
  and the Verilog subset front end are future work.

## 8. In the app

- **Logic parts.** `library/sym/Logic/` holds our own symbols (gates, inverter, buffer,
  tri-state, D/T flip-flops, a 4-bit counter, clock, 2:1 mux, constant 0/1, D/A and A/D
  bridges, a 4-bit DAC and ADC), each a subcircuit of `library/sub/tsd_logic.lib` whose
  body is a `.digital` block (generated by `library/tools/gen_logic.py`). A subcircuit's
  ports are digital nets, so the wires between logic parts are digital nets; the bridges
  connect them to analog parts. The analog nodes those ports create are not reported as
  having no path to ground. Example: `examples/counter_dac_rc.asc`.
- **Logic traces.** Opening transient results also loads the change lists (`wave_digital`:
  the `.tsw` next to the `.raw`, unless it is older than the `.raw`). A pane whose traces
  are all digital signals is drawn as logic lanes: a bit as 0/1 levels, X hatched red, Z a
  dashed mid-level line; a bus as value boxes in hexadecimal (per trace: decimal, signed,
  binary; trace menu Bus Values), with Expand Bus Bits. Changes closer than a pixel are a
  filled band. Probing a digital net on the schematic plots `D(net)`; digital and analog
  traces go to separate panes.
- **Cursors** on a logic trace read its value from the change list (no Δ or slope), step
  from edge to edge with the arrow keys, and snap to edges when dragged.
- **Netlist editor**: `.digital` blocks are highlighted (primitives, bus ranges, the analog
  node of a bridge), with completion and hover docs for primitives and parameters.
