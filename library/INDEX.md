# TurboSpice library index

Our own clean-room library: symbols in `sym/` (ANSI) and `sym-iec/` (IEC
resistor style), models in `sub/`, component databases in `cmp/`. Nothing here
is copied from ADI/LTspice or from vendor model files. Each model's comment
block names the public datasheet (and the table or figure) its parameters were
fitted to. Each part has a test circuit in `conformance/circuits/library/`
whose `* check:` lines state the datasheet targets and tolerances;
`python3 library/tools/check_library.py` runs them (add `--oracle` to run
LTspice instead).

## Passives and misc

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
`SpecialFunctions/odev`, `odev2` (the U+00D6 transconductance device, written
in Windows-1252 as LTspice does; `tools/gen_adevices.py`).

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
IC symbols): `ISO7637-2`, `ISO16750-2`, `SOAtherm-*`, `Misc/NE555*`,
`Misc/TowTom2`, `Misc/LT5400-*`, `Misc/LT5401`, `Misc/GS61008P`.
