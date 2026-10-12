#!/usr/bin/env python3
"""Fit TurboSpice's clean-room discrete-semiconductor models from datasheet figures.

Reads library/models/datasheet_figures.json (typical and limit values read
from public manufacturer datasheets) and writes:

* library/cmp/standard.{dio,bjt,mos,jft}: `.model` lines in LTspice's
  component-database format, so the netlister finds a part picked by name and
  the component pickers list it (`mfg=`, `type=`, `Vpk=`, `Iave=`, `Vceo=`,
  `Icrating=`, `Vds=`, `Ron=`, `Qg=` are catalog fields);
* library/sub/<part>.sub: darlington transistors (two transistors plus the
  datasheet's internal shunt resistors and C-E diode);
* library/models/igbt.lib: IGBTs (`Z` element, NIGBT model).

Every parameter comes from a datasheet figure through a first-order SPICE
relation (see PROVENANCE.md). Nothing is copied from vendor SPICE models or
from LTspice's own component database. Pure Python 3.9, no dependencies.

Run from anywhere:  python3 library/tools/fit_models.py
"""

import copy
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VT = 0.025865  # thermal voltage at 27 C


# ----------------------------------------------------------------- utilities


def g(v: float) -> str:
    """Compact number text (4 significant digits, SPICE exponent form)."""
    if v == 0:
        return "0"
    s = f"{v:.4g}"
    return s.replace("e-0", "e-").replace("e+0", "e").replace("e+", "e")


def params(p: dict) -> str:
    return " ".join(f"{k}={g(v)}" for k, v in p.items())


def bisect(f, lo: float, hi: float, n: int = 200) -> float:
    """Root of a monotone f on [lo, hi] (f(lo) and f(hi) of opposite sign)."""
    flo = f(lo)
    for _ in range(n):
        mid = 0.5 * (lo + hi)
        fm = f(mid)
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
    return 0.5 * (lo + hi)


def nelder_mead(f, x0, step=0.3, iters=3000, tol=1e-12):
    """Minimise f over a list of floats (simple Nelder-Mead)."""
    n = len(x0)
    pts = [list(x0)]
    for i in range(n):
        x = list(x0)
        x[i] += step
        pts.append(x)
    vals = [f(p) for p in pts]
    for _ in range(iters):
        order = sorted(range(n + 1), key=lambda i: vals[i])
        pts = [pts[i] for i in order]
        vals = [vals[i] for i in order]
        if abs(vals[-1] - vals[0]) < tol:
            break
        c = [sum(p[i] for p in pts[:-1]) / n for i in range(n)]
        xr = [c[i] + (c[i] - pts[-1][i]) for i in range(n)]
        fr = f(xr)
        if fr < vals[0]:
            xe = [c[i] + 2 * (c[i] - pts[-1][i]) for i in range(n)]
            fe = f(xe)
            pts[-1], vals[-1] = (xe, fe) if fe < fr else (xr, fr)
        elif fr < vals[-2]:
            pts[-1], vals[-1] = xr, fr
        else:
            xc = [c[i] + 0.5 * (pts[-1][i] - c[i]) for i in range(n)]
            fc = f(xc)
            if fc < vals[-1]:
                pts[-1], vals[-1] = xc, fc
            else:
                for j in range(1, n + 1):
                    pts[j] = [pts[0][i] + 0.5 * (pts[j][i] - pts[0][i]) for i in range(n)]
                    vals[j] = f(pts[j])
    best = min(range(n + 1), key=lambda i: vals[i])
    return pts[best]


def junction_c0(c: float, vr: float, vj: float, m: float) -> float:
    """Zero-bias capacitance from a capacitance quoted at reverse bias vr."""
    return c * (1 + vr / vj) ** m


# ----------------------------------------------------------------- loading


def resolve(entries: list) -> list:
    """Expand `same_as` entries (a copy of the named part with overrides)."""
    by = {}
    out = []
    for e in entries:
        if "same_as" in e:
            base = by[e["same_as"]]
            r = copy.deepcopy(base)
            r.update({k: v for k, v in e.items() if k != "same_as"})
            r["variant_of"] = e["same_as"]
        else:
            r = dict(e)
        by[r["name"]] = r
        out.append(r)
    return out


def zeners(families: list) -> list:
    out = []
    for fam in families:
        cols = fam["cols"]
        for row in fam["rows"]:
            r = dict(zip(cols, row))
            z = {k: v for k, v in fam.items() if k not in ("cols", "rows", "prefix")}
            z.update(r)
            z["name"] = fam["prefix"] + r["suffix"]
            z["type"] = "zener"
            out.append(z)
    return out


def load() -> dict:
    """Every part in datasheet_figures.json except the `held` ones: parts whose
    datasheet figures are verified but whose fitted model misses a datasheet
    check (value: the failed checks). They are kept for a better fit, not shipped."""
    figs = json.loads((ROOT / "models/datasheet_figures.json").read_text())
    held = set(figs.get("held", {}))
    d = _load(figs)
    for fam in d:
        d[fam] = [x for x in d[fam] if x.get("name") not in held]
    return d


def _load(figs: dict) -> dict:
    return {
        "diodes": resolve(figs["diodes"]),
        "zeners": zeners(figs["zener_families"]),
        "tvs": resolve(figs["tvs"]),
        "varactors": resolve(figs["varactors"]),
        "bjts": resolve(figs["bjts"]),
        "darlingtons": resolve(figs["darlingtons"]),
        "jfets": resolve(figs["jfets"]),
        "mosfets": resolve(figs["mosfets"]),
        "igbts": resolve(figs["igbts"]),
    }


# ----------------------------------------------------------------- diodes


