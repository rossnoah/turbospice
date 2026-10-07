# LTspice 26.1.1 `.options` — Specification

Syntax: `.options <name>[=<value>] [<name>[=<value>] ...]` (`.option` also accepted). Flags may be given bare (`.options debugtran`). Netlist options override GUI settings: an option given in the netlist wins over the matching choice in the Settings window, whose values are only defaults (LTspice Help: options--setsimulatoroptions, LTspice Help: spice).

Sources:
- PRIMARY: LTspice Help: options--setsimulatoroptions (the options table).
- Other LTspice Help pages: op--findthedcoperatingpoint, convergence, compression, spice, integrationmethods, steady, efficiencyreport, linductor, generalstructureandconventions, commandlineswitches, operation.
- LTspice assistant reference (secondary): SIMULATION-COMMANDS-REFERENCE, TROUBLESHOOTING-GUIDE, MEAS-REFERENCE, FAQ-AND-TIPS, WAVEFORM-VIEWER-GUIDE.
- Changelog: re/docs/spec/changelog-notes.md.

Column "Primary?" = listed in the primary table. **UNCERTAIN** marks conflicts or undocumented behavior.

Unit notation: defaults copied as written (`1pA` = 1e-12 A, `10fC` = 1e-14 C, `1μV` = 1e-6 V, `100μm` = 1e-4 m).

## 1. Options in the primary table

