# KiCad hand-off fixtures

Bundles (`tspice.kicad-handoff/1`) for `tests/kicad_import.rs`, `tests/kicad_schemas.rs`,
the CLI/MCP tests and `conformance/circuits/kicad/`. Every design here is our own.

| Folder | Design (`design.circuit`, Cathode's `.circuit` language) | Bundles |
|---|---|---|
| `ldo/` | 2-pin input connector, ferrite bead, AMS1117-3.3, red LED with resistor, RC filter | `block.json` (selection U1, C2, R3, D1 with an explicit `/VIN` supply port, `.tran 2m`), `design.json` (whole design, `.op`) |
| `amp/` | LM358 non-inverting stage (gain 2), clamp diode with `Sim.*` fields, a `Simulation_SPICE:VDC` source | `design.json` (whole design, SPICE text inline), `selection.json` (U1, R1, R2, C4; `+5V` rail at 5 V; explicit `/IN` input) |

`kicad.cir` in each folder is KiCad's own SPICE export of the design, unmodified.

## How they were made

Nothing in the Cathode or KiCad repositories was changed; the steps ran on a copy in `/tmp`.

1. Build the schematic headless with Cathode's compiler, from a `/tmp` copy of the cathode
   repository (KiCad's `kicad-cli` from `/Applications/Cathode.app`):

   ```sh
   npx tsx packages/circuit/src/cli.ts build examples/<name>   # writes <name>.kicad_sch
   ```

   For `amp/`, Cathode's sync kept only some of D2's `Sim.*` fields, so `Sim.Device=D` and
   `Sim.Params=is=4n n=1.9 rs=0.6` were added to the D2 instance in the `.kicad_sch` by hand
   before exporting.

2. Export with KiCad:

   ```sh
   kicad-cli sch export netlist --format spice    -o kicad.cir <name>.kicad_sch
   kicad-cli sch export netlist --format kicadxml -o kicad.xml <name>.kicad_sch
   ```

3. Write the bundle with `gen_bundle.py` (a stand-in for Cathode's `sim_export`; it copies
   parts, pins, electrical types, `Sim.*` fields and nets from `kicad.xml`, and leaves port
   inference to `tspice kicad import`):

   ```sh
   python3 gen_bundle.py --xml kicad.xml --cir ldo/kicad.cir --id ldo-block \
       --refs U1,C2,R3,D1 --label "block ldo" --port "/VIN=supply:DC 5" \
       --analysis ".tran 2m" -o ldo/block.json
   python3 gen_bundle.py --xml kicad.xml --cir ldo/kicad.cir --id ldo-design \
       --label design --analysis .op -o ldo/design.json
   python3 gen_bundle.py --xml kicad.xml --cir amp/kicad.cir --id amp-design --inline \
       --analysis .op -o amp/design.json
   python3 gen_bundle.py --xml kicad.xml --cir amp/kicad.cir --id amp-sel \
       --refs U1,R1,R2,C4 --rail +5V=5 --port "/IN=input:DC 1" -o amp/selection.json
   ```

`kicad.xml` is not kept: it carries KiCad library descriptions that the tests don't need.