def diode_iv_fit(vf):
    """Is, N, Rs through three (I, V) forward points:
    V = N Vt ln(I/Is) + I Rs, least squares in V, with N >= 1 (an ideality
    factor below 1 is unphysical; points read off a curve can ask for one)."""
    (i1, v1), (i2, v2), (i3, v3) = vf
    n0 = min(max((v2 - v1) / (VT * math.log(i2 / i1)), 1.0), 6.0)
    is0 = i1 / math.exp(v1 / (n0 * VT))
    rs0 = max((v3 - n0 * VT * math.log(i3 / is0)) / i3, 1e-3)

    def cost(x):
        n, lis, lrs = x
        if n < 1.0 or n > 8:
            return 1e9
        return sum((n * VT * (math.log(i) - lis) + i * math.exp(lrs) - v) ** 2 for i, v in vf)

    n, lis, lrs = nelder_mead(cost, [n0, math.log(is0), math.log(rs0)], 0.2, 6000, 1e-18)
    return math.exp(lis), n, math.exp(lrs)


def diode_iv_fit_hi(vf, is_cap):
    """Is, N, Rs, Ikf through the forward points, for parts whose three-point
    fit needs an Is above the datasheet leakage (forward points only at high
    current, e.g. hyperfast rectifiers): N in [1, 2], Is <= is_cap, and SPICE's
    high-injection knee I = Inrm sqrt(Ikf / (Ikf + Inrm)) carries the extra
    slope (SPICE3 / LTspice diode, Ikf)."""

    def v_at(i, n, is_, rs, ikf):
        inrm = (i * i + math.sqrt(i ** 4 + 4 * ikf * ikf * i * i)) / (2 * ikf)
        return n * VT * math.log(inrm / is_) + i * rs

    def cost(x):
        n, lis, lrs, likf = x
        if n < 1.0 or n > 2.0 or lis > math.log(is_cap):
            return 1e9
        return sum((v_at(i, n, math.exp(lis), math.exp(lrs), math.exp(likf)) - v) ** 2 for i, v in vf)

    best = None
    for n0 in (1.2, 1.6, 2.0):
        x0 = [n0, math.log(is_cap) - 2, math.log(0.01), math.log(vf[1][0])]
        x = nelder_mead(cost, x0, 0.3, 8000, 1e-18)
        if best is None or cost(x) < cost(best):
            best = x
    n, lis, lrs, likf = best
    return math.exp(lis), n, math.exp(lrs), math.exp(likf)


TRR_TAIL = 0.0


def diode_tt(t: dict) -> float:
    """Transit time from the datasheet trr (charge control: the stored
    charge Tt*IF is removed by IR in Tt*ln(1 + IF/IR); the decay of the
    remaining charge down to Irr adds TRR_TAIL*Tt)."""
    return t["typ"] / (math.log(1 + t["if"] / t["ir"]) + TRR_TAIL)


def diode(d: dict) -> str:
    is_, n, rs = diode_iv_fit(d["vf"])
    ikf = None
    # In a p-n diode Is is the reverse current at small bias, so it must sit
    # well under the datasheet leakage limit (or 1 uA without one). If the
    # plain fit breaks that, refit with a high-injection knee. (In a Schottky
    # the leakage is Is itself, so the check does not apply.)
    is_cap = 0.2 * d["ir_max"][1] if d.get("ir_max") else 1e-6
    if d["type"] != "schottky" and is_ > is_cap:
        is_, n, rs, ikf = diode_iv_fit_hi(d["vf"], is_cap)
    kind = d["type"]
    m = 0.5 if kind == "schottky" else 0.33
    vj = 0.4 if kind == "schottky" else (1.8 if kind == "LED" else 0.7)
    c, vr = d["ct"]
    p = {"Is": is_, "N": n, "Rs": rs, "Cjo": junction_c0(c, vr, vj, m), "M": m, "Vj": vj}
    if ikf is not None:
        p["Ikf"] = ikf
    if d.get("trr"):
        p["Tt"] = d.get("tt", diode_tt(d["trr"]))
    p["BV"] = d["vrrm"] * 1.1
    p["IBV"] = 1e-5
    if kind == "schottky":
        # metal-semiconductor barrier: SPICE's Schottky temperature parameters
        # (barrier height ~0.69 eV, saturation-current exponent 2) instead of
        # the silicon p-n defaults EG = 1.11, XTI = 3 (SPICE2/SPICE3 user's guides;
        # Massobrio & Antognetti, Semiconductor Device Modeling with SPICE, ch. 1).
        # Found by the held-out validation set (conformance/validation/findings.md).
        p["Eg"] = 0.69
        p["Xti"] = 2
    return f".model {d['name']} D({params(p)} Iave={g(d['iave'])} Vpk={g(d['vrrm'])} mfg={d['mfg']} type={kind})"


def zener(z: dict) -> str:
    """Forward: three-point fit. Breakdown: I = Izt exp((V - BV)/(NBV Vt)) in
    series with Rs. NBV is the steepest of the three slopes allowed by
    ZZT (typ ~ 0.6 x max) at IZT, ZZK (typ ~ 0.6 x max) at IZK and the
    leakage limit IR at VR (aim at a quarter of it)."""
    is_, n, rs = diode_iv_fit(z["vf"])
    vz, izt = z["vz"], z["izt"]
    a_zzt = max(0.6 * z["zzt"] - rs, 0.05 * z["zzt"]) * izt
    a_zzk = max(0.6 * z["zzk"] - rs, 1.0) * z["izk"]
    a_leak = (vz - z["vr"]) / math.log(izt / (0.25 * z["ir"]))
    # NBV below 1 is allowed: it is a fit parameter for the breakdown knee, and
    # sharp low-voltage zeners need it to meet ZZK at IZK (TFZV6_8B: 60 ohm at
    # 0.1 mA is below Vt/IZK = 260 ohm)
    a = max(min(a_zzt, a_zzk, a_leak), 0.05 * VT)
    bv = vz - rs * izt
    c, vr = z.get("ct", [100e-12, 0])
    p = {
        "Is": is_,
        "N": n,
        "Rs": rs,
        "Cjo": junction_c0(c, vr, 0.7, 0.33),
        "M": 0.33,
        "Vj": 0.7,
        "BV": bv,
        "IBV": izt,
        "NBV": a / VT,
    }
    iave = z["pd"] / vz
    return f".model {z['name']} D({params(p)} Iave={g(iave)} Vpk={g(vz)} mfg={z['mfg']} type=zener)"


