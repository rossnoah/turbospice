#!/usr/bin/env python3
"""Benchmark tspice against LTspice on the circuits in this folder.

Usage: conformance/bench/bench.py [--no-ltspice] [--repeat N] [--tspice PATH] [filter...]

For each <name>.cir: copies it to a scratch folder, runs `tspice run` N times
(best wall time is reported) and, unless --no-ltspice, real LTspice once via
re/scripts/ltspice-run (its own "Total elapsed time" from the .log is reported,
which excludes the Wine start-up). Prints a table with both times, the speed
ratio, time-point counts and the .meas results side by side.
"""
import os
import re
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))


def find_oracle():
    p = os.path.join(ROOT, "re/scripts/ltspice-run")
    if os.path.isdir(os.path.join(ROOT, "re/runtime")):
        return p
    try:
        out = subprocess.run(["git", "-C", HERE, "worktree", "list", "--porcelain"],
                             capture_output=True, text=True).stdout
        main = out.split("\n")[0].split(" ", 1)[1]
        if os.path.isdir(os.path.join(main, "re/runtime")):
            return os.path.join(main, "re/scripts/ltspice-run")
    except Exception:
        pass
    return None


def read_log(path):
    b = open(path, "rb").read()
    if b[1:2] == b"\x00":
        return b.decode("utf-16-le", "replace")
    return b.decode("utf-8", "replace")


def meas_of(log):
    out = {}
    for line in log.splitlines():
        m = re.match(r"^\s*(\w+):\s.*?=\s*([-+0-9.eE]+)", line)
        if m:
            out.setdefault(m.group(1).lower(), []).append(float(m.group(2)))
    return out


def points_of(raw):
    try:
        b = open(raw, "rb").read(4000)
        t = b.decode("utf-16-le", "replace") if b[1:2] == b"\x00" else b.decode("latin1")
        m = re.search(r"No\. Points:\s*(\d+)", t)
        return int(m.group(1)) if m else 0
    except OSError:
        return 0


def main():
    args = sys.argv[1:]
    repeat = 3
    use_lt = True
    tspice = os.path.join(ROOT, "target/release/tspice")
    filt = []
    i = 0
    while i < len(args):
        a = args[i]
        if a == "--no-ltspice":
            use_lt = False
        elif a == "--repeat":
            repeat = int(args[i + 1])
            i += 1
        elif a == "--tspice":
            tspice = args[i + 1]
            i += 1
        else:
            filt.append(a)
        i += 1
    oracle = find_oracle() if use_lt else None
    work = os.path.join(HERE, "..", "work", "bench")
    os.makedirs(work, exist_ok=True)
    rows = []
    for f in sorted(os.listdir(HERE)):
        if not f.endswith(".cir") or (filt and not any(x in f for x in filt)):
            continue
        name = f[:-4]
        ours_dir = os.path.join(work, "tspice")
        lt_dir = os.path.join(work, "ltspice")
        os.makedirs(ours_dir, exist_ok=True)
        os.makedirs(lt_dir, exist_ok=True)
        shutil.copy(os.path.join(HERE, f), ours_dir)
        best = float("inf")
        for _ in range(repeat):
            t0 = time.perf_counter()
            r = subprocess.run([tspice, "run", os.path.join(ours_dir, f)], capture_output=True, text=True)
            best = min(best, time.perf_counter() - t0)
        ours_log = read_log(os.path.join(ours_dir, name + ".log")) if os.path.exists(os.path.join(ours_dir, name + ".log")) else ""
        ours_meas = meas_of(ours_log)
        ours_pts = points_of(os.path.join(ours_dir, name + ".raw"))
        lt_time = None
        lt_meas = {}
        lt_pts = 0
        if oracle:
            shutil.copy(os.path.join(HERE, f), lt_dir)
            subprocess.run([oracle, os.path.join(lt_dir, f)], capture_output=True)
            lp = os.path.join(lt_dir, name + ".log")
            if os.path.exists(lp):
                log = read_log(lp)
                m = re.search(r"Total elapsed time:\s*([0-9.]+)", log)
                lt_time = float(m.group(1)) if m else None
                lt_meas = meas_of(log)
                lt_pts = points_of(os.path.join(lt_dir, name + ".raw"))
        rows.append((name, best, lt_time, ours_pts, lt_pts, ours_meas, lt_meas, r.returncode))
    print("| circuit | tspice s | LTspice s | speed-up | points (ours/LT) |")
    print("|---|---:|---:|---:|---:|")
    for name, ours, lt, op, lp, _, _, rc in rows:
        sp = f"{lt / ours:.2f}x" if lt else "-"
        lts = f"{lt:.3f}" if lt is not None else "-"
        flag = "" if rc == 0 else f" (exit {rc})"
        print(f"| {name}{flag} | {ours:.3f} | {lts} | {sp} | {op}/{lp} |")
    print()
    for name, _, _, _, _, om, lm, _ in rows:
        keys = sorted(set(om) | set(lm))
        if not keys:
            continue
        print(f"{name}:")
        for k in keys:
            a = om.get(k, [])
            b = lm.get(k, [])
            if len(a) > 3 or len(b) > 3:
                errs = [abs(x - y) / max(abs(y), 1e-30) for x, y in zip(a, b)]
                print(f"  {k}: {len(a)}/{len(b)} values, max rel diff {max(errs) if errs else float('nan'):.2e}")
            else:
                print(f"  {k}: ours {a} LTspice {b}")


if __name__ == "__main__":
    main()