| Name | Default | Type / unit | Meaning | Primary? | Notes / other sources |
|---|---|---|---|---|---|
| abstol | 1pA (1e-12) | number, A | Current tolerance for Newton convergence (absolute part) | yes | convergence.md: try 1e-11..1e-9 |
| allow_ambiguous_models | false | flag | Downgrade the error for a model name defined more than once to a warning | yes | |
| baudrate | (none) | number, bit/s | Eye diagrams: the viewer folds the time axis every bit period | yes | viewer-only |
| chgtol | 10fC (1e-14) | number, C | Charge tolerance (absolute part) for truncation-error control | yes | not remembered by GUI (spice.md) |
| cshunt | 0 | number, F | Capacitor added from each node to ground | yes | convergence.md: subcircuit-internal nodes included; try 1e-21..1e-12 |
| cshuntintern | = cshunt | number, F | Capacitor added from each device-internal node to ground; follows cshunt unless set | yes | default tracks cshunt |
| debugtran | false | flag | Write per-device and per-node convergence trouble scores to the log; same as the .tran convreport keyword | yes | slows the run; scores below 1 are harmless, around 50 and up point at trouble. Equivalent to `.tran ... convreport` (convergence.md, transientanalysisoptions.md); added 24.1.0 |
| defad | 0 | number, m^2 | MOS drain area used when neither the instance nor the model gives one | yes | |
| defas | 0 | number, m^2 | MOS source area used when neither the instance nor the model gives one | yes | |
| defl | 100μm | number, m | MOS channel length used when neither the instance nor the model gives one (100 um) | yes | |
| defw | 100μm | number, m | MOS channel width used when neither the instance nor the model gives one (100 um) | yes | |
| delay | 0 | number, s | Eye diagrams: time shift applied to the bit boundaries | yes | viewer-only |
| fastaccess | false | flag | After the run, rewrite the .raw file in the FastAccess layout | yes | GUI "RAM for Fast Access Conversion" (operation.md); `-FastAccess` CLI |
| flagloads | false | flag | Treat external current sources as loads | yes | UNCERTAIN: effect (efficiency report load identification?) |
| gfarad | 1e-12 | number, S/F | Leak conductance per farad placed across every capacitor; capped at gmin (oracle: the leak is C*min(gfarad, gmin)) | yes | limited by gmin (changelog XVII 07/06/18). Changelog 26.0.0 adds a log warning about the default parallel resistance of capacitors above 1 kF, which comes from this. Oracle: the leak is C·min(gfarad, gmin) |
| gfloat | 1e-12 | number, S | Conductance tying floating nodes to ground when the topology check is on; capped at gmin | yes | limited by gmin (XVII 07/06/18) |
| gmin | 1e-12 | number, S | Conductance placed across each PN junction to help convergence | yes | gmin-stepping conductance scales with global gmin (XVII 08/01/18). convergence.md transient section says "Default=0" — almost certainly a doc typo; primary 1e-12 wins |
| gminsteps | 25 | integer | Number of gmin steps tried for the initial operating point; 0 turns gmin stepping off | yes | op page |
| gshunt | 0 | number, S | Conductance added from each node to ground | yes | convergence.md: including inside subcircuits; try 1e-21..1e-9 |
| itl1 | 100 | integer | Newton iteration cap for the DC operating point | yes | |
| itl2 | 50 | integer | Newton iteration cap per point of a DC sweep | yes | |
| itl4 | 10 | integer | Newton iteration cap per transient time point | yes | convergence.md: try 20..500; reliable only from 24.1 on |
| itl6 | 25 | integer | Number of source steps tried for the initial operating point; 0 turns source stepping off | yes | alias srcsteps |
| srcsteps | 25 | integer | Same as itl6 | yes | op page: `srcsteps=0` disables adaptive source stepping |
| list | false | flag | Write the expanded netlist to the log (takes precedence over the GUI setting) | yes | operation.md |
| logparams | false | flag | Write every parameter's effective value to the log | yes | |
| logopinfo | false | flag | Write semiconductor operating-point details to the log | yes | op page |
| maxclocks | Infin. | integer | Upper limit on the number of clock cycles kept | yes | steady-state/SMPS context. UNCERTAIN exact semantics |
| maxstep | Infin. | number, s | Largest allowed transient step. Oracle: with neither dTmax nor maxstep the step is limited to Tstop/1024 | yes | **CONFLICT**: LTspice Help: convergence and the assistant reference say default `tstop/1024`. Likely: option default is "unset/infinite", but the transient engine applies an effective limit of Tstop/1024 (or similar) when neither dTmax nor maxstep is given. UNCERTAIN — test |
| meascplxfmt | bode | enum: polar, cartesian, bode | How complex .meas results are printed (bode, polar or cartesian) | yes | bode = `(xdB,y°)`, polar = `(mag,y°)`, cartesian = `(re,im)` (MEAS-REFERENCE.md). DB Format codes 1 polar, 2 cartesian, 3 bode |
| measdgt | 6 | integer | Significant digits in .meas output. Oracle: 12 when not set; values above 16 act as 16 | yes | **CONFLICT**: the assistant reference says 12; the assistant reference example logs show 12 significant digits (e.g. `-3.00607194349dB`) without any measdgt setting. UNCERTAIN |
| method | trap | enum: trap, modtrap, gear | Integration method (trap, modtrap or gear); takes precedence over the GUI setting. trap is the default since 24.1.0 | yes | changelog 24.1.0: default changed from modified trap to trap. the assistant reference mentions only trap/gear. modtrap = trap plus 3-point ringing post-processing of saved data (integrationmethods.md) |
| minclocks | 10 | integer | Lower limit on the number of clock cycles kept | yes | UNCERTAIN semantics |
| mindeltagmin | 1e-4 | number | Stop adaptive gmin stepping when the gmin step falls below this | yes | |
| no_caret_warning | false | flag | Silence the warnings about the ^ operator | yes | `^` re-enabled 24.1.2 |
| nomarch | false | flag | Turn off live (marching) waveform display during the run | yes | GUI "Marching Waveforms" (operation.md) |
| noopiter | false | flag | Skip the plain Newton attempt and start the operating point with gmin stepping | yes | op page spells `noopIter` (case-insensitive) |
| numdgt | 6 | integer | Output precision; values above 6 store the dependent data as doubles in the .raw file | yes | the assistant reference: `numdgt=15` for double precision |
| pivrel | 1e-3 | number | Smallest acceptable ratio of a pivot to the largest entry in its column | yes | |
| pivtol | 1e-13 | number | Smallest acceptable pivot magnitude | yes | |
| plotreltol | .0025 | number | Waveform compression: relative tolerance | yes | compression.md |
| plotvntol | 10μV | number, V | Waveform compression: voltage tolerance | yes | |
| plotabstol | 1nA | number, A | Waveform compression: current tolerance | yes | |
| plotwinsize | 1024 | integer | Waveform compression window, in points; 0 turns compression off. Oracle: batch runs never compress, whatever this is set to | yes | **CONFLICT**: the assistant reference says 300. compression.md and changelog 26.0.0: compression is off by default. Likely: 1024 is the window size when compression is enabled, but the 26.x GUI default is disabled (equivalent to plotwinsize=0). UNCERTAIN for batch/netlist mode |
| ptrantau | .1 | number, s | Ramp time constant of the sources in pseudo-transient operating-point search; 0 turns that method off | yes | |
| ptranmax | 0 | number, s | If non-zero, the pseudo-transient run stops at this time and its state is taken as the operating point | yes | |
| reject_number_tails | false | flag | Make letters trailing a number (after any multiplier) a syntax error instead of ignoring them | yes | generalstructureandconventions.md; may break existing models |
| reltol | .001 | number | Relative tolerance for convergence and truncation error | yes | not remembered by GUI |
| solver | (none) | enum: norm, alt | Matrix arithmetic: norm (64-bit double) or alt (x87 80-bit); takes precedence over the GUI and the -norm/-alt flags | yes | Normal = 64-bit double; Alternate = x87 80-bit extended (spice.md). alt not available on ARM (convergence.md). GUI default Normal |
| srcstepmethod | 0 | integer | Which source-stepping algorithm is tried first | yes | values undocumented (UNCERTAIN) |
| sstol | .001 | number | Relative tolerance used to decide that steady state has been reached | yes | |
| ststclocks | 10 | integer | Clock cycles simulated after steady state is detected | yes | efficiencyreport.md: ten further cycles by default |
| ststdelay | 0 | number, s | Time before steady-state detection starts | yes | |
| temp | 27°C | number, °C | Temperature of instances that don't set their own | yes | `.step temp`, `.temp` override |
| thev_induc | 0 | integer/flag | 1 makes inductors without an explicit Rser have none; otherwise they get 1 mOhm | yes | changelog 26.0.0 (replaced Hacks setting). linductor.md: 1 mΩ default applies to inductors not mentioned in a K statement. UNCERTAIN interplay with K |
| tnom | 27°C | number, °C | Nominal temperature of models that don't set TNOM | yes | |
| topologycheck | 1 | integer | 0 skips the checks for floating nodes, voltage-source loops and impossible transformer windings | yes | XVII 07/06/18 topology check |
| trtol | 2.0 | number | Factor by which the truncation error is assumed to be overestimated; 2 since 24.0.0 (was 1) | yes | changelog 24.0.0: default changed 1 → 2. spice.md: remembered between GUI invocations; >1 usually better for transistor-level |
| trytocompact | 1 | integer | Non-zero lets LTRA lines compact their stored input history | yes | |
| vntol | 1μV | number, V | Voltage tolerance for Newton convergence (absolute part) | yes | |

