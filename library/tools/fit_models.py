#!/usr/bin/env python3
"""Fit TurboSpice's clean-room starter models from datasheet figures.

Reads library/models/datasheet_figures.json (typical and limit values
read from public manufacturer datasheets) and writes SPICE `.model`
statements to library/cmp/standard.{dio,bjt,mos,jft}. The netlister
includes these files with `.lib` when no LTspice library is configured,
and the component pickers list them.

The fits are deliberately simple first-order ones (textbook relations from
the SPICE device equations), so every parameter can be traced to a
datasheet figure. See library/models/PROVENANCE.md.

Run from anywhere:  python3 library/tools/fit_models.py
"""

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VT = 0.025865  # thermal voltage at 27 °C


def g(v: float) -> str:
    """Compact number text (4 significant digits, SPICE exponent form)."""
    if v == 0:
        return "0"
    s = f"{v:.4g}"
    return s.replace("e-0", "e-").replace("e+0", "e").replace("e+", "e")


def diode(d: dict) -> str:
    (i1, v1), (i2, v2), (i3, v3) = d["vf"]
    n = (v2 - v1) / (VT * math.log(i2 / i1))
    n = min(max(n, 1.0), 4.0)
    is_ = i1 / math.exp(v1 / (n * VT))
    rs = max((v3 - n * VT * math.log(i3 / is_)) / i3, 1e-3)
    p = {"Is": is_, "N": n, "Rs": rs, "Cjo": d["ct"], "M": 0.33 if d["type"] != "schottky" else 0.5}
    p["Vj"] = 0.4 if d["type"] == "schottky" else (1.8 if d["type"] == "LED" else 0.7)
    if d.get("trr"):
        # trr measured with IF = IR: trr ~ TT * ln(1 + IF/IR) = TT * ln 2
        p["Tt"] = d["trr"] / math.log(2)
    if d["type"] == "zener":
        p["BV"] = d["vz"]
        p["IBV"] = d["izt"]
        p["NBV"] = max(d["zzt"] * d["izt"] / VT, 1.0)
        vpk = d["vz"]
    else:
        p["BV"] = d["vrrm"] * 1.1
        p["IBV"] = 1e-5
        vpk = d["vrrm"]
    body = " ".join(f"{k}={g(v)}" for k, v in p.items())
    return f".model {d['name']} D({body} Iave={g(d['iave'])} Vpk={g(vpk)} mfg={d['mfg']} type={d['type']})"


def junction_c0(c: float, vr: float, vj: float = 0.75, m: float = 0.33) -> float:
    """Zero-bias capacitance from a capacitance quoted at reverse bias vr."""
    return c * (1 + vr / vj) ** m


def bjt(b: dict) -> str:
    ic, vbe = b["vbe"]
    is_ = ic / math.exp(vbe / VT)
    cjc = junction_c0(b["cobo"], 5.0)
    cje = junction_c0(b["cibo"], 0.5)
    # fT = 1 / (2 pi (TF + (Cje + Cjc) Vt / Ic)) at the test current
    tf = max(1 / (2 * math.pi * b["ft"]) - (cje + cjc) * VT / ic, 1e-12)
    icsat, vcesat = b["vcesat"]
    rc = max((vcesat - 0.1) / icsat, 0.05)
    p = {
        "Is": is_,
        "Bf": b["hfe"] * 1.1,
        "Nf": 1,
        "Vaf": b["vaf"],
        "Ikf": b["ikf"],
        "Ise": is_ * 2,
        "Ne": 1.5,
        "Br": 4,
        "Rb": 10 if b["ic"] < 1 else 1,
        "Rc": rc,
        "Cje": cje,
        "Mje": 0.33,
        "Vje": 0.75,
        "Cjc": cjc,
        "Mjc": 0.33,
        "Vjc": 0.75,
        "Tf": tf,
        "Tr": b["ts"],
        "Xtb": 1.5,
    }
    body = " ".join(f"{k}={g(v)}" for k, v in p.items())
    return f".model {b['name']} {b['pol']}({body} Vceo={g(b['vceo'])} Icrating={g(b['ic'])} mfg={b['mfg']})"


def mosfet(m: dict) -> str:
    gfs, idt = m["gfs"]
    kp = gfs * gfs / (2 * idt)
    vgst = m["vgs_ron"] - m["vth"]
    rch = 1 / (kp * vgst)
    rd = max(m["ron"] - rch, m["ron"] * 0.2)
    crss, ciss, coss = m["crss"], m["ciss"], m["coss"]
    isd, vsd = m["vsd"]
    n = 1.2
    p = {
        "Rd": rd * 0.8,
        "Rs": rd * 0.2,
        "Rg": 3,
        "Vto": m["vth"] * (1 if m["pol"] == "N" else -1),
        "Kp": kp,
        "Lambda": 0.01,
        "Cgdmax": crss * 4,
        "Cgdmin": crss * 0.5,
        "A": 0.5,
        "Cgs": max(ciss - crss, crss),
        "Cjo": junction_c0(max(coss - crss, crss), 25.0, 0.7, 0.5),
        "M": 0.5,
        "Vj": 0.7,
        "Is": isd / math.exp(vsd / (n * VT)),
        "N": n,
        "Rb": rd,
        "BV": m["vds"] * 1.1,
    }
    if m["pol"] == "N":
        p["Vto"] = abs(p["Vto"])
    body = " ".join(f"{k}={g(v)}" for k, v in p.items())
    flag = " pchan" if m["pol"] == "P" else ""
    return f".model {m['name']} VDMOS({body}{flag} Vds={g(m['vds'])} Ron={g(m['ron'])} Qg={g(m['qg'])} mfg={m['mfg']})"


def jfet(j: dict) -> str:
    vto = j["vto"]
    beta = j["idss"] / (vto * vto)
    p = {
        "Vto": vto,
        "Beta": beta,
        "Lambda": j["lambda"],
        "Rd": 1,
        "Rs": 1,
        "Cgs": j["ciss"] - j["crss"],
        "Cgd": junction_c0(j["crss"], 10.0, 0.6, 0.5),
        "Pb": 0.6,
        "Is": 1e-14,
    }
    body = " ".join(f"{k}={g(v)}" for k, v in p.items())
    kind = "NJF" if j["pol"] == "N" else "PJF"
    return f".model {j['name']} {kind}({body} mfg={j['mfg']})"


HEADER = """* TurboSpice clean-room starter models ({what}).
* Fitted by library/tools/fit_models.py from public datasheet figures
* (library/models/datasheet_figures.json); see library/models/PROVENANCE.md.
* First-order fits for getting started, not vendor models.
"""


def main() -> None:
    figs = json.loads((ROOT / "models/datasheet_figures.json").read_text())
    out = ROOT / "cmp"
    out.mkdir(exist_ok=True)
    files = {
        "standard.dio": ("diodes", [diode(d) for d in figs["diodes"]]),
        "standard.bjt": ("bipolar transistors", [bjt(b) for b in figs["bjts"]]),
        "standard.mos": ("power MOSFETs", [mosfet(m) for m in figs["mosfets"]]),
        "standard.jft": ("JFETs", [jfet(j) for j in figs["jfets"]]),
    }
    for name, (what, lines) in files.items():
        (out / name).write_text(HEADER.format(what=what) + "\n".join(lines) + "\n")
        print(f"{name}: {len(lines)} models")


if __name__ == "__main__":
    main()
