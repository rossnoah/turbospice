#!/usr/bin/env python3
"""Timing calibration for the benchmark: how much do Wine and Rosetta 2 slow LTspice down?

LTspice is a Windows x86-64 program. On this Mac it runs under Wine (CrossOver) with Rosetta 2
translating its x86-64 code to arm64. The benchmark times LTspice by its own "Total elapsed
time", which leaves out the Wine start-up, but the emulation still slows the simulation itself.
This script measures that slow-down so the report can give a bracket (as run on the Mac, and an
estimate for native x86 hardware of the same speed):

1. Emulation factor. The same code is built for arm64 and for x86-64 and both builds are run
   on this machine (the x86-64 one under Rosetta 2):
   - C kernels (bench/calib/kernels.c): dense LU, banded LU, junction-model evaluation and
     branchy integer code, each timed inside the program;
   - TurboSpice itself (a whole SPICE engine, the closest stand-in for LTspice's code mix) on a
     few benchmark circuits, built with `cargo build --release -p tspice-cli --target
     x86_64-apple-darwin`.
   Factor = x86-64 time / arm64 time, the fastest of --reps alternating runs each.
   The emulation factor used by the report is the geometric mean over the TurboSpice circuits.
   Wine itself is not an emulator: Windows code runs as ordinary x86-64 code under Rosetta, so
   the per-instruction cost is the same as for a macOS x86-64 binary.
2. Wine start-up. A one-resistor circuit is run through re/scripts/ltspice-run several times;
   process wall time vs LTspice's own elapsed time.

    python3 bench/calib/calibrate.py [--reps 5] [--no-ltspice]

Writes docs/bench/CALIBRATION.json (read by tspice-bench).
"""
import argparse
import datetime
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CIRCUITS = ["rc_mesh_71", "rc_line_5000", "ring_l1_21", "invchain_l1_100", "boost_ideal_dcm",
            "flyback_k098_snub", "pfc_boost", "invchain_bsim4_20"]


def sh(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, **kw)


def load_avg():
    try:
        return float(sh(["sysctl", "-n", "vm.loadavg"]).stdout.split()[1])
    except Exception:
        return None


def machine():
    cpu = sh(["sysctl", "-n", "machdep.cpu.brand_string"]).stdout.strip() or "unknown CPU"
    osv = sh(["sw_vers", "-productVersion"]).stdout.strip()
    return "%s, macOS %s" % (cpu, osv)


def geomean(v):
    v = [x for x in v if x and x > 0]
    return math.exp(sum(math.log(x) for x in v) / len(v)) if v else None


def kernels(work, reps):
    src = os.path.join(ROOT, "bench", "calib", "kernels.c")
    cc = shutil.which("clang") or "cc"
    bins = {}
    for arch in ("arm64", "x86_64"):
        out = os.path.join(work, "kernels_" + arch)
        r = sh([cc, "-O2", "-arch", arch, "-o", out, src, "-lm"])
        if r.returncode != 0:
            sys.exit("compiling kernels for %s failed:\n%s" % (arch, r.stderr))
        bins[arch] = out
    best = {"arm64": {}, "x86_64": {}}
    for _ in range(reps):
        for arch in ("arm64", "x86_64"):
            cmd = ([] if arch == "arm64" else ["arch", "-x86_64"]) + [bins[arch], "3"]
            js = json.loads(sh(cmd).stdout)
            for k, v in js.items():
                if k != "arch":
                    best[arch][k] = min(v, best[arch].get(k, 1e30))
    return {k: {"arm64_s": best["arm64"][k], "x86_64_s": best["x86_64"][k],
                "factor": best["x86_64"][k] / best["arm64"][k]} for k in best["arm64"]}


def find_case(name):
    for d in sorted(os.listdir(os.path.join(ROOT, "bench", "circuits"))):
        p = os.path.join(ROOT, "bench", "circuits", d, name + ".cir")
        if os.path.isfile(p):
            return p
    return None


def tspice_once(binary, x86, cir, work):
    d = tempfile.mkdtemp(dir=work)
    net = os.path.join(d, os.path.basename(cir))
    shutil.copy(cir, net)
    cmd = (["arch", "-x86_64"] if x86 else []) + [binary, "run", "--json", "--no-store", "--no-ltspice-lib", "--timeout", "600", net]
    t0 = time.perf_counter()
    r = sh(cmd)
    wall = time.perf_counter() - t0
    shutil.rmtree(d, ignore_errors=True)
    if r.returncode != 0:
        return None, None
    try:
        sim = json.loads(r.stdout)["timing"]["simulate_ms"] / 1e3
    except Exception:
        sim = None
    return wall, sim