def tvs(t: dict) -> str:
    """LTspice's piecewise-linear ("ideal") diode: forward Vfwd + Ron, off
    leakage Roff, reverse breakdown Vrev + Rrev. VBR is centred in the
    datasheet window at IT; Rrev puts VC at IPP 15% inside the limit;
    Roff gives a fifth of the IR limit at VRWM; Ron gives ~3.0 V at 50 A
    (limit 3.5 V)."""
    vbr = 0.5 * (t["vbr"][0] + t["vbr"][1])
    vc = vbr + 0.85 * (t["vc"] - vbr)
    rrev = (vc - vbr) / (t["ipp"] - t["it"])
    reveps = 0.05 * vbr
    vrev = vbr - t["it"] * rrev - reveps / 2
    p = {
        "Ron": (3.0 - 0.7) / 50,
        "Roff": t["vrwm"] / (0.2 * t["ir"]),
        "Vfwd": 0.65,
        "Epsilon": 0.1,
        "Vrev": vrev,
        "Rrev": rrev,
        "RevEpsilon": reveps,
        "Cjo": t["cj"],
        "M": 0.33,
        "Vj": 0.7,
    }
    return f".model {t['name']} D({params(p)} Iave=0.5 Vpk={g(t['vrwm'])} mfg={t['mfg']} type=TVS)"


def varactor(v: dict) -> str:
    """C(VR) = Cjo/(1 + VR/Vj)^M: M from the datasheet tuning ratio, Cjo
    from the nominal capacitance; Rs from Q = 1/(2 pi f C Rs)."""
    vj = 0.75
    r = v["ratio"]
    m = math.log(r["typ"]) / math.log((1 + r["v2"] / vj) / (1 + r["v1"] / vj))
    c, vr = v["ct"]
    cjo = junction_c0(c, vr, vj, m)
    q, qv, f = v["q"]
    cq = cjo / (1 + qv / vj) ** m
    rs = 1 / (2 * math.pi * f * cq * q)
    p = {"Is": 1e-14, "N": 1, "Rs": rs, "Cjo": cjo, "M": m, "Vj": vj, "Fc": 0.5, "BV": v["vr"] * 1.2, "IBV": 1e-6}
    return f".model {v['name']} D({params(p)} Iave=0.01 Vpk={g(v['vr'])} mfg={v['mfg']} type=varactor)"


# ----------------------------------------------------------------- BJTs


def gp_dc(p: dict, vbe: float, vce: float):
    """Gummel-Poon forward-active DC (no ohmic resistances): (Ic, Ib)."""
    vbc = vbe - vce
    ef = math.exp(min(vbe / (p["Nf"] * VT), 700)) - 1
    er = math.exp(min(vbc / VT, 700)) - 1
    i_f = p["Is"] * ef
    i_r = p["Is"] * er
    q1 = 1 / (1 - vbc / p["Vaf"])
    q2 = i_f / p["Ikf"]
    qb = q1 / 2 * (1 + math.sqrt(1 + 4 * q2))
    ic = (i_f - i_r) / qb - i_r / p["Br"]
    ib = i_f / p["Bf"] + p["Ise"] * (math.exp(vbe / (p["Ne"] * VT)) - 1) + i_r / p["Br"]
    return ic, ib


def gp_at(p: dict, ic: float, vce: float):
    """(hFE, Vbe) at collector current ic."""
    vbe = bisect(lambda v: gp_dc(p, v, vce)[0] - ic, 0.0, 1.6, 45)
    icx, ib = gp_dc(p, vbe, vce)
    return icx / ib, vbe


def typical_hfe(b: dict):
    """(ic, vce, typ) points: datasheet typicals, else the min/max limit
    scaled by the anchor point's typ/limit ratio."""
    anchor = next(h for h in b["hfe"] if h[2] is not None)
    lim = anchor[3] if anchor[3] is not None else anchor[2]
    ratio = anchor[2] / lim
    pts = []
    for ic, vce, typ, mn, mx in b["hfe"]:
        if typ is None:
            # limits at high current sit further below the typical curve
            typ = mn * ratio * (1.5 if ic > anchor[0] else 1.0)
            typ = min(typ, 0.9 * anchor[2] if ic > anchor[0] else typ)
            if mx is not None:
                typ = min(typ, 0.9 * mx)
        pts.append((ic, vce, typ))
    return pts, anchor


