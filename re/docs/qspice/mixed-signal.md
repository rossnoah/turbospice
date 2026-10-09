# QSPICE mixed-signal behaviour: user-code blocks, Verilog and gate devices

Sources: black-box runs of our own circuits on QSPICE64 (build Oct 6 2026) in the dev-only
oracle bottle (see [oracle.md](oracle.md)), using **our own** probe block that logs every call
it receives; the shipped help, read for behaviour only. Nothing here is QSPICE code, and
TurboSpice will not be ABI-compatible with QSPICE's user-code devices (see
`docs/ideas/MIXED-SIGNAL.md` for our own design). The probe sources and logs stay in
`scratch/qspice-digital/` (gitignored).

QSPICE has three ways to put digital behaviour in a circuit:

| mechanism | what it is |
|---|---|
| user-code block (device letter `Ø`) | a native Windows DLL that the simulator loads by module name and calls on every time point. Written in C/C++ (the GUI generates a template and compiles it with a bundled compiler), or in Verilog, which is translated to C++ with Verilator first and then compiled the same way |
| gate device (letter `¥`) | built-in fixed-function logic: gates, flip-flops, Schmitt trigger, monostable, phase detector and a few SMPS helpers, with analog-style output stages |
| behavioural sources | B-sources with boolean expressions, as in other SPICEs |

## 1. User-code block (Ø device)

### Netlist form

```
Ø<name> «<in>´<type> ...» «<out>´<type> ...» «<common>» <module> [<ctype> <name>=<expr> ...] [instance params]
```

The three «» groups are inputs, outputs and an optional common (reference) node. Each node
carries a data-type suffix after `´`: `b` (bool), `c`/`uc` (8-bit), `s`/`us` (16-bit),
`i`/`ui` (32-bit), `i64`/`ui64`, `f` (float32), `d` (double), and in the C++ flow `str` and
`bytes`. A port with no suffix is an analog double. After the module name come typed user
parameters (`int id=3 double tol=1n`, with expressions allowed) and then the fixed instance
parameters below. The netlist is Latin-1; see [netlist-dialect.md](netlist-dialect.md).

| instance parameter | observed effect |
|---|---|
| `REF` | threshold for bool inputs: input is true when V(in) − V(common) > REF (default 0.5 V) |
| `VHIGH` | voltage driven for a true bool output (default 1 V); false drives 0 V |
| `VLSB` | volts per LSB for integer ports, in both directions (default 1 V) |
| `ROUT` | output resistance of every output (default 1 kΩ); the output is a Thevenin source |
| `COUT` | capacitance on every output (default 0) |
| `MAXTIMESTEP` | turns the block into a sampled block: it is evaluated at multiples of this period (see below) |

### Analog/digital conversion at the ports (observed)

Measured with a block that copies each input type to an output of the same type, `.dc`
sweep from −0.6 V to 70 V, `VLSB=0.25`, `REF=0.4`, `VHIGH=1.5`:

- **Integer inputs** are `round(V / VLSB)` (round to nearest; −0.6 V → −2, 1.9625 V → 8).
  Unsigned 8-bit inputs clamp at 0 for negative voltages; signed 8-bit saturates at 127.
- **Integer outputs** drive `value × VLSB`, saturated to the type's range (char tops out at
  127 × 0.25 = 31.75 V, uchar at 255 × 0.25 = 63.75 V).
- **Float inputs** receive the raw voltage (no VLSB scaling). A float32 output of −1.2 appeared
  as −0.3 V with `VLSB=0.25`, so non-double outputs are scaled by VLSB.
- **Double ports** pass volts unscaled (default `VLSB=1` hides the difference in most designs).
- **Bool inputs** compare against `REF`; bool outputs drive 0 / `VHIGH` through `ROUT`
  (`VHIGH=2`, `ROUT=100`, 300 Ω load → 1.5 V, as a Thevenin source predicts).

There is no hysteresis, no unknown/high-impedance state and no strength model: every port
value is a plain number and every output is always driven.

