# Behavior-relevant changelog notes (curated)

Sources:
- `LTspiceChangeLog.txt` (program changelog 24.0.0 .. 26.1.1), Windows bundle `re/extract/win_x64/APPDIR:./LTspiceChangeLog.txt` (Mac bundle copy stops at 26.0.2)
- `ChangeLog.txt` (Mac bundle, `drive_c/Program Files/ADI/LTspice/ChangeLog.txt`; mostly model-library changes, but contains LTspice XVII-era (2016-2021) program changes)

Only entries that affect netlist syntax, simulator semantics, or features a reimplementation must match are listed. Date format as in source.

## Netlist syntax / parser
| Version/date | Change | Spec impact |
|---|---|---|
| 24.1.0 (10/8/24) | "Always accept `3k4` notation as 3.4k (no longer optional)" | lexical: embedded-multiplier-as-decimal-point is always on |
| 24.1.0 | Enhanced netlist syntax checking | stricter than XVII; see 24.1.8/24.1.10 relaxations |
| 24.1.0 | Introduced string parameters (easy stepping of models and subcircuits) | `.param x="str"`; string params in model/subckt names |
| 24.1.0 | Allow device flags to be set to zero for ease of parameterization | e.g. `off=0`, flag-style instance params accept `=0/1` |
| 24.1.2 (2/1/25) | Re-enabled caret operator | `^` exists again in expressions (meaning context dependent; see expressions.md) |
| 24.1.2 | Duplicate .model cards accepted if identical | duplicate detection rule |
| 24.1.2 | Duplicate .func/.param/.subckt accepted if they come from the same location in the same file | duplicate detection rule (e.g. same file .lib'ed/.inc'ed twice) |
| 24.1.3 | Re-enabled expanded netlist functionality | |
| 24.1.5 (3/09/25) | Node names can be expressions again, officially supported | node names like `{expr}` ; see open-questions |
| 24.1.6 | table() can load numbers from external file | expressions.md |
| 24.1.6 | Enhanced .wave directive | dot-commands.md |
| 24.1.8 | Unknown .model parameters are silent warnings again instead of errors | model parser leniency |
| 24.1.10 | PWL files: auto fallback to `PWL SCOPEDATA=...` behavior if data non-monotonic (warning in log) | sources |
| 24.1.10 | SCOPEDATA file name can be a string parameter | |
| 24.1.10 | Behavioral expressions `V({param})` with string parameter node names | |
| 24.1.10 | Syntax errors inside unused subckt definitions in libraries are silently ignored if not instantiated | lazy subckt parse/validation |
| 24.1.10 | MOS model binning silently ignored if only one model | |
| 24.1.10 | Optional smoothed half-sine transition for PULSE sources | new PULSE option (param name: see elements.md) |
| 24.0.5 | Fixed controlled source POLY(n) with parameters | |
| XVII 02/19/17 | Legacy poly() syntax allows parameters in subcircuits | |
| XVII 10/14/19 | Unicode U+2212 accepted as minus sign | lexical |
| XVII 01/27/17 | Unicode and Microsoft OEM lower-case Greek mu both accepted as micro multiplier | lexical (`µ`/`μ` = u) |
| XVII 01/24/18 | Environment variables CAPITAL_KILO and PASTE_OMEGA implemented | lexical/GUI (exact semantics undocumented; see open questions) |
| XVII 09/11/19 | Ternary `?:` parsed in larger scope so subckt name-mangling colons aren't confused with ternary colon | expressions/hierarchy names use ':' |
| XVII 07/22/17 | Modified nested ternary evaluation; deeper nesting allowed | |
| XVII 07/17/18 | strtod replaced with 64-bit-accurate version | number parsing precision |
| XVII 02/05/19 | `.step` statements in .lib'ed files are ignored | dot-commands |
| XVII 05/24/19 | PULSE() with fewer than five required coefficients is an error (use PWL for steps) | sources |
| XVII 05/06-07/19 | Ambiguity of some PULSE() parameter configurations resolved; switched which interpretation is used | sources; open question |
| XVII 04/24/18 | SINE behavior with Ncycles corrected | sources |
| XVII 07/16/18 | B-sources find device currents for devices whose names start with the "wrong" letter; K statements work with inductor names not starting with L | name resolution |
| XVII 10/08/19 | `.text` user-defined strings supported | string params predecessor |
| XVII 01/06/17 | Revised case handling for letters other than A-Z | case-insensitivity for non-ASCII |
| XVII 08/10/17 | Unconnected pins of bused devices no longer share one floating node | netlister |

