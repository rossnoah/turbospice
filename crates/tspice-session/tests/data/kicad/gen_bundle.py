#!/usr/bin/env python3
"""Build a tspice.kicad-handoff/1 bundle from KiCad's own exports.

This is a test-fixture helper standing in for Cathode's `sim_export`. It reads
the two files `kicad-cli` writes for a schematic,

    kicad-cli sch export netlist --format spice    -o kicad.cir  design.kicad_sch
    kicad-cli sch export netlist --format kicadxml -o kicad.xml  design.kicad_sch

and writes a bundle with the parts (pins, electrical types, Sim.* fields),
the nets and any ports given on the command line. Port inference is left to
`tspice kicad import`, which infers a role for every cut net that the bundle
does not list.

Usage:
    gen_bundle.py --xml kicad.xml --cir kicad.cir --id ID [--refs R1,C2,U1]
                  [--label TEXT] [--inline] [--port NET=ROLE[:DRIVE]] ...
                  [--rail NET=VOLTS] ... [--analysis LINE] [--directive LINE] ...
                  -o handoff.json
"""

import argparse
import json
import os
import re
import xml.etree.ElementTree as ET

GROUND = {"gnd", "0", "gnd!"}


def spice_lines(text):
    """Instance name -> first token list of each element line (continuations joined)."""
    out = {}
    logical = []
    for raw in text.splitlines():
        s = raw.strip()
        if not s or s.startswith("*"):
            continue
        if s.startswith("+") and logical:
            logical[-1] += " " + s[1:]
        else:
            logical.append(s)
    for s in logical:
        if s.startswith("."):
            continue
        toks = s.split()
        out[toks[0].upper()] = toks
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--xml", required=True)
    ap.add_argument("--cir", required=True)
    ap.add_argument("--id", required=True)
    ap.add_argument("--refs", help="comma-separated refs in scope (default: the whole design)")
    ap.add_argument("--label")
    ap.add_argument("--inline", action="store_true", help="embed the SPICE text instead of a path")
    ap.add_argument("--port", action="append", default=[])
    ap.add_argument("--rail", action="append", default=[])
    ap.add_argument("--analysis", action="append", default=[])
    ap.add_argument("--directive", action="append", default=[])
    ap.add_argument("--probe", action="append", default=[])
    ap.add_argument("-o", "--output", required=True)
    a = ap.parse_args()

    root = ET.parse(a.xml).getroot()
    cir_text = open(a.cir, encoding="utf-8").read()
    lines = spice_lines(cir_text)

    libparts = {}
    for lp in root.iter("libpart"):
        key = (lp.get("lib"), lp.get("part"))
        pins = {p.get("num"): (p.get("name") or "", p.get("type") or "") for p in lp.iter("pin")}
        fields = {f.get("name"): (f.text or "") for f in lp.iter("field")}
        libparts[key] = (pins, fields)

    pin_net = {}
    nets = []
    for n in root.iter("net"):
        name = n.get("name")
        nets.append(name)
        for node in n.iter("node"):
            pin_net[(node.get("ref"), node.get("pin"))] = name

    scope = set(a.refs.split(",")) if a.refs else None
    parts = []
    for c in root.iter("comp"):
        ref = c.get("ref")
        ls = c.find("libsource")
        key = (ls.get("lib"), ls.get("part"))
        lib_pins, lib_fields = libparts.get(key, ({}, {}))
        fields = dict(lib_fields)
        for f in c.iter("field"):
            fields[f.get("name")] = f.text or ""
        sim = {}
        for k in ("Device", "Type", "Pins", "Params", "Library", "Name"):
            if fields.get("Sim." + k):
                sim[k.lower()] = fields["Sim." + k]
        toks = lines.get(ref.upper()) or lines.get("X" + ref.upper())
        if toks is None:
            status = "excluded"
        elif len(toks) == 2 and toks[1] == "__" + ref:
            status = "unmodeled"
        elif "device" in sim:
            status = "modeled"
        else:
            status = "inferred"
        pins = []
        for num in sorted(lib_pins, key=lambda s: (len(s), s)):
            name, typ = lib_pins[num]
            pins.append({"number": num, "name": name, "type": typ, "net": pin_net.get((ref, num))})
        part = {
            "ref": ref,
            "uuid": (c.findtext("tstamps") or "").strip(),
            "lib_id": f"{key[0]}:{key[1]}",
            "value": c.findtext("value") or "",
            "in_scope": scope is None or ref in scope,
            "status": status,
            "pins": pins,
        }
        if sim:
            part["sim"] = sim
        if status == "inferred" and ref[:1] in "RCL":
            part["tunable"] = "Value"
        parts.append(part)

    rails = dict(r.split("=", 1) for r in a.rail)
    net_list = []
    for n in nets:
        last = n.rsplit("/", 1)[-1].lower()
        kind = "ground" if last in GROUND else ("power" if not n.startswith("/") else "signal")
        e = {"kicad": n, "spice": n, "kind": kind}
        if n in rails:
            e["rail"] = {"voltage": float(rails[n])}
        net_list.append(e)

    ports = []
    for p in a.port:
        net, rest = p.split("=", 1)
        role, _, drive = rest.partition(":")
        e = {"net": net, "role": role}
        if drive:
            e["drive"] = drive
        ports.append(e)

    bundle = {
        "format": "tspice.kicad-handoff/1",
        "id": a.id,
        "source": {
            "tool": "kicad",
            "tool_version": root.get("version", ""),
            "project": "/tmp/project",
            "scope": "design" if scope is None else "selection",
            "scope_label": a.label or ("design" if scope is None else ", ".join(sorted(scope))),
        },
        "spice": {"dialect": "kicad-ngspice"},
        "parts": parts,
        "nets": net_list,
        "ports": ports,
    }
    if a.inline:
        bundle["spice"]["text"] = cir_text
    else:
        bundle["spice"]["path"] = os.path.basename(a.cir)
    if a.analysis:
        bundle["analyses"] = a.analysis
    if a.directive:
        bundle["directives"] = a.directive
    if a.probe:
        bundle["probes"] = a.probe
    with open(a.output, "w", encoding="utf-8") as f:
        json.dump(bundle, f, indent=2)
        f.write("\n")


if __name__ == "__main__":
    main()
