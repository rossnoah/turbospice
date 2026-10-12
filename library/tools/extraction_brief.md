# Datasheet extraction brief (agents)

How an agent extracts datasheet figures for one part (or one zener series) into
TurboSpice's clean-room discrete model library. The coordinator merges the
results into `library/models/datasheet_figures.json`, fits them with
`fit_models.py` and tests them with `discrete_tests.py` (datasheet checks, and
LTspice's own model of the same part as a comparison).

## Clean-room rules (mandatory)

- Every number comes from the part's public **manufacturer datasheet** (an
  archived copy of that same datasheet is fine when the maker no longer hosts
  it). Tables and typical-characteristic figures only.
- Never read anything under `re/` in the repo. Never read any LTspice file
  (`standard.mos/.dio/.bjt/.jft`, LTspice `lib/` folders) anywhere on disk.
- Never download or open a vendor SPICE model. Datasheet sourcing rules:
  - Prefer direct PDF links from search results, and the manufacturer's
    datasheet URL patterns.
  - On a product page, only follow a link whose URL or link text says
    "datasheet" / "data sheet" / "DS". Never follow or fetch a link whose URL
    or text mentions "spice", "model", "pspice", "simulation", "ibis", ".lib",
    ".mod", ".cir", ".sub", ".txt", ".zip".
  - Never search for "<part> spice" or "<part> model".
  - Never guess or brute-force document numbers in a manufacturer's URL
    scheme (e.g. `vishay.com/docs/<number>/...`, `vishay.com/doc?<number>`):
    Vishay serves SPICE models and R-C thermal models under the same scheme.
    If search finds no datasheet, write status "no_datasheet".
  - Before reading a downloaded file, check it is a PDF datasheet
    (`file`, first page text). If you opened a model by mistake: STOP, delete
    it, write status "contaminated" with an empty entry.
- Never use catalog values from LTspice or third-party SPICE/model sites.

## No invented values

- Do not assume, estimate or fill in any value that is not printed in the
  datasheet (table or curve). No "geometric mean of limits", no "generic
  curve", no guessed capacitance.
- Exceptions: the library-wide defaults existing entries already use for
  quantities datasheets rarely give (MOSFET `lambda`, `rg` when no Rg is given,
  BJT `vaf` when there is no Early-voltage data, JFET `lambda` when there is no
  output-conductance data). List them in `meta.defaults_used`.
- If `fit_models.py` needs a field the datasheet does not give, set status
  "partial", list the field in `meta.missing`, and leave it out. Partial parts
  do not ship.
- Values read off a curve are fine; say which figure and the reading.

## Steps

1. Read `library/tools/fit_models.py` (which fields each family consumes,
   their order and meaning) and existing entries of the family in
   `library/models/datasheet_figures.json` (keys: diodes, zener_families, tvs,
   varactors, bjts, darlingtons, jfets, mosfets). Skim
   `library/models/PROVENANCE.md`. Match the schema exactly; SI units.
2. Find the datasheet, download only the datasheet PDF with curl into a fresh
   empty directory `/tmp/ds/<UNIT>/`, extract text with `pdftotext -layout`.
   For curves, and for PDFs whose text is scrambled, render pages with
   `pdftoppm -png -r 110` and look at the images.
3. Names: use the exact catalogue part name you were given as `name` (for a
   zener family, `prefix` + row `suffix` must reproduce each given name
   exactly, e.g. prefix `UDZV`, suffix `6_2B`). If the datasheet spells it
   differently, mention that in `ds`. `mfg` uses no spaces: `Linear_Systems`,
   `AOS` (Alpha & Omega), `International_Rectifier`, `Diodes_Inc.`.
4. A dual or array part (two devices in one package): model one device and say
   so in notes. A part that fits no family `fit_models.py` handles is
   "unsupported".
5. Zener series: write one `zener_families` entry with one row per given part
   name (the datasheet's table covers all of them). Shared values (forward
   curve, capacitance, tolerance, power) go at family level only if the
   datasheet gives them for the whole series. Leave out rows the datasheet does
   not list and say so.
6. Write `library/models/staging/<UNIT>.json`:

   ```json
   {"family": "<key>", "entry": { ...exactly as it would appear in that list... },
    "meta": {"parts": ["..."], "datasheet_url": "...", "datasheet_rev": "...",
             "status": "ok|partial|no_datasheet|unsupported|contaminated",
             "missing": [], "defaults_used": [], "notes": "...", "minutes": 0}}
   ```

   `entry` has `ds` (title + document number/revision) and `fig` (tables and
   figures used). For no_datasheet / unsupported / contaminated, write `{}` as
   the entry.
7. Do not edit any other repo file. Do not run `fit_models.py` or
   `discrete_tests.py`.

## Retry pass (units with `"retry": true`)

An earlier agent found no datasheet for this unit (its notes are in
`library/models/staging/<UNIT>.json`; read them first so you don't repeat the same dead ends).
Try other sources for the **same manufacturer datasheet**: the Wayback Machine
(`web.archive.org/web/2020id_/<original URL>`), distributor-hosted copies (Mouser, Digi-Key,
LCSC, RS, Farnell, Arrow, TME), datasheet archives (alldatasheet, datasheetarchive,
datasheet4u, xdevs), the successor company (Fairchild → onsemi, IR → Infineon, NXP →
Nexperia, Siliconix → Vishay) and a browser user agent (`curl -A "Mozilla/5.0 ..."`) where a
site returns 403. Check the PDF is the manufacturer's datasheet for this exact part. All the
clean-room rules above still apply (no models, no guessed document numbers). If you still find
nothing, keep status "no_datasheet" and add what you tried to the notes.