### Life cycle (observed call order)

Our probe exported the main evaluation function plus the optional hooks the help describes
(a per-instance max-step query, a timestep-truncation hook, post-process and destroy). Logged
sequence:

1. The DLL is loaded once per simulation run (one process attach/detach, even across `.step`).
2. **Instance creation is lazy**: the first evaluation call passes a null state pointer and the
   block allocates its own state. Instances were created in reverse netlist order. The block
   can read the simulation time, the temperature, its instance name, the step number and the
   number of steps through exported variables the simulator fills in.
3. The very first call at t=0 sees all inputs at 0 (before any solve); then the block is called
   several more times at t=0 during the operating-point Newton iterations, with the
   "for keeps" flag false.
4. During `.tran`, for each time point:
   - the truncation hook is called (one or more times) with the **candidate** time `t` while the
     simulator's committed time is still the previous point, and with the inputs of the
     candidate solution. The timestep passed in is `+inf`; the hook may only lower it;
   - after the point is accepted, the main function is called **once** with "for keeps" true;
   - then the max-step hook is called with the accepted time.
   No call ever saw time go backwards: rejected candidates are seen only by the truncation
   hook, never by the main function, so the block's state never needs rolling back.
5. With `.step`, all instances are destroyed and recreated for every step (fresh state, same
   loaded DLL). The post-process hook ran only once, after the last step.
6. At the end: post-process, then destroy for each instance.

`.op` and `.dc`: the main function is called about 6 times per operating point with "for
keeps" false; the hooks are never called. `.ac`: the block is evaluated only for the
operating point; its outputs are constant, so its AC response is exactly zero (no small-signal
model). **Pitfall observed:** state changes made during the non-"for keeps" operating-point
calls persist. Our counter counted one clock edge during the `.op` iterations because the
input went 0 → 1 between the first (pre-solve) call and the second.

### Latency: outputs lag by one accepted time point

The main function runs after the analog solve of point *n* has converged. The outputs it
computes are used by the analog solve of point *n+1*. In the waveform file the output value
at *t_n* is still the old one. In a counter driven by a 1 µs clock ramp the count changed one
time point after the ramp crossed the threshold. So a block is effectively a sample-and-hold
updated at accepted points, and without timestep control the latency is one (possibly large)
timestep.

### Timestep negotiation

Two hooks give the block control over the analog timestep:

| hook | when | observed effect |
|---|---|---|
| max-step query | after each accepted point | the return value caps the next step. A block with an internal 3.3 µs clock that returned "time to my next edge" made the simulator land **exactly** on each edge (3.3e-6, 6.6e-6, ...). The step after the edge was then cut by the analog truncation error as the output moved |
| truncation hook | before accepting each candidate point | the block may reduce the timestep. Returning a small value (we used 1 ns) when its outputs would change at the candidate time makes the simulator **reject** the candidate and retry at `previous + value`. It then grows the step again (×2 per point) and repeats until the change falls inside a step no larger than the requested value. A clock crossing was localised to 1 ns this way, in about six retries |

Without either hook the block only sees the analog's own time points (in a probe, a 60 ns
step around a 1 µs clock ramp), so its edge timing is quantised to the analog timestep. The
help's recommended pattern for the truncation hook is to run the evaluation on a copy of the
state and shrink the step if any output would change.

`MAXTIMESTEP=<T>` is different again: the main function was called only when the simulation
crossed a multiple of *T* (270 calls for 10 µs at T = 37 ns), with `t` = the sample time
(3.7e-8, 7.4e-8, ...), while the analog point was later (3.906e-8, 7.8125e-8). The sample
instants are not breakpoints: the analog steps do not land on them. This is a cheap
"discrete-time block" mode, with up to one analog step of skew.

### Verilog flow

