# Model library: provenance

TurboSpice ships a clean-room library of discrete semiconductor models, so the component
pickers and the simulator work without an LTspice installation. `library/INDEX.md` lists every
part, with its datasheet and the result of its datasheet test.

- **What ships:**
  - `library/cmp/standard.dio`, `standard.bjt`, `standard.mos` and `standard.jft`: SPICE
    `.model` text, plus the catalog parameters the pickers show (`mfg`, `type`, `Vpk`, `Iave`,
    `Vceo`, `Icrating`, `Vds`, `Ron`, `Qg`). The netlister adds `.lib <library>/cmp/standard.dio`
    (and the others) when a schematic uses D, Q, J or M devices. That is how a part picked by
    name, such as `2N3904`, finds its model.
  - `library/sub/<part>.sub`: darlington transistors.
  - `library/models/igbt.lib`: IGBTs.
- **When it's used:** only when no LTspice library is configured. With an LTspice library,
  its own `cmp/` folder takes over, for both the pickers and the netlist.
- **How it was made:** `library/tools/fit_models.py` fits each model from the datasheet figures
  in `datasheet_figures.json`, using first-order SPICE relations (below). Each entry there
  names its datasheet (`ds`) and the table or figure the numbers came from (`fig`). Nothing
  is copied from vendor SPICE models or from LTspice's component database. These models are
  good for design work at room temperature. For exact results, use the manufacturer's model.
- **How it's checked:** `library/tools/discrete_tests.py` writes one test circuit per part
  (`conformance/circuits/library/<part>.cir`). Each circuit measures the datasheet quantities
  and lists the datasheet value and tolerance for each one. `discrete_tests.py check` runs
  the circuits through `tspice`. The conformance harness also compares them against LTspice
  goldens (the same circuit and model run on LTspice), which tests the simulator rather than
  the model.
- **Comparison with LTspice's own models:** where LTspice ships a model of the same part,
  `discrete_tests.py oracle` runs the test circuit with LTspice's model, loaded from its own
  library at run time. Only the measured numbers are kept (`oracle_compare.json`), and they
  appear as a comment in the test circuit. No LTspice model text is stored.

## Fitting method

| Device | Datasheet figures used | Parameters |
|---|---|---|
| Diode | VF at three currents (typical curve), CT at a bias, trr with its test currents, VRRM | Is, N and Rs solved through the three VF points; Cjo = CT·(1 + VR/Vj)^M; Tt = trr/ln(1 + IF/IR) (charge control; 1N4148/1N914 set by simulating the trr circuit); BV = 1.1·VRRM |
| Zener | VZ at IZT, ZZT, ZZK at IZK, IR at VR, VF limit | BV = VZ − Rs·IZT and IBV = IZT. NBV is the steepest of three slopes: ZZT (typ ≈ 0.6 × limit), ZZK (typ ≈ 0.6 × limit) and the IR limit (aims at ¼ of it) |
| TVS | VBR window at IT, VC at IPP, IR at VRWM, VF at 50 A | LTspice's piecewise-linear diode (Vrev, Rrev, Roff, Vfwd, Ron): VBR centred, VC 15% inside its limit, leakage 1/5 of its limit |
| Varactor | CT at a bias, tuning ratio, Q | M from the ratio (Vj = 0.75 V), Cjo from CT, Rs from Q = 1/(2πfCRs) |
| BJT | hFE points (typical, or limits scaled by the typical/limit ratio at the anchor point), VBE(on), VCE(sat), VBE(sat), fT, Cobo, Cibo, ts | Bf, Ikf and Ise least-squares fitted to the hFE points with the Gummel-Poon DC equations; Is from VBE(on), or from a low-current VBE read off the "On Voltages" figure (`vbe_low`) when VBE(on) is given only at amperes (TIP41C/TIP42C), in which case Rb and Re are solved together from VBE(on) and VBE(sat); Rc from VCE(sat); Rb from VBE(sat); Cjc and Cje referred to zero bias; Tf from fT; Tr from ts by charge control |
| Darlington | hFE, VBE(on), VCE(sat), Cob, internal resistors from the datasheet schematic | Two Gummel-Poon transistors (the driver at a fraction of the area), Is from VBE(on) at 80% of its limit, Bf from the composite hFE typical |
| JFET | IDSS and gfs (or VGS(off) and rDS(on) for switch types) | Vto = −2·IDSS/gfs, Beta = IDSS/Vto², or Beta = 1/(2·abs(Vto)·rDS) |
| MOSFET (VDMOS) | VGS(th), RDS(on) at one or two VGS, gfs or the transfer curve, Ciss, Coss, Crss, Qg, VSD, Qrr | Kp and Rd + Rs from two RDS(on) points (else from gfs); Vto from VGS(th) at its test current; Cgs = Ciss − Crss; Cgdmin, Cgdmax and A from Crss and the total gate charge; Cjo from Coss − Crss; body diode from VSD; Tt = Qrr/IF |
| IGBT (NIGBT) | VCE(on), VGE(th), Qg, Cies | Hefner-model Area, Kp, Vt, Cgs and Tau set by simulating the datasheet conditions; other parameters at their defaults |

Per-part options in `datasheet_figures.json` (library-2 additions):

- `ct_leak_sub`: the capacitance ramp subtracts the DC reverse current first (Schottky diodes
  whose leakage is comparable to C·dV/dt: 1N5820, 1N5821, MBR0520L).
