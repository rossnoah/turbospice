# Mixed-signal simulation in TurboSpice: a design proposal

Status: P1 (milestone 1: the digital kernel, bridges, built-in primitives, change lists in
`dataset.rs`) is implemented, with logic lanes in the app viewer, logic parts for schematics and `.meas` on change lists (docs/spec/digital.md sections 5 and 8); the netlist syntax and semantics are in
[docs/spec/digital.md](../spec/digital.md). P2 onwards is a proposal. Owner: engine. Related: `docs/PLAN.md` (M7 "digital"),
the A-devices in `crates/tspice-sim/src/devices/adev.rs`, the QSPICE study in
`re/docs/qspice/mixed-signal.md`.

This is our own design, worked out from first principles and the published co-simulation
literature (event-driven logic simulation as in Verilog/VHDL simulators, and the analog/digital
interface ideas behind XSPICE code models and Verilog-AMS connect modules). QSPICE was used only
as a black-box oracle and a source of ideas. **TurboSpice will not load QSPICE DLLs, will not
implement its user-code ABI and will not ship any QSPICE code, headers or files.** A QSPICE design
that uses a user-code block has to be ported to our plugin format by its author (or an agent, see
§8). That is a deliberate choice.

## 1. Goals and non-goals

Goals:

1. **User blocks**: users (and AI agents) can write a behavioural block in a real programming
   language, drop it on a schematic and simulate it alongside the analog circuit, on every
   platform we ship (macOS arm64/x86-64, Windows, Linux, and the browser build).
2. **Verilog**: a synthesizable-style Verilog module (counters, state machines, PWM
   controllers, SPI/I²C peripherals, digital filters) can be simulated against the analog
   plant without hand translation.
3. **Correct timing**: digital events happen at exact times. The analog engine lands on them
   (breakpoints), and threshold crossings on analog inputs are located to a user tolerance.
   No hidden "one timestep late" latency.
4. **Safety**: a buggy or hostile block can't crash the app, read the user's files or hang the
   simulator.
5. **Digital waveforms** in the viewer and in our results contract, as first-class buses and
   bits, not as voltages that happen to be 0 or 1.
6. **Cheap when unused**: circuits without digital parts pay nothing.

Non-goals (for now): full IEEE 1364/1800 compliance, gate-level timing back-annotation (SDF),
VHDL, Verilog-AMS analog blocks (Verilog-A compact models are a separate PLAN item),
multi-rate co-simulation with external tools over sockets.

## 2. Architecture in one picture

```
             analog engine (MNA, Newton, LTE control)                 digital kernel
  ┌──────────────────────────────────────────────────┐     ┌──────────────────────────────────┐
  │ DeviceGroup "mixed" (one per circuit)             │     │ event queue (time, delta, event) │
  │  · A→D bridges: watch node voltages, find        │────▶│ nets: 4-state bits & buses       │
  │    threshold crossings (trunc/reject)            │     │ processes: plugin blocks, HDL    │
  │  · D→A bridges: drive Thevenin outputs with      │◀────│   processes, built-in gates      │
  │    edge shapes (rise/fall), stamped in load()    │     │ commits only at accepted points  │
  │  · next_breakpoint() = next scheduled D→A edge   │     └──────────────────────────────────┘
  └──────────────────────────────────────────────────┘
```

The digital side is a classical **event-driven kernel** with its own event queue and
4-state logic (`0 1 X Z`, with optional strengths later). It talks to the analog engine only
through **bridges** on the nets where the two meet. Digital-to-digital connections stay
digital: an event on a digital net wakes only the processes that read it, and no analog
unknowns are created. That is the main difference from QSPICE, where every connection between
user blocks is an analog node.

All of it lives in one `DeviceGroup` (the existing trait in `crates/tspice-sim/src/devices/mod.rs`),
so the analog engine needs no new concepts: `load` stamps the D→A drivers, `trunc` rejects
steps that skip a threshold crossing, `next_breakpoint` exposes the next scheduled digital
event, `accept` commits the digital time, and `take_event` restarts integration after an edge.

## 3. Semantics

### 3.1 Time

- One global time, in the analog engine's units (seconds, `f64`). The digital kernel also
  keeps a **delta counter** for zero-delay ordering at one instant, the way HDL simulators do.
- The digital kernel advances only to an **accepted** analog time point. It never sees
  rejected or trial points, so blocks never roll back (QSPICE gets this right, see the study).
- Between accepted points t₀ and t₁, the digital kernel processes every event in (t₀, t₁] in
  time order. That is safe because §4 guarantees that no analog→digital crossing and no
  digital→analog edge lies strictly inside (t₀, t₁) unless it is within the tolerances.

