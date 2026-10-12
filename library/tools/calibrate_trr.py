#!/usr/bin/env python3
"""Set a diode's transit time Tt by simulating its datasheet trr circuit.

The charge-control estimate (fit_models.diode_tt) ignores the junction
capacitance, which dominates the recovery of Schottky and small fast diodes;
their simulated trr then lands well above the datasheet typical. For every
diode whose typical-trr check fails, this scales Tt by typ/measured and
re-runs the test circuit (a few rounds), then writes the result into
datasheet_figures.json as `tt` with a `tt_note` (as for 1N4148).

Usage: python3 library/tools/calibrate_trr.py [rounds]
"""

import json
import re
import subprocess
import sys
from pathlib import Path

LIB = Path(__file__).resolve().parents[1]
FIGS = LIB / "models/datasheet_figures.json"
RESULTS = LIB / "models/test_results.json"
TOOLS = LIB / "tools"
NOTE = "Tt set by simulating the datasheet trr circuit (library/tools/calibrate_trr.py): the junction capacitance adds to the charge-control estimate"

sys.path.insert(0, str(TOOLS))
import fit_models as fm  # noqa: E402


def run(*args):
    subprocess.run([sys.executable, *args], check=True, capture_output=True)


def failing(results: dict) -> dict:
    """name -> (measured trr, typical) for diodes failing the typical-trr check."""
    out = {}
    for name, r in results.items():
        for f in r["failed"]:
            m = re.match(r"trr=(\S+) typ (\S+) ", f)
            if m:
                out[name] = (float(m.group(1)), float(m.group(2)))
    return out


def set_tt(lines: list, name: str, tt: float) -> bool:
    """Rewrite the one-line JSON entry of `name` with a new tt."""
    key = f'{{"name": "{name}",'
    for i, line in enumerate(lines):
        if line.lstrip().startswith(key):
            comma = line.rstrip().endswith(",")
            e = json.loads(line.strip().rstrip(","))
            e["tt"] = float(f"{tt:.4g}")
            e["tt_note"] = NOTE
            lines[i] = line[: len(line) - len(line.lstrip())] + json.dumps(e, ensure_ascii=False) + ("," if comma else "")
            return True
    return False


def main() -> int:
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 4
    todo = failing(json.loads(RESULTS.read_text()))
    print(f"{len(todo)} diodes miss their typical trr")
    for k in range(rounds):
        if not todo:
            break
        diodes = {d["name"]: d for d in fm.load()["diodes"]}
        lines = FIGS.read_text().split("\n")
        for name, (meas, typ) in todo.items():
            d = diodes.get(name)
            if not d or not d.get("trr"):
                continue
            tt = d.get("tt", fm.diode_tt(d["trr"])) * typ / meas
            set_tt(lines, name, tt)
        FIGS.write_text("\n".join(lines))
        run(str(TOOLS / "fit_models.py"))
        run(str(TOOLS / "discrete_tests.py"), "gen")
        names = list(todo)
        subprocess.run([sys.executable, str(TOOLS / "discrete_tests.py"), "check", *names], capture_output=True)
        res = json.loads(RESULTS.read_text())
        todo = {n: v for n, v in failing({n: res[n] for n in names if n in res}).items()}
        print(f"round {k + 1}: {len(todo)} still miss")
    print("re-run `discrete_tests.py check` (no filter) to refresh test_results.json for every part")
    return 0


if __name__ == "__main__":
    sys.exit(main())
