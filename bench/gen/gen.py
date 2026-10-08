#!/usr/bin/env python3
"""Generate the TurboSpice benchmark circuit set.

    python3 bench/gen/gen.py            # (re)writes bench/circuits/<category>/<name>.{cir,json}

Every circuit is original and written in a *portable SPICE subset* (SPICE3 syntax that
TurboSpice, LTspice and ngspice all accept). Per-engine differences are applied at run time
by the dialect adapter in bench/runner/src/dialect.rs. Circuits that need an LTspice-only
feature (.step, mc()) carry an "engines" whitelist.

The metadata schema is documented in docs/bench/METHODOLOGY.md ("Case metadata").
"""
import json
import math
import os
import random
import shutil
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import truth as T  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "circuits")
CASES = []

LT_ONLY = ["tspice", "ltspice"]  # .step / mc(): not in ngspice batch syntax


def f(x):
    """Format a number for a netlist (plain exponent notation, no engineering suffixes)."""
    if isinstance(x, int):
        return str(x)
    if x == 0:
        return "0"
    return "%.12g" % x


def case(name, category, family, desc, lines, analysis, **meta):
    m = {"name": name, "category": category, "family": family, "description": desc, "analysis": analysis}
    m.update(meta)
    text = "* %s: %s\n" % (name, desc) + "\n".join(lines) + "\n.end\n"
    CASES.append((m, text))


def pwl(points):
    return "PWL(" + " ".join("%s %s" % (f(t), f(v)) for t, v in points) + ")"


def step_points(amp, td, tr):
    return [(0.0, 0.0), (td, 0.0), (td + tr, amp)]


def tran(tstop, n=200):
    return ".tran %s %s" % (f(tstop / n), f(tstop))


# ---------------------------------------------------------------- shared device models (our own values)
DMOD = ".model DMOD D(Is=2e-14 N=1.05 Rs=0.05 Cjo=20e-12 Vj=0.7 M=0.4 Tt=4e-9 Bv=150 Ibv=1e-6)"
DFAST = ".model DFAST D(Is=1e-12 N=1.0 Rs=0.01 Cjo=50e-12 Vj=0.6 M=0.5 Tt=1e-9)"
QN = ".model QN NPN(Is=1e-15 Bf=180 Vaf=90 Br=4 Rb=40 Re=0.4 Rc=4 Cje=8e-12 Vje=0.75 Mje=0.33 Cjc=4e-12 Vjc=0.7 Mjc=0.4 Tf=0.35e-9 Tr=40e-9 Ikf=0.08)"
QP = ".model QP PNP(Is=1.2e-15 Bf=120 Vaf=60 Br=3 Rb=60 Re=0.6 Rc=6 Cje=10e-12 Vje=0.75 Mje=0.33 Cjc=6e-12 Vjc=0.7 Mjc=0.4 Tf=0.6e-9 Tr=60e-9 Ikf=0.05)"
NM1 = ".model NM1 NMOS(Level=1 Vto=0.7 Kp=110e-6 Gamma=0.45 Phi=0.7 Lambda=0.03 Tox=20e-9 Cgso=3e-10 Cgdo=3e-10 Cj=2e-4 Cjsw=1e-9 Mj=0.5 Mjsw=0.33 Pb=0.8)"
PM1 = ".model PM1 PMOS(Level=1 Vto=-0.75 Kp=45e-6 Gamma=0.5 Phi=0.7 Lambda=0.04 Tox=20e-9 Cgso=3e-10 Cgdo=3e-10 Cj=3e-4 Cjsw=1.2e-9 Mj=0.5 Mjsw=0.33 Pb=0.8)"
NM3 = ".model NM3 NMOS(Level=3 Vto=0.65 Kp=100e-6 Gamma=0.5 Phi=0.7 Tox=15e-9 Nsub=1e16 Uo=550 Vmax=1.5e5 Theta=0.1 Eta=0.02 Kappa=0.2 Xj=0.2e-6 Ld=0.05e-6 Cgso=2.5e-10 Cgdo=2.5e-10 Cj=2e-4 Cjsw=1e-9 Pb=0.8)"
PM3 = ".model PM3 PMOS(Level=3 Vto=-0.7 Kp=40e-6 Gamma=0.55 Phi=0.7 Tox=15e-9 Nsub=1.5e16 Uo=200 Vmax=1.2e5 Theta=0.12 Eta=0.02 Kappa=0.2 Xj=0.2e-6 Ld=0.05e-6 Cgso=2.5e-10 Cgdo=2.5e-10 Cj=3e-4 Cjsw=1.2e-9 Pb=0.8)"
NB3 = ".model NB3 NMOS(Level=8 Tox=4.1e-9 Vth0=0.42 K1=0.55 K2=-0.02 U0=0.042 Ua=-1e-9 Ub=2.5e-18 Vsat=1e5 Rdsw=150 Nch=2.3e17 Xj=1e-7 Pclm=1.2 Cgso=3e-10 Cgdo=3e-10 Cj=1e-3 Cjsw=2e-10 Capmod=3)"
PB3 = ".model PB3 PMOS(Level=8 Tox=4.1e-9 Vth0=-0.42 K1=0.55 K2=-0.02 U0=0.011 Ua=1e-9 Ub=1e-18 Vsat=8e4 Rdsw=300 Nch=4e17 Xj=1e-7 Pclm=1.0 Cgso=3e-10 Cgdo=3e-10 Cj=1.1e-3 Cjsw=2.2e-10 Capmod=3)"
NB4 = ".model NB4 NMOS(Level=14 Toxe=2.2e-9 Vth0=0.36 K1=0.45 U0=0.035 Vsat=1.1e5 Rdsw=120 Ndep=2.5e18 Xj=3e-8 Pclm=1.0 Cgso=2.5e-10 Cgdo=2.5e-10)"
PB4 = ".model PB4 PMOS(Level=14 Toxe=2.3e-9 Vth0=-0.36 K1=0.45 U0=0.009 Vsat=8e4 Rdsw=250 Ndep=3e18 Xj=3e-8 Pclm=0.9 Cgso=2.5e-10 Cgdo=2.5e-10)"
SWM = ".model SWM SW(Ron=0.02 Roff=1e7 Vt=2.5 Vh=0)"
NJ = ".model NJ NJF(Vto=-2 Beta=1.3e-3 Lambda=0.01 Rd=5 Rs=5 Cgs=3e-12 Cgd=1.5e-12 Is=1e-14)"


