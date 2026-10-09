# QSPICE feature overview (for TurboSpice)

Sources: the shipped QSPICE help (`QSPICE.chm`, build Oct 6 2026), read for behaviour and
summarised in our own words, plus black-box runs of our own circuits (see
[netlist-dialect.md](netlist-dialect.md) for the probes). Clean-room: nothing here comes from
QSPICE code, and no QSPICE text, examples, symbols or models are reproduced. Companion docs:
[oracle.md](oracle.md) (running it), [qraw-format.md](qraw-format.md) (results file).

Relevance column: **have** = TurboSpice already has an equivalent (usually because LTspice has
it), **gap** = QSPICE-only and absent from TurboSpice, **idea** = worth considering even though
LTspice compatibility does not require it, **n/a** = not relevant.

## Programs and engines

| Item | Behaviour | Relevance |
|---|---|---|
| `QSPICE64.exe` | The "fast math" simulator. Mostly 64-bit doubles with some 80-bit extended arithmetic. Batch switches `-binary`/`-ASCII`, `-o log`, `-r qraw`, `-p` (netlist on stdin), `-Meyer`/`-BSIM1` (MOS1–3 charge model), `-floaters` (floating-node check only), `-ProtectSelections`/`-ProtectSubcircuits` (encrypt a netlist in place) | have (single f64 engine) |
| `QSPICE80.exe` | The same simulator with more of its arithmetic in 80-bit `long double`. The GUI picks 64 or 80 from a "fast math" setting. `.option fastmath=` records the preferred engine; the simulator only warns on a mismatch | idea: an extended-precision accumulation mode for stiff or ill-conditioned circuits |
| `QPOST.exe` | A separate post-processor that runs `.meas` and `.four` against the `.qraw` after the run. Its output goes to the console or `-o` | have (`.meas` in `tspice-wave`); idea: running `.meas` against a saved dataset without re-simulating |
| `QUX.exe` | Schematic editor and waveform viewer in one program. Batch switches: `-Netlist`, `-Export` (CSV/ASCII/SPICE PWL/S2P), `-DLLvariables`, `-Run` | have (app + CLI) |
| GUI IPC | Schematic, simulator and viewer are separate processes. They talk through Windows messages, and the protocol is documented so that third-party schematic tools can drive QSPICE with marching waveforms and cross-probing | n/a (our session API does this job) |

## Analyses

| Directive | Behaviour (QSPICE) | Relevance |
|---|---|---|
| `.op` | On its own, writes one flat "plot". With `.step` it becomes an ordinary 2-D plot against the step parameter. Adds `P(dev)` power vectors | have |
| `.dc` | Sweeps up to six sources (or `temp`), each `lin`/`oct`/`dec`/`list` | have (LTspice limit is 3) |
| `.ac` | `oct`/`dec`/`lin`/`list`. **With no keyword the sweep is linear** | have; the default-lin form is a gap |
| `.tran` | `.tran TSTOP [UIC]` or the Berkeley `.tran TSTEP TSTOP [TSTART [TMAX]] [UIC\|SKIPBP]`. The first field is ignored unless it is larger than TSTOP | have |
| `.noise` | Same sweep forms as `.ac`. The output is a **power** density (V²/Hz), plus per-device contributions | have (we output V/√Hz like LTspice) |
| `.bode` | Loop gain of a switching supply, computed **in the time domain**. A series perturbation source is injected over a frequency range after TSETTLE. Options `BODE*` set the amplitude profile and tolerance. There is also a square-wave mode | have something close (LTspice FRA, `fra.rs`); idea: compare methods |
| `.net` | One-port or two-port S/Y/Z/H parameters in an `.ac` run. The source impedance comes from the input source's `Rser`, the load from a named resistor | have (`netparams.rs`) |
| `.four` | Run by QPOST. It takes an oversampled FFT of the last period(s), prints the old-style harmonic table, and gives two THD figures: one over the requested harmonics, and one in brackets over all FFT bins | have; idea: the second, all-bins THD |
| `.step` | Any number of dimensions. `lin`/`oct`/`dec`/`list` over `param NAME` or `temp`. Stepping a source or a model parameter directly is **not** supported | have (LTspice: 3 dimensions, but it also steps sources and model parameters) |
| `.temp` | List of constant temperatures | have |
| `.ic`, `.nodeset`/`.ns` | Standard. `.ic` also takes inductor currents | have |

## Device set

