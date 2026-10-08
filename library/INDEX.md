# TurboSpice library index

TurboSpice ships its own clean-room library, so schematics simulate without an LTspice
installation. Everything here is our own work. The symbol artwork is drawn by us, and the
models are behavioural macromodels whose parameters come from typical figures in public
datasheets. Each model file names its datasheet. No vendor SPICE model, symbol or LTspice
library file has been copied.

## Layout

| Folder | Contents |
|---|---|
| `sym/<Category>/*.asy` | Symbols. Where LTspice ships a symbol with the same name (for example `Misc/NE555`), the pin names, order and positions match it, so existing `.asc` files connect and netlist the same way. |
| `sub/*.sub` | Subcircuit models for the ICs below. Each IC symbol sets `SpiceModel <part>.sub`, so the netlister adds `.lib <part>.sub`, and the elaborator finds that file in `sub/`. |
| `cmp/standard.*` | Discrete device model catalogs: diodes, BJTs, MOSFETs and JFETs. See `models/PROVENANCE.md`. ICs are subcircuits, so they have no `cmp/` entries. Their parts list is the table below. |
| `models/` | Provenance notes and the datasheet figures behind the discrete models. |
| `tools/` | Generators and checks: `gen_primitives.py` (primitive symbols), `gen_ics.py` + `ic_symbols.py` (op amp and comparator models, all IC symbols), `fit_models.py` (discrete models), `check_ics.py` (datasheet checks for the IC models). |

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

Each model's header lists what it does not model, for example noise, temperature drift and
input common-mode limits.

## Checking the models

```sh
cargo build --release -p tspice-cli
python3 library/tools/check_ics.py              # tspice vs the datasheet targets
python3 library/tools/check_ics.py --oracle     # also show LTspice's values (local oracle)
python3 library/tools/check_ics.py --goldens    # regenerate conformance/golden/library/
cargo run --release -p tspice-conformance -- library   # tspice vs the LTspice goldens
```