def bjt_fit(b: dict) -> dict:
    """Gummel-Poon parameters from the datasheet hFE points, VBE(on),
    VCE(sat), fT, Cobo, Cibo and storage time."""
    pts, anchor = typical_hfe(b)
    ic0, vce0, h0 = anchor[0], anchor[1], anchor[2]
    vbe_ic, vbe_vce, vbe_typ = b["vbe_on"][0], b["vbe_on"][1], b["vbe_on"][2]
    # A typical VBE read at low current from the "On Voltages" figure
    # (`vbe_low`: [IC, VCE, VBE]) sets Is; the high-current VBE(on) typical
    # is then reached with an emitter resistance. Without it, a VBE(on)
    # given only at several amperes (TIP41C: 1.4 V at 6 A) would put the
    # ohmic drop into Is and leave VBE about 0.5 V high at small currents.
    hi_vbe = None
    if b.get("vbe_low") and vbe_typ is not None:
        hi_vbe = (vbe_ic, vbe_vce, vbe_typ)
        vbe_ic, vbe_vce, vbe_typ = b["vbe_low"]
    power = b["icmax"] >= 1.0
    base = {"Nf": 1.0, "Br": 4.0, "Vaf": b["vaf"], "Ne": 1.5}
    if vbe_typ is None:
        vbe_typ = 0.7 + 0.06 * math.log10(max(vbe_ic, 1e-6) / 0.01)

    icm = max(q[0] for q in pts)

    def build(x):
        # bounded: h0 <= Bf <= 8 h0, Ikf between 0.2x and 20x the largest
        # test current, Ise between 0.01x and 100x Is
        clamp = lambda v, lo, hi: min(max(v, lo), hi)  # noqa: E731
        bf = h0 * math.exp(clamp(x[0], 0.0, math.log(8)))
        ikf = icm * math.exp(clamp(x[1], math.log(0.2), math.log(20)))
        ise_r = math.exp(clamp(x[2], math.log(0.01), math.log(100)))
        p = dict(base, Bf=bf, Ikf=ikf, Is=1e-14)
        # Is so that Vbe(vbe_ic) = vbe_typ (high injection included)
        q2 = 1.0
        for _ in range(4):
            p["Is"] = vbe_ic * math.sqrt(q2) / math.exp(vbe_typ / VT)
            i_f = p["Is"] * math.exp(vbe_typ / VT)
            q2 = 0.5 * (1 + math.sqrt(1 + 4 * i_f / ikf))
        p["Ise"] = p["Is"] * ise_r
        return p

    def cost(x):
        p = build(x)
        e = 0.0
        for ic, vce, typ in pts:
            try:
                h, _ = gp_at(p, ic, vce)
            except (OverflowError, ZeroDivisionError, ValueError):
                return 1e9
            w = 25.0 if ic == ic0 else 1.0
            e += w * math.log(h / typ) ** 2
        return e

    x0 = [math.log(1.3), math.log(2.0), math.log(2.0)]
    x = nelder_mead(cost, x0, 0.4)
    p = build(x)

    # junction capacitances referred to zero bias
    cjc = junction_c0(b["cobo"][0], b["cobo"][1], 0.75, 0.33)
    cje = junction_c0(b["cibo"][0], b["cibo"][1], 0.75, 0.33)
    ft, ft_ic, _ = b["ft"]
    tf = max(1 / (2 * math.pi * ft) - (cje + cjc) * VT / ft_ic, 1e-12)
    # VCE(sat): Ebers-Moll intrinsic part plus Rc
    # Rc from the first point's typical (half the limit when only the limit
    # is given), but keeping every point at or below 80% of its limit.
    def vsat0(ic_s, ib_s):
        forced = ic_s / ib_s
        return VT * math.log((1 + (forced + 1) / p["Br"]) / max(1 - forced / p["Bf"], 0.05))

    typs = [(ic_k, ib_k, typ_k) for ic_k, ib_k, typ_k, _ in b["vcesat"] if typ_k is not None]
    if len(typs) >= 2:
        # several typical VCE(sat) points (the "Collector-Emitter Saturation
        # Voltage" figure): fit Br (the intrinsic Ebers-Moll part, which sets
        # VCE(sat) at low current) and Rc (the ohmic part at high current) to
        # all of them, least squares in log(VCE(sat)).
        def vsat_cost(x):
            br, rc_ = math.exp(x[0]), math.exp(x[1])
            if not (0.05 <= br <= 50):
                return 1e9
            q = dict(p, Br=br)
            e = 0.0
            for ic_k, ib_k, typ_k in typs:
                f = ic_k / ib_k
                v = VT * math.log((1 + (f + 1) / q["Br"]) / max(1 - f / q["Bf"], 0.05)) + ic_k * rc_
                e += math.log(v / typ_k) ** 2
            return e

        best = None
        for br0 in (0.3, 1.0, 4.0):
            y = nelder_mead(vsat_cost, [math.log(br0), math.log(0.1)], 0.4, 3000)
            if best is None or vsat_cost(y) < vsat_cost(best):
                best = y
        p["Br"] = math.exp(best[0])
    if b["vcesat"] and len(typs) >= 2:
        rc = math.exp(best[1])
        for ic_k, ib_k, _, max_k in b["vcesat"]:
            if max_k is not None:
                rc = min(rc, (0.8 * max_k - vsat0(ic_k, ib_k)) / ic_k)
    elif b["vcesat"]:
        ic_s, ib_s, typ_s, max_s = b["vcesat"][0]
        if typ_s is None:
            typ_s = 0.5 * max_s
        rc = (typ_s - vsat0(ic_s, ib_s)) / ic_s
        for ic_k, ib_k, _, max_k in b["vcesat"]:
            if max_k is not None:
                rc = min(rc, (0.8 * max_k - vsat0(ic_k, ib_k)) / ic_k)
    else:
        # no saturation data (RF parts): a nominal collector resistance
        rc = 2.0
    rc = max(rc, 0.01 if power else 0.1)
    # Rb from VBE(sat) at the largest base current (VBE(sat) = VBE + IB Rb)
    rb = 1.0 if power else 10.0
    vbs = [r for r in b.get("vbesat", []) if r[2] is not None or r[3] is not None]
    if vbs:
        ic_b, ib_b, mn_b, mx_b = max(vbs, key=lambda r: r[1])
        target = 0.5 * (mn_b + mx_b) if (mn_b is not None and mx_b is not None) else (mx_b * 0.9 if mx_b is not None else mn_b)
        vint = gp_at(p, ic_b, 0.3)[1]
        rb = min(max((target - vint) / ib_b, 0.1 if power else 0.5), 50.0)
    re_ = 0.0
    if hi_vbe is not None:
        # Rb and Re together from VBE(on) and VBE(sat) at high current:
        # V = Vint + IB*Rb + IE*Re at both points
        ic_h, vce_h, typ_h = hi_vbe
        h_h, vint_h = gp_at(p, ic_h, vce_h)
        rows = [(ic_h / h_h, ic_h * (1 + 1 / h_h), typ_h - vint_h)]
        if vbs:
            rows.append((ib_b, ic_b + ib_b, target - vint))
        if len(rows) == 2:
            (a1, b1, c1), (a2, b2, c2) = rows
            det = a1 * b2 - a2 * b1
            if abs(det) > 1e-12:
                rb = (c1 * b2 - c2 * b1) / det
                re_ = (a1 * c2 - a2 * c1) / det
        rb = min(max(rb, 0.1 if power else 0.5), 50.0)
        if re_ <= 0.0:
            a1, b1, c1 = rows[0]
            re_ = (c1 - a1 * rb) / b1
        re_ = max(re_, 0.0)
    out = dict(p)
    out.update(
        Re=re_,
        Rb=rb,
        Rc=rc,
        Cje=cje,
        Mje=0.33,
        Vje=0.75,
        Cjc=cjc,
        Mjc=0.33,
        Vjc=0.75,
        Tf=tf,
        Xtb=1.5,
    )
    # storage time: tau_s ~ (Tf + Tr*aR)/(1 - aF*aR) and
    # ts ~ tau_s * ln((IB1 + IB2)/(IC/hFE + IB2)); solve for Tr.
    sw = b.get("sw")
    if sw:
        ts = sw["ts_typ"] if "ts_typ" in sw else 0.6 * sw["ts_max"]
        ar = p["Br"] / (1 + p["Br"])
        af = p["Bf"] / (1 + p["Bf"])
        h = gp_at(p, sw["ic"], 1.0)[0]
        k = math.log((sw["ib1"] + sw["ib2"]) / (sw["ic"] / h + sw["ib2"]))
        tau_s = ts / k
        out["Tr"] = max((tau_s * (1 - af * ar) - tf) / ar, tf)
    else:
        out["Tr"] = 50 * tf
    order = ["Is", "Bf", "Nf", "Vaf", "Ikf", "Ise", "Ne", "Br", "Rb"] + (["Re"] if re_ > 0 else []) + ["Rc", "Cje", "Mje", "Vje", "Cjc", "Mjc", "Vjc", "Tf", "Tr", "Xtb"]
    return {k: out[k] for k in order}


