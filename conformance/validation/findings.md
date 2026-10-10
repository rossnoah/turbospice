## Findings

What the held-out data showed about the library, and what was done. Only clear model errors
were fixed (a fitting input that contradicts its own cited datasheet, or a parameter that
contradicts the device physics in the literature). Every other mismatch is left in place
and listed here, so the score stays honest evidence.

### Fixed

The "before" scores were measured on this dataset before the fix. The checks stay in the
dataset, but they are no longer independent evidence for the parameter that was fixed.

| # | Model error | Evidence | Fix | Score before -> after |
|---|---|---|---|---|
| F1 | Every Schottky diode used the silicon p-n temperature parameters (EG = 1.11 eV, XTI = 3) | 1N5817 VF fell 0.27 V from 25 to 125 C at 0.1 A (Vishay Fig. 3: 0.08 V); IR at 125 C 48 mA (Fig. 4: 8.8 mA) | `Eg=0.69 Xti=2` for `type=schottky` in `library/tools/fit_models.py`, the SPICE values for a metal-semiconductor barrier (SPICE2/SPICE3 user's guides; Massobrio & Antognetti) | 1N5817 8/14 -> 9/14 |
| F2 | UF4005-UF4007 were fitted to CJ = 10 pF at 4 V; the cited Vishay table says 17 pF (UF4001-4004 had it right) | all four CJ(VR) points of Vishay Fig. 7 were 15-35 % low | fitting input corrected to 17 pF in `datasheet_figures.json` | UF4007 3/14 -> 7/14 |
| F3 | Silicon VDMOS models had no temperature coefficient on Rd and Rs, which carry most of RDS(on), so RDS(on) rose only 9 % from 25 to 150 C | IRF540N Fig. 4: x2.47 at 150 C; 2N7002 (Nexperia) Fig. 8: x1.86 | Rd and Rs follow the lattice-limited mobility, mu ~ T^-2.42 (electrons) or T^-2.2 (holes) (Sze & Ng, sec. 1.5), as VDMOS `Trd1/Trd2/Trs1/Trs2`; GaN and SiC parts keep the defaults. LTspice gives the same RDS(on) at 150 C as tspice (oracle) | IRF540N 15/30 -> 18/30, 2N7002 8/11 -> 10/11 |
| F4 | TL431: the behavioural error amplifier's internal node wound up to -Vref while the device was off, so it took ~6 us to turn on | Fig. 6-14 pulse response settles in 0.55 us; the model sat at 4.9 V for 5 us | the amplifier's drive is bounded (-50 mV .. 1 V) in `library/sub/TL431.sub` | TL431 1/7 -> 2/7 |
| F5 | (simulator) `tspice run` panicked on an `.op` whose only top-level node is ground (no vectors) | the first BJT validation circuit | `Run::axis` returns an empty axis (`crates/tspice-wave/src/dataset.rs`, unit test) | - |

F3 also moved one check outside: IRF540N's ID at VGS = 7 V and 175 C. The model's transfer
characteristic is far too strong at high VGS (153 A against 99 A at 25 C), so at 7 V its
current is limited by Rd and Rs, which now heat up correctly. The transfer error is the real
problem (see below).

After the fixes the 206 discrete datasheet tests still pass (`discrete_tests.py check`), the
changed test circuits have fresh LTspice goldens, and the library conformance run is unchanged
(339 pass, 7 known-diff).

### Model errors not fixed

Each of these needs a new fitting target. Held-out data cannot be that target without ceasing
to be held out, so they are recommendations for the next fitting round: move the named
quantity into the fitting set, and find new held-out data for it.

| Area | What the data shows | Why not fixed here |
|---|---|---|
| Diode reverse leakage | 1N4148 IR at 25 C is 100x low (110 pA vs ~10 nA), UF4007 50x low, 1N5817 10x low. The models have only the ideal diffusion current, no generation current (ISR/NR) | leakage is not a fitting target |
| Rectifier series resistance | Rs from a three-point VF fit up to 1 A extrapolates badly: 1N4007 VF at 10 A 2.03 V (Fig. 2: 1.20 V), UF4007 at 3 A 2.31 V (1.80 V) | needs a high-current VF point in the fit |
| Rectifier capacitance law | M = 0.33 (graded junction) for silicon rectifiers; Diodes Fig. 4 shows M ~ 0.5 (1N4007 C at 1 V 11 pF vs 20 pF; at 100 V 2.9 vs 1.6 pF) | needs CJ at two voltages in the fit |
| Zener temperature coefficient | no TBV1, so SZ = 0 at IZT for every BZX84; Nexperia's limits run from -3.5 to +41 mV/K and exclude 0 from 6.2 V up (22 of 30 parts outside) | needs SZ as a fitting target |
| Zener capacitance | one 100 pF value for the whole BZX84 family; Nexperia's maximum is 90 pF at 10 V falling to 45 pF at 39 V (13 parts outside) | per-voltage CT needed in the fit |
| PNP gain at low current | PMBT3906 hFE at 0.1 mA 103 (Nexperia: 222); the onsemi fit's Ise/Ne roll off too early | the fit only had minimum limits below 10 mA |
| Power MOSFET transfer and body diode | IRF540N: ID 2-3x too high above VGS = 4.5 V (one Kp for all VGS), body-diode VSD at 100 A 2.27 V (1.46 V), Crss and Coss at 5 V 30 % low, Miller plateau 4.08 V (4.56 V) | needs the transfer and VSD curves in the fit |
| Op-amp macromodels | LM358: open-loop gain independent of load (100 dB at RL = 20 k, data 114 dB), CMRR 17 dB too high, supply current independent of supply, output stage ideal (VOL 55 mV sinking 1 mA, data 0.73 V; sinks 3.9 mA at 0.2 V, data 30 uA). TL072: output 1 V low into 200-400 ohm. Noise and distortion absent (documented as not modelled) | output-stage and CMRR structure are not in the macromodel |
| Linear regulators | static loops: ripple rejection and output impedance flat with frequency (LM7805 at 100 kHz: 72 dB vs 49 dB, 6.7 mOhm vs 174 mOhm); no load-step transient (LM317 dip 10 mV, data 2.66 V with CL = 0); the LM317 model has no line regulation at all (its cited table gives 0.01 %/V), so its ripple rejection is 130 dB | loop dynamics are not modelled; the LM317 line-regulation omission is a clear error, but its value is a table typical, so adding it is a fitting change (recommended) |
| NE555 | propagation delay 22 ns (Fig. 5-8: 230 ns), supply current 6.5 mA at 10 V (Fig. 5-5: 4.15 mA), timing interval independent of supply (Fig. 5-6: 0.56 %/V) | delay and supply dependence are not fitting targets |
| LM393 | falling-output response with small overdrive: 1.45 us at 5 mV (Fig. 7-3: 0.79 us), 0.28 us at 20 mV (0.52 us); the decision integrator is symmetric | needs both transition directions in the fit |
| UCC27517 | at VDD = 4.5 V the rise time is 8.4 ns (table 16 ns): the output resistances do not scale with VDD; DC pull-up drop 19 mV (50 mV), VOL 12 mV at 10 mA (5 mV typ, 10 mV max) | the fit used only VDD = 12 V edges |
| TL431 | small-signal amplification (the Fig. 6-11 test circuit) 4 dB low at 1 kHz and 15-17 dB high above 100 kHz; never falls to 0 dB (data: 1.7 MHz) | the 20 kHz pole was placed from the reference-impedance figure; the amplifier structure needs a second fit |
| NE5532 | output low saturation 1.0 V (the model's assumed swing) against 1.36 V in the datasheet's measured application circuit | the swing was an assumption, now contradicted by data |

What held up: the BJT models fitted to onsemi data match Nexperia's PMBT3904/PMBT3906
temperature curves (hFE ratios and VBE drift at -55 and 150 C: 10 of 10 for each), the
1N4148 forward-voltage drift at -40 and 150 C (8 of 8), every limit of the second-vendor 2N7002
table, and the LM393 response at 20 and 100 mV overdrive (rising).

### Datasheet inconsistencies found

Recorded so that nobody fits to the wrong one:

- TI NE555 (SLFS022K): the table gives 10 mA supply current at 15 V, output low, no load;
  Fig. 5-5 shows 5.0 mA for the same condition. The table gives 0.1 %/V typ, 0.5 %/V max
  monostable supply sensitivity; Fig. 5-6 shows 0.56 %/V. Fig. 6-6 (astable waveforms) is
  a drawing 11 % faster than the datasheet's own equation.
- Diodes Inc. 1N5817 (DS23001): Fig. 2 reads 0.69 V at 1 A for the 1N5817, above the table's
  0.45 V maximum (its pulse is 300 ms).
- TI LM340 (SNOSBT0L): Fig. 13's caption says IOUT = 1 A; its axis shows a 1.5 A step.
- Nexperia's 2N7002 (trench) and onsemi's (planar) are different devices: typical RDS(on)
  2.8 vs 1.2 ohm. Only Nexperia's limits and its temperature shape are used.

### Coverage and gaps

The dataset covers 17 library parts (47 when the 30 BZX84 voltages are counted) and one
application circuit, from 19 vendor datasheets fetched for this purpose. Not yet covered:

- **Switching-regulator efficiency vs load.** The library has no real switching-regulator IC
  (GenericBuck/Boost/BuckBoost are generic), and the UC3843 datasheet's measured off-line
  flyback (SLUS223, section 8.2: load step, ripple, loop gain) depends on a transformer whose
  leakage and core data the datasheet does not give. Building it is the next application
  candidate.
- **Filters built with library op amps.** The TI filter notes with measured responses use op amps
  that are not in the library (TLV9062 in SLOA049, THS3001 in SLOA024).
- **Gate-driver application waveforms.** The UCC27517 turn-on/turn-off oscilloscope shots
  (SLUSAY4D Fig. 26-27) do not label which trace is which clearly enough to digitize.
- **Parts:** MCP6002, OPA2134, OPA350, OPA376, OPA211, INA128, INA333, INA180, LM324, LM311,
  TLV3201, TLV3501, LM1117, AMS1117, LM79xx, LM4040, REF3025, UC3843, the 74HC/74LVC logic, the
  optocouplers, Hall sensors, passives, JFETs, Darlingtons, IGBT and most power MOSFETs. Their
  datasheets (all freely available) list held-out quantities of the same kinds used here.