### 3.2 A→D bridge (analog input into the digital world)

Parameters per port (defaults from a `.digital` model card or the block's port declaration):
`vil`, `vih` (hysteresis thresholds; `vth` sets both), `ttol` (time tolerance for locating a
crossing, default 1 ns or `tstop`/1e6, whichever is larger), and `x_between` (whether the band
between vil and vih reads as `X`, or the input holds its last value, which is the default).

Behaviour: at each candidate analog point the bridge compares the trial voltage with the last
accepted one. If a threshold was crossed and the step is longer than `ttol`, it asks for a
smaller step (through `trunc`, which the engine already treats as an LTE-style rejection) aimed
at the linearly interpolated crossing time. Once the crossing is bracketed within `ttol`, the
point is accepted and the bridge posts an event at the **interpolated crossing time**, not at
the accepted point. Digital timing is then accurate to `ttol` with no systematic lag.

### 3.3 D→A bridge (digital output into the analog world)

A Thevenin driver: `V = level(t)` behind `rout`, with optional `cout`. A change of logic value
at time tₑ starts a ramp from the current level to the new one over `trise`/`tfall` (or `0`
for an ideal step). tₑ and the end of the ramp are **breakpoints**, so the analog engine lands
exactly on them and restarts integration there (`take_event`). `X` drives the midpoint behind
`rout`; `Z` disconnects (a large resistance), which gives tri-state buses and open-drain
outputs.

Integer and real ports are DACs and ADCs: `value × vlsb (+ voffset)` out, and
`round((V − voffset) / vlsb)` in, saturated to the port's type, in the same spirit as QSPICE's
typed ports. One difference: ADC inputs also go through the crossing machinery, so a code
change is located in time like a bit edge (every LSB boundary is a threshold). That can be
switched off per port (`sampled`) when the input is only read on a clock edge.

### 3.4 Operating point and other analyses

- **DC operating point**: the digital kernel runs to quiescence at t=0 with the analog inputs
  from the current Newton iterate. Blocks run in **trial** mode during Newton iterations. State
  is committed only once the operating point has converged, then the kernel settles once more
  in commit mode. This avoids the QSPICE pitfall where an edge seen during the operating-point
  iterations permanently changed a block's state.
- If the loop doesn't settle (digital outputs feed analog inputs that flip them back), we fall
  back to source stepping with the digital outputs frozen at X and report it in the log.
- **.dc sweeps**: as the operating point, once per sweep point; state carries over between
  points in sweep order (documented).
- **.ac / .noise**: digital outputs are constant drivers at their operating-point values. A
  block may optionally provide a small-signal model (a matrix of gains from analog inputs to
  outputs), which lets a digital-loop block be linearised. Default: none, so its AC response is
  0, as in QSPICE.
- **.step / .mc**: each run gets fresh block instances; plugin modules stay loaded and
  compiled (instantiating a WASM instance is cheap).

## 4. Timestep and breakpoint negotiation

The engine already has every hook this needs. Per candidate step from t₀ with size h:

1. **Before the step**: `next_breakpoint(t₀)` returns the earliest of
   - the next queued digital event that drives a D→A bridge (output edge start or end), and
   - the next **self-scheduled wake-up** of any block (timers, `#delay` in HDL, sampled
     blocks' clock).
   The engine clips h to land on it, exactly as it does for PULSE corners.
2. **During Newton**: D→A bridges stamp fixed Thevenin sources (their level is a known
   function of time). No digital evaluation happens inside Newton, so digital blocks add no
   iterations.
3. **Candidate check** (`trunc`): each A→D bridge checks for a threshold crossing in
   (t₀, t₀+h]. If there is one and h > ttol, it returns the step to the interpolated crossing
   (with a small undershoot factor), and the engine rejects and retries. Blocks may also offer
   an optional **lookahead** hook ("given these trial inputs at t, would any output change?").
   That is the right model for blocks whose outputs are a pure combinational function of
   analog inputs, and it lets them demand localisation without the author writing
   copy-the-state logic.
4. **Accept** (`accept`): the bridges post crossing events at their interpolated times. The
   kernel runs every event up to t₀+h (delta cycles included), commits state, and schedules
   new D→A edges. Any new edge at a time ≤ t₀+h (zero-delay combinational paths) starts at
   t₀+h, the earliest possible, and the engine restarts integration (`take_event`).
5. **Max-step**: a block may cap the step while it is in some state (e.g. "while my PWM
   output is ramping, keep h ≤ 10 ns"). Rarely needed, because breakpoints carry the timing.

Cost model: an idle digital block costs nothing per analog step (the kernel doesn't run if
its queue is empty and no A→D bridge crossed). A busy clocked system costs one analog
breakpoint per edge that reaches the analog side, which is what any accurate simulator must
pay.

## 5. Plugin ABI for user blocks

### 5.1 Choice: WebAssembly first, native as an opt-in

| option | portability | safety | speed | toolchains | verdict |
|---|---|---|---|---|---|
| **WASM component (wasmtime)** | one `.wasm` runs on every OS/arch and in the browser build | sandboxed: no file system, no network, memory-isolated, fuel/epoch limits stop infinite loops | 1.2–2× native for this kind of code; the call overhead is ~tens of ns | Rust, C/C++ (clang/wasi-sdk), Zig, AssemblyScript, TinyGo, and Verilator output (C++) | **default** |
| native `cdylib` (C ABI) | per-platform builds, code signing | none: a crash kills the app | fastest | any | opt-in, "trusted" checkbox, desktop only |
| Rust trait in-tree | n/a | full | fastest | Rust | for built-in blocks only |

WASM is the recommendation: a schematic with a block stays portable (the `.wasm` travels next
to the `.asc` or embedded in it), the browser/WASM build of TurboSpice can run it, and an
AI-authored block can be run without trusting it. Native plugins use the **same interface**
through a C header we write ourselves, for users with heavy, trusted code (large DSP models).

### 5.2 Interface (WIT sketch, our own)

```wit
package tspice:block@0.1.0;

interface types {
  /// 4-state logic, packed: one value per bit.
  enum logic { zero, one, x, z }
  variant value { bit(logic), bus(list<logic>), int(s64), uint(u64), real(f64) }
  record port { name: string, dir: direction, kind: port-kind, width: u32 }
  enum direction { input, output, inout }
  enum port-kind { logic, int, real, analog-sample }
  record param { name: string, value: value-or-string }
  variant value-or-string { v(value), s(string) }
}

interface block {
  use types.{value, port, param};
  /// Static description: ports and parameters (used by the schematic editor to build the symbol).
  describe: func() -> descriptor;
  /// One instance per placed block (per .step run).
  resource instance {
    constructor(params: list<param>, instance-name: string);
    /// Called when inputs changed or a self-scheduled wake-up is due. `commit` is false
    /// during operating-point Newton iterations and lookahead; the block must not keep
    /// state changes made with commit = false (the host also snapshots/restores memory).
    eval: func(t: f64, inputs: list<tuple<u32, value>>, commit: bool) -> eval-result;
    /// Optional: small-signal gains d(out)/d(in) at the operating point.
    ac-model: func() -> option<list<tuple<u32, u32, f64>>>;
    /// End of run: summary text for the log, plus any named scalar results (.meas-like).
    finish: func() -> list<tuple<string, f64>>;
  }
  record eval-result {
    /// Output changes, each with a delay from t (0 = now, after a delta cycle).
    outputs: list<scheduled>,
    /// Absolute time at which to call eval again even if no input changes (timers).
    wake-at: option<f64>,
    /// Optional cap on the analog step while in this state.
    max-step: option<f64>,
  }
  record scheduled { port: u32, value: value, delay: f64 }
  record descriptor { ports: list<port>, params: list<param>, doc: string }
}

/// Host functions a block may import.
interface host {
  use types.{value};
  log: func(level: u8, msg: string);            // goes to the simulation log, time-stamped
  temperature: func() -> f64;
  step-info: func() -> tuple<u32, u32>;          // current .step run, number of runs
  probe: func(name: string, v: value);    // extra internal signal written to the waveform file
}

world block-world { import host; export block; }
```

Points worth calling out:

- **Event-driven, not per-step**: `eval` runs only when an input changes or a wake-up is due.
  QSPICE calls every block on every accepted analog point, so cost grows with the analog step
  count rather than the digital activity.
- **Outputs carry their own delay**, so the kernel schedules them exactly. Timing is in the
  block's semantics rather than in step-control hooks the author has to write by hand.
- **Trial vs commit** is in the signature, and the host enforces it: for `commit = false` it
  snapshots the instance's linear memory (cheap copy-on-write in wasmtime) and restores it
  after the call. Authors can't leak state from trial evaluations even by mistake.
- **`analog-sample` ports** give a block the raw voltage (a real) without threshold
  machinery, for blocks that do their own sampling on a clock.
- **Determinism**: no wall clock, no randomness except a host-seeded PRNG (`.mc`/`.step`
  reproducible), no threads.
- **Limits**: per-call fuel (or epoch deadline) and a memory cap. Exceeding them is a
  simulation error that names the block, not a hang.

### 5.3 Language bindings

We publish small SDKs that hide the WIT plumbing:

- **Rust**: `tspice-block` crate with `#[block]` derive. Ports are struct fields with types
  (`Bit`, `Bus<8>`, `u16`, `f64`), parameters are fields with `#[param(default = ...)]`, and
  `fn eval(&mut self, cx: &mut Cx)` reads inputs and calls `cx.set(port, value, delay)`.
  Built with `cargo build --target wasm32-wasip2`.
- **C/C++**: a header + a tiny glue file, built with the WASI SDK (clang). We can bundle the
  WASI SDK's clang for one-click compiles from the app, as QSPICE bundles a compiler, but it
  produces WASM.
- **Python-like scripting** (later): a restricted expression/statement language compiled by us
  to WASM, for quick blocks without a toolchain. It could reuse `tspice-expr` for expressions.

## 6. The Verilog path

Two complementary routes:

### 6.1 Verilator → C++ → WASM (full-featured, offline compile)

1. `tspice block build counter.v --top counter` (CLI, also a button in the app) runs
   **Verilator** (LGPL-3.0/Artistic-2.0; the generated code is the user's) with
   `--cc --build` options targeting wasm32-wasi via the WASI SDK's clang.
2. Our generator writes a thin C++ adapter (our code, from the Verilator model API): it maps
   ports to the WIT interface, calls `eval()` on input events, and for clocked designs splits
   evaluation at clock edges. It maps `$display` to `host.log`. It exposes Verilator's
   `timeInc`/`nextTimeSlot` so `#delays` and `always #5 clk = ~clk` become `wake-at`
   requests, which keeps Verilog-internal timing exact against the analog side.
3. The output is a normal `.wasm` block plus a JSON port descriptor. The symbol is generated
   from the module header.

Pros: real Verilog, fast, reuses a mature tool. Cons: needs the Verilator + clang toolchain
(heavy; ship it as an optional download, or run the compile as a service). Verilator is
2-state by default, so X/Z modelling inside the module is limited; X at the bridges is still
handled by our kernel. We don't vendor Verilator into the core app; we invoke it.

### 6.2 Native event-driven HDL subset (built in, no toolchain)

A small in-tree Rust interpreter/compiler for a **synthesizable Verilog subset**: modules,
`wire`/`reg`/`logic`, vectors, `assign`, `always @(posedge/negedge/*)`, blocking and
non-blocking assignment, `if/case`, parameters, simple `#delay` on assignments, `$display`,
module instantiation. 4-state semantics. It compiles to a process graph executed directly by
the digital kernel (no WASM boundary, and digital-to-digital nets between modules stay in the
kernel).

This is the path that makes "type a Verilog snippet in the schematic and press Run" work
everywhere, including the browser build. It is also the path AI agents use most (§8): small,
readable modules, instant compile, good error messages with line numbers.

Recommendation: build 6.2 first, the subset an LTspice/QSPICE user typically writes (counters,
FSMs, PWM, SPI). Add 6.1 when users bring real RTL.

### 6.3 Built-in digital primitives

Gates, flip-flops, latches, counters, Schmitt triggers, a PWM comparator and so on are
implemented in Rust on the same kernel. Each has a bridge-aware analog model when placed
between analog nets, so LTspice A-devices (already in `adev.rs`) keep their exact LTspice
behaviour. The new primitives are for digital-native schematics.

## 7. Netlist, schematic and results

- **Netlist** (LTspice dialect stays untouched; this is an extension):
  ```
  .block pwmctl file=pwmctl.wasm                 * or file=pwm.v top=pwm (HDL subset / Verilator)
  .digital dflt vil=0.8 vih=2.0 vol=0 voh=3.3 rout=50 trise=2n tfall=2n ttol=1n
  YU1 clk en duty[7:0] out pwmctl model=dflt period=10u
  ```
  The `Y` letter (unused by LTspice) introduces a block instance. Buses use `name[7:0]`
  shorthand, expanded into bit nets by the elaborator. `circuit.rs` gets additive variants: a
  `Block` element and a `DigitalModel`.
- **Schematic**: a block symbol is generated from `describe()` (ports and parameters). The
  user can restyle it. Digital wires and buses are drawn differently from analog wires. Where
  a digital net meets an analog pin, a bridge glyph shows its model (`dflt`).
- **Results contract** (`dataset.rs`, additive): new `VarKind::Logic` (one bit: values 0, 1,
  X, Z) and `VarKind::Bus { width }`. They are stored **sparsely as change lists**
  (time, value) rather than resampled onto the analog time axis, because digital traces can
  have millions of edges and no analog activity. The `.raw` writer, for LTspice compatibility,
  writes bits as voltages on the analog axis (0/1, X as 0.5) in an optional extra file. The
  native format and the viewer use the change lists.
- **Viewer**: digital traces in a logic-analyzer lane (bit rows, bus values printed in hex/dec,
  X in red, Z dashed), sharing the time cursor with analog panes. Buses expand to bits. Bus
  values can be plotted as analog (`int(bus)`) in waveform math. `.meas` gains `WHEN
  dig(x)==1` and edge counting.

## 8. AI agents authoring blocks through MCP

The MCP server (`tspice-mcp`) gets a small set of tools so an agent can write, build, test and
place a block in one loop:

| tool | does |
|---|---|
| `block_scaffold(name, ports, params, language)` | returns a template (Rust, C or Verilog-subset) with the port declarations filled in |
| `block_build(path)` | compiles (HDL subset: in-process; Rust/C: toolchain or build service) and returns **structured diagnostics** (file, line, message) |
| `block_describe(path)` | ports, parameters and docs read back from the built block |
| `block_test(path, vectors)` | runs the block **without a circuit**: the agent gives a stimulus table (time, input values) and gets the output event list. It is the fast unit-test loop |
| `edit_schematic` / `set_design_content` (existing) | place the generated symbol and wire it |
| `run_simulation`, `read_waveforms` (existing, extended) | digital traces come back as change lists, not resampled arrays, so they are compact enough for an agent's context |

Design choices that make this work well for agents:

- **WASM sandbox = agent code is safe to run** without asking the user to trust it. Native
  plugins are never built or loaded by an agent tool.
- The **HDL subset compiles in-process in milliseconds** with precise errors, so the
  edit-build-test loop is tight.
- `block_test` gives the agent a **truth-table / testbench** loop separate from the analog
  circuit, so it debugs logic before debugging mixed-signal interaction.
- Diagnostics include the event trace around a failure ("output `q` went X at 12.5 µs because
  input `rst` was X"). Agents fix bugs faster with causes than with waveforms.

## 9. What QSPICE gets right and wrong (observed, see re/docs/qspice/mixed-signal.md)

Right, and we keep the idea (not the code):

- User code is a first-class schematic component; the GUI builds the template from the
  symbol's ports and compiles in one click.
- Typed ports with automatic conversion (`REF`, `VHIGH`, `VLSB`, `ROUT`, `COUT`).
- Blocks only ever see accepted time points (no rollback burden), and a separate hook lets
  them influence step size.
- `$display`/printf output goes to the simulation log, time-stamped.
- A cheap sampled mode (`MAXTIMESTEP`) for discrete-time blocks.

Wrong, or not right for us:

- **Native, unsandboxed DLLs**, Windows-only, built with a bundled compiler. A block crash or
  stray write takes the simulator down, and a schematic with a block isn't portable.
- **One accepted-point latency** on every output, and edge timing **quantised to the analog
  step** unless the author hand-writes truncation logic (evaluate on a copy, compare, shrink).
  The Verilog flow gets no step control at all.
- **State leaks from trial evaluations**: blocks are called during operating-point
  iterations without a "commit" distinction in practice, and state changed there persists.
- **No event queue**: every block is called on every analog point; digital-to-digital
  connections go through analog nodes. Large digital designs cost analog unknowns, and their
  cost grows with the analog activity.
- **No X/Z**, so no tri-state buses and no visible uninitialised state.
- Digital results are stored as analog voltages on the analog time axis.

## 10. Phasing

| phase | content | size |
|---|---|---|
| P1 | digital kernel (events, 4-state nets, delta cycles), A→D/D→A bridges hooked into `DeviceGroup`, `.digital` model, `Logic`/`Bus` in `dataset.rs`, viewer logic lanes | M |
| P2 | WASM block host (wasmtime), WIT interface, Rust SDK, `Y` element, generated symbols, MCP `block_*` tools | M |
| P3 | Verilog subset front end (parser → process graph), `$display`, testbench runner | L |
| P4 | C/C++ SDK, Verilator → WASM pipeline, optional native plugins | M |
| P5 | small-signal models for blocks, `.meas` on digital signals, bus math, X-propagation diagnostics | S–M |

Open questions:

- WASM runtime size in the desktop app (wasmtime adds a few MB). Is the browser build's own
  engine (the browser's WASM) good enough to run blocks?
- Whether the HDL subset's 4-state semantics should match Verilog exactly (X-optimism in `if`)
  or be stricter.
- Licensing review for bundling the WASI SDK clang and offering Verilator as a download.