def bjt(b: dict) -> str:
    p = bjt_fit(b)
    return f".model {b['name']} {b['pol']}({params(p)} Vceo={g(b['vceo'])} Icrating={g(b['icmax'])} mfg={b['mfg']})"


def darlington_dc(m: dict, area1: float, r1, r2, ic: float, vce: float):
    """Composite (hFE, VBE) of the darlington at total collector current ic."""
    m1 = dict(m, Is=m["Is"] * area1, Ise=m["Ise"] * area1, Ikf=m["Ikf"] * area1)

    def split(ic2):
        h2, vbe2 = gp_at(m, ic2, vce)
        ie1 = ic2 / h2 + (vbe2 / r2 if r2 else 0.0)
        h1, vbe1 = gp_at(m1, ie1, vce - vbe2)
        ic1 = ie1 * h1 / (h1 + 1)
        ib = ic1 / h1 + (vbe1 / r1 if r1 else 0.0)
        return ic1 + ic2, ib, vbe1 + vbe2

    ic2 = bisect(lambda x: split(x)[0] - ic, ic * 0.5, ic, 35)
    tot, ib, vbe = split(ic2)
    return tot / ib, vbe


def darlington_fit(d: dict) -> dict:
    """One Gummel-Poon set for both transistors (the driver at `area1` of the
    output's area). Is puts VBE(on) at 80% of its limit; Bf puts the
    composite hFE on the datasheet typical at the anchor point."""
    power = bool(d.get("power"))
    area1 = 0.05 if power else 0.2
    r1, r2 = d.get("r1"), d.get("r2")
    anchor = next(h for h in d["hfe"] if h[2] is not None)
    ic0, vce0, h0 = anchor[0], anchor[1], anchor[2]
    vic, vvce, _, vmax = d["vbe_on"]
    vbe_t = 0.8 * vmax
    ikf = (3 if power else 20) * max(h[0] for h in d["hfe"])
    m = {"Is": 1e-14, "Bf": 100.0, "Nf": 1, "Vaf": 100, "Ikf": ikf, "Ise": 1e-14, "Ne": 1.5, "Br": 2}

    def fv(lis):
        m["Is"] = math.exp(lis)
        m["Ise"] = 2 * m["Is"]
        return darlington_dc(m, area1, r1, r2, vic, vvce)[1] - vbe_t

    def fb(lbf):
        m["Bf"] = math.exp(lbf)
        return math.log(darlington_dc(m, area1, r1, r2, ic0, vce0)[0] / h0)

    for _ in range(5):
        fv(bisect(lambda x: -fv(x), math.log(1e-22), math.log(1e-8), 35))
        fb(bisect(fb, math.log(3), math.log(5000), 35))
    return m