- `sic`: SiC MOSFETs get a body-diode emission coefficient of 4 (the PiN diode's 3 V knee);
  `vsd_vgs` holds the gate at the datasheet's VSD condition (−4 V), since at VGS = 0 the
  channel conducts in the third quadrant; `maxstep` sets a transient maximum step where the
  default leaves the Coss ramp too coarse.
- `vsd_tol` widens the VSD typical check (EPC2036: its reverse conduction is the channel,
  set near VGS(th) by the model).
- BJTs without saturation data (`"vcesat": []`, RF parts such as the BFR92P) get Rc = 2 Ω and
  no VCE(sat) check.
- The MPSH10/MMBTH10 datasheet prints a vendor SPICE model. It was not used: the fit takes
  only the table limits and the typical-characteristics figures, like every other part.

Library-3 (the LTspice-catalogue sweep, 2026-10) adds about 1,950 parts. Their figures were
read by one agent per part (or per zener series) following `library/tools/extraction_brief.md`,
checked value by value against the datasheet by a second agent that downloaded it on its own,
and disputed values settled by a third. Only parts the checker confirmed are merged; parts
whose datasheet lacks a field the fit needs are left out, never filled in. A merged part ships
only if its fitted model meets every datasheet check; the others are listed under `held` in
`datasheet_figures.json` (with the checks they miss) and `fit_models.py` skips them. The per-part
records, with datasheet URLs and notes, are in `library/models/staging/` (and `pilot/`,
`wave1/`). The part *names* follow LTspice's catalogue so existing schematics resolve; every
number comes from the manufacturer's datasheet. Fitting additions for these parts:

- **MOSFET `mtriode`:** when two RDS(on) points and gfs disagree on one square law by more
  than 15%, Kp comes from gfs (saturation) and VDMOS's `mtriode` carries the triode
  conductance the RDS(on) points need.
- **MOSFET source degeneration:** where Rs = Rx/4 would pull the measured gfs = g/(1 + g Rs)
  more than 15% below the datasheet (high-voltage parts, mostly drift resistance), Rs is
  kept below 0.3/gfs and Kp comes from the intrinsic g = gfs/(1 − gfs Rs).
- **MOSFET transfer curves:** VGS(th) is weighted like 25 transfer points when the plain fit
  misses a datasheet typical by more than 15%.
- **BJT VCE(sat) curves:** with two or more typical VCE(sat) points, Br (the intrinsic
  Ebers-Moll part, which sets VCE(sat) at low current) and Rc are fitted to all of them.
- **Rectifiers with forward data only at amperes:** when the three-point fit needs an Is
  above a fifth of the leakage limit (or 1 µA), it is refitted with N ≤ 2, Is under that
  bound and SPICE's high-injection knee `Ikf`.
- **Zener NBV below 1:** sharp low-voltage zeners need it to meet ZZK at IZK.
- **Diode trr calibration:** `library/tools/calibrate_trr.py` sets Tt by simulating the
  datasheet trr circuit when the charge-control estimate misses the typical (the junction
  capacitance dominates Schottky and small fast diodes); the result is stored as `tt` with a
  `tt_note`, as for 1N4148.

Where a datasheet gives only a limit, the fit uses a fraction of it. The fraction is stated
in the fitting code: 0.8 × the limit for RDS(on), 0.75 × for Qg, and 0.5 × for VCE(sat). The
test then checks the limit itself.

## Held-out validation

`conformance/validation/` scores the models against datasheet data they were not fitted to
(temperature behaviour, other operating regions, second-vendor datasheets, measured
application circuits); the result is `docs/validation/REPORT.md`. It led to three changes in
the fitting rules above, each from the literature or the cited datasheet rather than from the
held-out data:

- Schottky diodes get `Eg=0.69 Xti=2` (metal-semiconductor barrier) instead of the silicon
  p-n defaults.
- Silicon VDMOS models get `Trd1/Trd2/Trs1/Trs2` from the lattice-limited mobility law
  (mu ~ T^-2.42 for electrons, T^-2.2 for holes), so RDS(on) rises with temperature; GaN and
  SiC parts keep the defaults.
- UF4005-UF4007 use the cited table's CJ = 17 pF (was mistyped as 10 pF).

## Regenerating

```
python3 library/tools/fit_models.py
python3 library/tools/discrete_tests.py gen
python3 library/tools/discrete_tests.py check
python3 library/tools/discrete_tests.py index
conformance/generate-goldens.sh -j 2 library/     # LTspice goldens (dev machines only)
```

To add a part, add its figures (with `ds` and `fig`) to `datasheet_figures.json`, or add a
`same_as` entry for a package variant, then run the steps above. The app's tests check that
each picker lists at least 10 parts and that a 2N3904 circuit simulates.

## Ideal op amp (`library/sub/opamp.sub`)

- **What ships:** one subcircuit, `opamp` (pins `invin noninvin out`, parameters `Aol` and
  `GBW`), matching the bundled `OpAmps/opamp` symbol.
- **When it's used:** `library/sub` is searched by `.lib` after an LTspice library, so
  `.lib opamp.sub` finds it when no LTspice library is configured. If a netlist calls a
  subcircuit that isn't defined and `library/sub/<name>.sub` exists, the session includes it
  and adds a note to the run's diagnostics, so the op amp works without any `.lib` line.
- **How it was made:** written from the textbook single-pole model: a transconductance `Aol`
  into 1 Ω with a capacitor `Aol/(2π·GBW)` (dominant pole at `GBW/Aol`), buffered by a
  unity-gain VCVS. Nothing is copied from LTspice's library.
