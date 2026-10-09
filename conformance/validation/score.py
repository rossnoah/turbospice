#!/usr/bin/env python3
"""Score TurboSpice's library models against held-out real-world data.

The dataset is conformance/validation/{parts,apps}/*.json (see README.md). Each
check names a circuit under conformance/validation/circuits/ and a `.meas`
result (or a Python expression over the circuit's `.meas` results). The scorer
runs every circuit once with `tspice`, evaluates each check against its
real-world limits and writes docs/validation/REPORT.md.

Limits come from the data, never from the simulator:
  * a datasheet limit (`min` and/or `max`) is used as printed;
  * a typical value (`typ`, from a table or digitized from a curve) gets the
    band of its tolerance class (CLASSES below, fixed before any scoring run)
    widened by the stated digitization error `dig`.

Usage:
  python3 conformance/validation/score.py [--report PATH] [--json PATH] [-j N] [filter ...]

A filter keeps the subjects (parts or application circuits) whose name contains
it. Needs target/release/tspice (cargo build --release -p tspice-cli).
"""
import json
import math
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CIRC = HERE / "circuits"
TSPICE = Path(os.environ.get("TSPICE", ROOT / "target/release/tspice"))
REPORT = ROOT / "docs/validation/REPORT.md"

# Tolerance classes for typical values: band = max(rel * |typ|, abs) + dig, or,
# for `log` classes, typ / factor .. typ * factor (dig is then relative too).
# These are the spread one production unit shows around a datasheet typical,
# set once from engineering experience; they are the same for every part.
CLASSES = {
    "voltage": dict(rel=0.05, abs=0.02, why="junction and output voltages: +-5 % or +-20 mV"),
    "drift": dict(rel=0.25, abs=0.0, why="change of a quantity with temperature or bias: +-25 %"),
    "ratio": dict(rel=0.20, abs=0.0, why="dimensionless ratios of the same quantity: +-20 %"),
    "gain": dict(rel=0.35, abs=0.0, why="current gain, transconductance, open-loop gain: +-35 %"),
    "time": dict(rel=0.35, abs=0.0, why="switching, delay and recovery times: +-35 %"),
    "cap": dict(rel=0.25, abs=0.0, why="capacitance and charge: +-25 %"),
    "current": dict(rel=0.20, abs=0.0, why="forward and operating currents: +-20 %"),
    "resistance": dict(rel=0.25, abs=0.0, why="on-resistance, impedance: +-25 %"),
    "freq": dict(rel=0.30, abs=0.0, why="bandwidths, corner and oscillator frequencies: +-30 %"),
    "db": dict(rel=0.0, abs=3.0, why="levels in dB (gain, rejection): +-3 dB"),
    "phase": dict(rel=0.0, abs=10.0, why="phase: +-10 degrees"),
    "eff": dict(rel=0.0, abs=0.03, why="efficiency: +-3 points"),
    "transient": dict(rel=0.35, abs=0.0, why="peak deviation of a transient response (load or line step): +-35 %"),
    "overshoot": dict(rel=0.0, abs=0.10, why="overshoot or undershoot as a fraction of the step: +-10 points"),
    "leak": dict(log=3.0, why="leakage currents: within a factor of 3"),
    "decade": dict(log=10 ** 0.5, why="quantities that spread over decades (distortion, noise corners): within half a decade"),
}


def num(s):
    s = s.strip()
    m = re.match(r"\(([-+0-9.eE]+)dB,([-+0-9.eE]+)", s)
    if m:
        return 10 ** (float(m.group(1)) / 20)
    sfx = {"t": 1e12, "g": 1e9, "meg": 1e6, "k": 1e3, "m": 1e-3, "u": 1e-6, "n": 1e-9,
           "p": 1e-12, "f": 1e-15}
    m = re.match(r"([-+0-9.eE]+)(meg|[tgkmunpf])?$", s, re.I)
    if not m:
        raise ValueError(s)
    return float(m.group(1)) * sfx.get((m.group(2) or "").lower(), 1)


def read_log(path):
    raw = path.read_bytes()
    if raw[:2] == b"\xff\xfe" or (len(raw) > 1 and raw[1] == 0):
        text = raw.decode("utf-16-le", "replace")
    else:
        text = raw.decode("utf-8", "replace")
    res = {}
    for line in text.splitlines():
        # `.four`: the first trace's THD in percent, as `thd_pct`
        m = re.match(r"^Total Harmonic Distortion:\s*([-+0-9.eE]+)%", line)
        if m:
            res.setdefault("thd_pct", float(m.group(1)))
            continue
        # TRIG/TARG results: `name=<value> FROM <t1> TO <t2>`
        m = re.match(r"^(\w+)=(\S+) FROM ", line)
        if m:
            try:
                res[m.group(1).lower()] = num(m.group(2))
            except ValueError:
                pass
            continue
        m = re.match(r"^(\w+): (.*)$", line)
        if not m:
            continue
        name, rest = m.group(1).lower(), m.group(2)
        try:
            if " AT " in rest:
                v = rest.rsplit(" AT ", 1)[1].split()[0]
            else:
                body = re.split(r" (?:at|FROM) ", rest)[0]
                v = body.rsplit("=", 1)[1]
            res[name] = num(v)
        except (ValueError, IndexError):
            continue
    return res