## 2. Options NOT in the primary table

| Name | Default | Type | Meaning | Source | Notes |
|---|---|---|---|---|---|
| referencenode | (none; node 0) | node name | Node the solver uses internally as its reference; results are still relative to node 0 | changelog XVII 04/14/17 | Output still referred to node 0. UNCERTAIN |
| autognd | 0 | integer/flag | 1 lets the solver pick a node other than 0 as its internal reference | changelog XVII 04/14/17 | Results still relative to node 0; works with initial conditions (XVII 05/26/17). UNCERTAIN |
| convreport | n/a | `.tran`/`.fra` keyword, not an option | Same as debugtran | transientanalysisoptions.md | listed here to avoid confusion |

Requested by the task but **not found in any source** (do not implement unless empirically observed): `itl3`, `itl5`, `maxord`, `trapdamp`, `sspct`, `nopts`, `defnrd/defnrs`, `keepopinfo`. UNCERTAIN: LTspice may silently accept/ignore unknown option names (inherited from SPICE3 behavior) — test.

Related non-option constant: `GMIN` is also a predefined `.param` constant (1e-12) (LTspice Help: param).

## 3. GUI-equivalent settings (Tools > Settings, formerly "Control Panel")

Sources: LTspice Help: settings, spice.md, integrationmethods.md, compression.md, operation.md, savedefaults.md, netlistoptions.md, hacks.md, commandlineswitches.md, changelog.