def tspice_circuits(arm, x86, work, reps):
    out = []
    for name in CIRCUITS:
        cir = find_case(name)
        if not cir:
            continue
        best = {"arm": [1e30, 1e30], "x86": [1e30, 1e30]}
        ok = True
        for _ in range(reps):
            for key, binary in (("arm", arm), ("x86", x86)):
                w, s = tspice_once(binary, key == "x86", cir, work)
                if w is None:
                    ok = False
                    break
                best[key][0] = min(best[key][0], w)
                if s is not None:
                    best[key][1] = min(best[key][1], s)
        if not ok:
            print("  %s: run failed, skipped" % name, file=sys.stderr)
            continue
        row = {"case": name, "arm64_s": best["arm"][0], "x86_64_s": best["x86"][0],
               "factor": best["x86"][0] / best["arm"][0]}
        if best["arm"][1] < 1e29 and best["x86"][1] < 1e29:
            row["simulate_factor"] = best["x86"][1] / best["arm"][1]
        print("  %-20s arm64 %.3f s  x86-64 %.3f s  factor %.2f" % (name, row["arm64_s"], row["x86_64_s"], row["factor"]), file=sys.stderr)
        out.append(row)
    return out


def read_log(path):
    b = open(path, "rb").read()
    if len(b) > 1 and b[1] == 0:
        return b.decode("utf-16-le", errors="replace")
    return b.decode("utf-8", errors="replace")


def wine(work, runs):
    script = os.path.join(ROOT, "re", "scripts", "ltspice-run")
    if not os.path.isfile(script) or not os.path.isdir(os.path.join(ROOT, "re", "runtime")):
        return None
    d = os.path.join(work, "wine")
    os.makedirs(d, exist_ok=True)
    cir = os.path.join(d, "trivial.cir")
    with open(cir, "w") as fh:
        fh.write("* trivial\nV1 a 0 1\nR1 a 0 1k\n.op\n.options numdgt=16 plotwinsize=0\n.end\n")
    walls, els = [], []
    for _ in range(runs):
        t0 = time.perf_counter()
        sh([script, cir])
        walls.append(time.perf_counter() - t0)
        log = read_log(os.path.join(d, "trivial.log"))
        for line in log.splitlines():
            if "Total elapsed time:" in line:
                els.append(float(line.split(":")[1].split()[0]))
    walls.sort()
    els.sort()
    return {"runs": runs, "trivial_wall_s": walls[len(walls) // 2],
            "trivial_elapsed_s": els[len(els) // 2] if els else None, "walls": walls, "elapsed": els}


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--reps", type=int, default=5)
    ap.add_argument("--tspice", default=os.path.join(ROOT, "target", "release", "tspice"))
    ap.add_argument("--tspice-x86", default=os.path.join(ROOT, "target", "x86_64-apple-darwin", "release", "tspice"))
    ap.add_argument("--no-ltspice", action="store_true")
    ap.add_argument("--wine-runs", type=int, default=7)
    ap.add_argument("--out", default=os.path.join(ROOT, "docs", "bench", "CALIBRATION.json"))
    a = ap.parse_args()
    work = os.path.join(ROOT, "bench", ".cache", "calib")
    os.makedirs(work, exist_ok=True)
    load0 = load_avg()
    print("C kernels ...", file=sys.stderr)
    k = kernels(work, a.reps)
    for n, v in k.items():
        print("  %-12s factor %.2f" % (n, v["factor"]), file=sys.stderr)
    circ = []
    if os.path.isfile(a.tspice) and os.path.isfile(a.tspice_x86):
        print("TurboSpice arm64 vs x86-64 ...", file=sys.stderr)
        circ = tspice_circuits(a.tspice, a.tspice_x86, work, a.reps)
    else:
        print("no x86-64 TurboSpice build (cargo build --release -p tspice-cli --target x86_64-apple-darwin); circuits skipped", file=sys.stderr)
    w = None
    if not a.no_ltspice:
        print("Wine start-up ...", file=sys.stderr)
        w = wine(work, a.wine_runs)
    kf = [v["factor"] for v in k.values()]
    emu = geomean([c["factor"] for c in circ]) or geomean(kf)
    out = {
        "date": datetime.date.today().isoformat(),
        "machine": machine(),
        "reps": a.reps,
        "load_average": {"start": load0, "end": load_avg()},
        "kernels": k,
        "tspice_circuits": circ,
        "wine": w,
        "summary": {
            "emulation_factor": emu,
            "emulation_basis": "tspice circuits" if circ else "C kernels",
            "kernel_geomean": geomean(kf),
            "kernel_min": min(kf),
            "kernel_max": max(kf),
            "circuit_min": min((c["factor"] for c in circ), default=None),
            "circuit_max": max((c["factor"] for c in circ), default=None),
        },
    }
    with open(a.out, "w") as fh:
        json.dump(out, fh, indent=1)
        fh.write("\n")
    print("emulation factor %.2f; wrote %s" % (emu, a.out), file=sys.stderr)


if __name__ == "__main__":
    main()