def run(cir):
    """Run one circuit; return ({meas: value}, error text or None)."""
    env = dict(os.environ, TSPICE_LIBRARY=str(ROOT / "library"))
    log = cir.with_suffix(".log")
    if log.exists():
        log.unlink()
    try:
        p = subprocess.run([str(TSPICE), "--no-ltspice-lib", "run", str(cir)], env=env,
                           capture_output=True, text=True, timeout=900)
    except subprocess.TimeoutExpired:
        return {}, "timeout"
    res = read_log(log) if log.exists() else {}
    # the run artefacts are not part of the dataset
    for ext in (".log", ".raw", ".op.raw", ".db", ".tsw"):
        f = cir.with_suffix(ext)
        if f.exists():
            f.unlink()
    if p.returncode != 0 and not res:
        return {}, (p.stdout + p.stderr).strip().splitlines()[-1:] or ["failed"]
    return res, None


def limits(chk):
    """(lo, hi, basis) for a check."""
    if "typ" not in chk:
        lo, hi = chk.get("min", -math.inf), chk.get("max", math.inf)
        return lo, hi, "datasheet limit"
    typ = chk["typ"]
    cls = CLASSES[chk["class"]]
    dig = chk.get("dig", 0.0)
    if "log" in cls:
        f = cls["log"] * (1 + dig)
        lo, hi = sorted((typ / f, typ * f))
        return lo, hi, f"typ x/÷ {f:.3g} ({chk['class']})"
    band = max(cls["rel"] * abs(typ), cls["abs"]) + dig
    return typ - band, typ + band, f"typ ± {band:.3g} ({chk['class']}, dig {dig:g})"


SAFE = {"abs": abs, "min": min, "max": max, "log10": math.log10, "sqrt": math.sqrt,
        "db": lambda x: 20 * math.log10(abs(x)), "pi": math.pi}


def evaluate(expr, res):
    names = dict(SAFE)
    names.update(res)
    return float(eval(expr.lower(), {"__builtins__": {}}, names))


def load(filters):
    subjects = []
    for kind in ("parts", "apps"):
        for f in sorted((HERE / kind).glob("*.json")):
            s = json.loads(f.read_text())
            s["_kind"] = kind
            s["_file"] = f.relative_to(ROOT).as_posix()
            if filters and not any(x.lower() in s["name"].lower() for x in filters):
                continue
            subjects.append(s)
    return subjects


def fmt(v, unit=""):
    if v is None or (isinstance(v, float) and not math.isfinite(v)):
        return "-" if v is None or math.isnan(v) else ("∞" if v > 0 else "-∞")
    a = abs(v)
    if a == 0:
        return f"0 {unit}".strip()
    for p, s in ((1e9, "G"), (1e6, "M"), (1e3, "k"), (1, ""), (1e-3, "m"), (1e-6, "µ"),
                 (1e-9, "n"), (1e-12, "p"), (1e-15, "f")):
        if a >= p * 0.9995:
            break
    if unit in ("", "dB", "deg", "x", "V/V", "dB/dec", "mV/K") or "%" in unit:
        return f"{v:.4g} {unit}".strip()
    return f"{v / p:.4g} {s}{unit}"


def main():
    args = sys.argv[1:]
    report, jpath, jobs = REPORT, None, 6
    filters = []
    i = 0
    while i < len(args):
        a = args[i]
        if a == "--report":
            report = Path(args[i + 1]); i += 2; continue
        if a == "--json":
            jpath = Path(args[i + 1]); i += 2; continue
        if a == "-j":
            jobs = int(args[i + 1]); i += 2; continue
        filters.append(a)
        i += 1
    if not TSPICE.exists():
        sys.exit(f"{TSPICE} not found: cargo build --release -p tspice-cli")
    subjects = load(filters)
    cirs = sorted({c["circuit"] for s in subjects for c in s["checks"]})
    with ThreadPoolExecutor(jobs) as ex:
        results = dict(zip(cirs, ex.map(lambda c: run(CIRC / c), cirs)))

    out = []
    for s in subjects:
        rows = []
        for c in s["checks"]:
            res, err = results[c["circuit"]]
            lo, hi, basis = limits(c)
            try:
                v = evaluate(c["meas"], res) if not err else None
            except (NameError, ZeroDivisionError, ValueError, TypeError) as e:
                v, err = None, f"missing result ({e})"
            ok = v is not None and math.isfinite(v) and lo <= v <= hi
            rows.append(dict(id=c["id"], what=c["what"], src=c["src"], value=v, lo=lo, hi=hi,
                             typ=c.get("typ"), basis=basis, ok=ok, err=err,
                             unit=c.get("unit", ""), modelled=c.get("modelled", True),
                             kind=c.get("type", "table")))
        out.append(dict(name=s["name"], kind=s["_kind"], file=s["_file"],
                        title=s.get("title", ""), rows=rows, notes=s.get("notes", [])))

    write_report(out, report, filters)
    if jpath:
        jpath.write_text(json.dumps(out, indent=1, default=str) + "\n")
    tot = sum(len(o["rows"]) for o in out)
    ok = sum(r["ok"] for o in out for r in o["rows"])
    print(f"{ok}/{tot} checks inside real-world limits ({100 * ok / max(tot, 1):.1f} %)")
    for o in out:
        n = len(o["rows"])
        k = sum(r["ok"] for r in o["rows"])
        print(f"  {o['name']:24s} {k:3d}/{n:<3d}")
        for r in o["rows"]:
            if not r["ok"]:
                print(f"      out: {r['id']:24s} {fmt(r['value'], r['unit']):>12s}  "
                      f"[{fmt(r['lo'], r['unit'])}, {fmt(r['hi'], r['unit'])}]"
                      + (f"  ({r['err']})" if r["err"] else ""))


