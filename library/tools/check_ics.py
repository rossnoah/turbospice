#!/usr/bin/env python3
"""Run the IC library test circuits and compare their .meas results with the
datasheet targets written in each circuit.

Each circuit under conformance/circuits/library/ states its targets as
comment lines:

    * expect: <meas name> <target> <tolerance>   free text (datasheet source)

<tolerance> is relative when it ends in `%` (e.g. `10%`), else absolute.
Complex AC results printed as `(<dB>dB,<deg>deg)` are compared by magnitude.

Usage:
  python3 library/tools/check_ics.py [filter ...]            run tspice
  python3 library/tools/check_ics.py --oracle [filter ...]   also run LTspice
  python3 library/tools/check_ics.py --goldens [filter ...]  write LTspice goldens

`--goldens` writes conformance/golden/library/<stem>/ in the layout of
conformance/generate-goldens.sh. That script copies only sibling include files
next to the circuit, and our circuits load models from library/sub with
`.lib <name>.sub`, so this script copies the needed library/sub files next to
the circuit for the oracle run instead. Oracle runs: at most 2 at a time.
"""
import hashlib
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CIRC = ROOT / "conformance/circuits/library"
GOLD = ROOT / "conformance/golden/library"
SUB = ROOT / "library/sub"
TSPICE = ROOT / "target/release/tspice"


def find_oracle():
    if os.environ.get("LTSPICE_RUN"):
        return os.environ["LTSPICE_RUN"]
    p = ROOT / "re/scripts/ltspice-run"
    if (ROOT / "re/runtime").is_dir():
        return str(p)
    out = subprocess.run(["git", "-C", str(ROOT), "worktree", "list", "--porcelain"],
                         capture_output=True, text=True).stdout.split("\n")
    main = out[0].split(" ", 1)[1] if out and out[0].startswith("worktree ") else None
    if main and (Path(main) / "re/runtime").is_dir():
        return str(Path(main) / "re/scripts/ltspice-run")
    return None


def expects(text):
    out = []
    for line in text.splitlines():
        m = re.match(r"\*\s*expect:\s*(\S+)\s+(\S+)\s+(\S+)\s*(.*)", line)
        if m:
            out.append((m.group(1).lower(), m.group(2), m.group(3), m.group(4).strip()))
    return out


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


def libs_used(text):
    return [m.group(1) for m in re.finditer(r"^\s*\.lib\s+\"?([^\s\"]+)", text, re.M | re.I)]


def run_tspice(cir):
    env = dict(os.environ, TSPICE_LIBRARY=str(ROOT / "library"))
    p = subprocess.run([str(TSPICE), "--no-ltspice-lib", "run", str(cir)], env=env,
                       capture_output=True, text=True)
    log = cir.with_suffix(".log")
    if p.returncode != 0 or not log.exists():
        return None, (p.stdout + p.stderr).strip()[-400:]
    return read_log(log), None


def oracle_run(cir, oracle, keep=None):
    """Run LTspice on a copy of `cir` with its library/sub models alongside."""
    text = cir.read_text()
    tmp = Path(tempfile.mkdtemp(prefix="icgold_", dir=ROOT / "conformance"))
    try:
        shutil.copy(cir, tmp / cir.name)
        for lib in libs_used(text):
            if (SUB / lib).exists():
                shutil.copy(SUB / lib, tmp / lib)
        subprocess.run([oracle, str(tmp / cir.name)], capture_output=True, timeout=600)
        log = tmp / cir.with_suffix(".log").name
        res = read_log(log) if log.exists() else None
        # an empty result (LTspice failed or timed out) must not replace a golden
        if keep is not None and res:
            keep.mkdir(parents=True, exist_ok=True)
            for f in keep.iterdir():
                f.unlink()
            stem = cir.stem
            for ext in ("raw", "op.raw", "log", "db"):
                f = tmp / f"{stem}.{ext}"
                if f.exists():
                    shutil.copy(f, keep / f.name)
            shutil.copy(cir, keep / cir.name)
            # same hash as conformance/generate-goldens.sh (circuit + sibling includes)
            (keep / "SOURCE.sha256").write_text(hashlib.sha256(cir.read_bytes()).hexdigest() + "\n")
        return res
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def fmt(v):
    return "missing" if v is None else f"{v:.5g}"


def judge(value, target, tol):
    t = num(target)
    if tol.endswith("%"):
        lim = abs(t) * float(tol[:-1]) / 100
    else:
        lim = num(tol)
    return abs(value - t) <= lim


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    use_oracle = "--oracle" in sys.argv or "--goldens" in sys.argv
    goldens = "--goldens" in sys.argv
    oracle = find_oracle() if use_oracle else None
    if use_oracle and not oracle:
        sys.exit("LTspice oracle not found (set LTSPICE_RUN)")
    cirs = sorted(c for c in CIRC.glob("*.cir") if not args or any(a in c.stem for a in args))
    orc = {}
    if oracle:
        def job(c):
            return c, oracle_run(c, oracle, GOLD / c.stem if goldens else None)
        with ThreadPoolExecutor(2) as ex:
            for c, r in ex.map(job, cirs):
                orc[c] = r
    npass = nfail = 0
    for c in cirs:
        text = c.read_text()
        res, err = run_tspice(c)
        print(f"== {c.stem}")
        if res is None:
            print(f"   tspice FAILED: {err}")
            nfail += 1
            continue
        for name, target, tol, why in expects(text):
            v = res.get(name)
            ok = v is not None and math.isfinite(v) and judge(v, target, tol)
            npass += ok
            nfail += not ok
            line = (f"   {'PASS' if ok else 'FAIL'} {name:10s} tspice={fmt(v):>12} "
                    f"target={target} +-{tol}")
            if oracle:
                o = (orc.get(c) or {}).get(name)
                line += f"  ltspice={fmt(o)}"
                if o is not None and v is not None and o != 0:
                    line += f" ({(v - o) / abs(o):+.1e})"
            print(line + f"  ({why})")
    print(f"\n{npass} passed, {nfail} failed")
    sys.exit(1 if nfail else 0)


if __name__ == "__main__":
    main()