# ================================================================= ANALYTIC
def analytic():
    cat = "analytic"
    # ---- RC step (PWL ramp-step, exact)
    for i, (r, c, trf) in enumerate([(1e3, 1e-6, 1e-3), (1e3, 1e-9, 1e-2), (1.0, 1.0, 1e-3), (1e6, 1e-12, 0.05), (50.0, 2e-6, 0.2)]):
        tau = r * c
        pts = step_points(1.0, 0.1 * tau, trf * tau)
        tstop = 8 * tau
        case("rc_step_%d" % i, cat, "rc", "RC low-pass step, tau=%s" % f(tau),
             ["V1 in 0 " + pwl(pts), "R1 in out " + f(r), "C1 out 0 " + f(c), tran(tstop)],
             "tran", tstop=tstop, probes=["v(out)"],
             truth=[T.lti_pwl_truth([1.0], [1.0, tau], pts, "v(out)")],
             physics=[{"kind": "charge", "i": "i(v1)", "sign": -1, "c": c, "a": "out", "b": "0"}])
    # ---- RL step
    for i, (r, l) in enumerate([(10.0, 1e-3), (1e3, 10e-6), (0.1, 1e-6)]):
        tau = l / r
        pts = step_points(1.0, 0.1 * tau, 1e-3 * tau)
        tstop = 8 * tau
        case("rl_step_%d" % i, cat, "rl", "RL step, tau=%s" % f(tau),
             ["V1 in 0 " + pwl(pts), "L1 in out " + f(l), "R1 out 0 " + f(r), tran(tstop)],
             "tran", tstop=tstop, probes=["v(out)"],
             truth=[T.lti_pwl_truth([1.0], [1.0, tau], pts, "v(out)")])
    # ---- series RLC step (output across C)
    for i, q in enumerate([0.1, 0.49, 0.7071, 2.0, 20.0]):
        l, c = 10e-6, 1e-9
        w0 = 1 / math.sqrt(l * c)
        r = math.sqrt(l / c) / q
        tstop = (40 + 4 * q) / w0 * (1 if q < 5 else 5)
        pts = step_points(1.0, 1 / w0, 0.05 / w0)
        case("rlc_series_q%s" % str(q).replace(".", "p"), cat, "rlc", "series RLC step, Q=%s" % q,
             ["V1 in 0 " + pwl(pts), "R1 in a " + f(r), "L1 a out " + f(l), "C1 out 0 " + f(c), "Vs out x 0", "Rx x 0 1e12", tran(tstop)],
             "tran", tstop=tstop, probes=["v(out)"],
             truth=[T.lti_pwl_truth([1.0], [1.0, r * c, l * c], pts, "v(out)")])
    # ---- parallel RLC driven by a current ramp-step
    for i, q in enumerate([1.0, 10.0]):
        l, c = 1e-3, 1e-6
        w0 = 1 / math.sqrt(l * c)
        r = q * math.sqrt(l / c)
        pts = step_points(1e-3, 1 / w0, 0.2 / w0)
        tstop = 12 * q / w0 + 20 / w0
        case("rlc_parallel_%d" % i, cat, "rlc", "parallel RLC, current step, Q=%s" % q,
             ["I1 0 out " + pwl(pts), "R1 out 0 " + f(r), "L1 out 0 " + f(l), "C1 out 0 " + f(c), tran(tstop)],
             "tran", tstop=tstop, probes=["v(out)"],
             truth=[T.lti_pwl_truth([0.0, l], [1.0, l / r, l * c], pts, "v(out)")])
    # ---- lossless LC tank, long runs: phase and amplitude drift (energy conservation)
    for n_per in (100, 1000):
        l, c = 1e-6, 1e-9
        w0 = 1 / math.sqrt(l * c)
        per = 2 * math.pi / w0
        pts = step_points(1e-3, 0.5 * per, 0.25 * per)
        tstop = n_per * per
        case("lc_tank_%dper" % n_per, cat, "lc", "lossless LC tank, current step, %d periods" % n_per,
             ["I1 0 out " + pwl(pts), "L1 out m " + f(l), "Vl m 0 0", "C1 out 0 " + f(c), ".tran %s %s" % (f(per / 50), f(tstop))],
             "tran", tstop=tstop, probes=["v(out)"], window=[tstop - 5 * per, tstop],
             truth=[T.lti_pwl_truth([0.0, l], [1.0, 0.0, l * c], pts, "v(out)")],
             physics=[{"kind": "lc_energy", "c": c, "v": "v(out)", "l": l, "i": "i(vl)", "i0": 1e-3, "from": 2 * per}],
             tight_n=200 * n_per, tol=1e-2)
    # ---- RC ladders (unloaded): transient
    for n in (2, 3, 5, 8):
        r, c = 1e3, 1e-9
        mats = []
        lines = ["V1 n0 0 " + pwl(step_points(1.0, 1e-6, 1e-7))]
        for k in range(n):
            mats.append(T.abcd_series([r]))
            mats.append(T.abcd_shunt_y([0.0, c]))
            lines += ["R%d n%d n%d %s" % (k + 1, k, k + 1, f(r)), "C%d n%d 0 %s" % (k + 1, k + 1, f(c))]
        num, den = T.chain_tf(T.chain(mats), 0.0, None)
        tstop = 4 * r * c * n * n + 2e-6
        lines.append(tran(tstop))
        pts = step_points(1.0, 1e-6, 1e-7)
        case("rc_ladder_tran_%d" % n, cat, "ladder", "%d-section RC ladder step" % n, lines, "tran",
             tstop=tstop, probes=["v(n%d)" % n],
             truth=[T.lti_pwl_truth(num, den, pts, "v(n%d)" % n)])
    # ---- RC ladders: AC
    for n in (4, 16):
        r, c = 1e3, 1e-9
        mats, lines = [], ["V1 n0 0 DC 0 AC 1"]
        for k in range(n):
            mats += [T.abcd_series([r]), T.abcd_shunt_y([0.0, c])]
            lines += ["R%d n%d n%d %s" % (k + 1, k, k + 1, f(r)), "C%d n%d 0 %s" % (k + 1, k + 1, f(c))]
        num, den = T.chain_tf(T.chain(mats), 0.0, None)
        lines.append(".ac dec 20 100 1e8")
        case("rc_ladder_ac_%d" % n, cat, "ladder", "%d-section RC ladder AC" % n, lines, "ac",
             probes=["v(n%d)" % n, "v(n%d)" % (n // 2)], truth=[T.ac_truth(num, den, "v(n%d)" % n)])
    # ---- doubly terminated LC ladder filters (Butterworth / Chebyshev): AC and step
    def lc_ladder(g, r0, fc):
        wc = 2 * math.pi * fc
        mats, lines = [], []
        node = "in"
        for k, gk in enumerate(g):
            if k % 2 == 0:  # shunt C
                c = gk / (wc * r0)
                mats.append(T.abcd_shunt_y([0.0, c]))
                lines.append("C%d %s 0 %s" % (k + 1, node, f(c)))
            else:  # series L
                l = gk * r0 / wc
                nxt = "n%d" % (k + 1)
                mats.append(T.abcd_series([0.0, l]))
                lines.append("L%d %s %s %s" % (k + 1, node, nxt, f(l)))
                node = nxt
        return mats, lines, node

    for kind, n, rip in [("butter", 3, 0), ("butter", 5, 0), ("butter", 7, 0), ("butter", 9, 0), ("cheby", 3, 0.5), ("cheby", 5, 0.5), ("cheby", 7, 1.0)]:
        g = T.butterworth_g(n) if kind == "butter" else T.chebyshev_g(n, rip)
        r0, fc = 50.0, 1e6
        mats, body, out = lc_ladder(g, r0, fc)
        num, den = T.chain_tf(T.chain(mats), r0, r0)
        lines = ["V1 src 0 DC 0 AC 1", "Rs src in %s" % f(r0)] + body + ["RL %s 0 %s" % (out, f(r0)), ".ac dec 50 1e4 1e8"]
        case("lc_%s%d_ac" % (kind, n), cat, "lcfilter", "%s LC ladder n=%d, AC" % (kind, n), lines, "ac",
             probes=["v(%s)" % out], truth=[T.ac_truth(num, den, "v(%s)" % out)])
        if n in (3, 5) or kind == "cheby" and n == 5:
            if kind == "cheby" and n == 3:
                continue
            pts = step_points(2.0, 1e-7, 2e-8)
            tstop = 8e-6
            lines = ["V1 src 0 " + pwl(pts), "Rs src in %s" % f(r0)] + body + ["RL %s 0 %s" % (out, f(r0)), tran(tstop)]
            case("lc_%s%d_step" % (kind, n), cat, "lcfilter", "%s LC ladder n=%d, step" % (kind, n), lines, "tran",
                 tstop=tstop, probes=["v(%s)" % out], truth=[T.lti_pwl_truth(num, den, pts, "v(%s)" % out)])
    # ---- simple AC: RC LP/HP and RLC band-pass
    case("ac_rc_lowpass", cat, "acsimple", "RC low-pass AC",
         ["V1 in 0 DC 0 AC 1", "R1 in out 1e3", "C1 out 0 1e-7", ".ac dec 20 1 1e9"], "ac",
         probes=["v(out)"], truth=[T.ac_truth([1.0], [1.0, 1e-4], "v(out)")])
    case("ac_rc_highpass", cat, "acsimple", "CR high-pass AC",
         ["V1 in 0 DC 0 AC 1", "C1 in out 1e-7", "R1 out 0 1e3", ".ac dec 20 1 1e9"], "ac",
         probes=["v(out)"], truth=[T.ac_truth([0.0, 1e-4], [1.0, 1e-4], "v(out)")])
    for q in (1.0, 10.0, 300.0):
        l, c = 1e-3, 1e-9
        r = math.sqrt(l / c) / q
        case("ac_rlc_bandpass_q%d" % q, cat, "acsimple", "series RLC band-pass (output across R), Q=%g" % q,
             ["V1 in 0 DC 0 AC 1", "L1 in a " + f(l), "C1 a out " + f(c), "R1 out 0 " + f(r), ".ac dec 200 1e4 1e6"], "ac",
             probes=["v(out)"], truth=[T.ac_truth([0.0, r * c], [1.0, r * c, l * c], "v(out)")])
    # ---- Sallen-Key with an exact unity buffer (E gain 1)
    r1, r2, c1, c2 = 10e3, 10e3, 2.2e-9, 1e-9
    num, den = [1.0], [1.0, c2 * (r1 + r2), r1 * r2 * c1 * c2]
    sk = ["R1 in a " + f(r1), "R2 a b " + f(r2), "C1 a out " + f(c1), "C2 b 0 " + f(c2), "E1 out 0 b 0 1"]
    case("sallenkey_ac", cat, "opamp", "unity-gain Sallen-Key LP, AC", ["V1 in 0 DC 0 AC 1"] + sk + [".ac dec 40 10 1e7"], "ac",
         probes=["v(out)"], truth=[T.ac_truth(num, den, "v(out)")])
    pts = step_points(1.0, 1e-5, 1e-6)
    case("sallenkey_step", cat, "opamp", "unity-gain Sallen-Key LP, step", ["V1 in 0 " + pwl(pts)] + sk + [tran(3e-4)], "tran",
         tstop=3e-4, probes=["v(out)"], truth=[T.lti_pwl_truth(num, den, pts, "v(out)")])
    # ---- finite-gain inverting integrator (E, A=1e5)
    a, rin, rf, cf = 1e5, 10e3, 1e6, 10e-9
    tau = rf * cf
    num = [-a * rf]
    den = [rin * (a + 1) + rf, tau * rin * (a + 1)]
    pts = step_points(0.1, 1e-3, 1e-4)
    case("lossy_integrator_step", cat, "opamp", "inverting lossy integrator, E-source opamp A=1e5",
         ["V1 in 0 " + pwl(pts), "R1 in inm " + f(rin), "R2 inm out " + f(rf), "C1 inm out " + f(cf), "E1 out 0 0 inm " + f(a), tran(0.06)],
         "tran", tstop=0.06, probes=["v(out)"], truth=[T.lti_pwl_truth(num, den, pts, "v(out)")])
    # ---- single-pole opamp (G + RC + buffer) in a non-inverting amp: AC and step
    gm, rp, cp, rf, rg = 1e-3, 1e8, 1.59e-9, 9e3, 1e3
    a0, taup = gm * rp, rp * cp
    beta = rg / (rf + rg)
    num, den = [a0], [1 + a0 * beta, taup]
    op = ["G1 0 p inp inm " + f(gm), "Rp p 0 " + f(rp), "Cp p 0 " + f(cp), "E2 out 0 p 0 1", "Rf out inm " + f(rf), "Rg inm 0 " + f(rg)]
    case("opamp_1pole_noninv_ac", cat, "opamp", "single-pole opamp model, G=10 non-inverting, AC",
         ["V1 inp 0 DC 0 AC 1"] + op + [".ac dec 20 1 1e8"], "ac", probes=["v(out)"], truth=[T.ac_truth(num, den, "v(out)")])
    pts = step_points(0.1, 1e-6, 1e-7)
    case("opamp_1pole_noninv_step", cat, "opamp", "single-pole opamp model, G=10 non-inverting, step",
         ["V1 inp 0 " + pwl(pts)] + op + [tran(2e-5)], "tran", tstop=2e-5, probes=["v(out)"],
         truth=[T.lti_pwl_truth(num, den, pts, "v(out)")])
    # ---- lossless transmission lines (lattice-diagram truth)
    for name, rs, rl in [("matched", 50.0, 50.0), ("open", 50.0, 1e9), ("lowz", 10.0, 5.0), ("mismatch", 100.0, 200.0)]:
        z0, td, tr = 50.0, 1e-9, 0.3e-9
        pts = step_points(1.0, 0.2e-9, tr)
        tstop = 20e-9
        gl, gs = (rl - z0) / (rl + z0), (rs - z0) / (rs + z0)
        _, kinks = T.pwl_kinks(pts)
        terms, k = [], 0
        while True:
            coef = z0 / (rs + z0) * (1 + gl) * (gl * gs) ** k
            t_shift = (2 * k + 1) * td
            if abs(coef) < 1e-12 or t_shift > tstop:
                break
            terms += [[t + t_shift, coef * ds, 0] for t, ds in kinks]
            k += 1
        tr_obj = {"kind": "modes", "signal": "v(out)", "offset": 0.0,
                  "modes": [{"a0": 0.0, "a1": 1.0, "poles": [], "res": []}], "terms": terms}
        case("tline_%s" % name, cat, "tline", "lossless T line Z0=50 Td=1n, Rs=%g RL=%g" % (rs, rl),
             ["V1 s 0 " + pwl(pts), "Rs s in " + f(rs), "T1 in 0 out 0 Z0=50 Td=1e-9", "RL out 0 " + f(rl), tran(tstop)],
             "tran", tstop=tstop, probes=["v(out)"], truth=[tr_obj], tol=3e-3)
    # ---- diode IV (current-driven) and diode + resistor (voltage-driven)
    for i, (is_, n, rs) in enumerate([(1e-14, 1.0, 0.0), (2e-9, 1.8, 0.5), (1e-16, 1.2, 5.0)]):
        xs = [k * 50e-6 for k in range(201)]
        ys = [T.diode_v(x, is_, n, rs) for x in xs]
        case("diode_iv_%d" % i, cat, "diode", "diode IV by current sweep, Is=%g N=%g Rs=%g" % (is_, n, rs),
             ["I1 0 a DC 0", "D1 a 0 DX", ".model DX D(Is=%s N=%s Rs=%s)" % (f(is_), f(n), f(rs)), ".dc I1 0 0.01 5e-5"],
             "dc", probes=["v(a)"], truth=[{"kind": "samples", "signal": "v(a)", "x": xs, "y": ys}], tol=1e-4)
    for i, (r, is_, n, rs) in enumerate([(1e3, 1e-14, 1.0, 0.1), (47.0, 5e-12, 1.5, 0.0)]):
        xs = [-1 + k * 0.05 for k in range(121)]
        ys = [T.diode_series_v(x, r, is_, n, rs)[0] for x in xs]
        case("diode_res_%d" % i, cat, "diode", "source-resistor-diode DC sweep, R=%g" % r,
             ["V1 in 0 DC 0", "R1 in a " + f(r), "D1 a 0 DX", ".model DX D(Is=%s N=%s Rs=%s)" % (f(is_), f(n), f(rs)), ".dc V1 -1 5 0.05"],
             "dc", probes=["v(a)"], truth=[{"kind": "samples", "signal": "v(a)", "x": xs, "y": ys}], tol=1e-4)
    # ---- resistor grids (DC operating point, exact linear solve)
    for nside, seed in [(10, 1), (30, 2)]:
        rnd = random.Random(seed)
        idx = lambda i, j: i * nside + j  # noqa: E731
        nn = nside * nside
        rows = [dict() for _ in range(nn)]
        rhs = [0.0] * nn
        lines = []
        rc = 0

        def addg(a, b, g):
            rows[a][a] = rows[a].get(a, 0) + g
            if b is not None:
                rows[b][b] = rows[b].get(b, 0) + g
                rows[a][b] = rows[a].get(b, 0) - g
                rows[b][a] = rows[b].get(a, 0) - g
        for i in range(nside):
            for j in range(nside):
                for di, dj in ((0, 1), (1, 0)):
                    ii, jj = i + di, j + dj
                    if ii < nside and jj < nside:
                        r = rnd.choice([100.0, 220.0, 470.0, 1e3, 2.2e3, 4.7e3])
                        rc += 1
                        lines.append("R%d g%d_%d g%d_%d %s" % (rc, i, j, ii, jj, f(r)))
                        addg(idx(i, j), idx(ii, jj), 1 / r)
        # ground the far corner through 10 ohm, drive the near corner with 1 V through 50 ohm, inject 1 mA mid-grid
        lines += ["Rg g%d_%d 0 10" % (nside - 1, nside - 1), "Rsrc vin g0_0 50", "V1 vin 0 1", "I1 0 g%d_%d 1e-3" % (nside // 2, nside // 3)]
        addg(idx(nside - 1, nside - 1), None, 0.1)
        addg(idx(0, 0), None, 1 / 50)
        rhs[idx(0, 0)] += 1 / 50
        rhs[idx(nside // 2, nside // 3)] += 1e-3
        v = T.solve_banded(rows, rhs, nside)
        probes = ["v(g%d_%d)" % (i, j) for i, j in [(0, 0), (1, 1), (nside // 2, nside // 3), (nside - 2, nside - 1), (nside // 3, nside - 1)]]
        vals = {p: v[idx(*map(int, p[3:-1].split("_")))] for p in probes}
        case("rgrid_op_%d" % nside, cat, "rgrid", "%dx%d random resistor grid, .op" % (nside, nside), lines + [".op"], "op",
             probes=probes, truth=[{"kind": "op", "values": vals}], tol=1e-6)
    # ---- noise with analytic answers
    kt4 = 4 * T.KB * T.T300
    case("noise_rdivider", cat, "noise", "resistor divider output noise = sqrt(4kT R1||R2)",
         ["V1 in 0 DC 0 AC 1", "R1 in out 3e3", "R2 out 0 6e3", ".noise v(out) V1 dec 5 1 1e6"], "noise",
         probes=["onoise"], truth=[{"kind": "noise", "signal": "onoise", "terms": [{"c": kt4 * 2e3, "w0": 1.0, "num": [1.0], "den": [1.0]}]}])
    case("noise_rc", cat, "noise", "RC low-pass output noise",
         ["V1 in 0 DC 0 AC 1", "R1 in out 10e3", "C1 out 0 1e-9", ".noise v(out) V1 dec 10 10 1e8"], "noise",
         probes=["onoise"], truth=[{"kind": "noise", "signal": "onoise", "terms": [{"c": kt4 * 1e4, "w0": 1.0, "num": [1.0], "den": [1.0, 1e-5]}]}])
    a, rin, rf = 1e5, 2e3, 20e3
    case("noise_inv_amp", cat, "noise", "inverting amp (E, A=1e5): resistor noise at the output",
         ["V1 in 0 DC 0 AC 1", "R1 in inm " + f(rin), "R2 inm out " + f(rf), "E1 out 0 0 inm " + f(a), ".noise v(out) V1 dec 5 1 1e6"], "noise",
         probes=["onoise"], truth=[{"kind": "noise", "signal": "onoise", "terms": [
             {"c": kt4 * rin, "w0": 1.0, "num": [a * rf], "den": [a * rin + rf + rin]},
             {"c": kt4 * rf, "w0": 1.0, "num": [a * rin], "den": [a * rin + rf + rin]}]}])
    # RC network: S_v = 4kT Re(Z_out(jw)) (generalised Nyquist), Z_out by complex linear solve per frequency
    rnd = random.Random(7)
    nnode = 12
    elems = []
    lines = ["V1 in 0 DC 0 AC 1", "Rin in n0 1e3"]
    for k in range(1, nnode):
        j = rnd.randrange(0, k)
        r = rnd.choice([1e3, 3.3e3, 10e3, 33e3])
        elems.append(("R", k, j, r))
        lines.append("R%d n%d n%d %s" % (len(elems), k, j, f(r)))
        if rnd.random() < 0.6:
            c = rnd.choice([1e-10, 1e-9, 1e-8])
            elems.append(("C", k, None, c))
            lines.append("C%d n%d 0 %s" % (len(elems), k, f(c)))
        if rnd.random() < 0.3:
            r2 = rnd.choice([10e3, 100e3])
            elems.append(("R", k, None, r2))
            lines.append("R%d n%d 0 %s" % (len(elems), k, f(r2)))
    out = nnode - 1
    xs = [10 * 10 ** (k / 10) for k in range(71)]
    ys = []
    for fr in xs:
        w = 2 * math.pi * fr
        y = [[0j] * nnode for _ in range(nnode)]

        def stamp(a, b, g):
            y[a][a] += g
            if b is not None:
                y[b][b] += g
                y[a][b] -= g
                y[b][a] -= g
        stamp(0, None, 1e-3)  # Rin to the (AC-shorted) source
        for kind, a_, b_, val in elems:
            stamp(a_, b_, 1 / val if kind == "R" else 1j * w * val)
        rhs = [0j] * nnode
        rhs[out] = 1.0
        z = T.solve_dense(y, rhs)[out]
        ys.append(math.sqrt(kt4 * z.real))
    case("noise_rc_network", cat, "noise", "random 12-node RC tree: noise = sqrt(4kT Re Zout)",
         lines + [".noise v(n%d) V1 dec 10 10 1e7" % out], "noise", probes=["onoise"],
         truth=[{"kind": "samples", "signal": "onoise", "x": xs, "y": ys, "logx": True}])
    # ---- linear controlled sources at DC (G/E/F/H)
    case("ctrl_sources_op", cat, "rgrid", "E/G/F/H chain at the operating point",
         ["V1 a 0 1.5", "R1 a b 1e3", "R2 b 0 2e3", "E1 c 0 b 0 3", "R3 c d 500", "G1 0 e d 0 2e-3", "R4 e 0 1.5e3",
          "Vs e f 0", "R5 f 0 750", "F1 0 g Vs 4", "R6 g 0 100", "H1 h 0 Vs 2e3", "R7 h 0 1e3", ".op"], "op",
         probes=["v(b)", "v(c)", "v(e)", "v(g)", "v(h)"],
         truth=[{"kind": "op", "values": _ctrl_truth()}], tol=1e-6)


def _ctrl_truth():
    vb = 1.5 * 2 / 3
    vc = 3 * vb
    vd = vc  # no load on d except G's controlling input
    ig = 2e-3 * vd
    # G1 0 e: current flows from 0 through G into e -> injects ig into e; e has R4 || R5 (via Vs)
    req = 1 / (1 / 1.5e3 + 1 / 750)
    ve = ig * req
    i_vs = ve / 750
    vg = 4 * i_vs * 100  # F1 0 g: current 4*I(Vs) injected into g
    vh = 2e3 * i_vs
    return {"v(b)": vb, "v(c)": vc, "v(e)": ve, "v(g)": vg, "v(h)": vh}


# ================================================================= CLASSIC ANALOG
def opamp_b(name, inp, inm, out, a=2e5, vsat=12.0, fp=10.0, rout=50.0):
    """Saturating single-pole opamp from portable primitives: G -> RC pole -> tanh limiter -> Rout."""
    rp = 1e6
    cp = 1 / (2 * math.pi * fp * rp)
    return ["G%s 0 %s_p %s %s %s" % (name, name, inp, inm, f(a / rp)),
            "Rp%s %s_p 0 %s" % (name, name, f(rp)), "Cp%s %s_p 0 %s" % (name, name, f(cp)),
            "B%s %s_o 0 V=%s*tanh(V(%s_p)/%s)" % (name, name, f(vsat), name, f(vsat)),
            "Ro%s %s_o %s %s" % (name, name, out, f(rout))]


def analog():
    cat = "analog"
    # ---- opamp amplifiers with the saturating macromodel
    for g in (2, 11):
        rf, rg = (g - 1) * 1e3, 1e3
        lines = ["V1 in 0 SIN(0 0.5 1e3)"] + opamp_b("1", "in", "inm", "out") + ["Rf out inm " + f(rf), "Rg inm 0 " + f(rg), "RL out 0 10e3", tran(3e-3)]
        case("opamp_noninv_g%d" % g, cat, "opamp", "macromodel non-inverting amp G=%d, 1 kHz sine (G=11 clips)" % g, lines, "tran",
             tstop=3e-3, probes=["v(out)"])
    lines = ["V1 in 0 PULSE(-1 1 0 1e-6 1e-6 0.5e-3 1e-3)", "R1 in inm 10e3", "C1 inm out 10e-9", "R2 inm out 10e6"] + opamp_b("1", "0", "inm", "out") + [tran(5e-3)]
    case("opamp_integrator", cat, "opamp", "macromodel integrator, square in -> triangle out", lines, "tran", tstop=5e-3, probes=["v(out)"])
    # active filters with the macromodel (no closed form because of the model's finite GBW)
    lines = ["V1 in 0 DC 0 AC 1", "R1 in a 10e3", "R2 a b 10e3", "C1 a out 2.2e-9", "C2 b 0 1e-9"] + opamp_b("1", "b", "out", "out", a=1e5, fp=10.0) + [".ac dec 40 10 1e7"]
    case("sallenkey_macro_ac", cat, "filter", "Sallen-Key LP with finite-GBW macromodel", lines, "ac", probes=["v(out)"])
    lines = ["V1 in 0 DC 0 AC 1", "R1 in a 15.9e3", "C1 a inm 10e-9", "C2 a out 10e-9", "R3 inm out 31.8e3", "R2 a 0 1.6e3"] + opamp_b("1", "0", "inm", "out", a=1e5, fp=20.0) + [".ac dec 50 10 1e6"]
    case("mfb_bandpass_ac", cat, "filter", "multiple-feedback band-pass with macromodel", lines, "ac", probes=["v(out)"])
    sv = ["V1 in 0 DC 0 AC 1", "R1 in s 10e3", "R2 hp s 10e3", "R3 lp s 10e3", "R4 bp q 10e3", "R5 q 0 10e3"]
    sv += opamp_b("1", "q", "s", "hp", a=1e5, fp=20.0)
    sv += ["Ri1 hp i1 10e3", "Ci1 i1 bp 1e-9"] + opamp_b("2", "0", "i1", "bp", a=1e5, fp=20.0)
    sv += ["Ri2 bp i2 10e3", "Ci2 i2 lp 1e-9"] + opamp_b("3", "0", "i2", "lp", a=1e5, fp=20.0)
    # integrators invert; fix sign by using the inverting integrators' outputs as-is (classic KHN with sign flips)
    sv += [".ac dec 40 100 1e6"]
    case("state_variable_ac", cat, "filter", "three-opamp state-variable filter (HP/BP/LP)", sv, "ac", probes=["v(lp)", "v(bp)", "v(hp)"])
    # ---- CMOS two-stage opamp (level 1), unity-gain follower step + AC with loop-break inductor
    def cmos_opamp(inp, inm, out):
        return ["M1 d1 %s tail 0 NM1 W=20e-6 L=2e-6" % inm, "M2 d2 %s tail 0 NM1 W=20e-6 L=2e-6" % inp,
                "M3 d1 d1 vdd vdd PM1 W=40e-6 L=2e-6", "M4 d2 d1 vdd vdd PM1 W=40e-6 L=2e-6",
                "M5 tail bn 0 0 NM1 W=20e-6 L=2e-6", "M6 %s d2 vdd vdd PM1 W=160e-6 L=2e-6" % out,
                "M7 %s bn 0 0 NM1 W=40e-6 L=2e-6" % out, "Cc d2 cz 3e-12", "Rz cz %s 2e3" % out,
                "Ib vdd bn 20e-6", "M8 bn bn 0 0 NM1 W=20e-6 L=2e-6"]
    base = ["Vdd vdd 0 5", NM1, PM1]
    lines = base + ["V1 inp 0 PULSE(2 3 1e-6 5e-9 5e-9 4e-6 8e-6)"] + cmos_opamp("inp", "out", "out") + ["CL out 0 5e-12", tran(16e-6)]
    case("cmos_opamp_follower", cat, "cmos_opamp", "two-stage CMOS opamp (level 1) as follower, 1 V step", lines, "tran", tstop=16e-6, probes=["v(out)"])
    lines = base + ["V1 inp 0 DC 2.5 AC 1"] + cmos_opamp("inp", "fb", "out") + ["Lb out fb 1e6", "Cb fb 0 1", "CL out 0 5e-12", ".ac dec 20 1 1e9"]
    case("cmos_opamp_openloop_ac", cat, "cmos_opamp", "two-stage CMOS opamp open-loop AC (DC loop closed by 1 MH / 1 F)", lines, "ac", probes=["v(out)"])
    # ---- current mirrors (DC sweep of output voltage)
    mirrors = {
        "bjt_simple": ["Q1 b b 0 QN", "Q2 out b 0 QN", "Iref vcc b 1e-3"],
        "bjt_wilson": ["Q1 x x 0 QN", "Q2 y x 0 QN", "Q3 out y x QN", "Iref vcc y 1e-3"],
        "bjt_widlar": ["Q1 b b 0 QN", "Q2 out b e QN", "Re e 0 1e3", "Iref vcc b 1e-3"],
        "mos_cascode": ["M1 a a 0 0 NM1 W=20e-6 L=4e-6", "M2 out2 a 0 0 NM1 W=20e-6 L=4e-6", "M3 b b a 0 NM1 W=20e-6 L=4e-6",
                        "M4 out b out2 0 NM1 W=20e-6 L=4e-6", "Iref vcc b 50e-6"],
    }
    for nm, body in mirrors.items():
        lines = ["Vcc vcc 0 10", "Vo out 0 5", QN, NM1] + body + [".dc Vo 0 10 0.05"]
        case("mirror_%s" % nm, cat, "mirror", "current mirror (%s), output sweep" % nm, lines, "dc", probes=["i(vo)"])
    # ---- bandgap references over temperature
    lines = ["Vcc vcc 0 5", QN, "Q1 c1 b e1 QN", "Q2 c2 b e2 QN 8", "R1 e2 e1 600", "R2 e1 0 3.6e3", "Rc1 vcc c1 10e3", "Rc2 vcc c2 10e3",
             "E1 b 0 c1 c2 1e4", "Rout b 0 1e6", ".dc temp -40 125 5"]
    case("bandgap_brokaw", cat, "bandgap", "Brokaw-style bandgap with ideal amplifier, temperature sweep", lines, "dc", probes=["v(b)"])
    lines = ["Vcc vcc 0 5", DMOD, "I1 vcc a 10e-6", "D1 a 0 DMOD", "I2 vcc x 10e-6", "D2 x 0 DMOD 8",
             "B1 ref 0 V=V(a)+10*V(a,x)", "Rr ref 0 1e6", ".dc temp -40 125 5"]
    case("bandgap_diode", cat, "bandgap", "diode Delta-Vbe bandgap (behavioral sum), temperature sweep", lines, "dc", probes=["v(ref)", "v(a)"])
    # ---- oscillators
    lines = ["Vcc vcc 0 PULSE(0 10 0 1e-7 1e-7 1 2)", QN, "Q1 c b e QN", "Rb1 vcc b 47e3", "Rb2 b 0 22e3", "Re e 0 1e3", "Lc vcc c 10e-6",
             "C1 c e 1e-9", "C2 e 0 3.3e-9", "Cb b 0 100e-9", tran(60e-6)]
    case("osc_colpitts", cat, "osc", "BJT Colpitts oscillator (~1.8 MHz)", lines, "tran", tstop=60e-6, probes=["v(c)"],
         compare="features", window=[40e-6, 60e-6],
         features=[{"name": "period", "kind": "period", "probe": "v(c)", "level": 10.0, "edge": "rise", "from": 40e-6, "to": 60e-6},
                   {"name": "amplitude", "kind": "pp", "probe": "v(c)", "from": 50e-6, "to": 60e-6}],
         physics=[{"kind": "periodicity", "probe": "v(c)", "feature": "period"}])
    # Ik: a 2 us current kick; without it the DC equilibrium is exact and no engine starts oscillating
    lines = ["R1 out a 10e3", "C1 a b 10e-9", "R2 b 0 10e3", "C2 b 0 10e-9", "Rg inm 0 10e3", "Rf out inm 21e3", "Ik 0 b PULSE(0 1e-4 0 1e-7 1e-7 2e-6 1)"] + opamp_b("1", "b", "inm", "out", a=2e5, vsat=5.0, fp=1e3) + [tran(30e-3)]
    case("osc_wien", cat, "osc", "Wien-bridge oscillator, tanh-limited macromodel (~1.6 kHz)", lines, "tran", tstop=30e-3, probes=["v(out)"],
         compare="features",
         features=[{"name": "period", "kind": "period", "probe": "v(out)", "level": 0.0, "edge": "rise", "from": 20e-3, "to": 30e-3},
                   {"name": "amplitude", "kind": "pp", "probe": "v(out)", "from": 25e-3, "to": 30e-3}],
         physics=[{"kind": "periodicity", "probe": "v(out)", "feature": "period"}])
    lines = ["R1 out a 10e3", "C1 a 0 10e-9", "R2 out b 100e3", "R3 b 0 100e3", "Ik 0 b PULSE(0 1e-5 0 1e-7 1e-7 2e-6 1)"] + opamp_b("1", "b", "a", "out", a=1e5, vsat=5.0, fp=1e4, rout=10) + [tran(5e-3)]
    case("osc_relaxation", cat, "osc", "opamp relaxation (astable) oscillator", lines, "tran", tstop=5e-3, probes=["v(a)", "v(out)"],
         compare="features",
         features=[{"name": "period", "kind": "period", "probe": "v(a)", "level": 0.0, "edge": "rise", "from": 1e-3, "to": 5e-3},
                   {"name": "amplitude", "kind": "pp", "probe": "v(a)", "from": 2e-3, "to": 5e-3}],
         physics=[{"kind": "periodicity", "probe": "v(a)", "feature": "period"}])
    lines = ["Vcc vcc 0 5", QN, "Q1 c1 b1 0 QN", "Q2 c2 b2 0 QN", "Rc1 vcc c1 1e3", "Rc2 vcc c2 1e3", "Rb1 vcc b1 47e3", "Rb2 vcc b2 47e3",
             "C1 c1 b2 10e-9", "C2 c2 b1 12e-9", tran(5e-3)]
    case("osc_astable_bjt", cat, "osc", "BJT astable multivibrator", lines, "tran", tstop=5e-3, probes=["v(c1)"], compare="features",
         features=[{"name": "period", "kind": "period", "probe": "v(c1)", "level": 2.5, "edge": "rise", "from": 1.5e-3, "to": 5e-3},
                   {"name": "high", "kind": "max", "probe": "v(c1)", "from": 2e-3, "to": 5e-3}],
         physics=[{"kind": "periodicity", "probe": "v(c1)", "feature": "period"}])
    lines = ["C1 out a 10e-9", "R1 a 0 10e3", "C2 a b 10e-9", "R2 b 0 10e3", "C3 b c 10e-9", "Rin c inm 10e3", "Rf inm out 300e3", "Ik 0 a PULSE(0 1e-4 0 1e-7 1e-7 2e-6 1)"] + opamp_b("1", "0", "inm", "out", a=2e5, vsat=5.0, fp=1e3) + [tran(40e-3)]
    case("osc_phase_shift", cat, "osc", "RC phase-shift oscillator with macromodel", lines, "tran", tstop=40e-3, probes=["v(out)"], compare="features",
         features=[{"name": "period", "kind": "period", "probe": "v(out)", "level": 0.0, "edge": "rise", "from": 25e-3, "to": 40e-3}],
         physics=[{"kind": "periodicity", "probe": "v(out)", "feature": "period"}])
    # ---- BJT amplifiers
    ce = ["Vcc vcc 0 12", QN, "Rb1 vcc b 82e3", "Rb2 b 0 15e3", "Rc vcc c 4.7e3", "Re e 0 1e3", "Ce e 0 100e-6", "Cin in b 10e-6", "Cout c out 10e-6", "RL out 0 10e3"]
    case("bjt_ce_tran", cat, "bjtamp", "common-emitter amp, 1 kHz 10 mV sine", ["V1 in 0 SIN(0 0.01 1e3)"] + ce + [tran(5e-3)], "tran", tstop=5e-3,
         probes=["v(out)", "v(c)"], window=[2e-3, 5e-3])
    case("bjt_ce_ac", cat, "bjtamp", "common-emitter amp AC", ["V1 in 0 DC 0 AC 1"] + ce + [".ac dec 20 1 1e9"], "ac", probes=["v(out)"])
    lines = ["Vcc vcc 0 12", "Vee vee 0 -12", QN, QP, DMOD, "V1 in 0 SIN(0 8 1e3)", "Rb in b 1e3", "D1 bn b DMOD", "D2 b bp DMOD", "I1 vcc bn 2e-3", "I2 bp vee 2e-3",
             "Q1 vcc bn e1 QN", "Q2 vee bp e2 QP", "Re1 e1 out 0.5", "Re2 out e2 0.5", "RL out 0 8", tran(3e-3)]
    case("bjt_classab", cat, "bjtamp", "class-AB push-pull into 8 ohm", lines, "tran", tstop=3e-3, probes=["v(out)"], window=[1e-3, 3e-3])
    lines = ["Vcc vcc 0 10", QN, "V1 in 0 DC 0 AC 1", "Vb1 b1 0 1.6", "Cin in b1x 1e-6", "Rbx b1x b1 1e3", "Q1 m b1x e QN", "Re e 0 470",
             "Vb2 b2 0 4", "Q2 c b2 m QN", "Rc vcc c 5e3", "CL c 0 2e-12", ".ac dec 20 100 1e10"]
    case("bjt_cascode_ac", cat, "bjtamp", "BJT cascode AC", lines, "ac", probes=["v(c)"])
    lines = ["Vcc vcc 0 10", "Vee vee 0 -10", QN, "V1 inp 0 DC 0", "Q1 c1 inp t QN", "Q2 c2 0 t QN", "It t vee 1e-3", "Rc1 vcc c1 5e3", "Rc2 vcc c2 5e3", ".dc V1 -0.3 0.3 0.002"]
    case("bjt_diffpair_dc", cat, "bjtamp", "BJT differential pair transfer", lines, "dc", probes=["v(c1,c2)"])
    lines = ["Vcc vcc 0 15", QN, "V1 in 0 SIN(5 3 10e3)", "Q1 vcc in out QN", "Re out 0 1e3", tran(300e-6)]
    case("bjt_follower", cat, "bjtamp", "emitter follower", lines, "tran", tstop=300e-6, probes=["v(out)"])
    lines = ["Vdd vdd 0 15", NJ, "V1 in 0 SIN(0 0.5 10e3)", "Rg in g 1e6", "J1 vdd g s NJ", "Rs s 0 2e3", tran(300e-6)]
    case("jfet_follower", cat, "jfet", "JFET source follower", lines, "tran", tstop=300e-6, probes=["v(s)"])
    lines = ["Vdd vdd 0 5", NM3, "V1 in 0 DC 1.1 AC 1", "M1 d in 0 0 NM3 W=50e-6 L=1e-6", "Rd vdd d 5e3", "CL d 0 1e-12", ".ac dec 20 1e3 1e10"]
    case("mos3_cs_ac", cat, "mosamp", "level-3 MOSFET common-source AC", lines, "ac", probes=["v(d)"])
    lines = ["Vdd vdd 0 5", NM1, "V1 in 0 DC 0", "M1 d in 0 0 NM1 W=10e-6 L=2e-6", "Rd vdd d 10e3", ".dc V1 0 5 0.01"]
    case("mos1_cs_dc", cat, "mosamp", "level-1 MOSFET CS DC transfer", lines, "dc", probes=["v(d)"])
    # BJT ring of 3 inverters (RTL) as a nonlinear oscillator
    lines = ["Vcc vcc 0 5", QN] + sum([["Q%d c%d b%d 0 QN" % (k, k, k), "Rc%d vcc c%d 1e3" % (k, k), "Rb%d c%d b%d 4.7e3" % (k, (k - 1) % 3, k), "Cb%d b%d 0 20e-12" % (k, k)] for k in range(3)], []) + [".ic V(c0)=5 V(c1)=0", tran(4e-6)]
    case("rtl_ring3", cat, "osc", "3-stage RTL ring oscillator", lines, "tran", tstop=4e-6, probes=["v(c0)"], compare="features",
         features=[{"name": "period", "kind": "period", "probe": "v(c0)", "level": 2.0, "edge": "rise", "from": 1e-6, "to": 4e-6}],
         physics=[{"kind": "periodicity", "probe": "v(c0)", "feature": "period"}])


# ================================================================= POWER
def power():
    cat = "power"

    def buck(name, desc, fsw, duty, l, c, rl, vin=12.0, ideal=True, periods=300, sync=False, extra=None):
        per = 1 / fsw
        ton = duty * per
        lines = ["Vin vin 0 " + f(vin), SWM, DFAST,
                 "Vg g 0 PULSE(0 5 0 %s %s %s %s)" % (f(per / 1000), f(per / 1000), f(ton - per / 1000), f(per)),
                 "S1 vin sw g 0 SWM", "Vd 0 dk 0", "D1 dk sw DFAST", "L1 sw lo " + f(l), "Vl lo out 0", "C1 out 0 " + f(c), "RL out 0 " + f(rl)]
        if sync:
            lines += ["Vgn gn 0 PULSE(5 0 0 %s %s %s %s)" % (f(per / 1000), f(per / 1000), f(ton - per / 1000), f(per)), "Vs2 sw s2 0", "S2 s2 0 gn 0 SWM"]
        if extra:
            lines += extra
        tstop = periods * per
        lines.append(".tran %s %s" % (f(per / 50), f(tstop)))
        # power flowing into the converter's storage: Vin delivers -V*I(Vin); the switch carries -I(Vin);
        # Vd senses the diode current (Vd has 0 V, so V(dk) = 0).
        energy = {"kind": "energy", "from": tstop / 2, "terms": [
            {"coef": -1.0, "a": "vin", "b": "0", "i": "i(vin)", "source": True},
            {"coef": 1.0, "a": "vin", "b": "sw", "i": "i(vin)"},
            {"coef": -1.0, "a": "dk", "b": "sw", "i": "i(vd)"},
            {"coef": -1.0, "a": "out", "b": "0", "r": rl}],
            "stored": [{"l": l, "i": "i(vl)"}, {"c": c, "a": "out", "b": "0"}]}
        if sync:
            energy = None
        phys = [{"kind": "periodicity", "probe": "v(sw)", "period": per},
                {"kind": "kcl", "terms": [{"coef": -1.0, "i": "i(vin)"}, {"coef": 1.0, "i": "i(vd)"}, {"coef": -1.0, "i": "i(vl)"}]}]
        if sync:
            phys[1]["terms"].append({"coef": -1.0, "i": "i(vs2)"})
        if energy:
            phys.append(energy)
        case(name, cat, "buck", desc, lines, "tran", tstop=tstop, probes=["v(out)", "i(vl)"], window=[tstop * 0.8, tstop],
             compare="features",
             features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": tstop - 20 * per, "to": tstop},
                       {"name": "vout_ripple", "kind": "pp", "probe": "v(out)", "from": tstop - 5 * per, "to": tstop, "scale": 1e-3},
                       {"name": "il_avg", "kind": "avg", "probe": "i(vl)", "from": tstop - 20 * per, "to": tstop}],
             physics=phys, tol=3e-3)
    buck("buck_ideal_ccm_100k", "ideal-switch buck, CCM, 100 kHz", 100e3, 0.42, 47e-6, 47e-6, 2.0)
    buck("buck_ideal_ccm_500k", "ideal-switch buck, CCM, 500 kHz", 500e3, 0.3, 10e-6, 22e-6, 1.0)
    buck("buck_ideal_dcm", "ideal-switch buck, DCM (light load)", 100e3, 0.25, 10e-6, 47e-6, 50.0)
    buck("buck_ideal_long", "ideal-switch buck, 2000 periods", 200e3, 0.5, 22e-6, 100e-6, 3.0, periods=2000)
    buck("buck_sync", "synchronous ideal-switch buck", 250e3, 0.4, 15e-6, 47e-6, 1.5, sync=True)

    def boost(name, desc, fsw, duty, l, c, rl, vin=5.0, periods=400):
        per = 1 / fsw
        ton = duty * per
        lines = ["Vin vin 0 " + f(vin), SWM, DFAST, "Vg g 0 PULSE(0 5 0 %s %s %s %s)" % (f(per / 1000), f(per / 1000), f(ton - per / 1000), f(per)),
                 "L1 vin x " + f(l), "Vl x sw 0", "Vs sw s1 0", "S1 s1 0 g 0 SWM", "Vd sw d1 0", "D1 d1 out DFAST", "C1 out 0 " + f(c), "RL out 0 " + f(rl), ".tran %s %s" % (f(per / 50), f(periods * per))]
        tstop = periods * per
        case(name, cat, "boost", desc, lines, "tran", tstop=tstop, probes=["v(out)", "i(vl)"], compare="features",
             features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": tstop - 20 * per, "to": tstop},
                       {"name": "il_avg", "kind": "avg", "probe": "i(vl)", "from": tstop - 20 * per, "to": tstop}],
             physics=[{"kind": "energy", "from": tstop / 2, "terms": [
                 {"coef": 1.0, "a": "vin", "b": "0", "i": "i(vl)", "source": True},
                 {"coef": -1.0, "a": "s1", "b": "0", "i": "i(vs)"},
                 {"coef": -1.0, "a": "d1", "b": "out", "i": "i(vd)"},
                 {"coef": -1.0, "a": "out", "b": "0", "r": rl}],
                 "stored": [{"l": l, "i": "i(vl)"}, {"c": c, "a": "out", "b": "0"}]},
                 {"kind": "periodicity", "probe": "v(sw)", "period": per},
                 {"kind": "kcl", "terms": [{"coef": 1.0, "i": "i(vl)"}, {"coef": -1.0, "i": "i(vs)"}, {"coef": -1.0, "i": "i(vd)"}]}], tol=3e-3)
    boost("boost_ideal_ccm", "ideal-switch boost, CCM", 100e3, 0.5, 47e-6, 100e-6, 20.0)
    boost("boost_ideal_dcm", "ideal-switch boost, DCM", 100e3, 0.3, 4.7e-6, 100e-6, 200.0)
    # buck-boost (inverting)
    per = 1e-5
    lines = ["Vin vin 0 12", SWM, DFAST, "Vg g 0 PULSE(0 5 0 1e-8 1e-8 %s %s)" % (f(0.45 * per), f(per)), "S1 vin sw g 0 SWM", "L1 sw 0 33e-6",
             "D1 out sw DFAST", "C1 out 0 100e-6", "RL out 0 10", ".tran %s %s" % (f(per / 50), f(400 * per))]
    case("buckboost_inv", cat, "buckboost", "inverting buck-boost", lines, "tran", tstop=400 * per, probes=["v(out)"], compare="features",
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 380 * per, "to": 400 * per}], tol=3e-3)
    # flyback with coupled inductors
    for name, k in [("flyback_k0999", 0.999), ("flyback_k098_snub", 0.98)]:
        lines = ["Vin vin 0 24", SWM, DFAST, DMOD, "Vg g 0 PULSE(0 5 0 1e-8 1e-8 3e-6 1e-5)", "Lp vin d 100e-6", "Ls 0 sx 25e-6", "K1 Lp Ls %s" % f(k),
                 "S1 d 0 g 0 SWM", "D1 sx out DFAST", "C1 out 0 47e-6", "RL out 0 20", ".tran 2e-7 4e-3"]
        if k < 0.99:
            lines += ["Dc d cl DMOD", "Cs cl vin 10e-9", "Rs cl vin 10e3"]
        case(name, cat, "flyback", "flyback, coupled inductors k=%g" % k, lines, "tran", tstop=4e-3, probes=["v(out)"], compare="features",
             features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 3.8e-3, "to": 4e-3},
                       {"name": "vd_max", "kind": "max", "probe": "v(d)", "from": 3.8e-3, "to": 4e-3}], tol=5e-3)
    # MOSFET buck (level 1 high side with floating drive)
    lines = ["Vin vin 0 12", NM1, DFAST, "Vg g sw PULSE(0 10 0 2e-8 2e-8 4e-6 1e-5)", "M1 vin g sw sw NM1 W=20e-3 L=2e-6", "D1 0 sw DFAST",
             "L1 sw out 47e-6", "C1 out 0 47e-6", "RL out 0 3", ".tran 2e-7 3e-3"]
    case("buck_mos1", cat, "buck", "buck with level-1 NMOS high side, floating gate drive", lines, "tran", tstop=3e-3, probes=["v(out)"], compare="features",
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 2.8e-3, "to": 3e-3}], tol=5e-3)
    lines = ["Vin vin 0 12", PM1, NM1, DFAST, "Vg g 0 PULSE(12 0 0 2e-8 2e-8 4e-6 1e-5)", "M1 sw g vin vin PM1 W=60e-3 L=2e-6", "D1 0 sw DFAST",
             "L1 sw out 47e-6", "C1 out 0 47e-6", "RL out 0 3", ".tran 2e-7 3e-3"]
    case("buck_pmos1", cat, "buck", "buck with level-1 PMOS high side", lines, "tran", tstop=3e-3, probes=["v(out)"], compare="features",
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 2.8e-3, "to": 3e-3}], tol=5e-3)
    lines = ["Vin vin 0 12", DFAST, ".model VDM VDMOS(Rg=2 Rd=10e-3 Rs=5e-3 Vto=3 Kp=20 Cgdmax=1e-9 Cgdmin=50e-12 Cgs=1e-9 Cjo=0.5e-9 Is=1e-12 Rb=5e-3)",
             "Vg g sw PULSE(0 10 0 2e-8 2e-8 4e-6 1e-5)", "M1 vin g sw VDM", "D1 0 sw DFAST", "L1 sw out 47e-6", "C1 out 0 47e-6", "RL out 0 3", ".tran 2e-7 3e-3"]
    case("buck_vdmos", cat, "buck", "buck with a VDMOS high side", lines, "tran", tstop=3e-3, probes=["v(out)"], compare="features",
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 2.8e-3, "to": 3e-3}], tol=5e-3)
    # LDO: PMOS pass device + macromodel error amp, load step
    for name, cl in [("ldo_1u", 1e-6), ("ldo_10u", 10e-6)]:
        lines = ["Vin vin 0 5", PM1, "Vref ref 0 1.2", "M1 out g vin vin PM1 W=20e-3 L=1e-6", "R1 out fb 18e3", "R2 fb 0 12e3", "CL out 0 " + f(cl), "Resr out 0 1e6",
                 "Iload out 0 PULSE(1e-3 100e-3 200e-6 1e-6 1e-6 200e-6 1)"] + opamp_b("1", "fb", "ref", "ge", a=1e4, vsat=2.5, fp=1e3, rout=1e3) + ["Rge ge 0 1e6", "Bg g 0 V=2.5+V(ge)", ".tran 1e-6 600e-6"]
        # compared on features: the loop rings for many cycles after the step, so a point-wise
        # comparison mostly measures the ringing phase
        case(name, cat, "ldo", "LDO (PMOS pass + macromodel amp), load step 1->100 mA, CL=%g" % cl, lines, "tran", tstop=600e-6, probes=["v(out)"],
             compare="features",
             features=[{"name": "vout_final", "kind": "avg", "probe": "v(out)", "from": 350e-6, "to": 400e-6},
                       {"name": "undershoot", "kind": "min", "probe": "v(out)", "from": 190e-6, "to": 300e-6}])
    # rectifiers and charge pumps
    lines = ["V1 a b SIN(0 17 50)", "Rg b 0 1e6", DMOD, "D1 a p DMOD", "D2 b p DMOD", "D3 n a DMOD", "D4 n b DMOD", "Rn n 0 0.01", "C1 p n 1000e-6", "RL p n 100", tran(0.2)]
    case("bridge_rectifier", cat, "rectifier", "diode bridge + 1 mF reservoir, 50 Hz", lines, "tran", tstop=0.2, probes=["v(p,n)"], window=[0.1, 0.2],
         features=[{"name": "vavg", "kind": "avg", "probe": "v(p,n)", "from": 0.1, "to": 0.2}, {"name": "ripple", "kind": "pp", "probe": "v(p,n)", "from": 0.1, "to": 0.2}])
    lines = ["V1 a 0 SIN(0 10 1e3)", DMOD, "C1 a x 10e-6", "D1 0 x DMOD", "D2 x out DMOD", "C2 out 0 10e-6", "RL out 0 10e3", tran(50e-3)]
    case("voltage_doubler", cat, "rectifier", "half-wave voltage doubler", lines, "tran", tstop=50e-3, probes=["v(out)"], window=[20e-3, 50e-3],
         features=[{"name": "vfinal", "kind": "avg", "probe": "v(out)", "from": 45e-3, "to": 50e-3}])
    stages = 4
    lines = ["Vdd vdd 0 3", DMOD, "V1 p1 0 PULSE(0 3 0 1e-8 1e-8 4.9e-6 1e-5)", "V2 p2 0 PULSE(3 0 0 1e-8 1e-8 4.9e-6 1e-5)", "D0 vdd n1 DMOD"]
    for k in range(1, stages + 1):
        lines += ["C%d n%d p%d 100e-9" % (k, k, 1 if k % 2 else 2), "D%d n%d n%d DMOD" % (k, k, k + 1)]
    lines += ["Cout n%d 0 1e-6" % (stages + 1), "RL n%d 0 100e3" % (stages + 1), tran(5e-3)]
    case("dickson_pump", cat, "rectifier", "4-stage Dickson charge pump", lines, "tran", tstop=5e-3, probes=["v(n5)"],
         features=[{"name": "vfinal", "kind": "avg", "probe": "v(n5)", "from": 4.8e-3, "to": 5e-3}])
    # PFC-ish: rectified 50 Hz sine into a fixed-duty boost (ideal switch), 20 ms
    lines = ["V1 a b SIN(0 30 50)", "Rg b 0 1e6", DMOD, DFAST, SWM, "D1 a r DMOD", "D2 b r DMOD", "D3 0 a DMOD", "D4 0 b DMOD", "Cr r 0 1e-6",
             "L1 r x 200e-6", "Vl x sw 0", "Vg g 0 PULSE(0 5 0 1e-8 1e-8 6e-6 2e-5)", "S1 sw 0 g 0 SWM", "D5 sw out DFAST", "C1 out 0 220e-6", "RL out 0 200", ".tran 4e-7 40e-3"]
    case("pfc_boost", cat, "pfc", "rectified-sine fixed-duty boost (PFC-like), 40 ms", lines, "tran", tstop=40e-3, probes=["v(out)", "i(vl)"], compare="features",
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 30e-3, "to": 40e-3},
                   {"name": "il_rms", "kind": "rms", "probe": "i(vl)", "from": 30e-3, "to": 40e-3}], tol=5e-3)
    # Cuk converter
    lines = ["Vin vin 0 12", SWM, DFAST, "Vg g 0 PULSE(0 5 0 1e-8 1e-8 4e-6 1e-5)", "L1 vin a 100e-6", "S1 a 0 g 0 SWM", "C1 a b 10e-6", "D1 b 0 DFAST",
             "L2 b out 100e-6", "C2 out 0 47e-6", "RL out 0 10", ".tran 2e-7 6e-3"]
    case("cuk", cat, "buckboost", "Cuk converter", lines, "tran", tstop=6e-3, probes=["v(out)"], compare="features",
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 5.8e-3, "to": 6e-3}], tol=5e-3)