def darlington(d: dict) -> str:
    """A darlington as the datasheet draws it: driver Q1, output Q2, R1
    across Q1's B-E, R2 across Q2's B-E, a C-E diode (power types)."""
    pol = d["pol"]
    m = darlington_fit(d)
    power = bool(d.get("power"))
    area1 = 0.05 if power else 0.2
    ic_s, ib_s, _, max_s = d["vcesat"][0]
    cob, vcb = d["cob"]
    cjc = junction_c0(cob, vcb, 0.75, 0.33)
    m.update(
        Rb=1 if power else 10,
        Rc=max(0.3 * max_s / ic_s, 0.01),
        Cje=cjc * 2,
        Cjc=cjc,
        Tf=20e-9 if power else 2e-9,
        Tr=1e-6 if power else 100e-9,
    )
    q = "NPN" if pol == "NPN" else "PNP"
    lines = [
        f"* {d['name']}: {pol} darlington. TurboSpice clean-room model, fitted by",
        "* library/tools/fit_models.py from the datasheet figures in",
        f"* library/models/datasheet_figures.json ({d['ds']}).",
        f"* Vceo={g(d['vceo'])} Icrating={g(d['icmax'])} mfg={d['mfg']}",
        f".subckt {d['name']} C B E",
        f"Q1 C B M {d['name']}_Q {g(area1)}",
        f"Q2 C M E {d['name']}_Q",
    ]
    if d.get("r1"):
        lines.append(f"R1 B M {g(d['r1'])}")
        lines.append(f"R2 M E {g(d['r2'])}")
    if power:
        lines.append(f"D1 E C {d['name']}_D" if pol == "NPN" else f"D1 C E {d['name']}_D")
        lines.append(f".model {d['name']}_D D(Is=1e-12 N=1.5 Rs=0.05 Tt=1e-6 Cjo=100p BV={g(d['vceo'] * 1.1)})")
    lines.append(f".model {d['name']}_Q {q}({params(m)})")
    lines.append(f".ends {d['name']}")
    return "\n".join(lines) + "\n"


# ----------------------------------------------------------------- JFETs


def jfet(j: dict) -> str:
    """Square law Id = Beta (Vgs - Vto)^2 (1 + Lambda Vds).
    From IDSS and gfs (at VGS = 0): Vto = -2 IDSS/gfs, Beta = IDSS/Vto^2.
    From Vto and rDS(on) (switch types): Beta = 1/(2 |Vto| (rDS - Rd - Rs))."""
    pol = 1 if j["pol"] == "N" else -1
    lam = j["lambda"]
    rd = rs = 1.0
    vds = abs(j["vds"])
    if "gfs" in j and "idss" in j:
        vto = -2 * j["idss"] / j["gfs"]
        beta = j["idss"] / (vto * vto) / (1 + lam * vds)
    elif "rds" in j:
        vto = -abs(j["vto"])
        rd = rs = min(1.0, 0.05 * j["rds"])
        beta = 1 / (2 * abs(vto) * (j["rds"] - rd - rs))
    else:
        vto = -abs(j["vto"])
        beta = j["idss"] / (vto * vto) / (1 + lam * vds)
    p = {
        "Vto": vto,
        "Beta": beta,
        "Lambda": lam,
        "Rd": rd,
        "Rs": rs,
        "Cgs": j["cgs"],
        "Cgd": junction_c0(j["cgd"], 10.0, 0.6, 0.5),
        "Pb": 0.6,
        "Is": 1e-14,
    }
    kind = "NJF" if j["pol"] == "N" else "PJF"
    return f".model {j['name']} {kind}({params(p)} mfg={j['mfg']})"


# ----------------------------------------------------------------- VDMOS

F0 = math.pi / (math.pi + 2.0)


def cgd_shape(v: float, a: float):
    """LTspice VDMOS gate-drain capacitance shape (re/docs/spec/models.md
    6.3): returns (charge/delta, fraction) with C = Cgdmin + delta*frac."""
    if v > 0:
        frac = F0 + (1 - F0) * math.tanh(a * v)
        av = abs(a * v)
        lncosh = av + math.log1p(math.exp(-2 * av)) - math.log(2)
        return F0 * v + (1 - F0) * lncosh / a, frac
    frac = F0 * (1 + 2 / math.pi * math.atan(a * v))
    q = F0 * (v + 2 / math.pi * (v * math.atan(a * v) - math.log1p(a * a * v * v) / (2 * a)))
    return q, frac