def frac(rows):
    n = len(rows)
    k = sum(r["ok"] for r in rows)
    return k, n, (100.0 * k / n if n else 0.0)


def write_report(out, path, filters):
    L = []
    L.append("# Real-world validation report")
    L.append("")
    L.append("Generated by `python3 conformance/validation/score.py`"
             + (f" (filter: {' '.join(filters)})" if filters else "")
             + ". The dataset, its split into fitting targets and held-out checks, and the")
    L.append("tolerance policy are described in `conformance/validation/README.md`. Every number")
    L.append("below is TurboSpice's simulation of a library model compared with **measured or")
    L.append("specified real-world data that the model was not fitted to**.")
    L.append("")
    allrows = [r for o in out for r in o["rows"]]
    k, n, p = frac(allrows)
    km, nm, pm = frac([r for r in allrows if r["modelled"]])
    parts = [o for o in out if o["kind"] == "parts"]
    apps = [o for o in out if o["kind"] == "apps"]
    kp, np_, pp = frac([r for o in parts for r in o["rows"]])
    ka, na, pa = frac([r for o in apps for r in o["rows"]])
    L.append("## Summary")
    L.append("")
    L.append("| Set | Subjects | Checks | Inside limits | Fraction |")
    L.append("|---|---:|---:|---:|---:|")
    L.append(f"| Parts (held-out datasheet data) | {len(parts)} | {np_} | {kp} | {pp:.1f} % |")
    L.append(f"| Application circuits (published measurements) | {len(apps)} | {na} | {ka} | {pa:.1f} % |")
    L.append(f"| **All** | **{len(out)}** | **{n}** | **{k}** | **{p:.1f} %** |")
    L.append(f"| All, excluding effects the model states it does not model | | {nm} | {km} | {pm:.1f} % |")
    L.append("")
    tk, tn, tp = frac([r for r in allrows if r["kind"] == "table"])
    ck, cn, cp = frac([r for r in allrows if r["kind"] != "table"])
    L.append(f"By data type: table values and limits {tk}/{tn} ({tp:.1f} %), "
             f"digitized curves {ck}/{cn} ({cp:.1f} %).")
    L.append("")
    findings = HERE / "findings.md"
    if findings.exists():
        L.append(findings.read_text().rstrip())
        L.append("")
    for title, group in (("Parts", parts), ("Application circuits", apps)):
        if not group:
            continue
        L.append(f"## {title}")
        L.append("")
        L.append("| Name | Checks | Inside | Fraction | Outside |")
        L.append("|---|---:|---:|---:|---|")
        for o in group:
            k, n, p = frac(o["rows"])
            bad = ", ".join(f"`{r['id']}`" for r in o["rows"] if not r["ok"])
            L.append(f"| [{o['name']}](#{anchor(o['name'])}) | {n} | {k} | {p:.0f} % | {bad} |")
        L.append("")
    L.append("## Details")
    L.append("")
    L.append("Columns: the simulated value, the real-world interval it must fall in, and how the")
    L.append("interval was set (a datasheet limit, or a typical value with its tolerance class and")
    L.append("digitization error). `*` marks an effect the model's header says it does not model.")
    L.append("")
    for o in out:
        L.append(f"### {o['name']}")
        L.append("")
        if o["title"]:
            L.append(f"{o['title']} Data: `{o['file']}`.")
            L.append("")
        for note in o["notes"]:
            L.append(f"- {note}")
        if o["notes"]:
            L.append("")
        L.append("| Check | Source | Simulated | Real-world interval | Basis | |")
        L.append("|---|---|---:|---|---|---|")
        for r in o["rows"]:
            val = fmt(r["value"], r["unit"]) if r["value"] is not None else f"error: {r['err']}"
            mark = "inside" if r["ok"] else "**outside**"
            star = "" if r["modelled"] else " *"
            L.append(f"| {r['what']}{star} | {r['src']} | {val} | "
                     f"{fmt(r['lo'], r['unit'])} .. {fmt(r['hi'], r['unit'])} | {r['basis']} | {mark} |")
        L.append("")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(L) + "\n")


def anchor(name):
    return re.sub(r"[^a-z0-9 -]", "", name.lower()).replace(" ", "-")


if __name__ == "__main__":
    main()