# ================================================================= DIGITAL-ISH
def inv(k, a, y, n="NM1", p="PM1", wn=2e-6, wp=5e-6, l=1e-6):
    return ["Mn%d %s %s 0 0 %s W=%s L=%s" % (k, y, a, n, f(wn), f(l)), "Mp%d %s %s vdd vdd %s W=%s L=%s" % (k, y, a, p, f(wp), f(l))]


def digital():
    cat = "digital"
    for n, (nm, pm, mods, vdd, lvl) in [(5, ("NM1", "PM1", [NM1, PM1], 5, "l1")), (20, ("NM1", "PM1", [NM1, PM1], 5, "l1")), (100, ("NM1", "PM1", [NM1, PM1], 5, "l1")),
                                       (20, ("NM3", "PM3", [NM3, PM3], 3.3, "l3")), (20, ("NB3", "PB3", [NB3, PB3], 1.2, "bsim3")), (20, ("NB4", "PB4", [NB4, PB4], 1.0, "bsim4"))]:
        lines = ["Vdd vdd 0 " + f(vdd)] + mods + ["V1 n0 0 PULSE(0 %s 1e-9 1e-10 1e-10 5e-9 10e-9)" % f(vdd)]
        for k in range(n):
            lines += inv(k, "n%d" % k, "n%d" % (k + 1), nm, pm, l=1e-6 if lvl in ("l1", "l3") else 0.13e-6, wn=2e-6 if lvl in ("l1", "l3") else 0.5e-6,
                         wp=5e-6 if lvl in ("l1", "l3") else 1.2e-6)
            lines.append("Cl%d n%d 0 5e-15" % (k, k + 1))
        lines.append(".tran 2e-11 30e-9")
        last = "n%d" % n
        case("invchain_%s_%d" % (lvl, n), cat, "invchain", "%d-stage CMOS inverter chain (%s)" % (n, lvl), lines, "tran", tstop=30e-9, probes=["v(%s)" % last],
             features=[{"name": "t_edge2", "kind": "cross", "probe": "v(%s)" % last, "level": vdd / 2, "edge": "either", "n": 2, "scale": 1e-9}],
             tol=3e-3, save=True)
    for n, nm, pm, mods, vdd, lvl in [(5, "NM1", "PM1", [NM1, PM1], 5, "l1"), (11, "NM1", "PM1", [NM1, PM1], 5, "l1"), (21, "NM1", "PM1", [NM1, PM1], 5, "l1"),
                                      (51, "NM1", "PM1", [NM1, PM1], 5, "l1"), (5, "NM3", "PM3", [NM3, PM3], 3.3, "l3"), (11, "NM3", "PM3", [NM3, PM3], 3.3, "l3"),
                                      (11, "NB3", "PB3", [NB3, PB3], 1.2, "bsim3"), (11, "NB4", "PB4", [NB4, PB4], 1.0, "bsim4")]:
        small = lvl.startswith("bsim")
        lines = ["Vdd vdd 0 " + f(vdd)] + mods
        for k in range(n):
            lines += inv(k, "n%d" % k, "n%d" % ((k + 1) % n), nm, pm, l=0.13e-6 if small else 1e-6, wn=0.5e-6 if small else 2e-6, wp=1.2e-6 if small else 5e-6)
            lines.append("Cl%d n%d 0 10e-15" % (k, (k + 1) % n))
        lines.append(".ic V(n0)=0")
        est = n * (0.06e-9 if small else 0.4e-9) * 2
        tstop = 30 * est
        lines.append(".tran %s %s" % (f(tstop / 1000), f(tstop)))
        case("ring_%s_%d" % (lvl, n), cat, "ring", "%d-stage CMOS ring oscillator (%s)" % (n, lvl), lines, "tran", tstop=tstop, probes=["v(n0)"],
             compare="features", save=True,
             features=[{"name": "period", "kind": "period", "probe": "v(n0)", "level": vdd / 2, "edge": "rise", "from": tstop / 3, "to": tstop},
                       {"name": "swing", "kind": "pp", "probe": "v(n0)", "from": tstop / 2, "to": tstop}],
             physics=[{"kind": "periodicity", "probe": "v(n0)", "feature": "period"}])
    for lvl, nm, pm, mods, vdd in [("l1", "NM1", "PM1", [NM1, PM1], 5), ("l3", "NM3", "PM3", [NM3, PM3], 3.3), ("bsim3", "NB3", "PB3", [NB3, PB3], 1.2)]:
        small = lvl.startswith("bsim")
        lines = ["Vdd vdd 0 " + f(vdd)] + mods + ["V1 a 0 0"] + inv(0, "a", "y", nm, pm, l=0.13e-6 if small else 1e-6, wn=0.5e-6 if small else 2e-6, wp=1.2e-6 if small else 5e-6) + [".dc V1 0 %s %s" % (f(vdd), f(vdd / 500))]
        case("inv_vtc_%s" % lvl, cat, "vtc", "CMOS inverter VTC (%s)" % lvl, lines, "dc", probes=["v(y)"], tol=1e-3)
    lines = ["Vdd vdd 0 5", NM1, PM1, "Va a 0 5", "Vb b 0 0", "Mn1 y a m 0 NM1 W=4e-6 L=1e-6", "Mn2 m b 0 0 NM1 W=4e-6 L=1e-6",
             "Mp1 y a vdd vdd PM1 W=5e-6 L=1e-6", "Mp2 y b vdd vdd PM1 W=5e-6 L=1e-6", ".dc Vb 0 5 0.01"]
    case("nand2_vtc", cat, "vtc", "CMOS NAND2 VTC (input B)", lines, "dc", probes=["v(y)"])
    # SR latch from cross-coupled NOR2 gates
    def nor(k, a, b, y):
        return ["Mna%d %s %s 0 0 NM1 W=2e-6 L=1e-6" % (k, y, a), "Mnb%d %s %s 0 0 NM1 W=2e-6 L=1e-6" % (k, y, b),
                "Mpa%d m%d %s vdd vdd PM1 W=10e-6 L=1e-6" % (k, k, a), "Mpb%d %s %s m%d vdd PM1 W=10e-6 L=1e-6" % (k, y, b, k), "Cy%d %s 0 20e-15" % (k, y)]
    lines = ["Vdd vdd 0 5", NM1, PM1, "Vs s 0 PULSE(0 5 5e-9 1e-10 1e-10 3e-9 40e-9)", "Vr r 0 PULSE(0 5 25e-9 1e-10 1e-10 3e-9 40e-9)"] + nor(1, "r", "qb", "q") + nor(2, "s", "q", "qb") + [".tran 2e-11 120e-9"]
    case("sr_latch", cat, "latch", "cross-coupled NOR SR latch", lines, "tran", tstop=120e-9, probes=["v(q)"], tol=3e-3,
         features=[{"name": "t_set", "kind": "cross", "probe": "v(q)", "level": 2.5, "edge": "rise", "n": 1, "scale": 1e-9}])