def mosfet_fit(m: dict) -> dict:
    mtriode = None
    vth_min, vth_typ, vth_max, ith = m["vth"]
    if vth_typ is None:
        vth_typ = 0.5 * (vth_min + vth_max)
    ron = [(r[0], r[1], r[2] if r[2] is not None else 0.8 * r[3], r[3]) for r in m["ron"]]
    if len(ron) >= 2 and (ron[1][2] == ron[0][2] or ron[1][0] == ron[0][0]):
        # two equal RDS(on) values (or one gate voltage) carry no slope: use the first point and gfs
        ron = ron[:1] + ron[2:]
    if "transfer" in m:
        # transfer-curve points (saturation, Id = Kp/2 (Vgs - Vto)^2) and
        # VGS(th) at ith, least squares in log(Id) and relative VGS(th)
        pts = m["transfer"]

        def cost(x, w=1.0):
            vto, lkp = x
            kp = math.exp(lkp)
            e = w * ((vto + math.sqrt(2 * ith / kp)) / vth_typ - 1) ** 2
            for v, i in pts:
                if v <= vto:
                    return 1e9
                e += math.log(kp / 2 * (v - vto) ** 2 / i) ** 2
            return e

        vto, lkp = nelder_mead(cost, [vth_typ, math.log(50.0)], 0.3, 4000, 1e-16)
        if m["vth"][1] is not None and abs((vto + math.sqrt(2 * ith / math.exp(lkp))) / vth_typ - 1) > 0.15:
            # many transfer points outvote VGS(th): weight it like 25 points
            vto, lkp = nelder_mead(lambda x: cost(x, 25.0), [vth_typ, math.log(50.0)], 0.3, 4000, 1e-16)
        kp = math.exp(lkp)
        vgs, _, r0, _ = ron[0]
        rx = max(r0 - 1 / (kp * (vgs - vto)), 0.05 * r0)
        if len(ron) >= 2:
            # the second RDS(on) point sets the triode conductance Kp*mtriode
            (va, _, ra, _), (vb, _, rb, _) = ron[0], ron[1]
            k_tri = (1 / (vb - vto) - 1 / (va - vto)) / (rb - ra)
            if k_tri > 0 and abs(k_tri / kp - 1) > 0.15:
                mtriode = k_tri / kp
                rx = max(ra - 1 / (k_tri * (va - vto)), 0.05 * ra)
    else:
        vto = vth_typ
        kp = None
        for _ in range(6):
            if len(ron) >= 2:
                (va, _, ra, _), (vb, _, rb, _) = ron[0], ron[1]
                kp = (1 / (vb - vto) - 1 / (va - vto)) / (rb - ra)
                rx = ra - 1 / (kp * (va - vto))
            else:
                gtyp, gmin, _, gid = m["gfs"]
                gfs = gtyp if gtyp is not None else 1.5 * gmin
                kp = gfs * gfs / (2 * gid)
                rx = ron[0][2] - 1 / (kp * (ron[0][0] - vto))
            if kp <= 0 or rx < 0.1 * ron[0][2]:
                # the channel carries 85% of RDS(on) at the first point
                rx = 0.15 * ron[0][2]
                kp = 1 / ((ron[0][2] - rx) * (ron[0][0] - vto))
            vto = vth_typ - math.sqrt(2 * ith / kp)
        # Two RDS(on) points set the triode conductance Kp*mtriode; gfs sets
        # the saturation Kp (gfs = sqrt(2 Kp Id)). A power MOSFET's channel is
        # far from one square law across both, so when the triode fit misses
        # the datasheet gfs by more than 15%, take Kp from gfs and let
        # LTspice's VDMOS mtriode carry the rest (saturation at Vds = Vgst/mtriode).
        gtyp, _, _, gid = m.get("gfs") or (None, None, None, None)
        if len(ron) >= 2 and gtyp is not None and abs(math.sqrt(2 * kp * gid) / gtyp - 1) > 0.15:
            k_tri = kp
            kp = gtyp * gtyp / (2 * gid)
            mtriode = k_tri / kp
            vto = vth_typ - math.sqrt(2 * ith / kp)
            # the RDS(on) points were solved with the old Vto: re-solve Kp*mtriode and Rx
            (va, _, ra, _), (vb, _, rb, _) = ron[0], ron[1]
            k_tri = (1 / (vb - vto) - 1 / (va - vto)) / (rb - ra)
            if k_tri > 0:
                mtriode = k_tri / kp
                rx = max(ra - 1 / (k_tri * (va - vto)), 0.1 * ra)
    # Source degeneration: the measured gfs is g/(1 + g Rs). Where the default
    # split (Rs = Rx/4) would leave gfs more than 15% below the datasheet
    # typical (high-voltage parts, whose RDS(on) is mostly drift region), keep
    # Rs below 0.3/gfs and take Kp from the intrinsic g = gfs/(1 - gfs Rs).
    rs_part = 0.25 * rx
    gtyp, _, _, gid = m.get("gfs") or (None, None, None, None)
    if gtyp and gid and "transfer" not in m:
        g_eff = math.sqrt(2 * kp * gid)
        g_eff /= 1 + g_eff * rs_part
        if g_eff < 0.85 * gtyp:
            k_tri = kp * (mtriode or 1.0)
            for _ in range(4):
                rs_part = min(0.25 * rx, 0.3 / gtyp)
                g0 = gtyp / (1 - gtyp * rs_part)
                kp = g0 * g0 / (2 * gid)
                vto = vth_typ - math.sqrt(2 * ith / kp)
                if len(ron) >= 2:
                    mtriode = k_tri / kp
                else:
                    k_tri = kp * (mtriode or 1.0)
                    rx = max(ron[0][2] - 1 / (k_tri * (ron[0][0] - vto)), 0.1 * ron[0][2])
    a = 0.5
    caps = m["caps"]
    vdsc = caps["vds"]
    ciss, coss, crss = caps["ciss"][0], caps["coss"][0], caps["crss"][0]
    qg = m.get("qg")
    # Cgd(V) = Cgdmin + delta*frac(Vgd). Crss at Vgd = -vdsc pins one
    # combination; the Miller charge Qgd (Vgd from Vpl - Vdd to ~Vpl) the other.
    _, fr = cgd_shape(-vdsc, a)
    if qg:
        # total gate charge with a resistive load: Vgs from 0 to qg["vgs"]
        # while Vgd goes from -Vdd to about +Vgs:
        #   Qg = Cgs Vgs + cmin (Vgs + Vdd) + delta (q(Vgs) - q(-Vdd))
        # and Crss = cmin + delta frac(-vdsc).
        qtyp = qg["typ"] if qg["typ"] is not None else 0.75 * qg["max"]
        vg, vdd = qg["vgs"], qg["vds"]
        cgs0 = max(ciss - crss, 0.1 * ciss)
        rest = qtyp - cgs0 * vg
        # rest = cmin (vg + vdd) + delta (q(vg) - q(-vdd)); crss = cmin + delta fr.
        # The shape parameter A sets how much charge the Miller region can
        # hold for a given Crss: take the smallest A (softest transition)
        # that leaves Cgdmin >= 0.3 Crss.
        sol = None
        for k in range(41):
            a = 0.1 * 100 ** (k / 40)
            _, fr = cgd_shape(-vdsc, a)
            qa, _ = cgd_shape(vg, a)
            qb, _ = cgd_shape(-vdd, a)
            delta = (rest - crss * (vg + vdd)) / ((qa - qb) - fr * (vg + vdd))
            cmin = crss - delta * fr
            sol = (a, cmin, delta)
            if delta > 0 and cmin >= 0.3 * crss:
                break
        a, cmin, delta = sol
        if delta <= 0 or cmin < 0.3 * crss:
            cmin = 0.3 * crss
            _, fr = cgd_shape(-vdsc, a)
            delta = (crss - cmin) / fr
    else:
        cmin = 0.5 * crss
        delta = (crss - cmin) / fr
    cgdmax = cmin + delta
    cgs = max(ciss - crss, 0.1 * ciss)
    vj, mj = 0.7, 0.5
    cjo = junction_c0(max(coss - crss, 0.1 * coss), vdsc, vj, mj)
    # body diode: 75% of VSD across the junction, 25% across Rb
    isd, vsd_typ, vsd_max = m["vsd"]
    if vsd_typ is None:
        vsd_typ = 0.8 * vsd_max
    # body diode emission coefficient: GaN reverse conduction and the SiC PiN
    # body diode (3 V knee) are far softer than a silicon junction
    n = 2.0 if m.get("gan") else (4.0 if m.get("sic") else 1.2)
    rb = 0.25 * vsd_typ / isd
    is_d = isd / math.exp(0.75 * vsd_typ / (n * VT))
    p = {
        "Rd": rx - rs_part,
        "Rs": rs_part,
        "Rg": m.get("rg", 2),
        "Vto": vto if m["pol"] == "N" else -vto,
        "Kp": kp,
        "Lambda": m.get("lambda", 0.01),
        "Cgdmax": cgdmax,
        "Cgdmin": cmin,
        "A": a,
        "Cgs": cgs,
        "Cjo": cjo,
        "M": mj,
        "Vj": vj,
        "Is": is_d,
        "N": n,
        "Rb": rb,
        "BV": m["vds"] * 1.1,
    }
    if mtriode is not None:
        p["mtriode"] = mtriode
    if "trr" in m:
        trr, qrr, i_f = m["trr"]
        p["Tt"] = qrr / i_f
    return p


