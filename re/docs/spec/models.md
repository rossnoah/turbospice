# LTspice 26.1.1 Device Models (.MODEL) Specification

Status: behavioural facts about LTspice 26.1.1 (model types, parameter names, defaults, units, selection rules), gathered from LTspice's documentation and changelog (`re/docs/spec/changelog-notes.md`) and checked against the oracle where noted. The `Sources:` lines cite where each fact was found; no text is reproduced from them. Findings marked "(observed in bundled library)" come from read-only scans of the model libraries and example schematics shipped in `re/extract/` (`lib/lib/cmp/standard.*`, `lib/lib/sub/**`, `examples/**`); they show what LTspice's own libraries rely on, not what the documentation promises.

Conventions in this document:

- Parameter names, aliases, units, default values and the device/level each belongs to are interoperability facts. They are recorded as LTspice documents them (documented unit or default errors are kept and flagged after the table and in the JSON fragment with `"uncertain": true`), and checked against LTspice by black-box runs where noted (see `answers.md`). The descriptions are our own, written from the SPICE literature (Berkeley SPICE3 manual, Gummel-Poon, VBIC, BSIM, EKV, Statz, Parker-Skellern, Hefner, Massobrio and Antognetti).
- `UNCERTAIN:` marks anything that is undocumented, contradictory, or inferred. Each one needs an empirical test against LTspice 26.1.1.
- "Infin." means the parameter is effectively infinite or disabled. `1/Gmin` means the reciprocal of the `gmin` option, which defaults to 1e-12, so 1e12 ohms. UNCERTAIN: whether this tracks a user-set `.options gmin` or always uses the default.
- Parameter names are case-insensitive. Netlist text is Unicode case-folded (generalstructureandconventions.md).

Machine-readable companion: `re/docs/spec/_fragments/models.json`.

---

## 1. `.MODEL` card syntax

Sources: LTspice Help: model--defineaspicemodel, LTspice Help: mmosfet (Model Binning), LTspice Help: generalstructureandconventions, LTspice Help: circuitelements, LTspice Help: options--setsimulatoroptions, LTspice Help: param--user-definedparameters, LTspice Help: netlistoptions, LTspice Help: step--parametersweeps, spec/changelog-notes.md, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE.

### 1.1 Basic form

```spice
.model <modname>|<string expression> <type>[(<parameter list>)]
```

- `<modname>` is a plain name. Alternatively, `<string expression>` is a `{...}` expression that evaluates to a string (string parameters were introduced in 24.1.0). Instances can also name their model with a string expression, for example `D1 N1 N2 {diode}` with `.param diode = select(n, "1N4148", "1N4007", "1N914")`.
- `<type>` is one of the type keywords in section 2.
- The parentheses are written as optional (`[(...)]`) in the syntax line. Bundled libraries use all of these forms (observed in bundled library):
  - `.model X D(Is=1e-10)`: parentheses directly after the type.
  - `.model BS170 NMOS (Level=3 ...)` and `.MODEL ESDO SW (Ron=50 ...)`: whitespace before `(`.
  - `.MODEL DN1 D   IS=1P KF=5.00N AF=1` and `.MODEL REXP RES TCE= 4.74559`: no parentheses at all.
  - `.model POX PMOS (LEVEL=2,KP=4.00E-05,VTO=-0.7,...)`: commas as separators.
  - `IS =14.0E-18` and `TCE= 4.7`: whitespace around `=`.
  - `.model DX D(Is=0 Cjo={Cjo} m={m} ...)`: parameter values given as `{expr}` brace expressions.
  - `.model D D` and `.model NJ NJF`: a bare type with no parameters, so every default applies.
- Continuation: a line that begins with `+` continues the previous line (the `+` is removed). Model cards often span many `+` lines.
- Comments: `*` at the start of a line, and `;` starts an end-of-line comment. Bundled example: `.model BS170 NMOS (Level=3 W=200u L=1u Tox=0.05u  ; dimensions`, where the rest of the card continues on `+` lines.
- Flag parameters: some model parameters are bare keywords with no `=value`, for example `pchan`, `nchan`, `oneway` (VDMOS and level-2 SW), and the LTRA flags `NoStepLimit`, `NoControl`, `LinInterp`, `MixedInterp`, `TruncNr`, `TruncDontCut`. Instance flags may also take a value; 0.5 or more means on (circuitelements.md). From 24.1.0 a flag may be given the value zero, so it can be driven by a parameter. UNCERTAIN: whether `pchan=1`, `oneway=0` and similar forms are also accepted inside `.model` cards.
- `Noiseless` appears as a flag on `D` and `SW` cards in bundled libraries (1181+87 occurrences, for example `.MODEL ESDO SW (Ron=50 ... Noiseless)`) (observed in bundled library). The help pages do not document it. UNCERTAIN: it presumably removes the device's noise contribution in `.noise`.
- Numeric values use the normal number lexer: engineering suffixes, `M` = milli, `Meg` = 1e6, ignored trailing letters, and `3k4` notation (generalstructureandconventions.md).

### 1.2 AKO (A Kind Of) derived models

```spice
.model <modname>|<string expression> ako: <modname>|<string expression> [<type>] [(<parameter list>)]
```

- Example: `.model SLOW ako:NORMAL D(tt=10n)`. SLOW is identical to NORMAL except for `tt`.
- The type is optional. If it is given, it must match the source model's type.
- The spelling `ako:` has a colon. The help shows both `ako: <modname>` (with a space) and `ako:NORMAL` (no space), so both spacings must be accepted. Upper case `AKO:P1 PNP   IS =...` without parentheses also appears in bundled libraries (observed in bundled library).
- Binning rule (mmosfet.md): AKO cannot alias an entire binned set. `.MODEL H1 ako:N1 nmos` is an error when `N1` names only a set of `N1.*` bin models. AKO of one bin member (`.MODEL Psi2 ako:N1.1 nmos`) is allowed.
- UNCERTAIN: whether AKO chains (AKO of an AKO), forward references (the source defined later in the file), and cross-scope references (subcircuit-local models) are allowed.

### 1.3 Duplicate model names

- Two models may share a name if their types differ; the documentation discourages it (model--defineaspicemodel.md).
- `.options allow_ambiguous_models` (default false): normally, a model that is referenced and defined more than once is an error. With this option the error becomes a warning and the run continues. UNCERTAIN: which definition wins when the option is set (first or last).
- 24.1.2 changelog: identical duplicate `.model` cards are accepted. Byte-identical or semantically identical? UNCERTAIN. Example: the same library `.lib`-included twice.
- The error is raised only for a model that is in use. Unused duplicates are presumably tolerated. UNCERTAIN.
- UNCERTAIN: how a same-name, different-type pair resolves. Is the instance letter used to choose (D chooses type D, Q chooses NPN/PNP, M chooses NMOS/PMOS/VDMOS)?

### 1.4 Unknown parameters

- 24.1.8 changelog: unknown `.model` parameters went back to being silent warnings rather than errors. Unknown parameter names are ignored, with at most a warning in the log. This matters because bundled libraries use many undocumented names (section 13).
- UNCERTAIN: whether a parameter that belongs to a different level of the same type (for example a level-3-only MOS parameter on a level-1 card) is treated as unknown or silently accepted.

### 1.5 Default models emitted by the netlister

- With the schematic option "Default Devices" enabled, the netlister adds a default model statement such as `.model D D`, so the simulator does not complain that a default model is being used. It does the same for bipolar, MOSFET and JFET transistors (netlistoptions.md). This implies:
  - an instance that references a model named after its type keyword (for example a diode whose value is `D`) gets that default model, and
  - an undefined model probably causes a message or error. UNCERTAIN: is a missing model an error, or a warning that falls back to defaults? The emitted names are presumably `.model NPN NPN`, `.model PNP PNP`, `.model NMOS NMOS`, `.model PMOS PMOS`, `.model NJF NJF`, `.model PJF PJF`.
- "Default Libraries" adds `.lib` lines for `standard.dio`/`.bjt`/`.mos`/`.jft` (and `user.*` files) to the netlist.

### 1.6 Stepping model parameters

`.step <TYPE> <modname>(<param>) ...`, for example `.step NPN 2N2222(VAF) 50 100 25`. The type keyword is required (step--parametersweeps.md).

### 1.7 Model binning (MOSFET)

Source: LTspice Help: mmosfet, section "Model Binning"; changelog 24.1.10.

- Binning is documented for every MOSFET model, VDMOS included (its table has Lmin/Lmax/Wmin/Wmax).
- A binned set is a group of `.model` definitions named `basename.id`. `id` is arbitrary and must be unique within the set.
- When an instance references `basename`, LTspice searches all models whose name is `basename.<something>`, in netlist order. It picks the first one whose `Lmin`, `Lmax`, `Wmin` and `Wmax` are compatible with the instance's L and W.
- Naming the full name (`N1.1`) suppresses the search. That model is used even if L/W are out of range.
- If no bin matches, it is an error.
- Bin parameters: `Lmin`, `Lmax`, `Wmin`, `Wmax` (meters, default 0).
- UNCERTAIN:
  - Whether the bounds are inclusive (`Lmin <= L <= Lmax`?) or half-open. The doc example has bins [1u,4u] and [4u,40u], and L=4.001u selects the second bin, so that example does not settle the boundary.
  - Whether a bound of 0 means "unbounded".
  - Which L/W are compared: drawn values, or values after the `defl`/`defw` defaults are applied.