# ================================================================= STIFF / NASTY / SCALING
def stiff():
    cat = "stiff"
    for rs in (1e-3, 1e-6):
        lines = ["V1 a b SIN(0 325 50)", "Rg b 0 1e9", ".model DB D(Is=1e-12 N=1.1 Rs=%s Cjo=100e-12 Tt=5e-6)" % f(rs), "D1 a p DB", "D2 b p DB", "D3 n a DB", "D4 n b DB",
                 "Rn n 0 1e-3", "Rsrc p p2 %s" % f(rs * 10), "C1 p2 n 2200e-6", "RL p2 n 50", tran(0.1)]
        case("bridge_tiny_rs_%s" % ("1m" if rs > 1e-5 else "1u"), cat, "bridge", "mains diode bridge, Rs=%g, 2.2 mF" % rs, lines, "tran", tstop=0.1, probes=["v(p2,n)"],
             compare="features",
             features=[{"name": "vavg", "kind": "avg", "probe": "v(p2,n)", "from": 0.06, "to": 0.1}, {"name": "ripple", "kind": "pp", "probe": "v(p2,n)", "from": 0.06, "to": 0.1}],
             tol=5e-3)
    lines = ["Vcc vcc 0 5", QN, "V1 in 0 SIN(2.5 2.5 1e3)", "Rb in b1 10e3", "Q1 c1 b1 e QN", "Q2 c2 b2 e QN", "Rc1 vcc c1 1e3", "Rc2 vcc c2 1.5e3", "Re e 0 100",
             "R1 c1 b2 8e3", "R2 b2 0 10e3", tran(3e-3)]
    case("schmitt_bjt", cat, "schmitt", "emitter-coupled BJT Schmitt trigger", lines, "tran", tstop=3e-3, probes=["v(c2)"], compare="features",
         features=[{"name": "t_up", "kind": "cross", "probe": "v(c2)", "level": 3.0, "edge": "rise", "n": 2, "scale": 1e-6},
                   {"name": "t_dn", "kind": "cross", "probe": "v(c2)", "level": 3.0, "edge": "fall", "n": 2, "scale": 1e-6}])
    lines = ["R1 out a 10e3", "C1 a 0 1e-9", "R2 out b 10e3", "R3 b 0 10e3", "Ik 0 b PULSE(0 1e-5 0 1e-8 1e-8 1e-7 1)", "B1 o 0 V=5*tanh(1e6*(V(b)-V(a)))", "Ro o out 1", tran(1e-3)]
    case("relax_hardcomp", cat, "relax", "relaxation oscillator with gain-1e6 comparator (no pole)", lines, "tran", tstop=1e-3, probes=["v(a)"], compare="features",
         features=[{"name": "period", "kind": "period", "probe": "v(a)", "level": 0.0, "edge": "rise", "from": 2e-4, "to": 1e-3}],
         physics=[{"kind": "periodicity", "probe": "v(a)", "feature": "period"}])
    lines = ["V1 vdd 0 12", SWM, DMOD, "Vg g 0 PULSE(5 0 1e-3 1e-9 1e-9 1 2)", "L1 vdd x 10e-3", "Vl x d 0", "S1 d 0 g 0 SWM", "D1 d vdd DMOD", tran(3e-3)]
    case("inductive_kick_clamped", cat, "kick", "switch opens an inductor, flyback-diode clamp", lines, "tran", tstop=3e-3, probes=["i(vl)", "v(d)"],
         features=[{"name": "il_end", "kind": "value_at", "probe": "i(vl)", "x": 2e-3}, {"name": "vpeak", "kind": "max", "probe": "v(d)", "from": 0.9e-3, "to": 3e-3}])
    lines = ["V1 vdd 0 12", SWM, "Vg g 0 PULSE(5 0 1e-3 1e-9 1e-9 1 2)", "L1 vdd x 10e-3", "Vl x d 0", "S1 d 0 g 0 SWM", "Cs d s 10e-9", "Rs s 0 100", "Cp d 0 10e-12", tran(1.2e-3)]
    case("inductive_kick_snubber", cat, "kick", "switch opens an inductor into an RC snubber (kV ringing)", lines, "tran", tstop=1.2e-3, probes=["v(d)"],
         compare="features",
         features=[{"name": "vpeak", "kind": "max", "probe": "v(d)", "from": 0.9e-3, "to": 1.2e-3, "scale": 1.0},
                   {"name": "t_peak_cross", "kind": "cross", "probe": "v(d)", "level": 100.0, "edge": "rise", "n": 1, "scale": 1e-7}])
    # widely separated time constants (exact)
    r1, c1, r2, c2 = 1.0, 1e-12, 1e6, 1e-6  # tau 1 ps and 1 s, cascaded with a buffer
    pts = step_points(1.0, 1e-3, 1e-6)
    case("stiff_two_tau", cat, "stifflin", "1 ps and 1 s time constants (buffered cascade)",
         ["V1 in 0 " + pwl(pts), "R1 in a " + f(r1), "C1 a 0 " + f(c1), "E1 b 0 a 0 1", "R2 b out " + f(r2), "C2 out 0 " + f(c2), tran(3.0)],
         "tran", tstop=3.0, probes=["v(out)", "v(a)"],
         truth=[T.lti_pwl_truth([1.0], T.pmul([1.0, r1 * c1], [1.0, r2 * c2]), pts, "v(out)")])
    # RC meshes (scaling)
    for side in (32, 71, 100):
        lines = ["V1 in 0 PULSE(0 1 1e-9 1e-9 1e-9 1 2)", "Rin in m0_0 10"]
        for i in range(side):
            for j in range(side):
                if j + 1 < side:
                    lines.append("Rh%d_%d m%d_%d m%d_%d 100" % (i, j, i, j, i, j + 1))
                if i + 1 < side:
                    lines.append("Rv%d_%d m%d_%d m%d_%d 100" % (i, j, i, j, i + 1, j))
                lines.append("C%d_%d m%d_%d 0 1e-12" % (i, j, i, j))
        tstop = 2e-9 * side * side / 10 + 10e-9
        lines.append(".tran %s %s" % (f(tstop / 1000), f(tstop)))
        far = "m%d_%d" % (side - 1, side - 1)
        mid = "m%d_%d" % (side // 2, side // 2)
        case("rc_mesh_%d" % side, cat, "scaling", "%dx%d RC mesh (%d nodes)" % (side, side, side * side), lines, "tran", tstop=tstop,
             probes=["v(%s)" % mid, "v(%s)" % far], save=True, tight_n=4000, timeout=900)
    for n in (1000, 5000):
        lines = ["V1 n0 0 PULSE(0 1 1e-9 1e-9 1e-9 1 2)"] + sum([["R%d n%d n%d 1" % (k, k, k + 1), "C%d n%d 0 1e-12" % (k, k + 1)] for k in range(n)], [])
        tstop = 1e-12 * n * n * 0.3
        lines.append(".tran %s %s" % (f(tstop / 1000), f(tstop)))
        case("rc_line_%d" % n, cat, "scaling", "%d-section RC line" % n, lines, "tran", tstop=tstop, probes=["v(n%d)" % (n // 4), "v(n%d)" % (n // 2)], save=True,
             tight_n=4000, timeout=900)
    # long transient: driven RC, 2000 periods
    lines = ["V1 in 0 SIN(0 1 1e4)", "R1 in out 1e3", "C1 out 0 15.9e-9", ".tran 1e-6 0.2"]
    case("long_sine_rc", cat, "long", "RC driven by a sine, 2000 periods", lines, "tran", tstop=0.2, probes=["v(out)"], window=[0.199, 0.2], compare="both",
         features=[{"name": "amp", "kind": "pp", "probe": "v(out)", "from": 0.19, "to": 0.2}], tight_n=400000)
    # thyristor-like PNPN latch
    lines = ["Vcc vcc 0 10", QN, QP, "Ra vcc a 1e3", "Q1 b2 g k QN", "Q2 g b2 a QP", "Rgk g k 10e3", "Rk k 0 1", "Vt t 0 PULSE(0 2 1e-4 1e-7 1e-7 2e-6 1)", "Rt t g 1e3", tran(4e-4)]
    case("pnpn_latch", cat, "latch", "PNPN latch (SCR-like) triggered by a gate pulse", lines, "tran", tstop=4e-4, probes=["v(a)"],
         features=[{"name": "va_on", "kind": "avg", "probe": "v(a)", "from": 3e-4, "to": 4e-4}])
    # hard operating points
    lines = ["Vcc vcc 0 5", QN, "Q1 c1 c2 0 QN", "Q2 c2 c1 0 QN", "Rc1 vcc c1 1e3", "Rc2 vcc c2 1.01e3", "Rb1 c1 0 1e5", ".op"]
    case("op_bjt_flipflop", cat, "hardop", "cross-coupled BJT flip-flop (bistable) .op", lines, "op", probes=["v(c1)", "v(c2)"], tight=False)
    lines = ["Vcc vcc 0 15", QN] + sum([["Q%d c%d b%d 0 QN" % (k, k, k), "Rc%d vcc c%d 10e3" % (k, k), "Rf%d c%d b%d 100e3" % (k, (k - 1) if k else 9, k)] for k in range(10)], []) + ["Rbx b0 0 1e3", ".op"]
    case("op_bjt_chain", cat, "hardop", "10 direct-coupled BJT stages with a global feedback ring .op", lines, "op", probes=["v(c0)", "v(c5)", "v(c9)"], tight=False)
    lines = ["V1 in 0 SIN(0 1 1e3)", "B1 out 0 I=1e-12*(exp(V(in)/0.025)-1)", "R1 out 0 1", "C1 out 0 1e-6", tran(3e-3)]
    case("bsrc_exp", cat, "behav", "B-source exponential current (diode-like), sine drive", lines, "tran", tstop=3e-3, probes=["v(out)"])
    lines = ["V1 in 0 SIN(0 3 1e3)", ".model SWH SW(Ron=1 Roff=1e6 Vt=0 Vh=0.5)", "S1 out 0 in 0 SWH", "R1 vdd out 1e3", "Vdd vdd 0 5", "C1 out 0 1e-9", tran(5e-3)]
    case("switch_hyst", cat, "switch", "voltage switch with hysteresis driven by a sine", lines, "tran", tstop=5e-3, probes=["v(out)"], compare="features",
         features=[{"name": "t_on", "kind": "cross", "probe": "v(out)", "level": 2.5, "edge": "fall", "n": 2, "scale": 1e-6},
                   {"name": "t_off", "kind": "cross", "probe": "v(out)", "level": 2.5, "edge": "rise", "n": 2, "scale": 1e-6}])
    # .step: RC with 50 resistor values, each with an exact answer
    tau_list = []
    rvals = [100.0 * (k + 1) for k in range(50)]
    c = 1e-7
    pts = step_points(1.0, 1e-6, 1e-7)
    truths = []
    for r in rvals:
        truths.append([T.lti_pwl_truth([1.0], [1.0, r * c], pts, "v(out)")])
    case("step_rc_50", cat, "step", ".step of R over 50 values (exact per run)",
         ["V1 in 0 " + pwl(pts), "R1 in out {R}", "C1 out 0 " + f(c), ".param R=1k", ".step param R 100 5000 100", tran(4e-3)], "tran", tstop=4e-3,
         probes=["v(out)"], engines=LT_ONLY, truth_runs=truths, tight_n=4000)
    lines = ["V1 in 0 PULSE(0 1 0 1e-9 1e-9 0.5e-6 1e-6)", "R1 in out {R}", "C1 out 0 100e-12", "L1 out x 10e-6", "R2 x 0 50", ".param R=100",
             ".step param R 10 5000 10", tran(5e-6)]
    case("step_rlc_500", cat, "step", ".step of R over 500 values (RLC, pulse train)", lines, "tran", tstop=5e-6, probes=["v(out)"], engines=LT_ONLY,
         compare="features", features=[{"name": "vmax", "kind": "max", "probe": "v(out)", "from": 0.0, "to": 5e-6}], tight_n=4000)
    # Monte Carlo against the analytic distribution of a mc() divider
    lines = ["V1 in 0 1", "R1 in out {mc(1k,0.05)}", "R2 out 0 {mc(1k,0.05)}", ".step param run 1 400 1", ".op"]
    # Vout = R2/(R1+R2), R ~ U(1-t,1+t) iid; mean 0.5, std by quadrature
    tol = 0.05
    nq = 400
    acc, acc2 = 0.0, 0.0
    for i in range(nq):
        for j in range(nq):
            r1 = 1 - tol + 2 * tol * (i + 0.5) / nq
            r2 = 1 - tol + 2 * tol * (j + 0.5) / nq
            v = r2 / (r1 + r2)
            acc += v
            acc2 += v * v
    mean = acc / nq / nq
    std = math.sqrt(acc2 / nq / nq - mean * mean)
    case("mc_divider", cat, "montecarlo", "Monte Carlo (400 runs) of a mc(1k,5%) divider vs the analytic distribution", lines, "op", probes=["v(out)"], engines=LT_ONLY,
         compare="stats", stats={"probe": "v(out)", "mean": mean, "std": std, "n": 400}, tight=False)
    lines = ["V1 in 0 PULSE(0 1 0 1e-9 1e-9 1 2)", "R1 in out {mc(1k,0.1)}", "C1 out 0 {mc(1u,0.1)}", ".step param run 1 100 1", tran(5e-3)]
    case("mc_rc", cat, "montecarlo", "Monte Carlo RC step (100 runs): spread of V(out) at 1 ms", lines, "tran", tstop=5e-3, probes=["v(out)"], engines=LT_ONLY,
         compare="stats", stats={"probe": "v(out)", "at": 1e-3, "mean": _mc_rc_mean(), "std": _mc_rc_std(), "n": 100}, tight=False)


def _mc_rc_stats():
    nq = 300
    vals = []
    for i in range(nq):
        for j in range(nq):
            r = 1e3 * (0.9 + 0.2 * (i + 0.5) / nq)
            c = 1e-6 * (0.9 + 0.2 * (j + 0.5) / nq)
            vals.append(1 - math.exp(-1e-3 / (r * c)))
    m = sum(vals) / len(vals)
    s = math.sqrt(sum((v - m) ** 2 for v in vals) / len(vals))
    return m, s


def _mc_rc_mean():
    return _mc_rc_stats()[0]


def _mc_rc_std():
    return _mc_rc_stats()[1]


# ================================================================= AC / NOISE (non-analytic)
def acnoise():
    cat = "acnoise"
    lines = ["Vcc vcc 0 5", QN, "V1 in 0 DC 0 AC 1", "Rs in a 50", "Ca a b 1e-9", "Rb1 vcc b 30e3", "Rb2 b 0 6.8e3", "Q1 c b e QN", "Le e 0 2e-9", "Re e 0 100", "Ce e 0 1e-9",
             "Rc vcc c 1e3", "Cc c out 1e-9", "RL out 0 1e3", ".noise v(out) V1 dec 20 1e5 1e10"]
    case("lna_bjt_noise", cat, "noise", "BJT LNA (CE, emitter degeneration) output noise", lines, "noise", probes=["onoise"])
    case("lna_bjt_ac", cat, "ac", "BJT LNA (CE, emitter degeneration) AC", [x if not x.startswith(".noise") else ".ac dec 20 1e5 1e10" for x in lines], "ac", probes=["v(out)"])
    lines = ["Vdd vdd 0 3.3", NM3, "V1 in 0 DC 0 AC 1", "Rs in g0 50", "Cg g0 g 10e-12", "Rbias g bias 100e3", "Vb bias 0 1.0", "M1 d g 0 0 NM3 W=100e-6 L=0.5e-6",
             "Rd vdd d 1e3", "CL d 0 0.2e-12", ".noise v(d) V1 dec 20 1e4 1e10"]
    case("lna_mos_noise", cat, "noise", "MOS (level 3) CS LNA noise", lines, "noise", probes=["onoise"])
    lines = ["Vcc vcc 0 10", "Vee vee 0 -10", QN, "V1 inp 0 DC 0 AC 1", "Q1 c1 inp t QN", "Q2 c2 0 t QN", "It t vee 1e-3", "Rc1 vcc c1 5e3", "Rc2 vcc c2 5e3", ".noise v(c2) V1 dec 10 1 1e8"]
    case("diffpair_noise", cat, "noise", "BJT differential pair noise", lines, "noise", probes=["onoise", "inoise"])
    lines = ["Vdd vdd 0 15", NJ, "V1 in 0 DC 0 AC 1", "Rg in g 1e6", "J1 d g s NJ", "Rs s 0 500", "Cs s 0 100e-6", "Rd vdd d 4.7e3", ".noise v(d) V1 dec 10 1 1e8"]
    case("jfet_noise", cat, "noise", "JFET CS amp noise", lines, "noise", probes=["onoise"])
    lines = ["V1 in 0 DC 0 AC 1", "R1 in a 10e3", "R2 a b 10e3", "C1 a 0 2e-9", "C2 in x 1e-9", "C3 x b 1e-9", "R3 x 0 5e3", "Rl b 0 1e6", ".ac dec 100 100 1e6"]
    case("twin_t_notch", cat, "ac", "twin-T notch", lines, "ac", probes=["v(b)"])
    lines = ["V1 in 0 DC 0 AC 1", "Rs in a 1e3", "C1 a 0 1e-9", "G1 0 b a 0 1e-3", "G2 a 0 b 0 1e-3", "C2 b 0 100e-9", "R1 b 0 1e7", ".ac dec 100 100 1e6"]
    case("gyrator_ac", cat, "ac", "gyrator-simulated inductor resonator", lines, "ac", probes=["v(a)"])
    lines = ["V1 src 0 DC 0 AC 1", "Rs src in 50", "C1 in 0 3.18e-9", "L2 in m 15.9e-6", "R2 m n 2", "C3 n 0 3.18e-9", "RL n 0 50", ".ac dec 50 1e4 1e8"]
    case("lc_lossy_ac", cat, "ac", "3rd-order LC filter with lossy inductor", lines, "ac", probes=["v(n)"])
    lines = ["Vdd vdd 0 5", NM1, PM1, "V1 inp 0 DC 2.5 AC 1",
             "M1 d1 fb tail 0 NM1 W=20e-6 L=2e-6", "M2 d2 inp tail 0 NM1 W=20e-6 L=2e-6", "M3 d1 d1 vdd vdd PM1 W=40e-6 L=2e-6", "M4 d2 d1 vdd vdd PM1 W=40e-6 L=2e-6",
             "M5 tail bn 0 0 NM1 W=20e-6 L=2e-6", "M6 out d2 vdd vdd PM1 W=160e-6 L=2e-6", "M7 out bn 0 0 NM1 W=40e-6 L=2e-6", "Cc d2 cz 3e-12", "Rz cz out 2e3",
             "Ib vdd bn 20e-6", "M8 bn bn 0 0 NM1 W=20e-6 L=2e-6", "Rf out fb 90e3", "Rg fb 0 10e3", "CL out 0 5e-12", ".noise v(out) V1 dec 10 10 1e8"]
    case("cmos_opamp_noise", cat, "noise", "two-stage CMOS opamp, G=10, output noise", lines, "noise", probes=["onoise"])


# ================================================================= NEWER MODELS AND A-DEVICES
# A-devices (LTspice special functions), the IGBT, ideal diodes, Flux=/Q= elements, the Chan
# core and Laplace sources are LTspice-only syntax, so those cases run on TurboSpice and
# LTspice. VBIC, MESFET, LTRA, TXL and URC exist in ngspice too (VBIC is level=9 in LTspice
# and level=4 in ngspice; the dialect adapter renames it).
QV = ".model QV NPN(Level=9 Is=2e-16 Ibei=1e-18 Nei=1 Cje=0.4e-12 Cjc=0.2e-12 Cjcp=0.1e-12 Tf=40e-12 Tr=4e-9 Rci=40 Vo=2 Gamm=1e-11 Rbi=60 Rbx=10 Re=1.5 Rcx=8 Vef=50 Ver=4 Ikf=30e-3 Bfn=1)"
MF = ".model MF NMF(Vto=-1.2 Beta=8e-3 B=0.3 Alpha=2.5 Lambda=0.06 Rd=4 Rs=3 Cgs=0.6e-12 Cgd=0.15e-12 Pb=0.8 Is=1e-14 Kf=1e-16 Af=1)"
MFE = ".model MFE NMF(Vto=0.15 Beta=4e-3 B=0.5 Alpha=3 Lambda=0.05 Rd=2 Rs=2 Cgs=40e-15 Cgd=10e-15 Pb=0.7 Is=1e-15)"
AGATE = "Vhigh=1 Vlow=0"


def newmodels():
    # ---------------------------------------------------------------- digital: A-devices
    cat = "digital"
    # Ring of five inverting A-device buffers (pin 6 = complement) with RC between stages.
    lines = []
    for k in range(5):
        lines += ["A%d n%d 0 0 0 0 o%d 0 0 BUF Td=5e-9" % (k, k, k), "R%d o%d n%d 1e3" % (k, k, (k + 1) % 5), "C%d n%d 0 10e-12" % (k, (k + 1) % 5)]
    lines += [".ic V(n0)=0 V(n1)=1 V(n2)=0 V(n3)=1 V(n4)=0", ".tran 1e-9 2e-6"]
    case("adev_ring5", cat, "adev", "ring of 5 inverting A-device buffers, Td=5n, RC between stages", lines, "tran", tstop=2e-6,
         probes=["v(n0)"], compare="features", engines=LT_ONLY,
         features=[{"name": "period", "kind": "period", "probe": "v(n0)", "level": 0.5, "edge": "rise", "from": 0.5e-6, "to": 2e-6},
                   {"name": "swing", "kind": "pp", "probe": "v(n0)", "from": 1e-6, "to": 2e-6}],
         physics=[{"kind": "periodicity", "probe": "v(n0)", "feature": "period"}])
    # 4-bit ripple counter: DFLOPs toggled through /Q -> D, each clocked by the previous Q; a
    # binary-weighted resistor DAC sums the outputs into a staircase.
    lines = ["Vclk clk 0 PULSE(0 1 50e-9 2e-9 2e-9 48e-9 100e-9)"]
    prev = "clk"
    for k in range(4):
        lines += ["A%d qb%d 0 %s 0 0 qb%d q%d 0 DFLOP Trise=2e-9" % (k, k, prev, k, k), "Rq%d q%d 0 100e3" % (k, k), "Rqb%d qb%d 0 100e3" % (k, k)]
        prev = "qb%d" % k
    lines += ["Rd0 q0 dac 80e3", "Rd1 q1 dac 40e3", "Rd2 q2 dac 20e3", "Rd3 q3 dac 10e3", "Rdac dac 0 10e3", ".tran 1e-9 3.4e-6"]
    case("adev_ripple_counter4", cat, "adev", "4-bit ripple counter of A-device DFLOPs with a resistor DAC", lines, "tran", tstop=3.4e-6,
         probes=["v(dac)"], compare="features", engines=LT_ONLY, tol=3e-3,
         features=[{"name": "t_q3", "kind": "cross", "probe": "v(q3)", "level": 0.5, "edge": "rise", "n": 1, "scale": 1e-9},
                   {"name": "t_q3_fall", "kind": "cross", "probe": "v(q3)", "level": 0.5, "edge": "fall", "n": 1, "scale": 1e-9},
                   {"name": "dac_avg", "kind": "avg", "probe": "v(dac)", "from": 0.05e-6, "to": 3.25e-6}])
    # COUNTER as a divide-by-6 prescaler
    lines = ["Vclk clk 0 PULSE(0 1 0 5e-9 5e-9 45e-9 100e-9)", "A1 clk 0 0 0 0 p2 p1 0 COUNTER cycles=6 Trise=5e-9", "R1 p1 0 10e3", "R2 p2 0 10e3",
             "Rf p1 f 10e3", "Cf f 0 50e-12", ".tran 1e-9 6e-6"]
    case("adev_counter_div6", cat, "adev", "A-device COUNTER cycles=6 as a clock divider, RC-filtered output", lines, "tran", tstop=6e-6,
         probes=["v(f)"], compare="features", engines=LT_ONLY,
         features=[{"name": "period", "kind": "period", "probe": "v(p1)", "level": 0.5, "edge": "rise", "from": 1e-6, "to": 6e-6},
                   {"name": "f_avg", "kind": "avg", "probe": "v(f)", "from": 3e-6, "to": 6e-6}])
    # Schmitt-trigger RC relaxation oscillators: output delayed (Td) or slewed (Trise). (With
    # neither, both LTspice and TurboSpice stop with "time step too small" at the first trip.)
    for name, extra, desc in [("adev_schmitt_relax", " Td=100e-9", "Td=100n"), ("adev_schmitt_relax_trise", " Trise=200e-9", "Trise=200n")]:
        lines = ["A1 c 0 0 0 0 o x 0 SCHMITT Vt=0.5 Vh=0.2" + extra, "Rx x 0 1e6", "R1 o c 10e3", "C1 c 0 1e-9", ".ic V(c)=0", ".tran 1e-8 200e-6"]
        case(name, cat, "adev", "A-device SCHMITT RC relaxation oscillator (%s), T ~ 2RC ln(7/3) + delays" % desc, lines, "tran", tstop=200e-6,
             probes=["v(c)"], compare="features", engines=LT_ONLY,
             features=[{"name": "period", "kind": "period", "probe": "v(c)", "level": 0.5, "edge": "rise", "from": 40e-6, "to": 200e-6},
                       {"name": "c_max", "kind": "max", "probe": "v(c)", "from": 40e-6, "to": 200e-6}],
             physics=[{"kind": "periodicity", "probe": "v(c)", "feature": "period"}])
    # XOR phase detector of two 1 MHz clocks, RC-averaged: avg = 2 * delay / period
    lines = ["Va a 0 PULSE(0 1 0 2e-9 2e-9 498e-9 1e-6)", "Vb b 0 PULSE(0 1 200e-9 2e-9 2e-9 498e-9 1e-6)", "A1 a b 0 0 0 0 x 0 XOR Trise=5e-9",
             "R1 x f 10e3", "C1 f 0 1e-9", ".tran 1e-9 100e-6"]
    case("adev_xor_phase", cat, "adev", "A-device XOR phase detector, RC-averaged (avg = 0.4 V)", lines, "tran", tstop=100e-6,
         probes=["v(f)"], compare="features", engines=LT_ONLY,
         features=[{"name": "f_avg", "kind": "avg", "probe": "v(f)", "from": 80e-6, "to": 100e-6},
                   {"name": "f_ripple", "kind": "pp", "probe": "v(f)", "from": 90e-6, "to": 100e-6, "scale": 1e-2}])
    # First-order sigma-delta modulator: G-C integrator, DFLOP quantizer clocked at 1 MHz.
    lines = ["Vin in 0 PULSE(0 0.3 1e-6 1e-7 1e-7 1 2)", "Vclk clk 0 PULSE(0 1 0.5e-6 5e-9 5e-9 0.5e-6 1e-6)", "G1 0 int in 0 1e-4", "G2 int 0 q 0 1e-4",
             "Cint int 0 100e-12", "Rleak int 0 1e9", "A1 int 0 clk 0 0 qb q 0 DFLOP", "Rq q 0 100e3", "Rqb qb 0 100e3", "Rf q f 20e3", "Cf f 0 1e-9", ".tran 1e-8 300e-6"]
    case("adev_sigma_delta", cat, "adev", "first-order sigma-delta modulator (G-C integrator, DFLOP quantizer), bit density 0.3", lines, "tran", tstop=300e-6,
         probes=["v(f)"], compare="features", engines=LT_ONLY,
         features=[{"name": "q_avg", "kind": "avg", "probe": "v(q)", "from": 100e-6, "to": 300e-6},
                   {"name": "f_avg", "kind": "avg", "probe": "v(f)", "from": 200e-6, "to": 300e-6}])
    # One-bit full adder from A-device gates (XOR/AND/OR with delays)
    lines = ["Va a 0 PULSE(0 1 10e-9 1e-9 1e-9 99e-9 200e-9)", "Vb b 0 PULSE(0 1 10e-9 1e-9 1e-9 199e-9 400e-9)", "Vc ci 0 PULSE(0 1 10e-9 1e-9 1e-9 399e-9 800e-9)",
             "A1 a b 0 0 0 0 p 0 XOR Td=2e-9 Trise=1e-9", "A2 p ci 0 0 0 0 s 0 XOR Td=2e-9 Trise=1e-9",
             "A3 a b 0 0 0 0 g 0 AND Td=1.5e-9 Trise=1e-9", "A4 p ci 0 0 0 0 t 0 AND Td=1.5e-9 Trise=1e-9", "A5 g t 0 0 0 0 co 0 OR Td=1e-9 Trise=1e-9",
             "Rs s 0 10e3", "Rco co 0 10e3", "Cs s 0 0.1e-12", "Cco co 0 0.1e-12", ".tran 0.1e-9 800e-9"]
    case("adev_full_adder", cat, "adev", "1-bit full adder from A-device XOR/AND/OR gates with delays", lines, "tran", tstop=800e-9,
         probes=["v(s)", "v(co)"], compare="features", engines=LT_ONLY, tol=3e-3,
         features=[{"name": "t_s3", "kind": "cross", "probe": "v(s)", "level": 0.5, "edge": "either", "n": 3, "scale": 1e-9},
                   {"name": "t_co2", "kind": "cross", "probe": "v(co)", "level": 0.5, "edge": "either", "n": 2, "scale": 1e-9},
                   {"name": "s_avg", "kind": "avg", "probe": "v(s)", "from": 10e-9, "to": 810e-9}])
    # 5-stage ring of enhancement MESFET (Statz) inverters with resistor loads (all engines)
    lines = ["Vdd vdd 0 1.5", MFE]
    for k in range(5):
        lines += ["Z%d n%d n%d 0 MFE" % (k, (k + 1) % 5, k), "Rl%d vdd n%d 3e3" % (k, (k + 1) % 5), "Cl%d n%d 0 20e-15" % (k, (k + 1) % 5)]
    lines += [".ic V(n0)=0", ".tran 2e-12 4e-9"]
    case("ring_mesfet_5", cat, "ring", "5-stage MESFET (Statz) resistor-load ring oscillator", lines, "tran", tstop=4e-9, probes=["v(n0)"],
         compare="features",
         features=[{"name": "period", "kind": "period", "probe": "v(n0)", "level": 0.75, "edge": "rise", "from": 1.5e-9, "to": 4e-9},
                   {"name": "swing", "kind": "pp", "probe": "v(n0)", "from": 2e-9, "to": 4e-9}],
         physics=[{"kind": "periodicity", "probe": "v(n0)", "feature": "period"}])

    # ---------------------------------------------------------------- acnoise: OTA, VBIC, MESFET, Laplace, LTRA, URC
    cat = "acnoise"
    # gm-C low-pass with a linear OTA: H = 1/(1 + s C/g). OTA output current = G*V(2,1).
    g, c = 1e-3, 1e-9
    lines = ["V1 in 0 DC 0 AC 1", "A1 out in 0 0 0 0 out 0 OTA G=%s linear Vhigh=100 Vlow=-100" % f(g), "C1 out 0 %s" % f(c), ".ac dec 20 1e3 1e9"]
    case("ota_gmc_lowpass_ac", cat, "ota", "gm-C low-pass with a linear A-device OTA (exact)", lines, "ac", probes=["v(out)"], engines=LT_ONLY,
         truth=[T.ac_truth([1.0], [1.0, c / g], "v(out)")])
    # gm-C biquad (two-integrator loop): H = 1/(1 + s C1/g1 + s^2 C1 C2/(g1 g2))
    g1, g2, c1, c2 = 1e-3, 2e-3, 2e-9, 0.5e-9
    lines = ["V1 in 0 DC 0 AC 1", "A1 out in 0 0 0 0 n1 0 OTA G=%s linear Vhigh=100 Vlow=-100" % f(g1), "C1 n1 0 %s" % f(c1),
             "A2 out n1 0 0 0 0 out 0 OTA G=%s linear Vhigh=100 Vlow=-100" % f(g2), "C2 out 0 %s" % f(c2), ".ac dec 40 1e3 1e9"]
    case("ota_gmc_biquad_ac", cat, "ota", "gm-C two-integrator biquad with linear A-device OTAs (exact)", lines, "ac", probes=["v(out)", "v(n1)"],
         engines=LT_ONLY, truth=[T.ac_truth([1.0], [1.0, c1 / g1, c1 * c2 / (g1 * g2)], "v(out)")])
    # OTA input noise (en with a 1/f corner, in) through the gm-C low-pass
    lines = ["V1 in 0 DC 0 AC 1", "Rs in a 10e3", "A1 out a 0 0 0 0 out 0 OTA G=1e-3 linear Vhigh=100 Vlow=-100 en=20e-9 enk=1e3 in=1e-12",
             "C1 out 0 1e-9", ".noise V(out) V1 dec 10 10 1e8"]
    case("ota_noise", cat, "ota", "A-device OTA voltage and current noise (1/f corner) through a gm-C low-pass", lines, "noise", probes=["onoise"],
         engines=LT_ONLY)
    # VBIC common-emitter amplifier, AC and noise
    vb = ["Vcc vcc 0 5", QV, "Rb1 vcc b 47e3", "Rb2 b 0 10e3", "Rc vcc c 2e3", "Re e 0 200", "Ce e 0 10e-9", "Cin in b 1e-9", "Rs src in 50", "Q1 c b e QV"]
    case("vbic_ce_ac", cat, "vbic", "VBIC common-emitter amplifier AC", ["V1 src 0 DC 0 AC 1"] + vb + [".ac dec 20 1e3 1e10"], "ac", probes=["v(c)"])
    case("vbic_ce_noise", cat, "vbic", "VBIC common-emitter amplifier output noise", ["V1 src 0 DC 0 AC 1"] + vb + [".noise V(c) V1 dec 10 1e3 1e10"], "noise",
         probes=["onoise"])
    # MESFET common-source amplifier, AC and noise
    mf = ["Vdd vdd 0 5", MF, "Vg gb 0 -0.4", "Rg gb g 1e6", "Cin in g 10e-12", "Rs src in 50", "Z1 d g 0 MF", "Rd vdd d 500", "Cl d 0 0.2e-12"]
    case("mesfet_cs_ac", cat, "mesfet", "MESFET (Statz) common-source amplifier AC", ["V1 src 0 DC 0 AC 1"] + mf + [".ac dec 20 1e5 1e11"], "ac", probes=["v(d)"])
    case("mesfet_cs_noise", cat, "mesfet", "MESFET (Statz) common-source amplifier noise (thermal and 1/f)", ["V1 src 0 DC 0 AC 1"] + mf + [".noise V(d) V1 dec 10 1e3 1e10"],
         "noise", probes=["onoise"])
    # Laplace source: second-order low-pass, exact AC
    w0, q = 2 * math.pi * 1e5, 2.0
    a1, a2 = 1 / (w0 * q), 1 / (w0 * w0)
    lines = ["V1 in 0 DC 0 AC 1", "E1 out 0 in 0 Laplace=1/(1+%s*s+%s*s*s)" % (f(a1), f(a2)), "R1 out 0 1e3", ".ac dec 40 1e3 1e7"]
    case("laplace_lp2_ac", cat, "laplace", "Laplace E-source, 2nd-order low-pass Q=2 (exact)", lines, "ac", probes=["v(out)"], engines=LT_ONLY,
         truth=[T.ac_truth([1.0], [1.0, a1, a2], "v(out)")])
    # LTRA lossy line AC with mismatched terminations
    lines = ["V1 src 0 DC 0 AC 1", "Rs src a 25", "O1 a 0 b 0 LOSSY", "RL b 0 200", ".model LOSSY LTRA(R=2 L=250e-9 C=100e-12 Len=2)", ".ac dec 100 1e5 1e9"]
    case("ltra_ac", cat, "ltra", "lossy LTRA line, mismatched ends, AC", lines, "ac", probes=["v(b)"])
    # URC distributed RC line AC
    lines = ["V1 in 0 DC 0 AC 1", "R1 in a 100", "U1 a b 0 URCM L=1e-3 N=8", "R2 b 0 1e6", ".model URCM URC(Rperl=10e6 Cperl=1e-9)", ".ac dec 20 1e2 1e9"]
    case("urc_ac", cat, "urc", "uniform RC line (URC, 8 lumps) AC", lines, "ac", probes=["v(b)"])

    # ---------------------------------------------------------------- power: IGBT, ideal diodes, nonlinear L, Chan core, closed loop
    cat = "power"
    lines = ["Vcc vcc 0 300", ".model MI NIGBT(Tau=1e-6)", ".model DF D(Is=1e-12 Rs=5e-3 Cjo=200e-12 Tt=50e-9)", "Z1 c g 0 MI", "L1 vcc x 500e-6", "Rl x c 2",
             "D1 c vcc DF", "Vg in 0 PULSE(0 15 2e-6 100e-9 100e-9 20e-6 50e-6)", "Rg in g 10", ".tran 1e-8 500e-6"]
    case("igbt_chopper", cat, "igbt", "IGBT chopper (NIGBT, Hefner) with inductive load and freewheeling diode, 20 kHz", lines, "tran", tstop=500e-6,
         probes=["v(c)", "i(l1)"], compare="features", engines=LT_ONLY, tol=5e-3,
         features=[{"name": "il_avg", "kind": "avg", "probe": "i(l1)", "from": 400e-6, "to": 500e-6},
                   {"name": "il_pp", "kind": "pp", "probe": "i(l1)", "from": 400e-6, "to": 500e-6},
                   {"name": "vc_max", "kind": "max", "probe": "v(c)", "from": 400e-6, "to": 500e-6}])
    lines = ["Vcc vcc 0 100", ".model MI NIGBT(Tau=2e-6)", "Z1 c g 0 MI", "Rl vcc c 20", "Vg in 0 PULSE(0 15 1e-6 50e-9 50e-9 10e-6 30e-6)", "Rg in g 20", ".tran 1e-8 60e-6"]
    case("igbt_resistive", cat, "igbt", "IGBT resistive switching (turn-off current tail)", lines, "tran", tstop=60e-6, probes=["v(c)"], compare="features", engines=LT_ONLY,
         features=[{"name": "t_off", "kind": "cross", "probe": "v(c)", "level": 50.0, "edge": "rise", "n": 1, "scale": 1e-7},
                   {"name": "t_on2", "kind": "cross", "probe": "v(c)", "level": 50.0, "edge": "fall", "n": 2, "scale": 1e-7},
                   {"name": "vc_on", "kind": "avg", "probe": "v(c)", "from": 35e-6, "to": 40e-6, "scale": 1.0}])
    # buck with an ideal (piecewise-linear) diode
    per = 5e-6
    lines = ["Vin vin 0 12", SWM, ".model DI D(Ron=5e-3 Roff=1e6 Vfwd=0.4)", "Vg g 0 PULSE(0 5 0 5e-9 5e-9 %s %s)" % (f(0.4 * per), f(per)), "S1 vin sw g 0 SWM",
             "D1 0 sw DI", "L1 sw lo 22e-6", "Vl lo out 0", "C1 out 0 47e-6", "RL out 0 2", ".tran %s %s" % (f(per / 50), f(400 * per))]
    case("buck_ideal_diode", cat, "buck", "ideal-switch buck with an ideal (Ron/Roff/Vfwd) diode", lines, "tran", tstop=400 * per, probes=["v(out)", "i(vl)"],
         compare="features", engines=LT_ONLY, tol=3e-3,
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 380 * per, "to": 400 * per},
                   {"name": "il_avg", "kind": "avg", "probe": "i(vl)", "from": 380 * per, "to": 400 * per},
                   {"name": "vout_ripple", "kind": "pp", "probe": "v(out)", "from": 395 * per, "to": 400 * per, "scale": 1e-3}])
    # ideal-diode bridge into an LC filter (DCM: the bridge catches and releases the node)
    lines = ["V1 a b SIN(0 20 50)", "Rg b 0 1e6", ".model DI D(Ron=10e-3 Roff=1e7 Vfwd=0.7)", "D1 a p DI", "D2 b p DI", "D3 n a DI", "D4 n b DI", "Rn n 0 1e-3",
             "L1 p x 10e-3", "C1 x n 470e-6", "RL x n 50", tran(0.2)]
    case("bridge_ideal_diode_lc", cat, "rectifier", "ideal-diode bridge into an LC filter, 50 Hz", lines, "tran", tstop=0.2, probes=["v(x,n)"], compare="features",
         engines=LT_ONLY,
         features=[{"name": "vavg", "kind": "avg", "probe": "v(x,n)", "from": 0.1, "to": 0.2}, {"name": "ripple", "kind": "pp", "probe": "v(x,n)", "from": 0.1, "to": 0.2}])
    # buck with a saturating (Flux=) inductor
    lines = ["Vin vin 0 12", SWM, DFAST, "Vg g 0 PULSE(0 5 0 1e-8 1e-8 %s %s)" % (f(0.5 * 1e-5), f(1e-5)), "S1 vin sw g 0 SWM", "Vd 0 dk 0", "D1 dk sw DFAST",
             "L1 sw lo Flux=30e-6*4*tanh(x/4) Rser=0", "Vl lo out 0", "C1 out 0 47e-6", "RL out 0 3", ".tran 2e-7 3e-3"]
    case("buck_sat_inductor", cat, "buck", "buck with a saturating inductor (Flux = L0*Isat*tanh(I/Isat))", lines, "tran", tstop=3e-3, probes=["v(out)", "i(vl)"],
         compare="features", engines=LT_ONLY, tol=3e-3,
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 2.8e-3, "to": 3e-3},
                   {"name": "il_max", "kind": "max", "probe": "i(vl)", "from": 2.8e-3, "to": 3e-3}])
    # transformer inrush with a hysteretic (Chan) core
    lines = ["V1 a 0 SIN(0 50 50 2e-3)", "Rs a b 0.5", "L1 b 0 Hc=40 Bs=1.5 Br=1.0 A=4e-4 Lm=0.15 Lg=0 N=300", "Rp b 0 5e3", ".tran 1e-5 0.1"]
    case("chan_core_inrush", cat, "magnetics", "magnetizing inrush of a hysteretic (Chan) core inductor", lines, "tran", tstop=0.1, probes=["i(l1)"], compare="features",
         engines=LT_ONLY, tol=5e-3,
         features=[{"name": "i_peak", "kind": "max", "probe": "i(l1)", "from": 0.0, "to": 0.04},
                   {"name": "i_rms", "kind": "rms", "probe": "i(l1)", "from": 0.06, "to": 0.1},
                   {"name": "i_avg", "kind": "avg", "probe": "i(l1)", "from": 0.06, "to": 0.1}])
    # VDMOS boost (all engines)
    lines = ["Vin vin 0 5", DFAST, ".model VDN VDMOS(Rg=1 Rd=5e-3 Rs=3e-3 Vto=2 Kp=30 Cgdmax=0.5e-9 Cgdmin=20e-12 Cgs=0.6e-9 Cjo=0.3e-9 Is=1e-12 Rb=5e-3)",
             "Vg g 0 PULSE(0 10 0 2e-8 2e-8 5e-6 1e-5)", "L1 vin sw 47e-6", "M1 sw g 0 VDN", "D1 sw out DFAST", "C1 out 0 100e-6", "RL out 0 20", ".tran 2e-7 4e-3"]
    case("boost_vdmos", cat, "boost", "boost with a VDMOS low side", lines, "tran", tstop=4e-3, probes=["v(out)"], compare="features", tol=5e-3,
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 3.8e-3, "to": 4e-3}])
    # closed-loop buck: OTA error amplifier, SCHMITT PWM comparator against a ramp, ideal switch
    per = 1e-5
    lines = ["Vin vin 0 12", SWM, DFAST, "Vref ref 0 1.25", "Vramp ramp 0 PULSE(0 1 0 %s 1e-8 0 %s)" % (f(per - 1e-8), f(per)),
             "A1 fb ref 0 0 0 0 comp 0 OTA G=1e-4 Iout=100e-6 Vhigh=1.2 Vlow=-0.2", "Rc comp cz 50e3", "Cc cz 0 2e-9", "Cp comp 0 20e-12",
             "A2 comp ramp 0 0 0 0 pwm 0 SCHMITT Vt=0 Vh=1e-3 Vhigh=5 Vlow=0", "S1 vin sw pwm 0 SWM", "D1 0 sw DFAST", "L1 sw lo 33e-6", "Vl lo out 0",
             "C1 out 0 100e-6", "RL out 0 2", "R1 out fb 3e3", "R2 fb 0 1e3", ".tran %s %s" % (f(per / 50), f(400 * per))]
    case("buck_adev_loop", cat, "buck", "closed-loop buck: A-device OTA error amp + SCHMITT PWM comparator (Vout = 5 V)", lines, "tran", tstop=400 * per,
         probes=["v(out)"], compare="features", engines=LT_ONLY, tol=3e-3,
         features=[{"name": "vout_avg", "kind": "avg", "probe": "v(out)", "from": 350 * per, "to": 400 * per},
                   {"name": "vout_max", "kind": "max", "probe": "v(out)", "from": 0.0, "to": 200 * per}])

    # ---------------------------------------------------------------- stiff: lines, Laplace transient, Q= capacitor, VBIC switching
    cat = "stiff"
    lines = ["V1 in 0 PULSE(0 1 2e-9 0.5e-9 0.5e-9 30e-9 100e-9)", "R1 in a 20", "O1 a 0 b 0 LOSSY", "R2 b 0 500", "C2 b 0 5e-12",
             ".model LOSSY LTRA(R=20 L=300e-9 C=120e-12 Len=2)", ".tran 1e-10 400e-9"]
    case("ltra_pulse", cat, "ltra", "lossy LTRA line, mismatched ends, pulse train", lines, "tran", tstop=400e-9, probes=["v(b)"], tol=3e-3)
    lines = ["V1 in 0 PULSE(0 1 1e-9 1e-9 1e-9 20e-9 60e-9)", "R1 in a 50", "Y1 a 0 b 0 ymod", "R2 b 0 50",
             ".model ymod txl R=10 L=9e-9 G=0 C=0.5e-12 length=12", ".tran 1e-10 120e-9"]
    case("txl_pulse", cat, "txl", "TXL lossy line (Y element), pulse train", lines, "tran", tstop=120e-9, probes=["v(b)"], tol=3e-3)
    lines = ["V1 in 0 PULSE(0 1 0 1e-9 1e-9 1e-6 2e-6)", "R1 in a 100", "U1 a b 0 URCM L=1e-3 N=8", "R2 b 0 1e6", ".model URCM URC(Rperl=10e6 Cperl=1e-9)", ".tran 1e-9 6e-6"]
    case("urc_pulse", cat, "urc", "uniform RC line (URC, 8 lumps), pulse train", lines, "tran", tstop=6e-6, probes=["v(b)"])
    # Laplace step: exact answer; LTspice evaluates Laplace sources by FFT impulse response
    pts = step_points(1.0, 2e-6, 0.1e-6)
    lines = ["V1 in 0 " + pwl(pts), "E1 out 0 in 0 Laplace=1/(1+%s*s+%s*s*s)" % (f(a1), f(a2)), "R1 out 0 1e3", tran(60e-6)]
    case("laplace_lp2_step", cat, "laplace", "Laplace E-source, 2nd-order low-pass Q=2, step (exact)", lines, "tran", tstop=60e-6, probes=["v(out)"], engines=LT_ONLY,
         truth=[T.lti_pwl_truth([1.0], [1.0, a1, a2], pts, "v(out)")])
    # charge-defined (Q=) varactor in a driven LC tank
    lines = ["V1 a 0 SIN(0 2 1.2e6)", "R1 a b 50", "L1 b c 10e-6", "C1 c 0 Q=1e-9*(x+0.1*x*x*x/3)", "Rp c 0 10e3", ".tran 1e-9 20e-6"]
    case("qcap_tank", cat, "nonlinear", "LC tank with a charge-defined (Q=) nonlinear capacitor C(v) = 1n (1 + 0.1 v^2), sine drive", lines, "tran", tstop=20e-6, probes=["v(c)"],
         window=[10e-6, 20e-6], engines=LT_ONLY, compare="both",
         features=[{"name": "vc_pp", "kind": "pp", "probe": "v(c)", "from": 15e-6, "to": 20e-6}])
    # VBIC saturating inverter (storage time)
    lines = ["Vcc vcc 0 5", QV, "Vin in 0 PULSE(0 2 10e-9 1e-9 1e-9 40e-9 100e-9)", "Rb in b 2e3", "Rc vcc c 1e3", "Q1 c b 0 QV", "CL c 0 1e-12", ".tran 1e-10 300e-9"]
    case("vbic_switch", cat, "vbic", "VBIC saturating inverter, pulse train (storage time)", lines, "tran", tstop=300e-9, probes=["v(c)"], compare="features",
         features=[{"name": "t_fall2", "kind": "cross", "probe": "v(c)", "level": 2.5, "edge": "fall", "n": 2, "scale": 1e-9},
                   {"name": "t_rise2", "kind": "cross", "probe": "v(c)", "level": 2.5, "edge": "rise", "n": 2, "scale": 1e-9},
                   {"name": "vc_low", "kind": "min", "probe": "v(c)", "from": 120e-9, "to": 150e-9, "scale": 0.1}])


def main():
    analytic()
    analog()
    power()
    digital()
    stiff()
    acnoise()
    newmodels()
    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    names = set()
    for m, text in CASES:
        assert m["name"] not in names, m["name"]
        names.add(m["name"])
        d = os.path.join(OUT, m["category"])
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, m["name"] + ".cir"), "w") as fh:
            fh.write(text)
        with open(os.path.join(d, m["name"] + ".json"), "w") as fh:
            json.dump(m, fh, indent=1, sort_keys=True)
            fh.write("\n")
    cats = {}
    for m, _ in CASES:
        cats[m["category"]] = cats.get(m["category"], 0) + 1
    print("%d cases: %s" % (len(CASES), ", ".join("%s=%d" % kv for kv in sorted(cats.items()))))


if __name__ == "__main__":
    main()