# Silicon drift-region and contact resistance follow the lattice-limited carrier
# mobility, mu ~ T^-2.42 for electrons and T^-2.2 for holes (Sze & Ng, Physics of
# Semiconductor Devices, 3rd ed., sec. 1.5). Rd and Rs get that law as VDMOS's
# quadratic coefficients about TNOM (300 K): R(T) = R (1 + a x + a (a - 1) / 2 x^2),
# x = (T - TNOM) / 300 K. Without them RDS(on) barely changed with temperature
# (found by the held-out validation set, conformance/validation/findings.md).
# GaN and SiC FETs keep the defaults: their resistances follow other laws.
MOBILITY_EXP = {"N": 2.42, "P": 2.2}


def mosfet_tc(m: dict) -> dict:
    if m.get("gan") or m.get("sic"):
        return {}
    a = MOBILITY_EXP[m["pol"]]
    t1, t2 = a / 300.15, a * (a - 1) / 2 / 300.15**2
    return {"Trd1": t1, "Trd2": t2, "Trs1": t1, "Trs2": t2}


def mosfet(m: dict) -> str:
    p = mosfet_fit(m)
    p.update(mosfet_tc(m))
    flag = " pchan" if m["pol"] == "P" else ""
    ron = m["ron"][0]
    ron_v = ron[2] if ron[2] is not None else ron[3]
    qg = m.get("qg")
    qg_v = (qg["typ"] if qg["typ"] is not None else qg["max"]) if qg else 0
    extra = f" Qg={g(qg_v)}" if qg_v else ""
    return f".model {m['name']} VDMOS({params(p)}{flag} Vds={g(m['vds'])} Ron={g(ron_v)}{extra} mfg={m['mfg']})"


# ----------------------------------------------------------------- IGBTs


def igbt(i: dict) -> str:
    p = i["model"]
    kind = "NIGBT" if i["pol"] == "N" else "PIGBT"
    return f".model {i['name']} {kind}({params(p)})"


# ----------------------------------------------------------------- output

HEADER = """* TurboSpice clean-room models ({what}).
* Fitted by library/tools/fit_models.py from public datasheet figures
* (library/models/datasheet_figures.json); see library/models/PROVENANCE.md
* and library/INDEX.md. Not vendor models: for exact results use the
* manufacturer's model.
"""


def build() -> dict:
    """{relative path: text} of every generated library file."""
    d = load()
    files = {}
    dio = [diode(x) for x in d["diodes"]]
    dio += [zener(x) for x in d["zeners"]]
    dio += [tvs(x) for x in d["tvs"]]
    dio += [varactor(x) for x in d["varactors"]]
    files["cmp/standard.dio"] = HEADER.format(what="diodes") + "\n".join(dio) + "\n"
    files["cmp/standard.bjt"] = HEADER.format(what="bipolar transistors") + "\n".join(bjt(x) for x in d["bjts"]) + "\n"
    files["cmp/standard.mos"] = HEADER.format(what="power MOSFETs") + "\n".join(mosfet(x) for x in d["mosfets"]) + "\n"
    files["cmp/standard.jft"] = HEADER.format(what="JFETs") + "\n".join(jfet(x) for x in d["jfets"]) + "\n"
    for x in d["darlingtons"]:
        files[f"sub/{x['name']}.sub"] = darlington(x)
    igbts = [i for i in d["igbts"] if "model" in i]
    if igbts:
        files["models/igbt.lib"] = (
            HEADER.format(what="IGBTs")
            + "* Use with a Z element (symbol Misc/nigbt): Z1 C G E <name>\n"
            + "\n".join(igbt(x) for x in igbts)
            + "\n"
        )
    return files


def main() -> None:
    for rel, text in build().items():
        path = ROOT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        n = text.count(".model ") if rel.startswith("cmp") else 1
        print(f"{rel}: {n}")


if __name__ == "__main__":
    main()
