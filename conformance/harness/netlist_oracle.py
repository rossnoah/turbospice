#!/usr/bin/env python3
"""Prepare schematic samples and generate LTspice `-netlist` goldens.

usage:
  netlist_oracle.py sample --out DIR --count N [--seed S] ROOT...   pick .asc files whose symbols resolve,
                                                                    copy each (plus local .asy/.asc) to DIR/<k>_<stem>/
  netlist_oracle.py run DIR [-j 5]                                  run the oracle on every DIR/*/*.asc lacking a .net
  netlist_oracle.py run-files FILE.asc... [-j 5]                    run the oracle on the given schematics

Goldens for ADI examples must stay in a git-ignored directory (conformance/work/).
Needs re/scripts/ltspice-run (local LTspice under Wine). Runs at most 4-6 jobs in parallel.
"""
import argparse
import os
import random
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
# ltspice-run needs re/runtime (git-ignored), so it must run from a checkout that has it.
RUN = Path(os.environ.get("LTSPICE_RUN", REPO / "re/scripts/ltspice-run"))
if not (RUN.parent.parent / "runtime").exists():
    RUN = Path("/Users/noah/Code/turbo-spice/re/scripts/ltspice-run")
LIB = Path("/Users/noah/Code/turbo-spice/re/extract/lib/lib/sym")


def decode(b):
    if b[:2] == b"\xff\xfe":
        return b[2:].decode("utf-16le", "replace")
    if len(b) > 3 and b[1] == 0:
        return b.decode("utf-16le", "replace")
    try:
        return b.decode("utf-8")
    except UnicodeDecodeError:
        return b.decode("cp1252", "replace")


def lib_index():
    idx = set()
    for dp, dn, fn in os.walk(LIB):
        for f in fn:
            if f.lower().endswith(".asy"):
                idx.add(f[:-4].lower())
    return idx


def symbols_of(text):
    out = []
    for line in text.splitlines():
        if line.startswith("SYMBOL "):
            t = line.split()
            if len(t) >= 2:
                out.append(re.split(r"[\\/]+", t[1])[-1])
    return out


def sample(args):
    idx = lib_index()
    files = []
    for root in args.roots:
        for dp, dn, fn in os.walk(root):
            for f in fn:
                if f.lower().endswith(".asc"):
                    files.append(Path(dp) / f)
    files.sort()
    rnd = random.Random(args.seed)
    rnd.shuffle(files)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    k = len(list(out.iterdir()))
    taken = 0
    for f in files:
        if taken >= args.count:
            break
        text = decode(f.read_bytes())
        syms = symbols_of(text)
        local = {p.stem.lower(): p for p in f.parent.iterdir() if p.suffix.lower() in (".asy", ".asc")} if len(syms) else {}
        if not syms or any(s.lower() not in idx and s.lower() not in local for s in syms):
            continue
        if "!.include" in text.lower() and args.skip_includes:
            continue
        d = out / f"{k:04d}_{f.stem}"
        d.mkdir()
        shutil.copy2(f, d / f.name)
        for s in syms:
            for ext in (".asy", ".asc"):
                p = local.get(s.lower())
                if p is not None:
                    for q in f.parent.iterdir():
                        if q.stem.lower() == s.lower() and q.suffix.lower() == ext and q.name != f.name:
                            shutil.copy2(q, d / q.name)
        k += 1
        taken += 1
    print(f"sampled {taken} schematics into {out}")


def run(args):
    todo = []
    for d in sorted(Path(args.dir).iterdir()):
        if not d.is_dir():
            continue
        main = [p for p in d.glob("*.asc") if p.stem.lower() == d.name.split("_", 1)[1].lower()]
        if main and not main[0].with_suffix(".net").exists():
            todo.append(main[0])
    run_list(todo, args.j)


def run_list(todo, jobs):
    def one(p):
        env = dict(os.environ, LTSPICE_TIMEOUT="60")
        subprocess.run([str(RUN), str(p), "-netlist"], env=env, stdout=subprocess.DEVNULL,
                       stderr=subprocess.DEVNULL, timeout=150)
        return p

    with ThreadPoolExecutor(jobs) as ex:
        for p in ex.map(one, todo):
            ok = p.with_suffix(".net").exists()
            print(("ok  " if ok else "FAIL"), p.parent.name, p.name, flush=True)


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("sample")
    s.add_argument("--out", required=True)
    s.add_argument("--count", type=int, default=200)
    s.add_argument("--seed", type=int, default=1)
    s.add_argument("--skip-includes", action="store_true")
    s.add_argument("roots", nargs="+")
    r = sub.add_parser("run")
    r.add_argument("dir")
    r.add_argument("-j", type=int, default=5)
    f = sub.add_parser("run-files")
    f.add_argument("files", nargs="+")
    f.add_argument("-j", type=int, default=5)
    a = ap.parse_args()
    if a.cmd == "sample":
        sample(a)
    elif a.cmd == "run":
        run(a)
    else:
        run_list([Path(x) for x in a.files], a.j)


if __name__ == "__main__":
    sys.exit(main())