| Letter | Device | Notable behaviour | Relevance |
|---|---|---|---|
| R | Resistor | Optional model (`RES`). `AC=` gives a separate (possibly complex) value for `.ac`; with no DC value the bias-point value is derived from it. NTC `B`, `TCE`, `TC` polynomial list. Self-heating from `RTH`/`CTH`, with the temperature rise exposed as node `R1.DT`. Sheet resistance from L/W | have basic R; gap: self-heating, AC-only value, NTC |
| C | Capacitor | `Rser`/`Rpar`/`Cpar`. Saturating capacitance (`VSAT`, `CSAT`, `SATFRAC`). Charge form `Q=expr` (transcapacitance allowed) and capacitance form `C=expr` | have Q=/C= behavioural caps (`nonlinear_lc.rs`); gap: VSAT saturation |
| L | Inductor | **No default series R.** A default **parallel** R of L/(1.59·GMIN) damps it; option `LFT` sets that R from a frequency instead. Saturation (`ISAT`, `LSAT`, `SATFRAC`). Inductance can be computed from the geometry of an air coil, a straight wire or a PCB stripline (material flags CU/AL/AG/AU/NI). `FLUX=expr` and `L=expr` forms | have FLUX=; gap: geometry calculators, ISAT saturation. Default R differs from LTspice (see dialect doc) |
| K | Mutual inductance | Any number of inductors. The whole coupling matrix is checked for positive-definiteness (eigenvalues), with a targeted error message | have; idea: the eigenvalue check |
| × (0xD7) | Transformer | Pins in one «…» group, `TURNS=` list. Ideal by default (infinite L, perfect coupling). With a finite `L` it adds leakage, Rser/Rpar, hipot R and saturation (`ISAT`, `LSAT`, `SATFRAC`) | gap; idea: an ideal-transformer primitive is cheap and useful |
| Y | Quartz crystal | Defined by resonant frequency, `dF` (series/parallel spacing; the sign picks which one is given), `Ctot`, `Q` (default from frequency) | gap (LTspice uses a C with Rser/Lser) |
| V, I | Sources | PULSE (with Ncycles), SIN/SINE, EXP (with repeat fields), SFFM, PWL (inline, file, `.wav`/`.qraw` track, `REPEAT FOR n`/`FOREVER`), **GAUSS**, **IGAUSS**, **CHIRP**. `TRIGGER=` condition, `TIMECTRL` (breakpoint policy), time/value scale factors, `LOG`/`XTRAP` interpolation. DC given together with a PULSE is used for the bias point. I sources also have `VSAT` (behaves as a load that never delivers power) | have most; gap: GAUSS/IGAUSS/CHIRP, TRIGGER, `.qraw` track PWL, I-source VSAT |
| E, F, G, H | Controlled sources | E/G take `LAPLACE=`, E takes `RSER`, G takes `RPAR`. LTspice-style `value=` and `POLY(n)` are also accepted (observed) | have |
| B | Behavioural | `V=`, `I=`, **`R=`** (Norton by default, `THEVENIN` flag) and **`P=`** (constant power, with `VPRXOVER`). `LAPLACE=`, `FREQ=` table (AC only), noise `KF`/`AF`. Can read currents of Norton devices (R, G, F, S, W) exactly, not lagged by a step | have V/I/R; gap: `P=`, exact Norton currents |
| D | Diode | SPICE diode; a **behavioural piecewise diode** (RON/ROFF/VFWD/VREV/RZEN with spline widths) selected by a positive `RON`; a **level 5 PIN diode** | have SPICE + LTspice ideal-diode params; gap: PIN diode |
| Q | BJT | Gummel-Poon (1), VBIC (4), HICUM 2.4 (8), MEXTRAM 504 (504) | have GP, VBIC, MEXTRAM; gap: HICUM |
| M | MOSFET | Levels 1/2/3, EKV 2.6 (5/12/55), BSIM3 (7/8/49/53), BSIM4 (14/54), HiSIM2 (68), HiSIM-HV (73), BSIM1/2 (-4/-5), SiC FET (2010). The `VDMOS` flag adapts level 1 to industry VDMOS cards. `NMOS`/`PMOS` instance flags force the polarity | have most incl. VDMOS, HiSIM-HV; gap: HiSIM2, SiC level 2010, BSIM1/2 |
| (M) | "Non-square-law" FET | A level-1 variant whose drain current is **linear** in Vgs in saturation, enabled when both `GM` and `RON` are positive (limits `IDS`, `ETA2`). Otherwise it keeps all the level-1 features | gap; low priority (a legacy-port convenience) |
| J, Z | JFET, MESFET | Standard (Z = Statz-style MESFET) | have |
| O, T, U | Lossy line (LTRA), lossless line, uniform RC line | T can be given as frequency plus normalised length (default ¼ wave at 1 GHz) instead of TD | have |
| S, W | Switches | `VT`/`VH` hysteresis, `TTOL` for timing accuracy. A **negative VH** gives a smooth transition. `ETA` keeps the Jacobian from going to zero | have |
| X | Subcircuit | `params:` optional | have |
| Ø (0xD8) | User-code device | A module in a DLL written in C++ (the Digital Mars compiler is bundled) or Verilog (translated to C++ by the bundled Verilator). Input/output/common pins go in three «…» groups, each pin typed. Typed parameters follow the module name. Instance parameters are `ROUT`, `COUT`, `VHIGH`, `REF`, `VLSB`, `MAXTIMESTEP`. Optional callbacks bound the step size and trim a step to an event, which lets the solver bisect to the edge | gap; the main QSPICE differentiator. idea: a WASM or Rust-plugin device with the same step-size hooks |
| ¥ (0xA5) | Gates and flops | A 16-pin functional block, unused pins tied to `¥`. Types: AND, OR, XOR (5/4 inputs + complement), D/JK/SR/T flops, retriggerable monostable, Schmitt (keyword spelled `HMITT`), clock/sync selector, RT-programmed oscillator, SMPS PWM flop, phase/frequency detector, AM/FM modulator. Outputs are a Vdd/Vss divider with set ramps and constant impedance (`ZMULT` mimics shoot-through), plus `TD`, `TTOL`, `UVLO` | have the equivalent (LTspice A-devices); different pin model |
| Ã (0xC3) | Gm block | `MULTGMAMP`: transconductor with a multiplier input, dual inputs (min/max combination), current and voltage limits, Vdsat-style output, UVLO and enable. `RROPAMP`: a generic rail-to-rail op-amp from Avol/GBW/slew/phase margin | gap (LTspice's closest are UniversalOpAmp and OTA); idea for macromodel work |
| € (0x80) | 12-bit DAC | 32-pin block: R-2R DAC with optional output buffer, two's-complement option, LSB convention | gap |
| £ (0xA3) | 64-pin functions | 16-bit digital comparator, 4→16 decoder (keyword `ECODER`), dual half-bridge gate driver with dead time and substrate diodes, 16:1 multiplexer, tri-state buffer | gap |

## Behavioural expressions, Laplace, parameters

| Feature | Behaviour | Relevance |
|---|---|---|
| Brace-free expressions | Expressions need no `{}` or quotes except inside lists of numbers (PWL etc.), where a space-free `+3*V` is also taken as one term | have (LTspice 24+ is similar) |
| Operators | `**` and `^` are both **power**. `^^` is XOR, `&`/`&&` AND, `\|`/`\|\|` OR, `%` modulo, `!=`/`<>`. Values are always double; true means > 0.5 | have; **dialect gap**: LTspice `^` is XOR |
| Constants | `E`, `K` (Boltzmann), `PI`, `Q`, `NAN` | partial |
| Preprocessor functions | A large libm set: Bessel `j0 j1 jn y0 y1 yn`, `erf erfc erfcx erfinv`, `gamma lgamma`, `cdfnorm cdfnorminv`, `cbrt hypot(...)`, `fdim`, `significand`, `annuity`, `compound`, `pown`/`powr`, `maxmag`/`minmag`, Monte Carlo `agauss`/`gauss`/`flat`/`mc`/`random`, `table`/`tbl` | partial; gap: Bessel, erfinv, cdfnorm, financial |
| B-source functions | `ddt`, `idt(x,ic,reset)`, `delay(x,t[,max])`, `state(n,x)` (value n steps ago), `dlim`/`ulim` (soft limits), `random(x)` (piecewise-linear noise), **`abortsim(x)`**, **`resetwave(x)`** | partial; gap: `abortsim`, `resetwave`, `state`, `dlim`/`ulim` |
| Laplace | On B, E and G. The expression is complex in `s` (trig, hyperbolic, log, sqrt allowed in AC). Built-in **filter prototypes**: Gaussian, Bessel, Butterworth, Chebyshev, inverse Chebyshev, each in LP/HP/BP/BS form. In `.tran`, rational functions of `s` are **realised exactly as a synthesised internal circuit** (no impulse-response convolution); an integrator-like infinite DC gain starts at zero | have Laplace; idea: state-space realisation of rational H(s) in tran, and the filter-prototype helpers |
| `.param` | Four scopes: global, inside a subckt body, on the `.subckt` line, and on the instance. The instance wins. `params:` is optional. Definition order is free | have |
| `.func` | `.func NAME(args) {expr}`; braces optional (observed) | have |
| Conditionals | `.if`/`.else`/`.endif` (mentioned only in passing) and `.display` (prints a string with parameters evaluated in scope) | idea: `.display` for parameter debugging |
| `.system` | Runs a shell command after the simulation, with `%DECK%`, `%RAWFILE%`, `%QPOST%`... set. No `+` continuation; a trailing `\` continues the line | n/a (security) |
| `.prot`/`.unprot` | QSPICE's own model encryption | n/a (clean-room: never decrypt) |

## Output control and post-processing

| Feature | Behaviour | Relevance |
|---|---|---|
| `.save` | Wildcards `*` (one hierarchy level) and `?` (one character). Ignored for `.noise`. Saved traces may be stored as formulas (`.alias`) | have `.save`; idea: the hierarchy-aware wildcard |
| `.plot` (= `.print`, `.probe`) | Plot suggestions for the viewer, optionally per analysis, with `LOG`/`LIN`/`DB`. Each `.plot` is a new pane | idea (we ignore `.plot`) |
| `.abscissa EXPR` | Sets a parametric x-axis | idea |
| `.meas` | HSPICE-style: `find`/`deriv` … `at`/`when`, `trig`/`targ` with `td`/`rise`/`fall`/`cross`/`last`, `avg`/`ave`/`max`/`min`/`pp`/`rms`/`integ` over `from`/`to` or trig/targ windows. Also **`four`** (one Fourier component) and **`fra`** (output/input ratio at one frequency, for SMPS loop gain). `.meas plot`/`rplot` adds results to the `.qraw` as plot hints | have the common set; gap: `four`, `fra`, `deriv`, `meas plot` |
| Waveform math | Derivative `D()`, second derivative `DD()`, group delay `TG()`/`TAUGRP()`, `J` (imaginary unit), `RE`/`IM`/`PH`, Bessel functions | partial; idea: group delay, `D()` |
| Options of note | `SAVEPOWERS` (true dissipation per device), `SAVEPARAM`/`LISTPARAM` (store or print evaluated parameters), `FORCESTEPDATASIZE` (keep the trace count fixed across steps), `CULLTIME`, `ABSOLUTETIME`, `MAX1STSTEP` (100 ns default), `LFT`, `LOWPHASENOISE` (free-running oscillators), `CAPOP`, `TRTOL2`, `TSPAWN`, `MEASDGT` | idea: `SAVEPOWERS` and `LISTPARAM` are cheap and useful |

## Co-simulation and instrument APIs

| Feature | Behaviour | Relevance |
|---|---|---|
| C++ DLL (Ø-device) | Per-step evaluation function, plus optional max-step and truncation callbacks. Port data types run from 1-bit bool to 64-bit integers, float/double and (C++ only) read-only strings. Multi-bit ports convert through `VLSB` (ADC/DAC) | gap; idea (see Ø above) |
| Verilog | Translated to C++ through Verilator into the same DLL interface. The help notes it is slower because it cannot answer step-size questions | gap |
| Socket API | A Ø-device whose evaluation is forwarded over TCP to a server process: little-endian packets of command, time and input doubles. QSPICE launches local servers itself (one per instance, `TSPAWN` delay). The server can be Python, Java, Rust... | idea: a language-neutral external-device protocol (could reuse our MCP/session plumbing) |
| Python API | Python implements device logic as a socket server; the client glue is auto-generated | idea, via the socket protocol |
| SPI / I²C APIs | Ready-made bus master/slave engines callable from a DLL, driven by scripts. They model the electrical protocol (clock edges, open-drain) inside the analog sim | gap; niche |
| Test gear | Talks SCPI over VISA (plus native NanoVNA). It pulls scope/VNA/LCR data in to overlay on simulation, build components from measurements, or use an oscillogram as a stimulus. A text file starting `#!SCPI` is a command script (`.open`, `.write`, `.read`, `.query`, `.scan`, `.sleep`, ...) | idea (lab-import of CSV/S2P is the realistic part) |

## GUI-side features worth noting

| Feature | Behaviour | Relevance |
|---|---|---|
| Programmable symbol attributes | Attribute templates with int/float ranges, multiple-choice drop-downs and `LOOKUP<>` inheritance of whole symbol contents from a repository | idea for our symbol editor |
| Hierarchy | A block symbol maps to a same-named schematic in the same directory. Ports are matched by name, not pin order; both top-down and bottom-up generation are supported | have (LTspice-style) |
| Viewer | Hardware-accelerated plotting, FFT of any radix, cursor statistics, `.meas` scripts, parametric plots, Smith chart for `.net` | have most |