- 24.1.10 changelog: binning is skipped without complaint when only one model is present. UNCERTAIN: probably, when a set has only one `basename.id` member, that member is used without range checking (no out-of-range error).
- Our illustration of the documented rules (the documentation's own example has the same structure). `Ψ2` versus `ψ2` exercises Unicode case folding.

```spice
.MODEL N1.1 NMOS LEVEL=1 LMIN=1u LMAX=4u WMIN=1u WMAX=4u
.MODEL N1.3 NMOS LEVEL=1 LMIN=4u LMAX=40u WMIN=1u WMAX=4u
.MODEL N1.2 NMOS LEVEL=1 LMIN=4u LMAX=40u WMIN=1u WMAX=4u
.MODEL Ψ2 ako:N1.1 nmos
M1 Nd Ng Ns Nb N1 l=1u w=2u      ; bin search picks N1.1
M2 Nd Ng Ns Nb N1 l=4.001u w=2u  ; N1.3 and N1.2 both fit; N1.3 wins by netlist order
M3 Nd Ng Ns Nb ψ2 l=1n w=2u      ; documented as an error: L outside the range of Ψ2 (inherited from N1.1)
M4 Nd Ng Ns Nb N1.1 l=1n w=2u    ; full name: no range check, N1.1 used
.MODEL H1 ako:N1 nmos            ; documented as an error: AKO of a whole bin set
```

UNCERTAIN: M3 and M4 conflict. A model referenced by its full name skips the range check (M4), yet an AKO copy of `N1.1` referenced by its own full name (`Ψ2`) is range-checked and errors (M3). Possibly an AKO-derived model keeps its bin limits and is always range-checked. Possibly `Ψ2` becomes an alias that joins the `N1` set. Needs a test.

### 1.8 Temperature conventions common to all models

- `TNOM` (parameter measurement temperature, degrees C) can be set on the model card. Otherwise it defaults to `.options tnom` (27 C).
- Instance temperature comes from the instance `temp=` parameter. Otherwise it comes from `.options temp` (27 C) or `.temp`/`.step temp`.
- MOSFET exception (mmosfet.md): instance `temp=` is documented for levels 1, 2, 3 and 6 only, and not for the BSIM levels 4, 5 and 8. UNCERTAIN: what happens with levels 9, 12, 14 and 73, and whether `temp=` on those instances is ignored or is an error.
- UNCERTAIN: `T_ABS` (PSpice absolute-temperature model parameter) appears on `D` and `RES` cards in bundled libraries (observed in bundled library). Its support is undocumented.

### 1.9 Device-rating annotation parameters

Diode, BJT, JFET and VDMOS cards accept annotation-only parameters such as `Vpk`, `Ipk`, `Iave`, `Irms`, `diss`, `Vceo`, `Icrating`, `Vds`, `Ron`, `Qg` and `mfg`. The schematic GUI displays them; they have no effect on the simulation. `mfg` takes a bare word value (`mfg=OnSemi`, `mfg=Linear_Systems`). Diode cards in `standard.dio` also carry `type=Silicon|Schottky|Zener|LED|FastRecovery|TVS|varactor` (observed in bundled library, about 1080 uses; undocumented, presumably a GUI category). UNCERTAIN: the lexical rule for these non-numeric values (bare identifiers versus strings).

Conflict: the VDMOS annotation parameter `Ron` (nominal on-resistance, annotation only) has the same name as the ideal-diode and switch parameter `Ron` (electrical). The parameter namespace is per model type.

---

## 2. Model type keywords

Sources: LTspice Help: model--defineaspicemodel (authoritative list), device pages, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE (same list).

### 2.1 Documented `.model` types

| Type | Element letter | Device | Help page |
|---|---|---|---|
| SW | S | Voltage-controlled switch | svoltagecontrolledswitch.md |
| CSW | W | Current-controlled switch | wcurrentcontrolledswitch.md |
| URC | U | Uniform distributed RC line | uuniformrc-line.md |
| LTRA | O | Lossy transmission line | olossytransmissionline.md |
| D | D | Diode | ddiode.md |
| NPN | Q | NPN bipolar transistor | qbipolartransistor.md |
| PNP | Q | PNP bipolar transistor | qbipolartransistor.md |
| NJF | J | N-channel JFET | jjfet.md |
| PJF | J | P-channel JFET | jjfet.md |
| NMOS | M | N-channel MOSFET (monolithic) | mmosfet.md |
| PMOS | M | P-channel MOSFET (monolithic) | mmosfet.md |
| NMF | Z | N-channel MESFET | zmesfetandigbt.md |
| PMF | Z | P-channel MESFET | zmesfetandigbt.md |
| NIGBT | Z | N-channel IGBT | zmesfetandigbt.md |
| PIGBT | Z | P-channel IGBT | zmesfetandigbt.md |
| VDMOS | M | Vertical double-diffused power MOSFET (N or P via `nchan`/`pchan` flag) | mmosfet.md |

The `Z` prefix is shared by MESFET and IGBT. The model type decides which device is built (zmesfetandigbt.md). The `M` prefix is shared by monolithic MOSFETs (4 nodes) and VDMOS (3 nodes). Again the model type decides. UNCERTAIN: how the parser decides the node count of an `M` line before it resolves the model. It is probably the token count after resolving the model name, as with the optional BJT substrate node.

### 2.2 Types that are not documented as `.model` types (flagged)

| Keyword | Status | Evidence |
|---|---|---|
| LPNP | UNCERTAIN: probably a lateral-PNP synonym for PNP with substrate geometry set to lateral. | The BJT `subs` parameter (1 vertical, 2 lateral) is documented as applying only when LPNP is not used. Used as `.model PN LPNP(BF=25 Cje=.3p Cjc=1.5p Rb=250)` in examples/Educational/LM308.asc (observed in bundled library, 4 uses). |
| VSWITCH | UNCERTAIN: PSpice voltage switch (`Von`, `Voff`, `Ron`, `Roff`). Not in help. | 15 uses in bundled `sub/*.lib`, for example `.MODEL SIN VSWITCH(RON=1k ROFF=1E11 VON=0.8 VOFF=0.2)` (observed in bundled library). Consistent with modelcompatibility.md, which says PSpice semiconductor and behavioural models run in LTspice. ISWITCH was not observed. |
| RES | UNCERTAIN: PSpice-style resistor model. Instance syntax `R17 0 62A REXP 1.09904` (model name before value). | 64 uses, for example `.MODEL REXP RES TCE= 4.74559`, with params `TCE` and `T_ABS` (observed in bundled library). The R help page documents no model form. |
| R | UNCERTAIN: SPICE3-style resistor model. | 1 use: `.model T R(R=1K tc1=0.003331667499583541)` in sub/ADR.lib (observed in bundled library). |
| CAP / C, IND / L | UNCERTAIN: no capacitor or inductor `.model` types are documented. ccapacitor.md ties the instance `temp` to tempcos in a matching `.model` statement, which implies some capacitor model form with tempcos exists. Not observed in bundled text libraries. `standard.cap`/`.ind`/`.res`/`.bead` are binary GUI part databases, not `.model` text. |
| CORE | Not a model type in LTspice docs. The Chan hysteretic core is specified with instance parameters on the `L` element (section 11). PSpice `CORE` models are not documented. |
| TLINE | Not a model type. TLINE is the symbol name of the lossless `T` element, which takes instance parameters `Zo=` and `Td=` and no model card (tlosslesstransmissionline.md). |
| Digital / A-device | No `.model` type. The A-device `<model>` field names a built-in device (INV, BUF, AND, OR, XOR, SCHMITT, SCHMTBUF, SCHMTINV, DFLOP, VARISTOR, MODULATE, OTA, ...), configured by instance parameters (section 12). |
| ISWITCH, DINPUT/DOUTPUT, UIO, GASFET, TRN, UADC/UDAC, etc. (PSpice/other) | Not documented. Treat as unknown. UNCERTAIN: error or ignore? |

---

## 3. Diode (`D`)

Source: LTspice Help: ddiode. Secondary: LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE (subset; consistent).

Instance: `Dnnn anode cathode <model>|<string expression> [area] [off] [m=<val>] [n=<val>] [temp=<value>]`. `m` sets the number of parallel devices and `n` the number of series devices. `area` gives equivalent parallel devices (Berkeley model).

There are two diode models, and the choice is made by which parameters are present, not by `LEVEL`:

- Idealized piecewise-linear diode: selected when the card sets any of Ron, Roff, Vfwd, Vrev or Rrev.
- Otherwise the extended Berkeley SPICE junction diode is used.

UNCERTAIN: `level=1` appears on 17 `D` cards in Contrib/Wolfspeed libraries, together with Berkeley parameters (observed in bundled library). Diode `LEVEL` is undocumented. Presumably level 1 is the Berkeley model and the parameter is otherwise ignored. Also untested: a card that mixes ideal-trigger parameters (Ron...) with Berkeley parameters (Is...). Bundled libraries do this a lot (`ron` 2793 uses, `is` 2237 uses), for example with `Ilimit`/`Epsilon`.

### 3.1 Idealized (region-wise linear) diode

Three linear regions: on, off and reverse breakdown. Forward conduction and reverse breakdown can be made nonlinear with a current limit (`Ilimit`, `Revilimit`), using `tanh()` to fit the forward slope to the limit current. `Epsilon` and `Revepsilon` set the width of quadratic transition regions, fitted so that I-V stays continuous in value and slope. `Epsilon` covers the off-to-forward transition and `Revepsilon` the off-to-reverse-breakdown transition.

| Name | Description | Units | Default |
| --- | --- | --- | --- |
| Ron | On-state (forward) resistance | mΩ | 1.0 |
| Roff | Off-state resistance | Ω | 1/Gmin |
| Vfwd | Forward voltage at which conduction begins | V | 0.0 |
| Vrev | Reverse voltage at which breakdown conduction begins (positive) | V | Infin. |
| Rrev | Resistance in reverse breakdown | Ω | Ron |
| Ilimit | Asymptotic forward current (tanh limiting) | A | Infin. |
| Revilimit | Asymptotic reverse breakdown current (tanh limiting) | A | Infin. |
| Epsilon | Voltage span of the smoothed off-to-forward knee | V | 0.0 |
| Revepsilon | Voltage span of the smoothed off-to-breakdown knee | V | 0.0 |

Flags:
- UNCERTAIN: `Ron` is listed with unit "mΩ" and default 1.0. The default may be 1 ohm or 1 milliohm. The assistant reference repeats "(mOhm) 1.0". The value is presumably in ohms (`Ron=.1` in the example) with a 1 ohm default. Test this.
- `Roff` default 1/Gmin. Changelog XVII 06/13/19 mentions a reduced gmin for ideal diodes. UNCERTAIN: what that reduction is.
- UNCERTAIN: whether Berkeley-model capacitance and noise parameters (`Cjo`, `Tt`, `Kf`) apply to the ideal diode. Observed bundled cards combine `Ron/Roff/Vfwd/Epsilon` with `Cjo`, `M`, `Vj`.

### 3.2 Berkeley SPICE diode (extended)

The Berkeley SPICE junction diode, extended with a more detailed breakdown characteristic and a recombination current. It adds high-injection `Ikf`, sidewall junction parameters, and a soft reverse recovery parameter `Vp` (K.J. Teng and S. Pan, Electronics Letters, 15 Feb 1996, Vol 32 No 4: a dQ/dt damping term on diode charge).

| Name | Description | Units | Default | Example |
| --- | --- | --- | --- | --- |
| Is | Saturation current (area-scaled) | A | 1e-14 | 1e-7 |
| Rs | Series resistance | Ω | 0.0 | 10. |
| N | Emission coefficient (ideality factor) | - | 1.0 | 1.0 |
| Tt | Transit time (diffusion charge per unit current) | sec | 0.0 | 2n |
| Cjo | Zero-bias junction capacitance | F | 0.0 | 2p |
| Vj | Junction built-in potential | V | 1.0 | 0.6 |
| M | Junction grading exponent | - | 0.5 | 0.5 |
| Eg | Bandgap energy for Is temperature scaling | eV | 1.11 | 1.11 Si  0.69 Sbd  0.67 Ge |
| Xti | Is temperature exponent | - | 3.0 | 3.0 jn  2.0 Sbd |
| Kf | 1/f noise coefficient | - | 0.0 |  |
| Af | 1/f noise current exponent | 1. | 1.0 |  |
| Fc | Forward-bias point, as a fraction of Vj, beyond which depletion capacitance is linearized | - | 0.5 |  |
| BV | Reverse breakdown voltage (positive) | V | Infin. | 40. |
| nbv | Emission coefficient of the breakdown current | - | 1.0 | 2.0 |
| Ibv | Reverse current at V = -BV | A | 1e-10 |  |
| Ibvl | Knee current of the low-level breakdown component | A | 0.0 |  |
| nbvl | Emission coefficient of the low-level breakdown component | - | 1.0 |  |
| Tnom | Temperature at which the parameters were extracted | °C | 27 | 50 |
| Isr | Saturation current of the recombination (space-charge) component | A | 0.0 |  |
| Nr | Emission coefficient of the recombination component | - | 2.0 |  |
| Ikf | Knee current for high-injection roll-off | A | Infin. |  |
| Tikf | First-order temperature coefficient of Ikf | /°C | 0.0 |  |
| Trs1 | First-order temperature coefficient of Rs | /°C | 0.0 |  |
| Trs2 | Second-order temperature coefficient of Rs | /°C2 | 0.0 |  |
| Tbv1 | First-order temperature coefficient of BV | /°C | 0.0 |  |
| Tbv2 | Second-order temperature coefficient of BV | /°C2 | 0.0 |  |
| Perim | Junction perimeter used for the sidewall terms | m | 0.0 |  |
| Isw | Saturation current of the sidewall junction | A | 0.0 |  |
| ns | Emission coefficient of the sidewall junction | - | 1.0 |  |
| Rsw | Series resistance of the sidewall path | Ω | 0.0 |  |
| Cjsw | Zero-bias capacitance of the sidewall junction | F | 0.0 |  |
| Vjsw | Built-in potential of the sidewall junction | V | Vj |  |
| mjsw | Grading exponent of the sidewall junction | - | 0.33 |  |
| Fcs | Forward-bias linearization fraction for the sidewall capacitance | - | Fc |  |
| Vp | Damping of stored-charge removal for soft reverse recovery | - | 0.0 | 0.65 |

Flags:
- UNCERTAIN: `Af` lists its unit as "1." (doc typo). It is unitless.
- `Vjsw` defaults to `Vj`, `Fcs` defaults to `Fc`, and `Rrev` (ideal model) defaults to `Ron`. Defaults that reference other parameters must be resolved after parsing.
- Temperature parameters: `Tnom`, `Eg`, `Xti`, `Tikf`, `Trs1`, `Trs2`, `Tbv1`, `Tbv2`.
- Noise parameters: `Kf`, `Af` (flicker). Shot and thermal noise are implicit.
- UNCERTAIN: `Cj0` (zero) is used as an alias of `Cjo` on 31 bundled cards (observed in bundled library). Undocumented.
- UNCERTAIN: no `Rsw`/`Isw` scaling rule with `Perim` is documented (the instance has no perimeter parameter, so model `Perim` is the only perimeter source).

### 3.3 Diode rating annotations (no electrical effect)

| Name | Description | Units |
| --- | --- | --- |
| Vpk | Rated peak voltage (annotation) | V |
| Ipk | Rated peak current (annotation) | A |
| Iave | Rated average current (annotation) | A |
| Irms | Rated RMS current (annotation) | A |
| diss | Rated power dissipation (annotation) | W |

---

## 4. Bipolar transistor (`NPN`, `PNP`; also `LPNP`?)

Source: LTspice Help: qbipolartransistor. Secondary: LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE. Changelog XVII 07/03/18 (corrected Cjc/Cje tempco), 02/14/18 (Re going negative trap), 05/03/18 (VBIC terminal resistances down to 1 mOhm).

Instance: `Qxxx Collector Base Emitter [Substrate Node] <model>|<string expression> [area] [off] [temp=<T>]`. CircuitElements also lists `[IC=Vbe,Vce]`.

Levels (model parameter `Level`):

| Level | Model | Notes |
|---|---|---|
| 1 (default) | Modified Gummel-Poon. Adds quasi-saturation (Kull-Nagel style `Rco`/`Gamma`/`Qco`/`Vo`), substrate conductivity, and BE/BC breakdown. Simplifies to Ebers-Moll when parameters are omitted. | `Level=1` explicitly observed on 4 cards (observed in bundled library). UNCERTAIN: the doc never says "level 1" explicitly. The default is inferred. |
| 9 | VBIC 1.2, 4-terminal, without excess-phase network and without self-heating. Code from D. Warning (DAnalyse GmbH). | Level 4 is documented as a synonym for 9. UNCERTAIN: the VBIC table lists `rth`/`Cth`/`Td`, yet the prose says no self-heating and no excess phase. Are those parameters ignored? |
| 4 | Synonym for 9 (VBIC) | |
| 504 | MEXTRAM 504 (NXP/Philips) | Parameters per the MEXTRAM 504 definition (not enumerated in LTspice docs). UNCERTAIN: which 504.x sub-version, and whether the substrate node and self-heating node are supported. |

UNCERTAIN: any other level value (2, 3, ...) is undocumented. Error, or fall back to GP?

### 4.1 Modified Gummel-Poon parameters (level 1)

| Name | Description | Units | Default |
| --- | --- | --- | --- |
| Is | Transport saturation current (area-scaled) | A | 1e-16 |
| Ibc | B-C diode saturation current, when set apart from Is | A | Is |
| Ibe | B-E diode saturation current, when set apart from Is | A | Is |
| Bf | Peak forward current gain (ideal) | - | 100 |
| Nf | Forward-mode emission coefficient | - | 1. |
| Vaf | Forward Early voltage (base-width modulation by Vbc) | V | Infin. |
| Ikf | Forward knee current where beta starts to fall at high injection | A | Infin. |
| nk | Exponent of the high-current beta roll-off | - | .5 |
| Ise | Saturation current of the non-ideal B-E (leakage) component | A | 0. |
| Ne | Emission coefficient of the non-ideal B-E component | - | 1.5 |
| Br | Peak reverse current gain (ideal) | - | 1. |
| Nr | Reverse-mode emission coefficient | - | 1. |
| Var | Reverse Early voltage (base-width modulation by Vbe) | V | Infin. |
| Ikr | Reverse knee current where beta starts to fall at high injection | A | Infin. |
| Isc | Saturation current of the non-ideal B-C (leakage) component | A | 0 |
| Nc | Emission coefficient of the non-ideal B-C component | - | 2 |
| Rb | Base resistance at low current | Ω | 0 |
| Irb | Base current at which the base resistance is midway between Rb and Rbm | A | Infin. |
| Rbm | Base resistance limit at high current | Ω | Rb |
| Re | Emitter series resistance | Ω | 0. |
| Rc | Collector series resistance | Ω | 0. |
| Cje | Zero-bias B-E junction capacitance | F | 0. |
| Vje | B-E junction built-in potential | V | 0.75 |
| Mje | B-E junction grading exponent | - | 0.33 |
| Tf | Forward transit time at low bias | sec | 0. |
| Xtf | Strength of the bias dependence of Tf | - | 0. |
| Vtf | Vbc scale of the bias dependence of Tf | V | Infin. |
| Itf | Collector-current scale of the bias dependence of Tf | A | 0. |
| Ptf | Excess phase at the frequency 1/(2*pi*Tf) | ° | 0. |
| Cjc | Zero-bias B-C junction capacitance | F | 0. |
| Vjc | B-C junction built-in potential | V | 0.75 |
| Mjc | B-C junction grading exponent | - | 0.33 |
| Xcjc | Share of Cjc tied to the internal base node (the rest to the external base) | - | 1. |
| Xcjc2 | Share of Cjc placed between the internal base and the extrinsic collector | - | 0 |
| extsub | Position of the substrate-capacitance tap between intrinsic and extrinsic collector | - | 0 |
| Tr | Reverse transit time | sec | 0. |
| Cjs | Zero-bias substrate junction capacitance | F | 0. |
| Xcjs | Share of Cjs tied to the internal collector node (inside Rc) | F | 0. |
| Vjs | Built-in potential of the substrate junction | V | 0.75 |
| Mjs | Grading exponent of the substrate junction | - | 0. |
| Xtb | Temperature exponent of Bf and Br | - | 0. |
| Eg | Bandgap energy for Is temperature scaling | eV | 1.11 |
| Xti | Is temperature exponent | - | 3. |
| Kf | 1/f noise coefficient | - | 0. |
| Af | 1/f noise current exponent | - | 1. |
| Fc | Forward-bias linearization fraction for the depletion capacitances | - | 0.5 |
| subs | Substrate geometry: 1 vertical, 2 lateral (applies when the type is not LPNP) | - | NPN: 1  PNP: 2 |
| BVcbo | C-B breakdown voltage | - | Infin. |
| nBVcbo | Exponent of the C-B breakdown characteristic | - | 5 |
| BVbe | E-B breakdown voltage (positive) | V | Infin. |
| Ibvbe | Reverse B-E current at V = -BVbe | A | 1e-10 |
| nbvbe | Emission coefficient of the B-E breakdown current | - | 1. |
| Tnom | Temperature at which the parameters were extracted | °C | 27 |
| Cn | Quasi-saturation: temperature exponent of epi hole mobility | 2.42 NPN  2.2  PNP |
| D | Quasi-saturation: temperature exponent of epi carrier saturation velocity | .87 NPN  .52 PNP |
| Gamma | Quasi-saturation: epi doping factor |  | 1e-11 |
| Qco | Quasi-saturation: epi charge factor | Coul | 0. |
| Quasimod | Flag: make the quasi-saturation terms temperature dependent | - | (not set) |
| Rco | Quasi-saturation: epi region resistance | Ω | 0. |
| Vg | Quasi-saturation: bandgap voltage extrapolated to 0 K | V | 1.206 |
| Vo | Quasi-saturation: voltage at which epi carrier velocity saturates | V | 10. |
| Tre1 | First-order temperature coefficient of Re | 1/°C | 0. |
| Tre2 | Second-order temperature coefficient of Re | 1/°C2 | 0. |
| Trb1 | First-order temperature coefficient of Rb | 1/°C | 0. |
| Trb2 | Second-order temperature coefficient of Rb | 1/°C2 | 0. |
| Trc1 | First-order temperature coefficient of Rc | 1/°C | 0. |
| Trc2 | Second-order temperature coefficient of Rc | 1/°C2 | 0. |
| Trm1 | First-order temperature coefficient of Rbm (Trm spelling) | 1/°C | 0. |
| Trm2 | Second-order temperature coefficient of Rbm (Trm spelling) | 1/°C2 | 0. |
| Iss | Saturation current of the substrate junction | A | 0. |
| Ns | Emission coefficient of the substrate junction | - | 1. |
| Tvaf1 | First-order temperature coefficient of Vaf | 1/°C | 0. |
| Tvaf2 | Second-order temperature coefficient of Vaf | 1/°C2 | 0. |
| Tvar1 | First-order temperature coefficient of Var | 1/°C | 0. |
| Tvar2 | Second-order temperature coefficient of Var | 1/°C2 | 0. |
| Tikf1 | First-order temperature coefficient of Ikf | 1/°C | 0. |
| Tikf2 | Second-order temperature coefficient of Ikf | 1/°C2 | 0. |
| Trbm1 | First-order temperature coefficient of Rbm | 1/°C | 0. |
| Trbm2 | Second-order temperature coefficient of Rbm | 1/°C2 | 0. |
| Tbvcbo1 | First-order temperature coefficient of BVcbo | 1/°C | 0. |
| Tbvcbo2 | Second-order temperature coefficient of BVcbo | 1/°C2 | 0. |

Flags:
- UNCERTAIN: the `Cn` and `D` rows lack a Units cell in the source table. The values shown are defaults (NPN 2.42 / PNP 2.2, and NPN .87 / PNP .52): polarity-dependent defaults.
- UNCERTAIN: `subs` default depends on polarity (NPN 1 = vertical, PNP 2 = lateral). The documentation says `subs` applies when LPNP is not used, which suggests an `LPNP` type that forces lateral geometry.
- UNCERTAIN: `Xcjs` lists its unit as "F", but it is a fraction. `BVcbo` lists its unit as "-", but it is a voltage. The documented `Ptf` description writes 2π as "2*Ω".
- UNCERTAIN: `Trm1`/`Trm2` (documented as an "Rmb" tempco) and `Trbm1`/`Trbm2` (Rbm tempco) both exist. They may be aliases.
- `Ibc` and `Ibe` default to `Is`, and `Rbm` defaults to `Rb`.
- `Quasimod` is a flag with default "(not set)".
- Temperature parameters: `Tnom`, `Eg`, `Xti`, `Xtb`, `Cn`, `D`, `Vg`, `Quasimod`, `Tre1/2`, `Trb1/2`, `Trc1/2`, `Trm1/2`, `Tvaf1/2`, `Tvar1/2`, `Tikf1/2`, `Trbm1/2`, `Tbvcbo1/2`.
- Noise parameters: `Kf`, `Af`.
- PSpice aliases `VA` (= Vaf?) and `IK` (= Ikf?) appear on bundled cards: `VA` 28 uses, `IK` 3 uses, for example `.MODEL POUT PNP (BF=80,IS=2.8E-15,VA=130,IK=6E+00,...)` (observed in bundled library). UNCERTAIN: are they honored as aliases, or ignored as unknown?
- The nominal number of terminals is 3 or 4, with the substrate node optional. UNCERTAIN: how the parser tells a 4th node from the model name (presumably by checking whether the token resolves to a model).

### 4.2 BJT rating annotations

| Name | Description | Units |
| --- | --- | --- |
| Vceo | Rated C-E voltage with the base open (annotation) | V |
| Icrating | Rated collector current (annotation) | A |
| mfg | Manufacturer name (annotation) | - |

### 4.3 VBIC parameters (level 9 / 4)

Parameters follow VBIC 1.2. LTspice documents its implementation as the 4-terminal form, without the excess-phase network and without self-heating.

| Name | Description | Unit | Default |
| --- | --- | --- | --- |
| Tnom | Temperature at which the parameters were extracted | °C | 27. |
| Rcx | Extrinsic collector series resistance | Ω | 0.1 |
| Rci | Intrinsic (epi) collector resistance | Ω | 0.1 |
| Vo | Voltage scale of epi carrier velocity saturation | V | Infin. |
| gamm | Epi doping factor (quasi-saturation) |  | 0.0 |
| hrcf | High-current modulation factor of Rci |  | Infin. (UNCERTAIN: the oracle behaves as 1, see answers.md) |
| Rbx | Extrinsic base series resistance | Ω | 0.1 |
| Rbi | Intrinsic base resistance (modulated by base charge) | Ω | 0.1 |
| Re | Emitter series resistance | Ω | 0.1 |
| Rs | Substrate series resistance | Ω | 0.1 |
| Rbp | Base resistance of the parasitic PNP | Ω | 0.1 |
| Is | Forward transport saturation current | A | 1e-16 |
| nf | Forward-mode emission coefficient |  | 1. |
| nr | Reverse-mode emission coefficient |  | 1. |
| Fc | Forward-bias depletion capacitance limit, as a fraction of the built-in potential |  | 0.9 |
| Cbeo | Fixed B-E overlap capacitance | F | 0.0 |
| Cje | Zero-bias B-E junction capacitance | F | 0.0 |
| pe | B-E junction built-in potential | V | 0.75 |
| me | B-E junction grading exponent |  | 0.33 |
| Aje | Smoothing of the forward-bias B-E capacitance limit |  | -0.5 |
| Cbco | Fixed B-C overlap capacitance | F | 0. |
| Cjc | Zero-bias intrinsic B-C junction capacitance | F | 0. |
| Qco | Epi charge factor (quasi-saturation) | C | 0. |
| Cjep | Zero-bias extrinsic B-C junction capacitance | F | 0. |
| pc | B-C junction built-in potential | V | 0.75 |
| mc | B-C junction grading exponent |  | 0.33 |
| Ajc | Smoothing of the forward-bias B-C capacitance limit |  | -0.5 |
| Cjcp | Zero-bias substrate-collector junction capacitance | F | 0. |
| ps | Substrate-collector junction built-in potential | V | 0.75 |
| ms | Substrate-collector junction grading exponent |  | 0.33 |
| Ajs | Smoothing of the forward-bias S-C capacitance limit |  | -0.5 |
| Ibei | Saturation current of the ideal B-E base current | A | 1e-18 |
| wbe | Fraction of the ideal B-E base current taken from the intrinsic junction (the rest from the extrinsic one) |  | 1. |
| nei | Emission coefficient of the ideal B-E base current |  | 1. |
| Iben | Saturation current of the non-ideal B-E base current | A | 0. |
| nen | Emission coefficient of the non-ideal B-E base current |  | 2. |
| ibci | Saturation current of the ideal B-C base current | A | 1e-16 |
| Nci | Emission coefficient of the ideal B-C base current |  | 1. |
| ibcn | Saturation current of the non-ideal B-C base current | A | 0. |
| ncn | Emission coefficient of the non-ideal B-C base current |  | 1. |
| avc1 | B-C weak-avalanche coefficient (first) | 1/V | 0. |
| avc2 | B-C weak-avalanche coefficient (second) | 1/V | 0. |
| isp | Transport saturation current of the parasitic PNP | A | 0. |
| wsp | Fraction of the parasitic transport current driven by the intrinsic B-C voltage |  | 1. |
| nfp | Forward emission coefficient of the parasitic PNP |  | 1. |
| Ibeip | Parasitic PNP: saturation current of the ideal B-E base current | A | 0. |
| ibenp | Parasitic PNP: saturation current of the non-ideal B-E base current | A | 0. |
| ibcip | Parasitic PNP: saturation current of the ideal B-C base current | A | 0. |
| ncip | Parasitic PNP: emission coefficient of the ideal B-C base current |  | 1. |
| Ibcnp | Parasitic PNP: saturation current of the non-ideal B-C base current | A | 0. |
| ncnp | Parasitic PNP: emission coefficient of the non-ideal B-C base current |  | 2. |
| Vef | Forward Early voltage (base-width modulation by Vbc) |  | Infin. |
| Ver | Reverse Early voltage (base-width modulation by Vbe) |  | Infin. |
| Ikf | Forward high-injection knee current | A | Infin. |
| ikr | Reverse high-injection knee current | A | Infin. |
| Ikp | High-injection knee current of the parasitic PNP | A | Infin. |
| tf | Forward transit time at low bias | s | 0. |
| Qtf | Base-width-modulation dependence of tf |  | 0. |
| Xtf | Strength of the bias dependence of tf |  | 0. |
| Vtf | Vbc scale of the bias dependence of tf | V | Infin. |
| Itf | Current scale of the bias dependence of tf | A | Infin. |
| tr | Reverse transit time | sec | 0. |
| Td | Forward excess-phase delay | Sec | 0. |
| kfn | B-E 1/f noise coefficient |  | 0. |
| afn | B-E 1/f noise current exponent |  | 1. |
| bfn | B-E 1/f noise frequency exponent |  | 1.0 |
| Xre | Re temperature exponent |  | 0. |
| Xrbi | Rbi temperature exponent |  | 0. |
| Xrci | Rci temperature exponent |  | 0. |
| Xrs | Rs temperature exponent |  | 0. |
| Xvo | Vo temperature exponent |  | 0. |
| Ea | Activation energy for Is temperature scaling | V | 1.12 |
| Eaie | Activation energy for Ibei temperature scaling | V | 1.12 |
| Eaic | Activation energy for Ibci and Ibeip temperature scaling | V | 1.12 |
| Eais | Activation energy for Ibcip temperature scaling | V | 1.12 |
| Eane | Activation energy for Iben temperature scaling | V | 1.12 |
| Eanc | Activation energy for Ibcn and Ibenp temperature scaling | V | 1.12 |
| Eans | Activation energy for Ibcnp temperature scaling | V | 1.12 |
| Xis | Is temperature exponent |  | 3. |
| Xii | Temperature exponent of the ideal base saturation currents (Ibei, Ibci, Ibeip, Ibcip) |  | 3. |
| Xin | Temperature exponent of the non-ideal base saturation currents (Iben, Ibcn, Ibenp, Ibcnp) |  | 3. |
| Tnf | Temperature coefficient of nf |  | 0. |
| Tavc | Temperature coefficient of avc2 |  | 0. |
| rth | Thermal resistance for self-heating | K/W | 0. |
| Cth | Thermal capacitance for self-heating | Ws/K | 0. |
| Vrt | Reach-through voltage of the intrinsic B-C depletion region | V | 0. |
| Art | Smoothing of the reach-through transition |  | 0.1 |
| Ccso | Fixed collector-substrate capacitance | F | 0. |
| qbm | Selects the SGP-style normalized base charge (qb) formulation |  | 0. |
| nkf | Exponent of the high-current beta roll-off |  | 0.5 |
| Xikf | Ikf temperature exponent |  | 0. |
| Xrcx | Rcx temperature exponent |  | 0. |
| Xrbx | Rbx temperature exponent |  | 0. |
| Xrbp | Rbp temperature exponent |  | 0. |
| Isrr | Ratio of reverse to forward transport saturation current |  | 1. |
| Xisr | Temperature exponent of the reverse saturation current |  | 0. |
| dear | Activation-energy offset for the reverse saturation current |  | 0. |
| Eap | Activation energy for Isp temperature scaling |  | 1.12 |
| Vbbe | B-E breakdown voltage (positive) | V | 0. |
| nbbe | Emission coefficient of the B-E breakdown current |  | 1. |
| Ibbe | Current scale of the B-E breakdown characteristic |  | 1e-06 |
| Tvbbe1 | First-order temperature coefficient of Vbbe |  | 0. |
| Tvbbe2 | Second-order temperature coefficient of Vbbe |  | 0. |
| Tnbbe | Linear temperature coefficient of nbbe |  | 0. |
| ebbe | Precomputed exp(-Vbbe/(nbbe*Vt)) |  | 0. |
| dtemp | Device temperature offset from the circuit temperature | ° | 0. |
| Vers | Model revision |  | 1.2 |
| Vref | Reference revision |  | 0. |

Flags:
- Several VBIC rows lack units or carry odd ones in the source: `Ibbe` has no unit; `Vef`/`Ver` have no unit (they are V); `Ea*` are listed in V (eV); the documentation calls `Eap` an excitation energy (it is an activation energy).
- `Fc` defaults to 0.9 here, versus 0.5 in GP.
- Resistances default to 0.1 ohm. The changelog says VBIC terminal resistances may go as low as 1 mOhm, which implies a lower clamp of 1 mOhm. UNCERTAIN: is it a clamp (values below 1m raised to 1m)?
- `Vers` is 1.2 and `Vref` is 0: revision selectors. UNCERTAIN: their effect.
- `dtemp` is a local temperature offset.
- Noise parameters: `kfn`, `afn`, `bfn`.
- Temperature parameters: `Tnom`, `X*`, `Ea*`, `Tnf`, `Tavc`, `Tvbbe1/2`, `Tnbbe`, `dtemp`.

---

## 5. JFET (`NJF`, `PJF`)

Source: LTspice Help: jjfet. Secondary: LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE.

Instance: `Jxxx D G S <model>|<string expression> [area] [off] [temp=T]`. CircuitElements adds `[IC=<Vds,Vgs>]`.

Model: Shichman-Hodges, extended with gate junction recombination current and impact ionization, plus the Parker-Skellern fitting parameter `B` (IEEE Trans CAD vol 9 no 5, 1990). Gate junction capacitances vary as the -1/2 power. The table includes a grading coefficient `m`, so they actually vary as -m. No levels are documented.

| Name | Description | Units | Default | Example |
| --- | --- | --- | --- | --- |
| Vto | Pinch-off (threshold) voltage | V | -2.0 | -2.0 |
| Beta | Transconductance coefficient (area-scaled) | A/V2 | 1e-4 | 1e-3 |
| Lambda | Output-conductance (channel-length modulation) coefficient | 1/V | 0.0 | 1e-4 |
| Rd | Drain series resistance | Ω | 0.0 | 100 |
| Rs | Source series resistance | Ω | 0.0 | 100 |
| Cgs | Zero-bias gate-source junction capacitance | F | 0.0 | 5p |
| Cgd | Zero-bias gate-drain junction capacitance | F | 0.0 | 1p |
| Pb | Gate junction built-in potential | V | 1.0 | 0.6 |
| m | Gate junction grading exponent | - | 0.5 | 0.8 |
| Is | Gate diode saturation current | A | 1e-14 | 1e-14 |
| B | Parker-Skellern doping-tail parameter (shape of the square-law region) | - | 1.0 | 1.1 |
| KF | 1/f noise coefficient | - | 0.0 |  |
| Nlev | Selects the channel noise formulation | - | 0.0 | 3.0 |
| Gdsnoi | Channel shot-noise factor, used when Nlev=3 | - | 1.0 | 2.0 |
| AF | 1/f noise current exponent | - | 1.0 |  |
| Fc | Forward-bias linearization fraction for the gate capacitances | - | 0.5 |  |
| Tnom | Temperature at which the parameters were extracted | °C | 27 | 50 |
| BetaTce | Exponential temperature coefficient of Beta | %/°C | 0.0 |  |
| VtoTc | Linear temperature coefficient of Vto | V/°C | 0.0 |  |
| N | Gate diode emission coefficient | - | 1.0 |  |
| Isr | Saturation current of the gate recombination component | A | 0.0 |  |
| Nr | Emission coefficient of the gate recombination component | - | 2.0 |  |
| alpha | Impact-ionization coefficient | 1/V | 0.0 |  |
| Vk | Impact-ionization knee voltage | V | 0.0 |  |
| Xti | Is temperature exponent | - | 3.0 |  |
| mfg | Manufacturer name (annotation) | - | 3.0 | ACME Semi Ltd. |

Flags:
- UNCERTAIN: the `mfg` default "3.0" is a doc copy error. It is an annotation string.
- Noise parameters: `KF`, `AF`, `Nlev` (noise equation selector, 0 default, 3 uses `Gdsnoi`), `Gdsnoi`. UNCERTAIN: the meaning of the `Nlev` values 0-3. They presumably follow HSPICE NLEV conventions.
- Temperature parameters: `Tnom`, `BetaTce` (%/C, exponential), `VtoTc` (V/C), `Xti`.
- UNCERTAIN: `Mj` (alias of `m`?) appears on 21 bundled NJF cards (observed in bundled library). `Vtotc`/`Betatce` casing varies.

---

## 6. MOSFET (`NMOS`, `PMOS`, `VDMOS`)

Sources: LTspice Help: mmosfet, LTspice Help: mosfetmodels, LTspice Help: options--setsimulatoroptions (defl/defw/defad/defas). Secondary: LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE (same level table), LTspice assistant reference: DEVICE-MODELS-GUIDE (its claim that all levels 1-73 exist is loose wording).

Monolithic instance:
`Mxxx Nd Ng Ns Nb <model>|<string expression> [m=<value>] [L=<len>] [W=<width>] [AD=<area>] [AS=<area>] [PD=<perim>] [PS=<perim>] [NRD=<value>] [NRS=<value>] [off] [IC=<Vds, Vgs, Vbs>] [temp=<T>]`

VDMOS instance (3 nodes):
`Mxxx Nd Ng Ns <model>|<string expression> [L=<len>] [W=<width>] [M=<area>] [m=<value>] [off] [IC=<Vds, Vgs, Vbs>] [temp=<T>]`

UNCERTAIN: VDMOS lists both `M=<area>` and `m=<value>`. With case-insensitive names these collide. The text gives no rule for telling them apart.

Instance defaults: L and W default to `.options defl` and `defw` (100 um). AD and AS default to `defad` and `defas` (0). PD and PS default to 0. NRD and NRS default to 1 according to the prose (the table says 0; see flags).

### 6.1 Levels (NMOS/PMOS)

`LEVEL` selects the model; the default is 1.

| Level | Model |
| --- | --- |
| 1 | Shichman-Hodges |
| 2 | MOS2. Ref: Vladimirescu and Liu, ERL Memo M80/7, UC Berkeley, 1980 |
| 3 | MOS3, semi-empirical. Ref: as level 2 |
| 4 | BSIM1. Ref: Sheu, Scharfetter and Ko, ERL Memo M85/42, UC Berkeley, 1985 |
| 5 | BSIM2. Ref: Jeng, ERL Memo M90/90, UC Berkeley, 1990 |
| 6 | MOS6. Ref: Sakurai and Newton, ERL Memo M90/19, UC Berkeley, 1990 |
| 7, 8, 49 | BSIM3v3.3.0 (UC Berkeley release of 29 July 2005) |
| 9 | BSIMSOI 3.2, silicon-on-insulator (UC Berkeley BSIM group, Feb 2004) |
| 12, 44, 55 | EKV 2.6 (EPFL). Ref: Bucher, Lallement, Theodoloz, Enz and Krummenacher, "The EPFL-EKV MOSFET Model Equations for Simulation, Version 2.6", EPFL, 1997 |
| 14, 54 | BSIM4.6.1 (UC Berkeley BSIM group, 18 May 2007) |
| 73 | HiSIM-HV 1.2 (Hiroshima University and STARC) |

Notes and flags:
- The documentation's prose counts seven monolithic MOSFET types, but its level table has 11 rows and 18 level numbers. The table is presumably authoritative.
- Levels 1, 2 and 3 share the parameter table in 6.2. Per-row level annotations restrict some parameters (for example `Lambda` applies to levels 1 and 2, and `Theta`/`Eta`/`Kappa`/`Xd` to level 3).
- Level 4 (BSIM1, Sheu/Scharfetter/Ko 1985): parameters per the Berkeley BSIM1 (SPICE3 level 4) manual (not enumerated in LTspice docs).
- Level 5 (BSIM2, Jeng 1990): parameters per the Berkeley BSIM2 (SPICE3 level 5) manual (not enumerated in LTspice docs).
- Level 6 (MOS6, Sakurai-Newton): parameters per the SPICE3 MOS6 definition (not enumerated in LTspice docs). UNCERTAIN: whether the 6.2 table applies to level 6.
- Levels 7, 8 and 49 (BSIM3v3.3.0, UC Berkeley, 29 July 2005): parameters per the BSIM3v3.3 manual (not enumerated in LTspice docs). UNCERTAIN: is the `VERSION` parameter honored (3.1, 3.2.x, 3.3)? Is the HSPICE level-49 `ACM` diode model supported?
- Level 9 (BSIMSOI 3.2, Feb 2004): parameters per the BSIMSOI 3.2 manual (not enumerated). UNCERTAIN: the number of terminals (4, 5 or more) for SOI body and backgate. Only 4-node syntax is documented.
- Levels 12, 44 and 55 (EKV 2.6, EPFL): parameters per "The EPFL-EKV MOSFET Model Equations for Simulation, Version 2.6" (not enumerated).
- Levels 14 and 54 (BSIM4.6.1, 18 May 2007): parameters per the BSIM4.6.1 manual (not enumerated). UNCERTAIN: `VERSION` selection, and the instance parameters (`NF`, `SA`, `SB`, `SD`, `RBDB`...) that BSIM4 normally supports. They are not documented for the LTspice M instance.
- Level 73 (HiSIM-HV 1.2, Hiroshima University and STARC): parameters per the HiSIM_HV 1.2 manual (not enumerated). The license page credits Hiroshima University and STARC for the HiSIM IGFET model. UNCERTAIN: no HiSIM2 level is listed.
- Third-party code credits: the license page (LTspice Help: licenseagreementdisclaimer) and LTspice assistant reference: FAQ-AND-TIPS list Berkeley SPICE, NXP MEXTRAM and Hiroshima HiSIM. BSIM and EKV provenance is stated in the mmosfet.md level table.
- UNCERTAIN: other level numbers (10, 11, 13, 47, 61, 62, 68, 69, 70, 103...) are not documented. Do they error, or fall back to level 1?
- Observed in bundled library: NMOS/PMOS cards use only levels 1, 2 and 3. Level 8 appears in help example dc--performadcsourcesweepanalysi.md (`.model nbsim NMOS Level=8`), relying on all BSIM3 defaults.

Charge model (levels 1-3): the simulation uses a Yang-Chatterjee charge-conserving channel charge model, while the log reports the older Meyer capacitances. Level 1 handles thin-oxide charge storage a little differently from levels 2 and 3. The documentation says these bias-dependent capacitances are present only when `Tox` is given. UNCERTAIN: Tox has a table default of 1e-7, yet the capacitances need Tox to be specified explicitly. So a default Tox apparently does not enable the intrinsic capacitances.

DC parameter derivation (levels 1-3): VTO, KP, LAMBDA, PHI and GAMMA are computed from process parameters (NSUB, TOX, ...) when those are given; explicitly given values take precedence. Junction overlap: `Is` (A) versus `Js` (A/m^2 times AD/AS). `CBD`/`CBS` (F) versus `CJ` (F/m^2). `RD`/`RS` versus `RSH` times `NRD`/`NRS`.

### 6.2 MOSFET level 1, 2 and 3 parameters

| Name | Description | Units | Default | Example |
| --- | --- | --- | --- | --- |
| Vto | Threshold voltage at Vbs = 0 | V | 0 | 1.0 |
| Kp | Process transconductance (mobility times Cox) | A/V2 | 2e-5 | 3e-5 |
| Gamma | Body-effect coefficient | V½ | 0. | 0.37 |
| Phi | Strong-inversion surface potential (2*phi_F) | V | 0.6 | 0.65 |
| Lambda | Channel-length modulation coefficient (levels 1, 2) | 1/V | 0. | 0.02 |
| wd | Channel width lost to lateral diffusion | m | 0. | 0.5u |
| Rd | Drain series resistance | Ω | 0. | 1. |
| Rs | Source series resistance | Ω | 0. | 1. |
| Rg | Gate series resistance | Ω | 0. | 1. |
| Rb | Bulk series resistance | Ω | 0. | 1. |
| Rds | Resistance shunting drain to source | Ω | 0. | 1Meg |
| Cbd | Zero-bias bulk-drain junction capacitance | F | 0. | 20f |
| Cbs | Zero-bias bulk-source junction capacitance | F | 0. | 20f |
| Is | Bulk junction saturation current (used when Js is not given) | A | 1e-14 | 1e-15 |
| N | Bulk junction emission coefficient | - | 1. |  |
| Pb | Bulk junction built-in potential | V | 0.8 | 0.87 |
| tt | Transit time of the bulk junctions | s | 0 | 1n |
| Cgso | Gate-source overlap capacitance per unit channel width | F/m | 0. | 4e-11 |
| Cgdo | Gate-drain overlap capacitance per unit channel width | F/m | 0. | 4e-11 |
| Cgbo | Gate-bulk overlap capacitance per meter (SPICE3 scales it by channel length) | F/m | 0. | 2e-10 |
| Rsh | Sheet resistance of the source/drain diffusions | Ω | 0. | 10. |
| Cj | Zero-bias bottom-wall junction capacitance per unit area | F/m2 | 0. | 2e-4 |
| Mj | Grading exponent of the bottom-wall junction | - | 0.5 | 0.5 |
| Cjsw | Zero-bias sidewall junction capacitance per unit perimeter | F/m | 0. | 1p |
| Mjsw | Grading exponent of the sidewall junction | - | .50 level 1  .33 level 2,3 |  |
| Js | Bulk junction saturation current per unit area | A/m2 | 0. | 1u |
| Jssw | Sidewall saturation current per unit perimeter | A/m | 0. | 1n |
| Tox | Gate oxide thickness | m | 1e-7 | 1e-7 |
| Nsub | Substrate doping concentration | 1/cm3 | 0. | 4e15 |
| Nss | Surface-state density | 1/cm2 | 0. | 1e+10 |
| Nfs | Fast surface-state density, sets subthreshold slope (levels 2, 3) | 1/cm2 | 0. | 1e+10 |
| Xd | Depletion width coefficient (level 3) | m | 0. | 100n |
| TPG | Gate material: +1 doped opposite to the substrate, -1 same as the substrate, 0 aluminium | - | 1 |  |
| Xj | Source/drain junction depth (levels 2, 3) | m | 0. | 1μ |
| Ld | Lateral diffusion length per side | m | 0. | 0.8μ |
| Uo | Low-field surface mobility | cm2/V/s | 600 | 700 |
| Ucrit | Critical gate field for mobility degradation (level 2) | V/cm | 1e4 | 1e4 |
| Uexp | Exponent of the mobility degradation (level 2) | - | 0. | 0.1 |
| Utra | Transverse-field mobility coefficient (level 2) | - | 0. | 0.3 |
| Vmax | Carrier saturation velocity (levels 2, 3) | m/s | 0. | 5e4 |
| Neff | Channel charge coefficient (level 2) | - | 1. | 5. |
| Kf | 1/f noise coefficient | - | 0. | 1e-26 |
| Af | 1/f noise current exponent | - | 1. | 1.2 |
| Nlev | Selects the channel noise formulation | - | 0 | 1 |
| Gdsnoi | Channel shot-noise factor, used when Nlev=3 | - | 1. | 2. |
| Fc | Forward-bias linearization fraction for the junction capacitances | - | 0.5 |  |
| Delta | Narrow-width threshold adjustment (levels 2, 3) | - | 0. | 1. |
| Theta | Mobility reduction with gate field (level 3) | - | 0. | 0.1 |
| Eta | Drain-induced barrier lowering coefficient (level 3) | - | 0. | 1. |
| Kappa | Output conductance factor in saturation (level 3) |  | 0.2 | 0.5 |
| Tnom | Temperature at which the parameters were extracted | °C | 27 | 50 |
| L | Channel length used when the instance gives none | m | defl | 20u |
| W | Channel width used when the instance gives none | m | defw | 20u |
| Ad | Drain diffusion area used when the instance gives none | m2 | defad | 200p |
| As | Source diffusion area used when the instance gives none | m2 | defas | 200p |
| Pd | Drain diffusion perimeter used when the instance gives none | m | 0. | 20u |
| Ps | Source diffusion perimeter used when the instance gives none | m | 0. | 20u |
| Nrd | Drain diffusion squares (times Rsh) used when the instance gives none | - | 0. | 1 |
| Nrs | Source diffusion squares (times Rsh) used when the instance gives none | - | 0. | 1 |
| Nrg | Gate squares used when the instance gives none | - | 0. | 1 |
| Nrb | Bulk squares used when the instance gives none | - | 0. | 1 |
| Lmin | Smallest L accepted by this bin | m | 0. | 10u |
| Lmax | Largest L accepted by this bin | m | 0. | 20u |
| Wmin | Smallest W accepted by this bin | m | 0. | 10u |
| Wmax | Largest W accepted by this bin | m | 0. | 20u |

Flags:
- UNCERTAIN: the table gives `Nrd`/`Nrs` a default of 0, but the prose gives PD/PS a default of 0 and NRD/NRS a default of 1. These are model-level defaults that the instance parameters override. Test with `Rsh` set.
- `L`, `W`, `Ad` and `As` model defaults are `defl`, `defw`, `defad` and `defas` (the `.options` values).
- `Mjsw` default is level-dependent: .50 for level 1, .33 for levels 2 and 3.
- `Kappa` has no unit cell in the source.
- `Rg`, `Rb`, `Rds`, `N`, `tt`, `wd`, `Nlev`, `Gdsnoi`, `Nrg` and `Nrb` are LTspice extensions beyond SPICE3 MOS1-3.
- UNCERTAIN: `U0` (digit zero) is used instead of `Uo` on 140 bundled NMOS cards, for example standard.mos level 3 (observed in bundled library). It is presumably an accepted alias.
- Temperature parameters: `Tnom` only (plus implicit `Phi`/`Eg` physics). Noise parameters: `Kf`, `Af`, `Nlev`, `Gdsnoi`.

### 6.3 VDMOS (vertical double-diffused power MOSFET)

Proprietary LTspice intrinsic device. The DC model is the same as level 1, except that L and W default to 1, so `Kp` is specified directly without scaling. Cgs is constant. Cgd follows an empirical form parameterized by `a`, `Cgdmin` and `Cgdmax`: tanh of Vgd for positive Vgd, and atan for negative Vgd. The documentation writes Vdg for the negative case, presumably meaning Vgd. The source-drain capacitance comes from a graded body diode connected across the source and drain electrodes, outside `Rs`/`Rd`. Polarity: N-channel by default. A `pchan` flag gives P-channel (`.model xyz VDMOS(Kp = 3 pchan)`).

| Name | Description | Units | Default | Example |
| --- | --- | --- | --- | --- |
| Vto | Gate threshold voltage | V | 0 | 1.0 |
| Kp | Transconductance coefficient (L and W default to 1, so not geometry-scaled) | A/V2 | 1. | .5 |
| Phi | Surface potential (enters the Vto temperature dependence) | V | 0.6 | 0.65 |
| Lambda | Channel-length modulation coefficient | 1/V | 0. | 0.02 |
| mtriode | Extra conductance factor in the linear region, so triode and saturation can be fitted separately | - | 1. | 2. |
| Ksubthres | Subthreshold conduction coefficient | - | 0. | 1m |
| BV | Drain-source breakdown voltage | V | Infin. | 40 |
| IBV | Breakdown current at Vds = BV | A | 100pA | 1u |
| NBV | Emission coefficient of the breakdown current | - | 1. | 10 |
| Rd | Drain series resistance | Ω | 0. | 1. |
| Rs | Source series resistance | Ω | 0. | 1. |
| Rg | Gate series resistance | Ω | 0. | 2. |
| Rds | Resistance shunting drain to source | Ω | Infin. | 10Meg |
| Rb | Body diode series resistance | Ω | 0. | .5 |
| Cjo | Zero-bias body diode capacitance | F | 0. | 1n |
| Cgs | Fixed gate-source capacitance | F | 0. | 500p |
| Cgdmin | Lower bound of the nonlinear gate-drain capacitance | F | 0. | 300p |
| Cgdmax | Upper bound of the nonlinear gate-drain capacitance | F | 0. | 1000p |
| A | Shape factor of the nonlinear Cgd characteristic | - | 1. | .5 |
| Is | Saturation current of the body diode | A | 1e-14 | 1e-15 |
| N | Body diode emission coefficient | - | 1. |  |
| Vj | Body diode built-in potential | V | 1. | 0.87 |
| M | Body diode grading exponent | - | 0.5 | 0.5 |
| Fc | Forward-bias linearization fraction for the body diode capacitance | - | 0.5 |  |
| oneway | Flag: the channel conducts in one direction only | - | - | - |
| tt | Transit time of the body diode | sec | 0. | 10n |
| Eg | Bandgap energy for body diode Is temperature scaling | eV | 1.11 |  |
| Xti | Body diode Is temperature exponent | - | 3. |  |
| L | Channel length scale factor | - | 1. |  |
| W | Channel width scale factor | - | 1. |  |
| Kf | 1/f noise coefficient | - | 0. |  |
| Af | 1/f noise current exponent | - | 1. |  |
| nchan | Flag: N-channel polarity | - | (true) | - |
| pchan | Flag: P-channel polarity | - | (false) | - |
| Tnom | Temperature at which the parameters were extracted | °C | 27 | 50 |
| Lmin | Smallest L accepted by this bin | m | 0. | 10u |
| Lmax | Largest L accepted by this bin | m | 0. | 20u |
| Wmin | Smallest W accepted by this bin | m | 0. | 1 |
| Wmax | Largest W accepted by this bin | m | 0. | 10 |
| Bex | Temperature exponent of Kp (mobility) | n.a. | -1.5 | -1.6 |
| vtotc | Linear temperature coefficient of Vto; when given, replaces the phi-based Vto(T) | V/°C | 0 | -3m |
| tksubthres1 | First-order temperature coefficient of Ksubthres | °C-1 | 0 | 1m |
| tksubthres2 | Second-order temperature coefficient of Ksubthres | °C-2 | 0 | 100u |
| Trs1 | First-order temperature coefficient of Rs | °C-1 | 0. | 5m |
| Trs2 | Second-order temperature coefficient of Rs | °C-2 | 0. | 100u |
| Trg1 | First-order temperature coefficient of Rg | °C-1 | 0. | 5m |
| Trg2 | Second-order temperature coefficient of Rg | °C-2 | 0. | 100u |
| Trd1 | First-order temperature coefficient of Rd | °C-1 | 0. | 5m |
| Trd2 | Second-order temperature coefficient of Rd | °C-2 | 0. | 100u |
| Trb1 | First-order temperature coefficient of Rb | °C-1 | 0. | 5m |
| Trb2 | Second-order temperature coefficient of Rb | °C-2 | 0. | 100u |

Flags:
- `oneway` is a flag that restricts channel current to one direction. `nchan` defaults to true and `pchan` to false. UNCERTAIN: what happens when both are given.
- `IBV` default "100pA".
- Temperature parameters: `Tnom`, `Bex` (Kp tempco power, -1.5), `vtotc` (if specified, it replaces the first-principles Vto(T) based on `phi`), `tksubthres1/2`, `Trs1/2`, `Trg1/2`, `Trd1/2`, `Trb1/2`, `Eg`, `Xti`. These were added in XVII 05/06/19 per the changelog.
- Noise parameters: `Kf`, `Af`. Observed in bundled library but undocumented for VDMOS: `nlev`/`gdsnoi` (8 uses), `subthres` (25 uses, for example `.model PDRV VDMOS(... subthres=5u is=0 pchan)`). UNCERTAIN: is `subthres` an alias of `Ksubthres`, or an IGBT-style parameter?
- Lmin, Lmax, Wmin and Wmax are present, so VDMOS binning is supported.

### 6.4 VDMOS rating annotations

| Name | Description | Units |
| --- | --- | --- |
| Vds | Rated drain-source voltage (annotation) | V |
| Ron | Typical on-resistance (annotation) | Ω |
| Qg | Gate charge needed to reach Ron (annotation) | C |
| mfg | Manufacturer name (annotation) | - |

Note: these annotation names `Vds`, `Ron` and `Qg` are distinct from the electrical parameters.

### 6.5 Adding MOSFET models (mosfetmodels.md)

User models go in `Documents\LTspice\user.mos`, which must contain `.model` statements only. Subcircuit MOSFETs need the instance prefix changed to `X`. This is GUI and library guidance with no simulator semantics.

---

## 7. MESFET (`NMF`, `PMF`) and IGBT (`NIGBT`, `PIGBT`)

Source: LTspice Help: zmesfetandigbt. Secondary: LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE (subset).

Instance: `Zxxx D G S <model>|<string expression> [area] [m=<value>] [off] [temp=<value>]` (MESFET) and `Zxxx C G E MNAME [area] [m=<value>] [off] [temp=<value>]` (IGBT). CircuitElements adds `[IC=<Vds,Vgs>]`.

### 7.1 MESFET (Statz et al., IEEE TED V34 N2, 1987)

| Name | Description | Units | Default |
| --- | --- | --- | --- |
| Vto | Threshold (pinch-off) voltage | V | -2.0 |
| Beta | Transconductance coefficient | A/V2 | 1e-4 |
| B | Statz doping-tail parameter | 1/V | 0.3 |
| Alpha | Statz tanh saturation parameter | 1/V | 2.0 |
| Lambda | Output-conductance coefficient | 1/V | 0.0 |
| Rd | Drain series resistance | Ω | 0.0 |
| Rs | Source series resistance | Ω | 0.0 |
| Cgs | Zero-bias gate-source capacitance | F | 0.0 |
| Cgd | Zero-bias gate-drain capacitance | F | 0.0 |
| Pb | Gate junction built-in potential | V | 1.0 |
| Kf | 1/f noise coefficient | - | 0.0 |
| Af | 1/f noise current exponent | - | 1.0 |
| Fc | Forward-bias linearization fraction for the gate capacitances | - | 0.5 |
| Is | Gate diode saturation current | A | 1e-14 |

Flags: `B` is listed with units 1/V. Noise parameters: `Kf`, `Af`. No `Tnom` or temperature parameters are documented. UNCERTAIN: is there any temperature dependence?

### 7.2 IGBT (Hefner-based, by R. Ritchie of ADI; adds subthreshold conduction and noise)

The source table has an empty header row. It is rendered here with the real header.

| Name | Description | Units | Default |
| --- | --- | --- | --- |
| Agd | Area of the gate-drain overlap | A/V2 | 5e-6 |
| area | Device active area | m2 | 1e-5 |
| BVF | Avalanche breakdown uniformity factor | - | 1.0 |
| BVN | Exponent of the avalanche multiplication | - | 4.0 |
| Cgs | Gate-source capacitance per unit active area | F/cm2 | 1.24e-8 |
| Coxd | Oxide capacitance of the gate-drain overlap, per unit area | F/cm2 | 3.5e-8 |
| Jsne | Emitter electron saturation current density | A/cm2 | 6.5e-13 |
| KF | Triode-region transconductance factor (not a noise parameter) | - | 1.0 |
| KP | MOS channel transconductance coefficient | A/V2 | 0.38 |
| MUN | Electron mobility in the base | cm2/(V·s) | 1500 |
| MUP | Hole mobility in the base | cm2/(V·s) | 450 |
| NB | Base (drift region) doping | 1/cm3 | 2e14 |
| Tau | Ambipolar carrier lifetime in the base | sec | 7.1e-6 |
| Theta | Transverse-field mobility reduction factor | 1/V | 0.02 |
| Vt | MOS channel threshold voltage | V | 4.7 |
| Vtd | Threshold for depletion under the gate-drain overlap | V | 1e-3 |
| WB | Metallurgical width of the base (drift) region | m | 9e-5 |
| subthres | Subthreshold conduction coefficient | - | 0.02 |
| Kfn | 1/f noise coefficient | - | 0.0 |
| Afn | 1/f noise current exponent | - | 1.0 |
| tnom | Temperature at which the parameters were extracted | °C | 27 |

Flags:
- UNCERTAIN: `Agd` (gate-drain overlap area) lists its unit as "A/V2". That is a doc error; it is an area (presumably m^2 or cm^2).
- `area` is both a model parameter (active area, default 1e-5 m^2) and an optional instance parameter. UNCERTAIN: does the instance area scale or override the model's?
- `KF` here is a triode-region factor, not flicker noise. The flicker noise parameters are `Kfn`/`Afn`. A reimplementation must not map IGBT `KF` to noise.
- Units mix cm and m: `Cgs`/`Coxd` are per cm^2, `Jsne` is A/cm^2, `NB` is 1/cm^3, `WB` is in m.
- Temperature parameter: `tnom` only.
- UNCERTAIN: `PIGBT` has no separate parameter list. It is presumably a polarity mirror.
- The help examples use `.model NIGBT NIGBT` with all defaults (examples/Educational/IGBT.asc; observed in bundled library).

---

## 8. Switches (`SW`, `CSW`)

Sources: LTspice Help: svoltagecontrolledswitch, LTspice Help: wcurrentcontrolledswitch. Secondary: LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE, LTspice assistant reference: TROUBLESHOOTING-GUIDE (recommends `Vh<0`).

### 8.1 Voltage-controlled switch `SW`

Instance: `Sxxx n1 n2 nc+ nc- <model>|<string expression> [on,off]`.

| Name | Description | Units | Default |
| --- | --- | --- | --- |
| Vt | Control voltage at the switching threshold | V | 0.0 |
| Vh | Hysteresis half-width (its sign selects the mode) | V | 0.0 |
| Ron | Resistance when closed | Ω | 1.0 |
| Roff | Resistance when open | Ω | 1/Gmin |
| Lser | Inductance in series with the switch | H | 0.0 |
| Vser | Voltage source in series with the switch | V | 0.0 |
| Ilimit | Maximum switch current | A | Infin. |

Level 1 (default) control modes:
- `Vh = 0`: hard switch at `Vt`.
- `Vh > 0`: hysteresis (Schmitt) with trip points `Vt - Vh` and `Vt + Vh`. Vh is half the hysteresis width.
- `Vh < 0`: smooth transition between `Vt - Vh` and `Vt + Vh`. Read literally, with Vh negative that is the range [Vt-|Vh|, Vt+|Vh|]. The transition follows a low-order polynomial fit to the logarithm of conduction. UNCERTAIN: the exact polynomial. It is presumably the SPICE3/XSPICE-style cubic in log(G).

Level 2 (`level=2`): a refinement of the level-1 smooth (negative-`Vh`) switch. Its conductance never reaches exactly Ron or Roff.
- `g(Vc) = exp(A * atan((Vc - Vt)/abs(Vh)) + B)`, with `A = log(Roff/Ron)/pi` and `B = log(1/(Roff*Ron))/2`.
- `I(V) = Ilimit * tanh(g(Vc) * V)`. For level 2, `Ilimit` defaults to 10 A (versus "Infin." for level 1).
- Level 2 supports one-direction conduction, enabled either by the flag `oneway` or by specifying `Vser`. `epsilon` (non-zero) smooths the forward-to-reverse-open transition.
- UNCERTAIN: `oneway` and `epsilon` are absent from the parameter table and documented only for level 2. Do `Lser`/`Vser`/`Ilimit` behave differently in level 1? For level 1, `Ilimit` is presumably an abrupt clamp. What does level 2 do with `Vh` >= 0?
- Observed in bundled library: `level=2` on 261+ SW cards (UniversalOpAmp, ADI libs), `level=1` on 18, `epsilon` on 20, and `Noiseless` common.

### 8.2 Current-controlled switch `CSW`

Instance: `Wxxx n1 n2 Vnam <model>|<string expression> [on,off]`. The control current is the current through voltage source `Vnam`.

| Name | Description | Units | Default |
| --- | --- | --- | --- |
| It | Control current at the switching threshold | A | 0.0 |
| Ih | Hysteresis half-width in current (its sign selects the mode) | A | 0.0 |
| Ron | Resistance when closed | Ω | 1.0 |
| Roff | Resistance when open | Ω | 1/Gmin |

The modes follow `Ih` in the same way as `Vh` for SW (0 = hard, >0 = hysteresis at It±Ih, <0 = smooth between It-Ih and It+Ih). UNCERTAIN: do `Lser`/`Vser`/`Ilimit`/`level=2`/`oneway`/`epsilon` apply to CSW? They are not documented.

---

## 9. Transmission lines (`LTRA`; `T` has no model)

### 9.1 Lossy transmission line `LTRA`

Source: LTspice Help: olossytransmissionline. Instance: `Oxxx L+ L- R+ R- <model>|<string expression>` (single-conductor; port 1 = L+/L-, port 2 = R+/R-).

| Name | Description | Units/Type | Default |
| --- | --- | --- | --- |
| R | Series resistance per unit length | Ω | 0. |
| L | Series inductance per unit length | H | 0. |
| G | Shunt conductance per unit length | 1/Ω | 0. |
| C | Shunt capacitance per unit length | F | 0. |
| Len | Line length in units (multiplies R, L, G and C) | - | 0. |
| Rel | Relative tolerance on slope change for placing breakpoints |  | 1. |
| Abs | Absolute tolerance on slope change for placing breakpoints |  | 1. |
| NoStepLimit | Flag: allow time steps longer than the line delay | (flag) | not set |
| NoControl | Flag: disable time-step control from the convolution error estimate | (flag) | not set |
| LinInterp | Flag: interpolate history linearly rather than quadratically | (flag) | not set |
| MixedInterp | Flag: fall back to linear interpolation when the quadratic fit looks unreliable | (flag) | not set |
| CompactRel | Relative tolerance for compacting the stored history |  | RELTOL |
| CompactAbs | Absolute tolerance for compacting the stored history |  | ABSTOL |
| TruncNr | Flag: use Newton-Raphson iteration in the time-step truncation estimate | (flag) | not set |
| TruncDontCut | Flag: never shrink the time step to bound impulse-response truncation error | (flag) | not set |

Flags: `Len` is the line length expressed in units (a dimensionless multiplier of the per-unit-length values). The flags are bare keywords. `CompactRel`/`CompactAbs` default to the `RELTOL`/`ABSTOL` options. This is the SPICE3 LTRA (Roychowdhury) model. UNCERTAIN: is the SPICE3 behavior that rejects or special-cases certain R/L/G/C combinations (RLC, RC, LC, RG supported; others error) kept? Changelog XVII 09/18/19 fixed transmission lines in pseudo-transient analysis. Bundled use: `LTRA(len={L} R={dR3} L={dL3} C={dC3})` (Wurth WE-SL lib; observed in bundled library).

### 9.2 Lossless transmission line `T` (no model card)

Source: LTspice Help: tlosslesstransmissionline. `Txxx L+ L- R+ R- Zo=<value> Td=<value>`. It models only one propagation mode. TLINE is the symbol name, not a model type. UNCERTAIN: SPICE3 alternatives `F=`/`NL=` are not documented.

---

## 10. Uniform RC line (`URC`)

Source: LTspice Help: uuniformrc-line. Instance: `Uxxx N1 N2 Ncom <model>|<string expression> L=<len> [N=<lumps>]`. Gertzberg (1974) lumped expansion with segments in geometric progression, increasing toward the middle with ratio `K`. If `ISPERL` is non-zero, the capacitors become reverse-biased diodes with saturation current `ISPERL` per meter and series resistance `RSPERL` per meter.

| Name | Description | Units | Default |
| --- | --- | --- | --- |
| K | Ratio between successive lump sizes (geometric progression) | - | 2.0 (help); 1.5 observed (answers.md, Transmission lines) |
| Fmax | Highest frequency the lumped expansion must represent | Hz | 1G |
| Rperl | Resistance per meter | Ω | 1K |
| Cperl | Capacitance per meter | F | 1e-15 (help); 1e-12 observed |
| Isperl | Diode saturation current per meter (non-zero turns the capacitance into a diode) | A | 0.0 |
| Rsperl | Diode series resistance per meter | Ω | 0.0 |

UNCERTAIN: the number of lumps when N is omitted. SPICE3 derives it from Fmax, K, Rperl, Cperl and L. Is the exact SPICE3 formula kept?

---

## 11. Inductor and capacitor "models" (no `.model` type documented)

Sources: LTspice Help: linductor, LTspice Help: inductormodels, LTspice Help: ccapacitor, LTspice Help: rresistor, LTspice assistant reference: DEVICE-MODELS-GUIDE.

### 11.1 Hysteretic core (Chan model), set as instance parameters on `L`

There is no `CORE` model type. The hysteretic core is the Chan et al. model (IEEE Trans. CAD, 1991), extended as described in US Patent 7,502,723, and is set through parameters on the `L` instance line:

```spice
L1 N001 0 Hc=16. Bs=.44 Br=.10 A=0.0000251 Lm=0.0198 Lg=0.0006858 N=1000
```

Core properties:

| Name | Description | Units |
| --- | --- | --- |
| Hc | Coercivity (H at B = 0 on the major loop) | Amp-turns/meter |
| Br | Remanent flux density (B at H = 0 on the major loop) | Tesla |
| Bs | Flux density at saturation | Tesla |

Mechanical dimensions:

| Name | Description | Units |
| --- | --- | --- |
| Lm | Magnetic path length, gap excluded | meter |
| Lg | Air-gap length | meter |
| A | Core cross-sectional area | meter**2 |
| N | Winding turns | - |

No defaults are documented. UNCERTAIN: the defaults, and whether the core can appear on a `.model` (PSpice `CORE`) or must be per-instance. Branch equations (images in the help): `Bup(H)` and `Bdn(H)` are the major-loop branches; the initial magnetization is `Bmag(H) = .5*(Bup(H)+Bdn(H))`; `Bsat(H) = Bs + mu0*H` asymptotically. UNCERTAIN: the exact Bup/Bdn formulas are in GIF images (Dupform.gif/Ddnform.gif), which were not converted to text. Minor loops follow the cited reference. With a nonzero gap, H is solved for core and gap assuming uniform cross-section.

### 11.2 Resistor, capacitor and inductor tempco "models"

- R: there is no documented model. Temperature dependence comes from instance `tc=tc1,tc2,...`. UNCERTAIN: the `RES` and `R` model types are observed in bundled libraries (see 2.2).
- C: the instance `temp` is documented as the temperature used for tempcos from a matching `.model` statement. UNCERTAIN: the capacitor model type keyword (`CAP`? `C`?) and its parameters are undocumented.
- L: the instance has linear and quadratic inductance tempcos. The documentation spells both `tc1`/`Tc1`; the second is presumably `tc2`. UNCERTAIN: no inductor `.model` is documented.

---

## 12. A-devices (special functions and digital): no `.model` types

Source: LTspice Help: aspecialfunctions. Secondary: LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE.

`Annn n001 ... n008 <model> [instance parameters]`. Here `<model>` is a built-in device name, not a `.model` card. Documented names: INV, BUF, AND, OR, XOR, SCHMITT, SCHMTBUF, SCHMTINV, DFLOP, VARISTOR, MODULATE, OTA. Symbols MOTA, MOTA2, MOTA3 and MOTA8 also map to OTA variants. The documentation admits that some of these devices are undocumented. The parameters below are instance parameters.

Gate and Schmitt output parameters:

| Name | Default | Description |
| --- | --- | --- |
| Vhigh | 1 | Output voltage for logic 1 |
| Vlow | 0 | Output voltage for logic 0 |
| Trise | 0 | Output rise time |
| Tfall | Trise | Output fall time |
| Tau | 0 | Time constant of the output RC |
| Cout | 0 | Capacitance at the output |
| Rout | 1 | Output resistance |
| Rhigh | Rout | Output resistance when driving high |
| Rlow | Rout | Output resistance when driving low |

Additional gate instance parameters: `Td` (propagation delay, default 0; input hold time equals Td), `Ref` (input threshold, default (Vhigh+Vlow)/2), `Vt`/`Vh` (Schmitt trip points Vt±Vh), `tripdt`. VARISTOR uses `rclamp`. MODULATE uses `mark`/`space` (frequency at FM input 1 V and 0 V; amplitude from the AM input, defaulting to 1 V).

OTA instance parameters:

| Name | Default | Description |
| --- | --- | --- |
| G | 1℧ | Output current per input volt (transconductance) |
| Vhigh | 2V | Upper output compliance voltage |
| Vlow | 0V | Lower output compliance voltage |
| Rclamp | 1Ω | Resistance that enforces the compliance limits |
| epsilon | 0V | Voltage over which Rclamp is phased in |
| Iout | 10µA | Maximum sourced output current |
| Isink | -Iout | Maximum sunk output current |
| asym |  | Flag: scale the tanh so both Iout and Isink hold and zero input gives zero output |
| linear |  | Flag: linear transfer instead of tanh |
| ref | 0V | Input offset voltage |
| en | 0V/√Hz | Input-referred voltage noise density |
| enk | 0Hz | 1/f corner frequency of en |
| in | 0A/√Hz | Input-referred differential current noise density |
| ink | 0Hz | 1/f corner frequency of in |
| incm | 0A/√Hz | Input-referred common-mode current noise density |
| incmk | 0Hz | 1/f corner frequency of incm |
| Rout | ∞ | Load resistance at the output |
| Cout | 0F | Load capacitance at the output |
| EAclk |  | Name of a gate whose clock period is used for steady-state detection (zero net OTA output charge over one period) |
| Ibuck |  | Expression for the part of the output current that does not slew the compensation capacitor |

UNCERTAIN: is it legal to define a `.model` for A-devices, for example `.model mygate AND(...)`? Not documented. The full behavior of these devices belongs in elements.md.

---

## 13. Undocumented model parameters and syntax observed in bundled libraries

All rows are "(observed in bundled library)". Each is UNCERTAIN until tested.

| Type | Name | Count (approx.) | Presumed meaning |
|---|---|---|---|
| D | `type` | ~1080 | GUI category (Silicon, Schottky, Zener, LED, FastRecovery, TVS, varactor); annotation |
| D | `Noiseless` | many | flag: no noise |
| D | `Cj0` | 31 | alias of Cjo |
| D | `level` | 17 (value 1) | Berkeley model |
| D | `T_ABS` | 2 | PSpice absolute device temperature |
| SW | `Noiseless` | many | flag: no noise |
| SW | `epsilon` | 20 | level-2 smoothing (documented in prose only) |
| NPN/PNP | `VA`, `IK` | 28 / 3 | PSpice aliases of Vaf / Ikf |
| NPN/PNP | `Level=1` | 4 | Gummel-Poon |
| NMOS/PMOS | `U0` | 140 | alias of Uo |
| NJF | `Mj` | 21 | alias of m (grading) |
| VDMOS | `subthres` | 25 | subthreshold parameter (IGBT has `subthres`; VDMOS documents `Ksubthres`) |
| VDMOS | `nlev`, `gdsnoi` | 8 | noise selector, as for MOS/JFET |
| RES | `TCE`, `T_ABS` | 55 / 9 | PSpice exponential tempco |
| VSWITCH | `Von`, `Voff`, `Ron`, `Roff` | 15 | PSpice switch |
| LPNP | GP params | 4 | lateral PNP |

Syntax variants observed: no-parenthesis cards, comma-separated lists, space before `(`, spaces around `=`, `{expr}` values, `AKO:` in upper case without parentheses, and a `;` comment within a multi-line card.

---

## 14. Third-party and compatibility notes

Sources: LTspice Help: modelcompatibility, LTspice Help: third-partymodels, LTspice Help: universalopampmodels, LTspice assistant reference: DEVICE-MODELS-GUIDE.

- The documentation says PSpice semiconductor and behavioural models run in LTspice. No list of PSpice-only model types or parameters is given. UNCERTAIN: the extent (VSWITCH, RES, `VA`/`IK` aliases and `T_ABS` are all observed in bundled libraries).
- LTspice SMPS macromodels use proprietary native devices and are not portable to PSpice.
- `.MODEL` cards define intrinsic devices. `.SUBCKT` defines macromodels. A model referenced from a symbol with prefix `X` must be a subcircuit.
- User libraries: `Documents\LTspice\user.dio`, `user.bjt`, `user.mos`, `user.jft`, `user.ind`, `user.res`. The netlister auto-includes them when "Default Libraries" is on. Do not edit `standard.*`.
- Universal OpAmp models (UniversalOpAmp1/2/3a/3b/4) are subcircuits in the OpAmps library, not intrinsic model types. Their parameters are documented only in examples/Educational/UniversalOpAmp.asc. Bundled UniversalOpAmp libraries rely on level-2 `SW` models.

---

## 15. Open questions summary

1. Ideal diode `Ron` default: 1 ohm or 1 mOhm? Exactly which parameters switch to the ideal model, and how mixed ideal and Berkeley cards behave.
2. Binning: bound inclusivity, a 0 bound meaning unbounded, AKO-of-bin-member range checking (the M3/M4 contradiction), and the "single model" binning bypass (24.1.10).
3. Duplicate model resolution: same name with different type, and identical duplicates (24.1.2); which definition wins under `allow_ambiguous_models`.
4. Unknown parameter handling: warning only (24.1.8); the log text.
5. Undocumented types: LPNP, VSWITCH, RES, R, and a capacitor model; the A-device `.model`.
6. MOS levels: behavior of undocumented level numbers; `temp=` support on levels 9/12/14/73; VERSION handling for BSIM3/BSIM4; the SOI terminal count.
7. BJT: whether `rth`/`Cth`/`Td` in VBIC are honored; MEXTRAM version; aliases `VA`/`IK`.
8. Switch: level-1 `Ilimit` behavior; `oneway`/`epsilon` on level 1; CSW extensions.
9. NRD/NRS default (0 per table versus 1 per prose).
10. Model flag syntax (`pchan=1`, `Noiseless`, `oneway=0`).
