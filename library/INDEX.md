# TurboSpice component library

TurboSpice's own clean-room library. It works without an LTspice installation; when an
LTspice library is configured, LTspice's `cmp/` files take over the pickers and the netlist.

| Folder | What |
|---|---|
| `sym/` | Symbols (our own drawings). Root symbols are pin-compatible with LTspice's standard symbols of the same name, so `.asc` files resolve. Subfolders (`Discretes/`, `Misc/`, `OpAmps/`) hold categories. |
| `sym-iec/` | The same primitives drawn IEC-style. |
| `cmp/` | Part databases. `standard.dio`, `.bjt`, `.jft` and `.mos` are in LTspice's text format: the netlister adds `.lib <library>/cmp/standard.*` for D, Q, J and M devices, and the component pickers list the parts. `standard.cap`, `.ind`, `.bead` and `.res` are the passive picker databases, in LTspice's binary record format (see [Passives and misc](#passives-and-misc)). ICs are subcircuits, so they have no `cmp/` entries; their parts list is under [ICs](#ics). |
| `sub/` | Subcircuits (`<name>.sub`), included automatically when a netlist calls a subcircuit of that name. Each IC symbol sets `SpiceModel <part>.sub`, so the netlister adds `.lib <part>.sub` and the elaborator finds that file here. |
| `models/` | Other model files, the datasheet figures the models are fitted from, provenance notes and test results. |
| `tools/` | Generators and checks: `fit_models.py` (discrete models), `discrete_tests.py` (discrete datasheet tests), `gen_primitives.py` (primitive symbols), `gen_ics.py` + `ic_symbols.py` (table-driven IC models: op amps, in-amps, current-sense amps, comparators, regulators, references, Hall sensors, 74LVC gates; all IC symbols), `ic_tests.py` (test circuits for the library-2 ICs), `check_ics.py` (datasheet checks for the IC models), `gen_passives_misc.py` + `gen_adevices.py` (passive and misc models, symbols and databases), `check_library.py` (datasheet checks for the passive and misc parts; `--oracle` runs LTspice instead), `fit_solar.py`. |

## Summary

318 modelled parts, each with a test circuit in `conformance/circuits/library/`.

| Category | Parts | Breakdown |
|---|---:|---|
| [Discretes](#discretes) | 206 | 55 Zener, 51 BJT (30 NPN incl. 3 RF, 21 PNP), 17 JFET (14 N, 3 P), 28 MOSFET (21 N, 7 P; 3 GaN, 2 SiC), 20 rectifier and signal diodes (9 fast), 14 Schottky, 7 Darlington (5 NPN, 2 PNP), 6 TVS, 4 LED, 3 varactor, 1 IGBT |
| [ICs](#ics) | 70 | 12 op amps, 2 instrumentation amps, 4 current-sense amps, 6 comparators, 11 digital, 16 power (regulators, switchers, controller, gate driver), 5 references, 2 analog switches, 3 optocouplers, 7 Hall sensors, 2 misc (555, crystal) |
| [Passives and misc](#passives-and-misc) | 42 | 27 named parts and 15 generic models: capacitors, inductors and cores, transformers, beads, fuses and PPTCs, varistor, NTC, potentiometer, relay, crystals and resonator, speaker, piezo, Li-ion cell, solar panel, DC motor, neon bulb |
| **Total** | **318** | |

Picker databases add 14 capacitors, 6 inductors, 2 beads and the E96 resistor series
(`cmp/`, see [Component databases](#component-databases-cmp)). There are 197 symbols in
`sym/` and 126 in `sym-iec/`.

**Test circuits (2026-10-09, release build, `main` after the 06d merges).** All 347 circuits in
`conformance/circuits/library/` run with `tspice run` and have LTspice goldens. In the
conformance harness 340 match them and 7 are known differences, each an engine difference
found with the new parts and listed in `docs/parity/engine-todo.md`: `LM4040-2.5`, `-4.1`,
`-5.0` (B-source current convergence below 40 uA) and `BSS123`, `EPC2001C`, `C3M0065090D`,
`C3M0280090D` (VDMOS capacitance ramps with gate capacitances and series resistances). Every
part passes its datasheet checks: `discrete_tests.py check` 206/206 and `check_ics.py` for the
ICs. The library-2 IC circuits were also run on LTspice (`check_ics.py --goldens`): every
datasheet quantity agrees with LTspice's within 1e-3, except switching times of the A-device,
comparator and PWM models (0.2-4 %), converter ripple (8-10 %) and the UC3843 oscillator
phase.

**Held-out validation.** `conformance/validation/` scores the models against real-world data
they were not fitted to (temperature behaviour, other operating regions, second-vendor
datasheets, measured application circuits): 282 checks on 18 subjects, 53.9 % inside the
real-world limits. The report, with the model errors found and fixed, is
`docs/validation/REPORT.md`.

## Discretes

All discrete models are fitted by `tools/fit_models.py` from figures in
`models/datasheet_figures.json`. Each part names its datasheet there, and the table or figure
the numbers were read from. `models/PROVENANCE.md` describes the method. None of them is a
vendor model or a copy of LTspice's database. Each part has a datasheet test in
`conformance/circuits/library/<part>.cir`, which the conformance harness also runs against
LTspice goldens.

- **Regenerate:** `python3 library/tools/fit_models.py && python3 library/tools/discrete_tests.py gen`.
- **Check against the datasheets:** `python3 library/tools/discrete_tests.py check` (needs
  `target/release/tspice`). It writes `models/test_results.json`.
- **Refresh this table:** `python3 library/tools/discrete_tests.py index`.
- **Compare with LTspice's own model of the same part** (dev machines only):
  `python3 library/tools/discrete_tests.py oracle`, then `gen`. It loads LTspice's model at run
  time and records only the measured numbers (`models/oracle_compare.json`). The numbers are
  shown as a comment in each test circuit.

How to use:

- **Diodes, BJTs, JFETs, MOSFETs:** place the generic symbol (`diode`, `zener`, `schottky`,
  `LED`, `varactor`, `TVSdiode`, `npn`, `pnp`, `njf`, `pjf`, `nmos`, `pmos`) and set Value to
  the part name. The pickers list every part.
- **Darlingtons:** use `Discretes\npn_darlington` or `Discretes\pnp_darlington` (Prefix X). The
  subcircuit `sub/<part>.sub` loads automatically.
- **IGBTs:** use `Misc\nigbt`, set Value to the part, and add `.lib <library>/models/igbt.lib`.

Test status is from the last `check` run. "pass n/n" means every datasheet check passed. The
checks are listed at the top of each test circuit, with their tolerances: typical values are
checked within ±5 to 35% depending on the quantity, and limits are checked as limits.

<!-- discretes:begin (generated by library/tools/discrete_tests.py index) -->
| Part | Kind | Maker | Model | Symbol | Datasheet | Datasheet test | LTspice equivalent compared |
|---|---|---|---|---|---|---|---|
| 1N4148 | Diode | onsemi | `cmp/standard.dio` | `diode` | onsemi 1N914/1N4148 (1N914/D) | pass 9/9 | 1N4148 |
| 1N914 | Diode | onsemi | `cmp/standard.dio` | `diode` | onsemi 1N914/1N4148 (1N914/D) | pass 9/9 | 1N914 |
| BAV99 | Diode | Nexperia | `cmp/standard.dio` | `diode` | Nexperia BAV99 series | pass 9/9 |  |
| 1N4001 | Diode | Diodes Inc. | `cmp/standard.dio` | `diode` | Diodes Inc. 1N4001-1N4007 (DS28002) | pass 8/8 |  |
| 1N4002 | Diode | Diodes Inc. | `cmp/standard.dio` | `diode` | Diodes Inc. 1N4001-1N4007 (DS28002) | pass 8/8 |  |
| 1N4003 | Diode | Diodes Inc. | `cmp/standard.dio` | `diode` | Diodes Inc. 1N4001-1N4007 (DS28002) | pass 8/8 |  |
| 1N4004 | Diode | Diodes Inc. | `cmp/standard.dio` | `diode` | Diodes Inc. 1N4001-1N4007 (DS28002) | pass 8/8 |  |
| 1N4005 | Diode | Diodes Inc. | `cmp/standard.dio` | `diode` | Diodes Inc. 1N4001-1N4007 (DS28002) | pass 8/8 |  |
| 1N4006 | Diode | Diodes Inc. | `cmp/standard.dio` | `diode` | Diodes Inc. 1N4001-1N4007 (DS28002) | pass 8/8 |  |
| 1N4007 | Diode | Diodes Inc. | `cmp/standard.dio` | `diode` | Diodes Inc. 1N4001-1N4007 (DS28002) | pass 8/8 |  |
| 1N5408 | Diode | Diodes Inc. | `cmp/standard.dio` | `diode` | Diodes Inc. 1N5400-1N5408 | pass 8/8 |  |
| UF4007 | Fast rectifier | Vishay | `cmp/standard.dio` | `diode` | Vishay UF4001-UF4007 | pass 8/8 |  |
| MUR160 | Fast rectifier | onsemi | `cmp/standard.dio` | `diode` | onsemi MUR160 (MUR160/D) | pass 8/8 |  |
| 1N5817 | Schottky | Diodes Inc. | `cmp/standard.dio` | `schottky` | Diodes Inc. 1N5817-1N5819 (DS23001) | pass 7/7 | 1N5817 |
| 1N5818 | Schottky | Diodes Inc. | `cmp/standard.dio` | `schottky` | Diodes Inc. 1N5817-1N5819 (DS23001) | pass 7/7 | 1N5818 |
| 1N5819 | Schottky | Diodes Inc. | `cmp/standard.dio` | `schottky` | Diodes Inc. 1N5817-1N5819 (DS23001) | pass 7/7 | 1N5819 |
| 1N5822 | Schottky | Diodes Inc. | `cmp/standard.dio` | `schottky` | Diodes Inc. 1N5820-1N5822 | pass 6/6 |  |
| SS14 | Schottky | Vishay | `cmp/standard.dio` | `schottky` | Vishay SS12-SS16 | pass 6/6 |  |
| BAT54 | Schottky | Nexperia | `cmp/standard.dio` | `schottky` | Nexperia BAT54 series | pass 8/8 | BAT54 |
| BAT85 | Schottky | Vishay | `cmp/standard.dio` | `schottky` | Vishay BAT85 | pass 7/7 |  |
| 1N5711 | Schottky | Vishay | `cmp/standard.dio` | `schottky` | Vishay 1N5711 | pass 7/7 |  |
| LED_Red | LED | Cree | `cmp/standard.dio` | `LED` | Cree C503B-RAN (5 mm AlInGaP red) | pass 6/6 |  |
| LED_Green | LED | Cree | `cmp/standard.dio` | `LED` | Cree C503B-GAN (5 mm InGaN green) | pass 6/6 |  |
| LED_Blue | LED | Cree | `cmp/standard.dio` | `LED` | Cree C503B-BAN (5 mm InGaN blue) | pass 6/6 |  |
| LED_White | LED | Cree | `cmp/standard.dio` | `LED` | Cree C503D-WAN (5 mm InGaN white) | pass 6/6 |  |
| SS34 | Schottky | Vishay | `cmp/standard.dio` | `schottky` | Vishay SS32-SS36 (document 88751, rev. 23-Apr-2020) | pass 7/7 |  |
| B140 | Schottky | Diodes Inc. | `cmp/standard.dio` | `schottky` | Diodes Inc. B120/B-B160/B (DS13002 Rev. 20-2) | pass 7/7 |  |
| BAT43 | Schottky | Vishay | `cmp/standard.dio` | `schottky` | Vishay BAT42/BAT43 (document 85660, rev. 2.2) | pass 7/7 |  |
| MBR0520L | Schottky | onsemi | `cmp/standard.dio` | `schottky` | onsemi/Fairchild MBR0520L (Rev. 1.1.0) | pass 7/7 |  |
| 1N5820 | Schottky | onsemi | `cmp/standard.dio` | `schottky` | onsemi 1N5820/1N5821/1N5822 (1N5820/D, Rev. 11) | pass 7/7 |  |
| 1N5821 | Schottky | onsemi | `cmp/standard.dio` | `schottky` | onsemi 1N5820/1N5821/1N5822 (1N5820/D, Rev. 11) | pass 7/7 |  |
| UF4001 | Fast rectifier | Vishay | `cmp/standard.dio` | `diode` | Vishay UF4001-UF4007 (document 88755, rev. 06-Apr-2020) | pass 8/8 |  |
| UF4002 | Fast rectifier | Vishay | `cmp/standard.dio` | `diode` | Vishay UF4001-UF4007 (document 88755, rev. 06-Apr-2020) | pass 8/8 |  |
| UF4003 | Fast rectifier | Vishay | `cmp/standard.dio` | `diode` | Vishay UF4001-UF4007 (document 88755, rev. 06-Apr-2020) | pass 8/8 |  |
| UF4004 | Fast rectifier | Vishay | `cmp/standard.dio` | `diode` | Vishay UF4001-UF4007 (document 88755, rev. 06-Apr-2020) | pass 8/8 |  |
| UF4005 | Fast rectifier | Vishay | `cmp/standard.dio` | `diode` | Vishay UF4001-UF4007 | pass 8/8 |  |
| UF4006 | Fast rectifier | Vishay | `cmp/standard.dio` | `diode` | Vishay UF4001-UF4007 | pass 8/8 |  |
| MUR120 | Fast rectifier | onsemi | `cmp/standard.dio` | `diode` | onsemi MUR105-MUR160 (MUR120/D, Rev. 13) | pass 8/8 |  |
| BZX84C2V4 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C2V7 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C3V0 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C3V3 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C3V6 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C3V9 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C4V3 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C4V7 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C5V1 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C5V6 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C6V2 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 | BZX84C6V2L |
| BZX84C6V8 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C7V5 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C8V2 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 | BZX84C8V2L |
| BZX84C9V1 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C10 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 | BZX84C10L |
| BZX84C11 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C12 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 | BZX84C12L |
| BZX84C13 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C15 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 | BZX84C15L |
| BZX84C16 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C18 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C20 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C22 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C24 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C27 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C30 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C33 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C36 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| BZX84C39 | Zener | onsemi | `cmp/standard.dio` | `zener` | onsemi BZX84C2V4LT1 series | pass 6/6 |  |
| 1N4728A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4729A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4730A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4731A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4732A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4733A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4734A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4735A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4736A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4737A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4738A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4739A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4740A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4741A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4742A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4743A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4744A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4745A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4746A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4747A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4748A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4749A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4750A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4751A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| 1N4752A | Zener | Vishay | `cmp/standard.dio` | `zener` | Vishay 1N4728A to 1N4764A (1 W zener) | pass 6/6 |  |
| SMBJ5.0A | TVS | Taiwan Semi | `cmp/standard.dio` | `TVSdiode` | Taiwan Semiconductor SMBJ series (600 W) | pass 4/4 |  |
| SMBJ12A | TVS | Taiwan Semi | `cmp/standard.dio` | `TVSdiode` | Taiwan Semiconductor SMBJ series (600 W) | pass 4/4 |  |
| SMBJ15A | TVS | Taiwan Semi | `cmp/standard.dio` | `TVSdiode` | Taiwan Semiconductor SMBJ series (600 W) | pass 4/4 |  |
| SMBJ24A | TVS | Taiwan Semi | `cmp/standard.dio` | `TVSdiode` | Taiwan Semiconductor SMBJ series (600 W) | pass 4/4 | SMBJ24CA |
| SMBJ33A | TVS | Taiwan Semi | `cmp/standard.dio` | `TVSdiode` | Taiwan Semiconductor SMBJ series (600 W) | pass 4/4 |  |
| SMBJ58A | TVS | Taiwan Semi | `cmp/standard.dio` | `TVSdiode` | Taiwan Semiconductor SMBJ series (600 W) | pass 4/4 |  |
| MMBV2101 | Varactor | onsemi | `cmp/standard.dio` | `varactor` | onsemi MMBV2101LT1 series | pass 4/4 |  |
| MMBV2109 | Varactor | onsemi | `cmp/standard.dio` | `varactor` | onsemi MMBV2101LT1 series | pass 4/4 |  |
| MMBV109 | Varactor | onsemi | `cmp/standard.dio` | `varactor` | onsemi MMBV109LT1 | pass 4/4 |  |
| 2N3904 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi 2N3904 (2N3904/D) | pass 12/12 | 2N3904 |
| 2N3906 | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi 2N3906 (2N3906/D) | pass 12/12 | 2N3906 |
| 2N2222A | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi P2N2222A (P2N2222A/D) | pass 12/12 | 2N2222 |
| PN2222A | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi PN2222A (PN2222A/D) | pass 12/12 |  |
| 2N2907A | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi 2N2907A (2N2907A/D) | pass 12/12 | 2N2907 |
| 2N4401 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi 2N4401 (2N4401/D) | pass 12/12 | 2N4401 |
| 2N4403 | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi 2N4403 (2N4403/D) | pass 12/12 | 2N4403 |
| BC547B | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi BC546/BC547/BC548 (BC546/D) | pass 10/10 | BC547B |
| BC547A | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi BC546/BC547/BC548 (BC546/D) | pass 10/10 |  |
| BC547C | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi BC546/BC547/BC548 (BC546/D) | pass 10/10 | BC547C |
| BC546B | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi BC546/BC547/BC548 (BC546/D) | pass 10/10 | BC546B |
| BC548B | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi BC546/BC547/BC548 (BC546/D) | pass 10/10 |  |
| BC847B | BJT NPN | Nexperia | `cmp/standard.bjt` | `npn` | Nexperia BC847 series | pass 10/10 | BC847B |
| BC557B | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi BC556B/BC557/BC558 (BC556B/D) | pass 10/10 | BC557B |
| BC557A | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi BC556B/BC557/BC558 (BC556B/D) | pass 10/10 |  |
| BC557C | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi BC556B/BC557/BC558 (BC556B/D) | pass 10/10 | BC557C |
| BC857B | BJT PNP | Nexperia | `cmp/standard.bjt` | `pnp` | Nexperia BC857 series | pass 10/10 | BC857B |
| BC337-25 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi BC337 (BC337/D) | pass 5/5 | BC337-25 |
| BC327-25 | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi BC327 (BC327/D) | pass 5/5 | BC327-25 |
| BC817-25 | BJT NPN | Nexperia | `cmp/standard.bjt` | `npn` | Nexperia BC817 series | pass 5/5 | BC817-25 |
| BC807-25 | BJT PNP | Nexperia | `cmp/standard.bjt` | `pnp` | Nexperia BC807 series | pass 5/5 | BC807-25 |
| 2N5551 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi 2N5550/2N5551 (2N5550/D) | pass 8/8 |  |
| 2N5401 | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi 2N5401 (2N5401/D) | pass 8/8 | 2N5401 |
| MPSA06 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi MPSA05/MPSA06 (MPSA05/D) | pass 5/5 |  |
| MPSA42 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi MPSA42 (MPSA42/D) | pass 6/6 |  |
| MPSA92 | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi MPSA92 (MPSA92/D) | pass 6/6 |  |
| BD139 | BJT NPN | STMicroelectronics | `cmp/standard.bjt` | `npn` | STMicroelectronics BD135/BD137/BD139 | pass 6/6 |  |
| BD140 | BJT PNP | STMicroelectronics | `cmp/standard.bjt` | `pnp` | STMicroelectronics BD136/BD138/BD140 | pass 6/6 |  |
| TIP31A | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi TIP31A/TIP31B/TIP31C (TIP31A/D) | pass 5/5 |  |
| TIP31C | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi TIP31A/TIP31B/TIP31C (TIP31A/D) | pass 5/5 |  |
| TIP32A | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi TIP32A/TIP32B/TIP32C (TIP32A/D) | pass 5/5 |  |
| TIP32C | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi TIP32A/TIP32B/TIP32C (TIP32A/D) | pass 5/5 |  |
| 2N3055 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi 2N3055/MJ2955 (2N3055/D) | pass 6/6 | 2N3055 |
| MJE13005 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi MJE13005 (MJE13005/D) | pass 10/10 |  |
| MMBT3904 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi MMBT3904L (MMBT3904LT1/D) | pass 12/12 |  |
| MMBT3906 | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi MMBT3906L (MMBT3906LT1/D) | pass 12/12 |  |
| MMBT2222A | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi MMBT2222AL (MMBT2222ALT1/D) | pass 12/12 |  |
| MMBT2907A | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi MMBT2907AL (MMBT2907ALT1/D) | pass 12/12 |  |
| PMBT3904 | BJT NPN | Nexperia | `cmp/standard.bjt` | `npn` | Nexperia PMBT3904 | pass 12/12 |  |
| PMBT3906 | BJT PNP | Nexperia | `cmp/standard.bjt` | `pnp` | Nexperia PMBT3906 | pass 12/12 |  |
| PMBT2222A | BJT NPN | Nexperia | `cmp/standard.bjt` | `npn` | Nexperia PMBT2222A | pass 12/12 |  |
| PMBT2907A | BJT PNP | Nexperia | `cmp/standard.bjt` | `pnp` | Nexperia PMBT2907A | pass 12/12 |  |
| TIP41C | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi TIP41/TIP42 series (TIP41A/D, Rev. 12) | pass 11/11 |  |
| TIP42C | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi TIP41/TIP42 series (TIP41A/D, Rev. 12) | pass 11/11 |  |
| D44H11 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi D44H/D45H series (D44H/D, Rev. 14) | pass 7/7 |  |
| D45H11 | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi D44H/D45H series (D44H/D, Rev. 14) | pass 7/7 |  |
| MJL3281A | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi MJL3281A/MJL1302A (MJL3281A/D, Rev. 12) | pass 9/9 |  |
| MJL1302A | BJT PNP | onsemi | `cmp/standard.bjt` | `pnp` | onsemi MJL3281A/MJL1302A (MJL3281A/D, Rev. 12) | pass 9/9 |  |
| MPSH10 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi/Fairchild MPSH10/MMBTH10 (Rev. B) | pass 9/9 |  |
| MMBTH10 | BJT NPN | onsemi | `cmp/standard.bjt` | `npn` | onsemi/Fairchild MPSH10/MMBTH10 (Rev. B) | pass 9/9 |  |
| BFR92P | BJT NPN | Infineon | `cmp/standard.bjt` | `npn` | Infineon BFR92P (2013-11-21) | pass 2/2 |  |
| TIP120 | Darlington NPN | onsemi | `sub/TIP120.sub` | `Discretes\npn_darlington` | onsemi TIP120-TIP127 (TIP120/D, Rev. 9) | pass 6/6 |  |
| TIP122 | Darlington NPN | onsemi | `sub/TIP122.sub` | `Discretes\npn_darlington` | onsemi TIP120-TIP127 (TIP120/D, Rev. 9) | pass 6/6 |  |
| TIP125 | Darlington PNP | onsemi | `sub/TIP125.sub` | `Discretes\pnp_darlington` | onsemi TIP120-TIP127 (TIP120/D, Rev. 9) | pass 6/6 |  |
| TIP127 | Darlington PNP | onsemi | `sub/TIP127.sub` | `Discretes\pnp_darlington` | onsemi TIP120-TIP127 (TIP120/D, Rev. 9) | pass 6/6 |  |
| MPSA13 | Darlington NPN | onsemi | `sub/MPSA13.sub` | `Discretes\npn_darlington` | onsemi MPSA13/MPSA14 (MPSA13/D) | pass 5/5 |  |
| MPSA14 | Darlington NPN | onsemi | `sub/MPSA14.sub` | `Discretes\npn_darlington` | onsemi MPSA13/MPSA14 (MPSA13/D) | pass 5/5 |  |
| BC517 | Darlington NPN | onsemi | `sub/BC517.sub` | `Discretes\npn_darlington` | onsemi BC517 (BC517/D) | pass 4/4 |  |
| J310 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi J309/J310 (J309/D) | pass 3/3 | J310 |
| MMBFJ310 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi MMBFJ309L/MMBFJ310L | pass 3/3 |  |
| J111 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi J111/J112/J113 (J111/D) | pass 4/4 | J111 |
| J112 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi J111/J112/J113 (J111/D) | pass 4/4 | J112 |
| J113 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi J111/J112/J113 (J111/D) | pass 4/4 | J113 |
| 2N5457 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi 2N5457 (2N5457/D) | pass 3/3 |  |
| 2N5458 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi 2N5457 (2N5457/D) | pass 3/3 |  |
| 2N5459 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi 2N5457 (2N5457/D) | pass 3/3 |  |
| 2N5484 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi 2N5484/2N5485/2N5486 | pass 3/3 | 2N5484 |
| 2N4416 | JFET N | Vishay | `cmp/standard.jft` | `njf` | Vishay 2N4416/2N4416A/SST4416 | pass 3/3 | 2N4416 |
| MMBF4416 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi MMBF4416/PN4416 | pass 3/3 |  |
| 2N3819 | JFET N | Fairchild | `cmp/standard.jft` | `njf` | Fairchild/onsemi 2N3819 | pass 3/3 |  |
| MPF102 | JFET N | onsemi | `cmp/standard.jft` | `njf` | onsemi MPF102 | pass 3/3 |  |
| BF245A | JFET N | NXP | `cmp/standard.jft` | `njf` | NXP BF245A/B/C | pass 3/3 |  |
| J175 | JFET P | onsemi | `cmp/standard.jft` | `pjf` | onsemi J174-J177 (J174/D) | pass 4/4 | J175 |
| J270 | JFET P | Vishay | `cmp/standard.jft` | `pjf` | Vishay J270/J271 | pass 3/3 |  |
| 2N5460 | JFET P | onsemi | `cmp/standard.jft` | `pjf` | onsemi 2N5460-2N5462 | pass 3/3 | 2N5460 |
| 2N7000 | MOSFET N | onsemi | `cmp/standard.mos` | `nmos` | onsemi 2N7000/2N7002/NDS7002A (NDS7002A/D, Rev. 3) | pass 17/17 |  |
| 2N7002 | MOSFET N | onsemi | `cmp/standard.mos` | `nmos` | onsemi 2N7000/2N7002/NDS7002A (NDS7002A/D, Rev. 3) | pass 17/17 | 2N7002 |
| BS170 | MOSFET N | onsemi | `cmp/standard.mos` | `nmos` | onsemi BS170/MMBF170 | pass 14/14 |  |
| BSS138 | MOSFET N | onsemi | `cmp/standard.mos` | `nmos` | onsemi BSS138 (BSS138/D) | pass 16/16 |  |
| BSS84 | MOSFET P | onsemi | `cmp/standard.mos` | `pmos` | onsemi BSS84 (BSS84/D, Rev. 5) | pass 10/10 | BSS84 |
| AO3400A | MOSFET N | AOS | `cmp/standard.mos` | `nmos` | Alpha & Omega AO3400A (Rev 3.1, July 2023) | pass 17/17 |  |
| AO3400 | MOSFET N | AOS | `cmp/standard.mos` | `nmos` | Alpha & Omega AO3400A (Rev 3.1, July 2023) | pass 17/17 |  |
| IRLML6344 | MOSFET N | Infineon | `cmp/standard.mos` | `nmos` | Infineon/IR IRLML6344TRPbF (2014-12-19) | pass 13/13 | IRLML6344 |
| IRF530N | MOSFET N | Infineon | `cmp/standard.mos` | `nmos` | Infineon/IR IRF530NPbF | pass 11/11 |  |
| IRF540N | MOSFET N | Infineon | `cmp/standard.mos` | `nmos` | Infineon/IR IRF540NPbF | pass 11/11 |  |
| IRFZ44N | MOSFET N | Infineon | `cmp/standard.mos` | `nmos` | Infineon/IR IRFZ44NPbF | pass 11/11 | IRFZ44N |
| IRLZ44N | MOSFET N | Infineon | `cmp/standard.mos` | `nmos` | Infineon/IR IRLZ44NPbF | pass 13/13 |  |
| IRF3205 | MOSFET N | Infineon | `cmp/standard.mos` | `nmos` | Infineon/IR IRF3205PbF | pass 11/11 |  |
| FQP30N06L | MOSFET N | onsemi | `cmp/standard.mos` | `nmos` | onsemi FQP30N06L | pass 17/17 |  |
| IRF9540N | MOSFET P | Infineon | `cmp/standard.mos` | `pmos` | Infineon/IR IRF9540NPbF | pass 10/10 |  |
| IRF4905 | MOSFET P | Infineon | `cmp/standard.mos` | `pmos` | Infineon/IR IRF4905PbF | pass 10/10 |  |
| EPC2045 | GaN FET N | EPC | `cmp/standard.mos` | `nmos` | EPC EPC2045 eGaN FET (rev. 2025-02-04) | pass 15/15 |  |
| AO3401A | MOSFET P | AOS | `cmp/standard.mos` | `pmos` | Alpha & Omega AO3401A (Rev 3.1, December 2023) | pass 15/15 |  |
| DMG2302U | MOSFET N | Diodes Inc. | `cmp/standard.mos` | `nmos` | Diodes Inc. DMG2302U (DS31838 Rev. 5-3) | pass 12/12 |  |
| DMP2305U | MOSFET P | Diodes Inc. | `cmp/standard.mos` | `pmos` | Diodes Inc. DMP2305U (DS31737 Rev. 8-2) | pass 14/14 |  |
| IRLML2502 | MOSFET N | Infineon | `cmp/standard.mos` | `nmos` | Infineon/IR IRLML2502PbF | pass 13/13 |  |
| IRLML6402 | MOSFET P | Infineon | `cmp/standard.mos` | `pmos` | Infineon/IR IRLML6402PbF | pass 13/13 |  |
| BSS123 | MOSFET N | onsemi | `cmp/standard.mos` | `nmos` | onsemi BSS123 (BSS123/D, Rev. 12) | pass 16/16 |  |
| NTR4101P | MOSFET P | onsemi | `cmp/standard.mos` | `pmos` | onsemi NTR4101P (NTR4101P/D, Rev. 13) | pass 16/16 |  |
| EPC2036 | GaN FET N | EPC | `cmp/standard.mos` | `nmos` | EPC EPC2036 eGaN FET (2022) | pass 16/16 |  |
| EPC2001C | GaN FET N | EPC | `cmp/standard.mos` | `nmos` | EPC EPC2001C eGaN FET (2025) | pass 16/16 |  |
| C3M0065090D | SiC MOSFET N | Wolfspeed | `cmp/standard.mos` | `nmos` | Wolfspeed C3M0065090D SiC MOSFET (Rev. 08, September 2024) | pass 11/11 |  |
| C3M0280090D | SiC MOSFET N | Wolfspeed | `cmp/standard.mos` | `nmos` | Wolfspeed C3M0280090D SiC MOSFET (Rev. 05, September 2024) | pass 11/11 |  |
| IRGB4062 | IGBT | Infineon | `models/igbt.lib` | `Misc\nigbt` | Infineon/IR IRGB4062DPbF (2013-07-17), IGBT section only (the co-packed diode is not modelled) | pass 5/5 |  |
<!-- discretes:end -->

## ICs

Pins are listed in subcircuit (SpiceOrder) order. Each part has a test circuit in
`conformance/circuits/library/<part>.cir` (plus `<part>_ac.cir` for the op amps' AC checks and `TLV3501_hyst.cir`).
The circuit's `* expect:` lines give datasheet targets for its `.meas` results, and it has an
LTspice golden in `conformance/golden/library/`.

| Category | Part | Pins | What it is | Datasheet basis |
|---|---|---|---|---|
| OpAmps | `opamp` | In- In+ OUT | Ideal single-pole op amp (Aol, GBW), no supply pins | none (ideal) |
| OpAmps | `GenericOpAmp` | In+ In- V+ V- OUT | Op amp with supply pins. Every figure is a parameter. The defaults are near ideal. | none (generic) |
| OpAmps | `LM358` | In+ In- V+ V- OUT | Single-supply bipolar op amp: 0.7 MHz, 0.3 V/us | TI LM358 (SLOS068) |
| OpAmps | `TL072` | In+ In- V+ V- OUT | JFET-input op amp: 3 MHz, 13 V/us | TI TL07x (SLOS080) |
| OpAmps | `MCP6002` | In+ In- V+ V- OUT | Rail-to-rail I/O CMOS op amp: 1 MHz, 100 uA | Microchip MCP600x (DS20001733) |
| OpAmps | `OPA100M` | In+ In- V+ V- OUT | Fast voltage-feedback op amp: 100 MHz, 300 V/us | generic 100 MHz-class figures |
| Comparators | `LM393` | In+ In- V+ V- OUT | Open-collector comparator: 1.3 us | TI LM393 (SLCS005) |
| Comparators | `TLV3501` | In+ In- V+ V- OUT | Push-pull comparator: 4.5 ns, 6 mV hysteresis | TI TLV3501 (SBOS321) |
| Misc | `NE555` | GND TRIG OUT RST CV THRS DIS Vcc | 555 timer, bipolar | TI NE555 (SLFS022) |
| Misc | `XTAL4` | X1 CASE1 X2 CASE2 | Quartz crystal (BVD), 4-pad SMD package | typical 16 MHz crystal figures |
| References | `TL431` | K A REF | Adjustable shunt regulator, 2.495 V | TI TL431 (SLVS543) |
| References | `REF3025` | IN OUT GND | 2.5 V series reference | TI REF30xx (SBAS284) |
| PowerProducts | `LM1117-3.3` | IN OUT GND | 800 mA LDO, fixed 3.3 V | TI LM1117 (SNOS412) |
| PowerProducts | `LM1117-5.0` | IN OUT GND | 800 mA LDO, fixed 5.0 V | TI LM1117 (SNOS412) |
| PowerProducts | `LM317` | IN ADJ OUT | 1.5 A adjustable regulator | TI LM317 (SLVS044) |
| PowerProducts | `GenericBuck` | VIN EN FB COMP SW GND | Peak-current-mode buck controller with a 3 A switch, 500 kHz | generic 4.5-36 V buck figures |
| PowerProducts | `UCC27517` | VDD GND IN+ IN- OUT | 4 A low-side gate driver | TI UCC27517 (SLUSAY0) |
| Optos | `LTV817` | A K C E | Phototransistor optocoupler. CTR is a parameter. | Lite-On LTV-817 |
| Digital | `74HC00` | A B Y VCC GND | 2-input NAND | Nexperia 74HC00 |
| Digital | `74HC02` | A B Y VCC GND | 2-input NOR | Nexperia 74HC02 |
| Digital | `74HC04` | A Y VCC GND | Inverter | Nexperia 74HC04 |
| Digital | `74HC14` | A Y VCC GND | Schmitt-trigger inverter | Nexperia 74HC14 |
| Digital | `74HC74` | D CP SD RD Q QN VCC GND | D flip-flop with active-low set and reset | Nexperia 74HC74 |
| Switches | `74HC4066` | Y Z E VCC GND | Bilateral analog switch | Nexperia 74HC4066 |
| Switches | `74HC4051` | Y0..Y7 Z S0 S1 S2 E VCC VEE GND | 8-channel analog multiplexer | Nexperia 74HC4051 |

Added by the library-2 workstream (models from `tools/gen_ics.py` unless noted, test circuits
from `tools/ic_tests.py`):

| Category | Part | Pins | What it is | Datasheet basis |
|---|---|---|---|---|
| OpAmps | `LM324` | In+ In- V+ V- OUT | Single-supply bipolar quad op amp: 1.2 MHz, 0.5 V/us, 35 nV/rtHz | TI LM324 (SLOS066AE) |
| OpAmps | `OPA2134` | In+ In- V+ V- OUT | FET-input audio op amp: 8 MHz, 20 V/us, 8 nV/rtHz, 3 fA/rtHz | TI OPA134/2134/4134 (SBOS058B) |
| OpAmps | `OPA350` | In+ In- V+ V- OUT | Rail-to-rail I/O CMOS op amp: 38 MHz, 22 V/us, 7 nV/rtHz | TI OPA350 (SBOS099D) |
| OpAmps | `OPA376` | In+ In- V+ V- OUT | Precision RRIO CMOS op amp (AD8605 class): 5 uV, 5.5 MHz, 7.5 nV/rtHz | TI OPA376 (SBOS406G) |
| OpAmps | `OPA211` | In+ In- V+ V- OUT | Ultra-low-noise bipolar op amp (LT1028 class): 1.1 nV/rtHz, 80 MHz | TI OPA211 (SBOS377L) |
| OpAmps | `NE5532` | In+ In- V+ V- OUT | Low-noise bipolar audio op amp: 12 MHz, 5 nV/rtHz | TI NE5532 (SLOS075K) |
| OpAmps | `INA128` | RG1 IN- IN+ V- REF OUT V+ RG2 | Instrumentation amplifier, G = 1 + 50k/RG (three op amps) | TI INA128/INA129 (SBOS051G) |
| OpAmps | `INA333` | RG1 IN- IN+ V- REF OUT V+ RG2 | Micropower rail-to-rail instrumentation amplifier, G = 1 + 100k/RG | TI INA333 (SBOS445C) |
| CurrentMonitors | `INA180A1`..`A4` | OUT GND IN+ IN- VS | Current-sense amplifier, gain 20/50/100/200, -0.2 to 26 V common mode | TI INA180 (SBOS741H) |
| Comparators | `LM339` | In+ In- V+ V- OUT | Open-collector quad comparator: 1.3 us | TI LM339 (SLCS006Z) |
| Comparators | `LM2903` | In+ In- V+ V- OUT | Open-collector comparator (automotive LM393) | TI LM393/LM2903 (SLCS005AH) |
| Comparators | `LM311` | In+ In- V+ V- COL EMIT | Comparator with open collector and emitter pin: 165 ns | TI LM111/211/311 (SLCS007K) |
| Comparators | `TLV3201` | In+ In- V+ V- OUT | Micropower push-pull comparator: 40 ns, 40 uA, 1.2 mV hysteresis | TI TLV3201 (SBOS561C) |
| PowerProducts | `LM7805`, `LM7812`, `LM7815` | IN OUT GND | 1.5 A positive fixed regulators, foldback current limit | TI LM340/LM78xx (SNOSBT0L) |
| PowerProducts | `LM7905`, `LM7912`, `LM7915` | IN OUT GND | 1.5 A negative fixed regulators (IN and OUT negative) | TI LM79xx (SNOSBQ7C) |
| PowerProducts | `AMS1117-3.3`, `AMS1117-5.0` | IN OUT GND | 1 A LDO, 1.1 V dropout | Advanced Monolithic Systems AMS1117 |
| PowerProducts | `GenericBoost` | VIN EN FB COMP SW GND | Peak-current-mode boost regulator, 600 kHz, 2.5 A switch (`sub/GenericBoost.sub`) | generic 2.7-24 V boost figures |
| PowerProducts | `GenericBuckBoost` | VIN EN FB COMP SW1 SW2 VOUT GND | Four-switch synchronous buck-boost, 1 MHz, 2 A (`sub/GenericBuckBoost.sub`) | generic 2.5-5.5 V buck-boost figures |
| PowerProducts | `UC3843` | COMP VFB ISENSE RT/CT GND OUTPUT VCC VREF | Current-mode PWM controller for flyback/forward/boost (`sub/UC3843.sub`) | TI UC184x (SLUS223H) |
| References | `LM4040-2.5`, `-4.1`, `-5.0` | K A | Precision micropower shunt references | TI LM4040 (SLOS456Q) |
| Optos | `4N35` | A K C E B | Phototransistor optocoupler with base pin, CTR parameter (`sub/4N35.sub`) | Vishay 4N35 (81181) |
| Optos | `6N137` | A K VCC VE VO GND | 10 MBd logic-output optocoupler with enable; AND A-device (`sub/6N137.sub`) | Vishay 6N137 (84732) |
| Sensors | `DRV5055A1`..`A4` | VCC OUT GND B | Ratiometric linear Hall sensor, 100/50/25/12.5 mV/mT at 5 V | TI DRV5055 (SBAS640C) |
| Sensors | `DRV5023FA`, `AJ`, `BI` | VCC OUT GND B | Unipolar Hall switch, open drain; SCHMITT A-device | TI DRV5023 (SLIS151G) |
| Digital | `74LVC1G00`, `1G04`, `1G08`, `1G14`, `1G32` | A [B] Y VCC GND | Single LVC gates, 24 mA, 5 V tolerant inputs; A-devices | TI SN74LVC1Gxx (SCES212AC, SCES214AF, SCES217AA, SCES218AA, SCES219W) |
| Digital | `74LVC1G74` | D CLK PRE CLR Q QN VCC GND | LVC D flip-flop with preset and clear; DFLOP A-device | TI SN74LVC1G74 (SCES794G) |

Notes on the library-2 parts:

- **Hall sensors:** the field is the voltage on pin `B` (1 V = 1 mT, positive for a south pole),
  so a magnet is a voltage source on that pin.
- **Noise:** the new op amps, in-amps, INA180 and DRV5055 carry white input noise (resistor
  thermal noise, buffered by an E source: LTspice leaves out the noise of a resistor that only
  B-sources read, see `re/docs/spec/answers.md`). The `_noise` and `_inoise` circuits check it
  with `.noise`. 1/f noise is not modelled.
- **AD8605 and LT1028 classes:** LTspice ships its own `AD8605` and `LT1028` symbols and models,
  and analog.com datasheets could not be fetched for fitting, so the library covers these
  classes with TI parts whose datasheets it cites (OPA376 and OPA211).
- **OPA211:** one 80 MHz gain-bandwidth for every gain; the datasheet's 45 MHz at G = 1 is not
  reproduced.
- **UC3843:** `UC3843_flyback.cir` is an application check (24 V to 5 V, 1 A non-isolated
  flyback), not a datasheet table.

Each model's header lists what it does not model, for example noise, temperature drift and
input common-mode limits.

### Checking the IC models

```sh
cargo build --release -p tspice-cli
python3 library/tools/gen_ics.py; python3 library/tools/ic_tests.py   # regenerate models, symbols, circuits
python3 library/tools/check_ics.py              # tspice vs the datasheet targets
python3 library/tools/check_ics.py --oracle     # also show LTspice's values (local oracle)
python3 library/tools/check_ics.py --goldens    # regenerate conformance/golden/library/
cargo run --release -p tspice-conformance -- library   # tspice vs the LTspice goldens
```

## Passives and misc

Each part has a test circuit in `conformance/circuits/library/` whose `* check:` lines
state the datasheet targets and tolerances; `python3 library/tools/check_library.py` runs
them (add `--oracle` to run LTspice instead).

Generated or copied by `library/tools/gen_passives_misc.py` (symbols, `cmp/`
databases, and the conformance copies of the model files).

### Part models (`sub/`)

| Part | Model file | Symbol (`sym/`) | What it models | Source |
|---|---|---|---|---|
| `mlcc_dcbias` (generic) | capacitors.sub | Passives/cap_dcbias | Class-II MLCC: charge law Q = C0·Vh·atan(V/Vh) (DC-bias derating), ESR, ESL, leakage | — |
| `GRM188R71H104K` | capacitors.sub | Passives/cap_dcbias | 100 nF 50 V X7R 0603 | Murata GRM188R71H104KA93 datasheet, DC-bias and impedance charts |
| `GRM31CR71E106K` | capacitors.sub | Passives/cap_dcbias | 10 µF 25 V X7R 1206 | Murata GRM31CR71E106KA12 datasheet, DC-bias and impedance charts |
| `cap_esr` (generic) | capacitors.sub | Passives/cap_film | Linear C with ESR, ESL, leakage | — |
| `ALU_1000U_16V` | capacitors.sub | Passives/polcap_alu | 1000 µF 16 V low-ESR electrolytic | Low-impedance series tables (Panasonic FR / Nichicon HE class) |
| `FILM_1U_63V` | capacitors.sub | Passives/cap_film | 1 µF 63 V PET film | WIMA MKS 2 class datasheet |
| `ind_softsat` (generic) | inductors.sub | Passives/inductor_sat | Flux = L0·Ik·atan(i/Ik) soft saturation, DCR, Cpar | — |
| `ind_hardsat` (generic) | inductors.sub | Passives/inductor_sat | Flux = L0·I0·tanh(i/I0) ferrite saturation | — |
| `XGL5050_103` | inductors.sub | Passives/inductor_sat | 10 µH molded power inductor | Coilcraft XGL5050 table (L, DCR, SRF, Isat 10/20/30 %) |
| `XAL5050_103` | inductors.sub | Passives/inductor_sat | 10 µH molded power inductor | Coilcraft XAL5050 table |
| `EE25_N87_50T` | inductors.sub | Passives/inductor_sat | Gapped ferrite core, hysteretic Chan model | TDK N87 material and E 25/13/7 core datasheets |
| `XFMR_GDT_1T1` | transformers.sub | Passives/xfmr_1to1 | 1:1 gate-drive transformer | Gate-drive transformer class tables |
| `XFMR_FLYBACK_3W` | transformers.sub | Passives/xfmr_3w | 3-winding flyback (pri/sec/aux) | 5–10 W flyback class tables |
| `XFMR_MAINS_230_12` | transformers.sub | Passives/xfmr_mains | 230 V : 12 V 10 VA 50/60 Hz | 10 VA EI 42 class datasheets |
| `bead` (generic) | beads.sub | Passives/bead | Rdc + (L ‖ R ‖ C) bead | — |
| `BLM18PG221SN1` | beads.sub | Passives/bead | 220 Ω @ 100 MHz bead | Murata datasheet |
| `BLM18AG601SN1` | beads.sub | Passives/bead | 600 Ω @ 100 MHz bead | Murata datasheet |
| `fuse` (generic) | protection.sub | Passives/fuse | I²t thermal fuse, latches open | — |
| `FUSE_F1A` | protection.sub | Passives/fuse | 1 A fast 5×20 mm | IEC 60127-2 sheet 1 / Littelfuse 217 opening times |
| `ptc_fuse` (generic) | protection.sub | Passives/ptc_fuse | Self-heating PPTC | — |
| `MF_R050` | protection.sub | Passives/ptc_fuse | 0.5 A hold PPTC | Bourns MF-R datasheet table |
| `varistor` (generic) | varistor.sub | Misc/xvaristor | MOV, I = 1 mA·(V/Vn)^α | — |
| `S14K275` | varistor.sub | Misc/xvaristor | 275 Vrms disc MOV | TDK SIOV datasheet table |
| `ntc` (generic) | thermistors.sub | Passives/thermistor_ntc | Beta-model NTC with self-heating | — |
| `NTCLE100E3103` | thermistors.sub | Passives/thermistor_ntc | 10 k NTC, B25/85 = 3977 K | Vishay NTCLE100E3 datasheet (doc. 29049) |
| `potentiometer` | potentiometer.sub | Passives/potentiometer | Linear or audio taper, wiper resistance | Taper definitions (A taper 10 % at mid) |
| `relay_spdt` (generic) | relays.sub | Passives/relay_spdt | Coil R+L, hysteretic contacts, armature lag | — |
| `G5V_1_DC5` | relays.sub | Passives/relay_spdt | 5 V SPDT signal relay | Omron G5V-1 coil table |
| `crystal` (generic) | resonators.sub | Passives/crystal | BVD crystal from Fl, CL, C1, R1, C0 | — |
| `FC135_32K768` | resonators.sub | Passives/crystal | 32.768 kHz tuning fork | Epson FC-135 sheet (C1, C0, ESR) |
| `XTAL_16M_HC49` | resonators.sub | Passives/crystal | 16 MHz HC-49/US | HC-49/US class tables |
| `CERRES_4M` | resonators.sub | Passives/crystal | 4 MHz ceramic resonator | Murata CERALOCK application manual class constants |
| `speaker` (generic) | transducers.sub | Passives/speaker | Thiele-Small electrical equivalent | Small, JAES 1972 |
| `SPK_8R_WOOFER` | transducers.sub | Passives/speaker | 8 Ω 6.5" woofer | Typical woofer T/S figures |
| `piezo` (generic) | transducers.sub | Passives/piezo | BVD piezo | — |
| `PIEZO_7BB_20_6` | transducers.sub | Passives/piezo | 20 mm piezo diaphragm | Murata 7BB-20-6 datasheet |
| `liion` (generic) | battery.sub | Passives/battery_liion | SOC-integrating OCV table + R0 + RC | Chen & Rincón-Mora 2006 model form |
| `NCR18650B` | battery.sub | Passives/battery_liion | 3350 mAh 18650 | Panasonic NCR18650B datasheet |
| `solar_panel` (generic) | solar.sub | Passives/solar_panel | Single-diode PV model, irradiance G | — |
| `SOLAR_36C_100W` | solar.sub | Passives/solar_panel | 36-cell 100 W panel | Typical STC datasheet figures (fit: `tools/fit_solar.py`) |
| `DC_motor` | DC_motor.lib | GeneralPurpose/Motor/DCMotor/DC_motor | Brushed DC motor (R, L, Ke, J, B); LTspice symbol-compatible | Textbook machine equations |
| `neonbulb` | neonbulb.sub | Misc/neonbulb | Neon lamp (strike/hold/Zon/Ihold/Tau); LTspice symbol-compatible | NE-2 class behaviour |

`varistor`, `potentiometer` and `neonbulb` live in files named after the
subcircuit, so they also resolve when a netlist calls them without a `.lib`.

### Component databases (`cmp/`)

LTspice's binary record format (MFC CArchive, see
`re/docs/formats/component-db.md`), our own entries:

- `standard.cap`: 14 capacitors (Murata MLCC C0G/X5R/X7R, generic electrolytics,
  film) with V, Irms, Rser, Lser.
- `standard.ind`: 6 inductors (Coilcraft XGL5050-103, XAL5050-103, generic values)
  with Ipk, Rser, Cpar.
- `standard.bead`: the two Murata beads (L, Ipk, Rser, Rpar, Cpar), for the
  LTspice-style `FerriteBead` symbol (an `L` with Rser/Rpar/Cpar).
- `standard.res`: IEC 60063 E96 values 10 Ω .. 1 MΩ (1 %, 0.1 W).

### LTspice-compatible symbols added

Pin names, positions, order and netlisting attributes match LTspice's symbols
of the same name; the drawings are ours. Top level: `FerriteBead`,
`FerriteBead2`, `npn3`, `fra`, `fraprobe`. `Misc/`: `battery`, `cell`,
`signal`, `xtal`, `fixedind`, `EuropeanCap`, `EuropeanPolcap`,
`EuropeanResistor`, `Epoly`, `Gpoly`, `urc`, `urc2`, `PIGBT`, `neonbulb`,
`xvaristor`, `DIAC`, `SCR`, `TRIAC`, `triode`, `tetrode`, `pentode`, `DIP8`,
`DIP10`, `DIP14`, `DIP16`, `DIP20`. `GeneralPurpose/Motor/DCMotor/DC_motor`.
`SpecialFunctions/odev`, `odev2` (the U+00D6 transconductance device, UTF-8 like
`fraprobe`; `tools/gen_adevices.py`).

Pending: the A-device symbols (`Digital/` `and`, `or`, `xor`, `buf`, `buf1`,
`inv`, `schmitt`, `schmtbuf`, `schmtinv`, `diffschmitt`, `diffschmtbuf`,
`diffschmtinv`, `dflop`, `srflop`, `counter`, `phidet`; `SpecialFunctions/`
`ota`, `ota2`, `mota`, `mota2`, `mota3`, `mota8`, `modulate`, `modulate2`,
`sample`, `varistor`). `gen_adevices.py --with-adevices` writes them, and their
netlists match LTspice's node order. Like LTspice's own symbols, they leave
gaps in SpiceOrder, and the shipped-symbol test in
`crates/tspice-schematic/tests/library_symbols.rs` rejects those gaps. They
get committed once that test allows gaps for Prefix `A`.

`conformance/circuits/schematic/ts_primitives.asc` places every added
non-A-device symbol with a label on each pin; its LTspice `-netlist` golden
(`conformance/golden/netlist/ts_primitives.net`) matches ours line for line.
For A-devices, LTspice ties unconnected and absent pins to the com net. Our
netlister uses `0` for them (re/docs/spec/answers.md). `DC_motor` is left out of that schematic because
LTspice's batch netlister exits with an error on it.
The symbols in `Passives/` are our own (no LTspice counterpart).

Not added (they need ADI model libraries with fixed subcircuit names, or are
IC symbols): `ISO7637-2`, `ISO16750-2`, `SOAtherm-*`, `Misc/NE555` variants
other than `Misc/NE555` itself (which is under [ICs](#ics)), `Misc/TowTom2`, `Misc/LT5400-*`, `Misc/LT5401`, `Misc/GS61008P`.
