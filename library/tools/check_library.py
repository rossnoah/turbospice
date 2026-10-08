#!/usr/bin/env python3
"""Run the library test circuits and check their .meas results against the
datasheet targets written in each circuit.

Each circuit under conformance/circuits/library/ states its targets as

    * check: <meas>[#<step>] <low> <high>      [free text]

(<step> is the 1-based .step index; values take SPICE suffixes). The script
copies the circuits and their sibling model files to a scratch folder, runs
them and prints PASS/FAIL per check.

    python3 library/tools/check_library.py                 # TurboSpice
    python3 library/tools/check_library.py --oracle        # LTspice (local oracle)
    python3 library/tools/check_library.py --oracle --ltspice-models  # LTspice
        with LTspice's own model files where one of ours has the same name
        (our copy is left out so LTspice's lib/sub one is found); compare only
    python3 library/tools/check_library.py NTC FUSE        # name filters
"""
import math
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CIRC = ROOT / "conformance" / "circuits" / "library"
SUFFIX = {"t": 1e12, "g": 1e9, "meg": 1e6, "k": 1e3, "m": 1e-3, "u": 1e-6, "µ": 1e-6, "n": 1e-9, "p": 1e-12, "f": 1e-15}
# Model files LTspice also ships under the same name (for --ltspice-models).
LTSPICE_SAME_NAME = {"neonbulb.sub", "DC_motor.lib"}


def num(s):
    m = re.fullmatch(r"([-+]?[0-9.]+(?:e[-+]?\d+)?)(meg|[tgkmuµnpf])?\w*", s.strip(), re.I)
    if not m:
        raise ValueError(s)
    return float(m.group(1)) * SUFFIX.get((m.group(2) or "").lower(), 1.0)


def val(s):
    """A .meas value: plain number or LTspice's complex '(XdB,Y°)'."""
    s = s.strip()
    m = re.match(r"\(([-+0-9.e]+)dB,([-+0-9.e]+)°\)", s)
    if m:
        return 10 ** (float(m.group(1)) / 20)
    m = re.match(r"([-+]?[0-9.]+(?:e[-+]?\d+)?|[-+]?inf|nan)", s, re.I)
    return float(m.group(1)) if m else math.nan


def read_log(p):
    b = p.read_bytes()
    t = b.decode("utf-16le") if len(b) > 1 and b[1] == 0 else b.decode("utf-8", "replace")
    out = {}
    lines = t.splitlines()
    i = 0
    while i < len(lines):
        ln = lines[i]
        m = re.match(r"Measurement: (\S+)", ln)
        if m:
            name = m.group(1).lower()
            i += 2
            while i < len(lines) and re.match(r"\s+\d+\t", lines[i]):
                step, v = lines[i].split("\t")[:2]
                out[f"{name}#{int(step)}"] = val(v)
                i += 1
            continue
        skip = ln.startswith(("Circuit", "Start", "Total", "Options", "solver", "WARNING"))
        m = re.match(r"(\w+): .*? AT (\S+)", ln)  # WHEN: the crossing point
        if m and not skip:
            out.setdefault(m.group(1).lower(), val(m.group(2)))
            i += 1
            continue
        m = re.match(r"(\w+): .*?=\s*(\(.*?\)|\S+)", ln)  # FIND/MAX/PARAM...
        if m and not skip:
            out.setdefault(m.group(1).lower(), val(m.group(2)))
        m = re.match(r"(\w+)=(\S+) FROM ", ln)  # TRIG/TARG
        if m and not skip:
            out.setdefault(m.group(1).lower(), val(m.group(2)))
        i += 1
    return out


def checks(cir):
    out = []
    for ln in cir.read_text(encoding="utf-8", errors="replace").splitlines():
        m = re.match(r"\*\s*check:\s*(\S+)\s+(\S+)\s+(\S+)", ln)
        if m:
            out.append((m.group(1).lower(), num(m.group(2)), num(m.group(3))))
    return out


def run(cir, oracle, lt_models, work):
    d = work / cir.stem
    d.mkdir()
    shutil.copy(cir, d)
    for f in CIRC.iterdir():
        if f.suffix.lower() in (".sub", ".lib", ".inc") and not (lt_models and f.name in LTSPICE_SAME_NAME):
            shutil.copy(f, d)
    if oracle:
        cmd = [str(ROOT_ORACLE()), str(d / cir.name)]
    else:
        cmd = [str(ROOT / "target" / "release" / "tspice"), "--no-ltspice-lib", "run", str(d / cir.name)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    log = d / (cir.stem + ".log")
    if not log.exists():
        return cir, None, r.stdout + r.stderr
    return cir, read_log(log), r.stdout + r.stderr


def ROOT_ORACLE():
    p = ROOT / "re" / "scripts" / "ltspice-run"
    if (ROOT / "re" / "runtime").is_dir():
        return p
    wt = subprocess.run(["git", "-C", str(ROOT), "worktree", "list", "--porcelain"], capture_output=True, text=True).stdout
    main = Path(wt.split("\n")[0].split(" ", 1)[1])
    return main / "re" / "scripts" / "ltspice-run"


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    oracle = "--oracle" in sys.argv
    lt_models = "--ltspice-models" in sys.argv
    cirs = sorted(c for c in CIRC.glob("*.cir") if not args or any(a.lower() in c.stem.lower() for a in args))
    work = Path(tempfile.mkdtemp(prefix="tspice-libcheck-"))
    jobs = 2 if oracle else 8
    npass = nfail = 0
    with ThreadPoolExecutor(jobs) as ex:
        for cir, meas, msg in ex.map(lambda c: run(c, oracle, lt_models, work), cirs):
            if meas is None:
                print(f"ERROR {cir.stem}: no log\n{msg}")
                nfail += 1
                continue
            for name, lo, hi in checks(cir):
                v = meas.get(name, math.nan)
                ok = lo <= v <= hi
                npass += ok
                nfail += not ok
                print(f"{'PASS' if ok else 'FAIL'}  {cir.stem:24s} {name:16s} {v:<14.6g} [{lo:g}, {hi:g}]")
    print(f"\n{npass} passed, {nfail} failed  (work dir {work})")
    sys.exit(1 if nfail else 0)


if __name__ == "__main__":
    main()