## Simulator semantics
| Version/date | Change | Spec impact |
|---|---|---|
| 24.0.0 | trtol default changed to 2 (was 1) | options.md |
| 24.1.0 | Default integration method changed to Trapezoidal (was modified trap) | analysis-semantics.md |
| 24.1.0 | `.savestate`/`.loadstate` added | dot-commands |
| 24.1.0 | `.option debugtran` adds log report of convergence challenges | options |
| 26.0.0 | loadstate/savestate/convreport can be part of .tran directive | .tran keywords |
| 26.0.0 | Inductors: default series resistance 1 mOhm indicated in GUI; `.options thev_induc=1` to use Rser=0 for all inductors (replaces Hacks setting) | elements/options; open question about exact semantics |
| 26.0.0 | Log warning for capacitors > 1kF regarding default parallel resistance | capacitors have a default parallel resistance (value undocumented) |
| 26.0.2 | Filename optional for .loadstate/.savestate; loadstate w/o filename and no default file -> start at t=0 with warning | |
| 26.0.2 | GUI warns if M suffix used for frequency/resistance, or F used for capacitance | M = milli, F = femto (not farad) |
| 24.1.9 | .MEAS results saved into an SQLite db file | |
| 24.0.6 | Fixed pseudo-transient OP with .tran startup | |
| XVII 04/11/19 | B-source function `smallsig()` returns 1 if .ac/.noise will follow the .op | expressions |
| XVII 06/13/19 | Reduced gmin added to ideal diodes | |
| XVII 07/06/18 | gfloat and gfarad limited by gmin | options |
| XVII 08/01/18 | gmin stepping conductance scales with global gmin | |
| XVII 04/14/17 | `.options referencenode=<node>`; `.option autognd=1` lets LTspice use another node than 0 as internal reference; output always referred to node 0 | options |
| XVII 05/26/17 | autognd cooperates with initial conditions | |
| XVII 04/13/17 | `.machine` no longer culled from hierarchical schematics | |
| XVII 12/11/17 | Command-line `-alt`/`-norm` select solver | |
| XVII 03/22/21 | Steady-state analysis start controllable by user | .tran steady |
| XVII 05/03/18 | VBIC terminal resistances down to 1 mOhm | models |
| XVII 05/06/19 | VDMOS temperature params Bex, VtoTc, Tksubthres1/2, Trs1/2, Trg1/2, Trd1/2, Trb1/2 | models |
| XVII 05/20/19 | Rpar supported for arbitrary nonlinear (flux) inductor | elements |
| XVII 07/03/18 | Corrected BJT Cjc/Cje temperature dependence | models |
| XVII 02/14/18 | Changed trap of Re going negative in bad BJT models | models |
| XVII 05/16/18 | First .step dimension reordered to be increasing | .step semantics |
| XVII 08/16/18 | Improved atanh() | expressions |
| XVII 09/18/19 | Fix transmission lines in pseudo-transient analysis | |
| XVII 05/25/17 | Circuit compiler optimizations (may eliminate circuit parts) | |
| XVII 07/06/18 | Initial topology check: errors for dangling nodes / current cutsets | topology checks |
| XVII 06/22/22 | Straight-line interpolation on log-scale plots | GUI |