The GUI writes a Verilog module template for the block's ports. A "compile" action runs
Verilator (bundled) to turn it into C++, compiles that with a bundled C++ compiler, and links
it with a generated C++ wrapper that converts the SPICE port values to the module's typed
inputs and outputs. The result is an ordinary user-code DLL.

Observed with a 4-bit counter (clocked from an analog PULSE): the Verilog `$display` output
goes to the simulator's console log, with the simulation time it was printed at. Outputs
update at accepted points with the same one-point latency as C++ blocks. The Verilog flow gets
no truncation or max-step logic of its own, so edges are not localised. The help itself
recommends C++ over Verilog for speed, because only C++ blocks can answer the timestep
questions, and describes Verilog as suitable when the clock is an analog node. (Not probed:
whether Verilog-internal delays or clocks can influence the analog timestep at all.)

Verilator's generated C++ (seen as stray build output) is the usual model class with
`eval()`, plus port members. The wrapper copies ports in, calls `eval()` and copies them out.

## 2. Gate device (¥ device)

A 16-pin built-in: `¥<name> VDD VSS Q Q̄ <inputs...> <unused pins as ¥> <TYPE> [params]`.
The logic threshold `REF` defaults to the supply midpoint. The output is a resistive divider
between VDD and VSS that ramps over `TRISE`/`TFALL`, with constant output resistance (`RSRC`,
default 100 Ω, `RSINK`), optional capacitances to the rails, delay `TD`/`TD2`, a supply
undervoltage lockout and an "impedance multiplier" that models cross-conduction.

Observed with an AND gate used as a buffer:

| case | observed |
|---|---|
| default (`TD=0`, `TRISE=TFALL=0`), input a 1 µs PULSE edge | output switched within one 1 ns step of the input crossing `REF`: the crossing was localised |
| `TD=100n TRISE=20n TFALL=50n` | output 10–90 % edges about 20 ns rising and 40 ns falling (a linear ramp), starting `TD` after the crossing |
| slow input ramp (20 µs), `TTOL` 1 µs (default), 100 ns or 10 µs | the crossing is **not** localised beyond the analog step (~98 ns); output switched 70 ns after the true crossing |
| same, `TTOL=1n` | crossing localised to 1 ns (steps of 1 ns around it); output switched 0.1 ns after the crossing |
| `TD=5u` | the delayed edge lands within one analog step of crossing + TD; no breakpoint is placed at that instant |

So `TTOL` acts as a temporal tolerance: how tightly the device brackets an input threshold
crossing in time, by cutting the analog step as the user-code truncation hook does. UNCERTAIN:
why the default (1 µs) localised the fast PULSE edge to 1 ns but not the 20 µs ramp; the
criterion may depend on the input slew, not only on `TTOL`.

## 3. What this means for us

- QSPICE's model is **one clockless co-simulation step per accepted analog point**, plus
  optional block-driven step control. There is no event queue, no delta cycles and no digital
  time separate from the analog time; digital-to-digital connections between blocks go through
  analog nodes (or through a single block, as the help advises for buses).
- Step control is opt-in and the burden is on the block author (who has to write the
  "evaluate on a copy and compare" logic). The default (no hooks) quantises digital timing to
  the analog step, which can be very coarse.
- Native DLLs: fast, but unsandboxed (a crash or stray write takes down the simulator; the
  help warns about writing into parameter strings). Windows-only, compiler bundled.
- Good ideas worth taking: typed ports with automatic A/D and D/A conversion configured by
  `REF`/`VHIGH`/`VLSB`/`ROUT`/`COUT`; lazy per-instance state; "for keeps" vs trial calls;
  max-step and truncation hooks; a sampled-block mode; `$display` routed to the log; the GUI
  generating the code template from the symbol's ports.
- Things to do differently: make trial and committed evaluations explicit so state cannot
  leak from operating-point iterations; give events exact times (breakpoints) instead of
  one-step latency; add X/Z states and drive strength where users need them; sandbox user
  code; keep digital-to-digital paths digital. See `docs/ideas/MIXED-SIGNAL.md`.