### 3.1 SPICE tab (LTspice Help: spice)
- Defaults for the simulator options; overridden by `.options`. Screenshot `spiceopt.png` not transcribed (UNCERTAIN full field list).
- Trtol: default 2; **remembered** between invocations.
- gmin, abstol, reltol, chgtol, vntol: editable but **not remembered** (reset to defaults on restart).
- Solver: "Normal" (double precision, 64-bit) vs "Alternate" (x87 80-bit extended, ~3 more decimal digits). Recommendation: Normal. Also via `.options solver=norm|alt` and command-line `-norm`/`-alt` (netlist overrides command line). Alternate not available on ARM (LTspice Help: convergence).
- Default integration method: Trapezoidal / Modified Trap / Gear (LTspice Help: integrationmethods says three methods are in Settings). Since 24.1.0 default is Trapezoidal. `.options method=` overrides.
- Max threads: defaults to the max concurrent threads supported by OS/CPU; actual usage depends on the circuit.
- Matrix compiler: defaults to object code (JIT-compiled machine code for the circuit). Not relevant to results.
- "Accept 3K4 as 3.4K": now always on (changelog 24.1.0).

### 3.2 Compression tab (LTspice Help: compression)
- Window Size (No. of Points) ↔ plotwinsize; Relative Tolerance ↔ plotreltol; Absolute Voltage tolerance [V] ↔ plotvntol; Absolute Current tolerance [A] ↔ plotabstol.
- Compression disabled by default (26.0.0). Settings remembered between invocations (24.1.0).
- Disable compression for `.four` and FFTs.

### 3.3 Operation tab (LTspice Help: operation)
- Marching Waveforms ↔ `nomarch` (inverse).
- Generate Expanded Listing ↔ `list`.
- Save all open files on start of simulation; Automatically delete .raw files; RAM for Fast Access Conversion (relates to `fastaccess`); others cosmetic.

### 3.4 Save Defaults tab (LTspice Help: savedefaults)
Used when no `.save` is given: Save Device Currents; Save Subcircuit Node Voltages; Save Subcircuit Device Currents; Don't save Ib(), Ie(), Is(), Ig(); device voltages / internal device voltages (internal use). Default states UNCERTAIN.

### 3.5 Netlist Options tab (LTspice Help: netlistoptions)
Convert 'μ' to 'u'; Reverse comp. order; Default Devices (`.model D D` etc.); Default Libraries (`.lib standard.dio` etc.). Netlister-only.

### 3.6 Hacks (deprecated, LTspice Help: hacks, linductor.md)
Formerly two inductor checkboxes: zero default Rser (removed in 26.0.0, replaced by `thev_induc=1`) and a minimum damping for inductors without Rpar (still referenced by linductor.md). Oracle (oracle-answers.md OQ-A9): the damping is an implicit 1e-12/L S shunt in `.op`/`.tran`, absent in `.ac`, replaced by an explicit Rpar.

### 3.7 Environment variables / command line (LTspice Help: commandlineswitches)
- `-alt`, `-norm`: solver (overridable by netlist `.options solver`).
- `-ascii`: ASCII .raw files. `-b`: batch mode (`deck.cir` → `deck.raw`). `-FastAccess`: convert .raw.
- Env `CAPITAL_KILO`, `PASTE_OMEGA`: GUI/display only.
