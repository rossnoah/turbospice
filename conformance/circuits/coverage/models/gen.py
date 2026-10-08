#!/usr/bin/env python3
"""Generate the model-parameter coverage netlists (coverage/models/**).

Every `.model` type/level and model parameter listed in
crates/tspice-netlist/params.json gets swept over (at least) three values,
extremes included, on a small bench per device family. Each parameter value
gets its own model card and instance (named after the parameter and value
index), so a mismatch in the harness report points straight at the parameter.

Benches: `dc` (sweep), `ac`, `temp` (`.dc` with `.step temp`), `tran`, and
`noise` (one netlist per parameter, `.step param` over its values).

Usage: python3 gen.py            (rewrites the generated .cir files)
Hand-maintained headers (`* tspice:` known-diff lines) live in KNOWN below so
re-running keeps them.

All values are our own; no vendor model text is used.
"""

import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OPTS = ".options numdgt=16 plotwinsize=0"

# file stem -> extra `* tspice:` header line(s) (known diffs etc.)
KNOWN = {}
KNOWN_FILE = os.path.join(HERE, "known.txt")
if os.path.exists(KNOWN_FILE):
    for line in open(KNOWN_FILE):
        line = line.rstrip("\n")
        if not line.strip() or line.startswith("#"):
            continue
        k, v = line.split(None, 1)
        KNOWN.setdefault(k, []).append(v)


def known_lines(stem):
    """`* tspice:` lines for a stem; a known.txt key ending in `*` matches by prefix."""
    keys = [k for k in KNOWN if k == stem or (k.endswith("*") and stem.startswith(k[:-1]))]
    return [f"* tspice: {v}" for k in keys for v in KNOWN[k]]


def parse_spec(spec):
    """`name=v1,v2,v3[@mp=x;mp2=y][#ip=z]` tokens; `i:` prefix = instance param."""
    out = []
    for tok in spec.split():
        inst = tok.startswith("i:")
        if inst:
            tok = tok[2:]
        extra_m = extra_i = ""
        if "#" in tok:
            tok, extra_i = tok.split("#", 1)
            extra_i = extra_i.replace(";", " ")
        if "@" in tok:
            tok, extra_m = tok.split("@", 1)
            extra_m = extra_m.replace(";", " ")
        name, vals = tok.split("=", 1)
        vals = vals.split(",") if vals else [""]
        out.append((name, vals, inst, extra_m, extra_i))
    return out


def sanitize(s):
    return re.sub(r"[^A-Za-z0-9]", "", s)


class Family:
    def __init__(self, name, kind, base, benches, groups, title, chunk=8):
        self.name, self.kind, self.base = name, kind, base
        self.benches, self.groups, self.title, self.chunk = benches, groups, title, chunk


NUM = re.compile(r"^[-+]?[0-9.]")


def card(mname, kind, parts):
    """Merge parameter strings left to right; a later `k=` with an empty value
    deletes `k`, a bare word is a flag, a bare number continues a vector value."""
    kv = {}
    order = []
    for idx, part in enumerate(p for p in parts if p):
        last = None
        for tok in part.split():
            if "=" in tok:
                k, v = tok.split("=", 1)
                kl = k.lower()
                if v == "" and idx > 0 and kl in kv:
                    del kv[kl]
                    order.remove(kl)
                    last = None
                    continue
                if kl not in kv:
                    order.append(kl)
                kv[kl] = (k, v)
                last = kl
            elif last is not None and NUM.match(tok):
                k, v = kv[last]
                kv[last] = (k, v + " " + tok)
            else:
                kl = tok.lower()
                if kl not in kv:
                    order.append(kl)
                kv[kl] = (tok, "")
                last = None
    params = " ".join(f"{kv[k][0]}={kv[k][1]}" if kv[k][1] != "" else kv[k][0] for k in order)
    return f".model {mname} {kind}({params})" if params else f".model {mname} {kind}"


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def emit(fam, outdir):
    files = []
    count = {}
    for bname, spec in fam.groups:
        if not bname.startswith("noise"):
            n = len(parse_spec(spec))
            cs = 1 if bname.startswith("tran") else fam.benches[bname].get("chunk", fam.chunk)
            count[bname] = count.get(bname, 0) + (n + cs - 1) // cs
    seen = {}
    for bname, spec in fam.groups:
        bench = fam.benches[bname]
        items = parse_spec(spec)
        if bname.startswith("noise"):
            for name, vals, inst, em, ei in items:
                stem = f"{fam.name}_{bname}_{'ip' if inst else ''}{sanitize(name)}"
                lines = [f"* {fam.title}: noise vs {name} ({', '.join(vals)})"]
                lines += known_lines(stem)
                lines += bench["src"]
                val = "{pv}"
                if inst:
                    lines.append(bench["inst"].format(X="1", M="MB", I=f" {name}={val} {ei}".rstrip()))
                    lines.append(card("MB", fam.kind, [fam.base, em]))
                else:
                    lines.append(bench["inst"].format(X="1", M="MN", I=(" " + ei) if ei else ""))
                    lines.append(card("MN", fam.kind, [fam.base, em, f"{name}={val}"]))
                lines.append(f".step param pv list {' '.join(dict.fromkeys(vals))}")
                lines += bench["ana"]
                lines += [OPTS, ".end", ""]
                files.append((stem, "\n".join(lines)))
            continue
        cs = 1 if bname.startswith("tran") else bench.get("chunk", fam.chunk)
        chunks = [items[i:i + cs] for i in range(0, len(items), cs)]
        for ci, ch in enumerate(chunks):
            seen[bname] = seen.get(bname, 0) + 1
            stem = f"{fam.name}_{bname}" + (f"{seen[bname]}" if count[bname] > 1 else "")
            if cs == 1:
                stem = f"{fam.name}_{bname}_{'ip' if ch[0][2] else ''}{sanitize(ch[0][0])}"
            names = " ".join(n for n, *_ in ch)
            lines = [f"* {fam.title}, {bname} bench: {names}"]
            lines += known_lines(stem)
            lines += bench["src"]
            fbase = (fam.base + " " + bench.get("base", "")).strip()
            models = [card("MB", fam.kind, [fbase])]
            lines.append(bench["inst"].format(X="base", M="MB", I=""))
            for name, vals, inst, em, ei in ch:
                for k, v in enumerate(vals):
                    x = f"{'ip' if inst else ''}{sanitize(name)}{k}"
                    if inst:
                        ip = f" {name}={v}" if v != "" else f" {name}"
                        if ei:
                            ip += " " + ei
                        if em:
                            mn = f"M{x}"
                            models.append(card(mn, fam.kind, [fbase, em]))
                        else:
                            mn = "MB"
                        lines.append(bench["inst"].format(X=x, M=mn, I=ip))
                    else:
                        mn = f"M{x}"
                        models.append(card(mn, fam.kind, [fbase, em, f"{name}={v}" if v != "" else name]))
                        lines.append(bench["inst"].format(X=x, M=mn, I=(" " + ei) if ei else ""))
            lines += models
            if bname.startswith("tran"):
                # keep transient goldens small: save only the per-instance nodes
                saves = []
                for l in "\n".join(lines).splitlines():
                    t = l.split()
                    if not t or t[0][0] in "*.+":
                        continue
                    for tok in t[1:]:
                        if "=" in tok:
                            break
                        if re.match(r"^[a-z]+(base|ip)?[a-z0-9]*\d?$", tok) and \
                                any(tok.endswith(s) for s in ("base",) + tuple(
                                    f"{'ip' if c[2] else ''}{sanitize(c[0])}{k}" for c in ch for k in range(len(c[1])))):
                            if f"V({tok})" not in saves:
                                saves.append(f"V({tok})")
                lines.append(".save " + " ".join(saves))
                # switching outputs are judged by their edges (timestep-limited);
                # the bench names which node letters are switching outputs
                meta = bench.get("meta", "")
                if bench.get("edge"):
                    es = [v for v in saves if v[2] in bench["edge"]]
                    meta = (f"edge_level=0 edge_tol=2e-3 nrms=0.02 edge_signals={','.join(es)} " + meta).strip()
                if meta:
                    lines.insert(1, f"* tspice: {meta}")
            elif bench.get("signals"):
                xs = ["base"] + [f"{'ip' if c[2] else ''}{sanitize(c[0])}{k}" for c in ch for k in range(len(c[1]))]
                sig = ",".join(t.format(X=x) for x in xs for t in bench["signals"])
                lines.insert(1, f"* tspice: vars=any signals={sig}")
            lines += bench["ana"]
            lines += [OPTS, ".end", ""]
            files.append((stem, "\n".join(lines)))
    for stem, text in files:
        write(os.path.join(outdir, fam.name, stem + ".cir"), text)
    return [s for s, _ in files]


# ---------------------------------------------------------------- benches

def two_term(elem, drive_dc, dc_ana, temp_ana, ac_bias=("0.7", "-3")):
    return {
        "dc": {"src": ["V1 a 0 0"], "inst": elem + "{X} a 0 {M}{I}", "ana": [dc_ana]},
        "temp": {"src": ["V1 a 0 0"], "inst": elem + "{X} a 0 {M}{I}",
                 "ana": [temp_ana, ".step temp list -40 27 125"]},
        "ac": {"src": [f"Vf f 0 {ac_bias[0]} AC 1", f"Vr r 0 {ac_bias[1]} AC 1"],
               "inst": "Rf{X} f nf{X} 1k\n" + elem + "f{X} nf{X} 0 {M}{I}\nRr{X} r nr{X} 1k\n"
                       + elem + "r{X} nr{X} 0 {M}{I}",
               "ana": [".ac dec 3 1k 10G"]},
        "tran": {"base": "cjo=1p", "src": ["V1 a 0 PULSE(1 -2 200n 2n 2n 400n 1u)"],
                 "inst": "R{X} a n{X} 50\n" + elem + "{X} n{X} 0 {M}{I}",
                 "ana": [".tran 0 1u 0 1n"]},
        "noise": {"src": ["V1 a 0 0.8", "R1 a n 1k"], "inst": elem + "{X} n 0 {M}{I}",
                  "ana": [".noise V(n) V1 dec 5 1 100k"]},
    }


DIODE = Family(
    "diode", "D", "Rs=10", two_term("D", None, ".dc V1 -10 1.5 0.125", ".dc V1 -10 1.5 0.25"),
    [
        ("dc", "is=1e-16,1e-12,1e-9 n=0.7,1.5,3 rs=1,100,1000 bv=1,4,8 ibv=1e-6,1e-3,0.1@bv=5 "
               "nbv=0.5,2,5@bv=5 ibvl=1e-9,1e-6,1e-4@bv=5 nbvl=1,3,10@bv=5;ibvl=1e-6 "
               "ikf=1e-4,1e-2,1 ik=1e-3,1e-1,10 isr=1e-12,1e-9,1e-7 nr=1,3,5@isr=1e-10 "
               "isw=1e-14,1e-11,1e-8@perim=1 ns=0.8,1.5,3@perim=1;isw=1e-11 rsw=1,100,1000@perim=1;isw=1e-11 "
               "perim=0.1,1,10@isw=1e-11 vb=2,6,9 level=1,1,1 tt=0,1n,1u"),
        ("dc", "leakage=1e-9,1e-6,1e-3 iave=1,10,100 ipk=1,10,100 irms=1,10,100 diss=0.1,1,10 vpk=10,100,1000 "
               "mfg=Acme,X1,none type=silicon,schottky,zener"),
        ("dc", "i:area=0.1,2,10 i:m=0.5,2,7 i:mfactor=3,3,3 i:mfact=2,2,2 i:n=2,3,5 i:perim=0.5,2,5@isw=1e-11 "
               "i:rpar=10,1k,1e6 i:off="),
        ("ac", "cjo=1p,10p,100p cj0=2p,20p,200p cj=3p,30p,300p vj=0.3,0.7,2 m=0.2,0.5,0.9 mj=0.25,0.4,0.6 "
               "fc=0,0.5,0.95 tt=1n,100n,10u cjsw=1p,10p,100p@perim=1 vjsw=0.3,0.7,2@perim=1;cjsw=10p "
               "mjsw=0.1,0.33,0.8@perim=1;cjsw=10p fcs=0,0.5,0.95@perim=1;cjsw=10p "
               "vp=0.1,0.65,2@cjo=10p;tt=10n"),
        ("ac", "rs=0.1,100,1e4 i:area=0.1,2,10@cjo=10p i:m=0.5,2,7@cjo=10p i:temp=-40,27,125@cjo=10p;tt=10n"),
        ("temp", "eg=0.6,1.11,1.5 xti=0,3,10 tnom=-20,27,100 t_measured=0,50,90 tref=-10,40,80 "
                 "trs1=-1e-2,1e-3,1e-2 trs2=-1e-4,1e-5,1e-4 tbv1=-1e-3,1e-4,1e-3@bv=5 "
                 "tbv2=-1e-5,1e-6,1e-5@bv=5 tikf=-5e-3,1e-3,1e-2@ikf=1e-3"),
        ("temp", "t_abs=-20,50,100 t_rel_gobal=-10,10,50 t_rel_local=-10,10,50 "
                 "i:temp=-40,60,150 i:off="),
        ("tran", "tt=1n,30n,300n vp=0.1,0.65,2@tt=30n cjo=10p,100p,1n m=0.2,0.5,0.9@cjo=100p "
                 "vj=0.3,0.7,2@cjo=100p fc=0.1,0.5,0.95@cjo=100p i:ic=-1,0.3,0.6"),
        ("noise", "kf=1e-16,1e-14,1e-12@af=1 af=0.5,1,2@kf=1e-14"),
        ("noise", "i:area=0.1,1,10@kf=1e-14"),
    ],
    "Diode D (Berkeley + idealized)",
)

# idealized (piecewise-linear) diode: selected by Ron/Roff/Vfwd/Vrev/Rrev
DIODEI = Family(
    "diode_ideal", "D", "Ron=1", two_term("D", None, ".dc V1 -10 1.5 0.125", ".dc V1 -10 1.5 0.25"),
    [
        ("dc", "ron=0.1,1,10 vfwd=0,0.5,1.2 roff=1e3,1e6,1e12 vrev=0.5,3,8 rrev=0.1,10,1000@vrev=3 "
               "ilimit=1e-3,0.02,0.1@vfwd=0.3 revilimit=1e-3,0.02,0.1@vrev=3 epsilon=0.01,0.2,0.6@vfwd=0.5"),
        ("dc", "revepsilon=0.01,0.2,1@vrev=3 rs=1,10,100 is=1e-16,1e-14,1e-12 n=1,2,3 "
               "i:area=0.1,2,10 i:m=0.5,2,7 i:n=2,3,5@vfwd=0.3"),
        ("ac", "cjo=1p,10p,100p tt=1n,100n,10u vj=0.3,0.7,2@cjo=10p m=0.2,0.5,0.9@cjo=10p "
               "ron=0.1,1,10@cjo=10p vfwd=0,0.5,1.2@cjo=10p"),
        ("temp", "ron=0.1,1,10 vfwd=0.3,0.5,1.2 vrev=1,3,8 i:temp=-40,60,150"),
        ("tran", "cjo=10p,100p,1n@vfwd=0.5 tt=1n,30n,300n@vfwd=0.5"),
    ],
    "Idealized diode D (Ron/Vfwd/Vrev)",
)

DIODE2 = Family(
    "diode2", "D", "level=2 Rs=10", two_term("D", None, ".dc V1 -10 1.5 0.125", ".dc V1 -10 1.5 0.25"),
    [
        ("dc", "level=1,2,2 jf=1e-12,1e-10,1e-8 jr=1e-12,1e-10,1e-8 ef=1e8,1e10,1e12 er=1e8,1e10,1e12 "
               "tox=2n,10n,100n l=1u,10u,100u w=1u,10u,100u xw=0,1u,5u"),
        ("dc", "i:l=1u,10u,100u i:w=1u,10u,100u tnom=0,27,80 t_abs=0,50,100 "
               "t_measured=0,50,90 tref=0,40,80 t_rel_gobal=-10,10,50 t_rel_local=-10,10,50"),
        ("noise", "kf=1e-16,1e-14,1e-12 af=0.5,1,2@kf=1e-14"),
    ],
    "Second diode model (level=2)",
)

BJT_B = {
    "dc": {"src": ["Vb b 0 0", "Vc c 0 0"], "inst": "Q{X} c b 0 {M}{I}",
           "ana": [".dc Vb 0.3 1.3 0.1 Vc -1 5 3"]},
    "temp": {"src": ["Vb b 0 0", "Vc c 0 2"], "inst": "Q{X} c b 0 {M}{I}",
             "ana": [".dc Vb 0.3 1.2 0.05", ".step temp list -40 27 125"]},
    "ac": {"src": ["Vcc vcc 0 5", "Vb b 0 0.75 AC 1"],
           "inst": "Q{X} c{X} b 0 {M}{I}\nRc{X} vcc c{X} 1k", "ana": [".ac dec 3 10k 10G"]},
    "tran": {"edge": "c", "base": "cje=0.5p cjc=0.3p", "src": ["Vcc vcc 0 5", "Vb b 0 PULSE(0 1.2 50n 2n 2n 200n 500n)"],
             "inst": "Rb{X} b b{X} 1k\nQ{X} c{X} b{X} 0 {M}{I}\nRc{X} vcc c{X} 1k",
             "ana": [".tran 0 500n 0 0.5n"]},
    "noise": {"src": ["Vcc vcc 0 5", "Vb b 0 0.7", "Rb b bb 10k", "Rc vcc c 1k"],
              "inst": "Q{X} c bb 0 {M}{I}", "ana": [".noise V(c) Vb dec 5 1 100k"]},
    "types": {"src": ["Vb b 0 0", "Vc c 0 0"], "inst": "Q{X} c b 0 {M}{I}",
              "ana": [".dc Vb -1.2 1.2 0.1 Vc -5 5 2.5"]},
}

BJT = Family(
    "bjt", "NPN", "Rb=100 Rc=5 Re=1", BJT_B,
    [
        ("dc", "is=1e-18,1e-15,1e-12 bf=10,100,1000 br=0.1,1,20 nf=0.8,1.2,2 nr=0.8,1.2,2 "
               "ise=1e-16,1e-14,1e-12 c2=1e-15,1e-13,1e-11 ne=1.2,1.5,3@ise=1e-14 isc=1e-16,1e-14,1e-12 "
               "c4=1e-15,1e-13,1e-11 nc=1.2,2,3@isc=1e-14"),
        ("dc", "ikf=1e-4,1e-2,1 ik=1e-3,3e-2,3 ikr=1e-4,1e-2,1 vaf=5,50,500 va=10,100,1000 "
               "var=2,20,200 vb=3,30,300 nk=0.3,0.5,1@ikf=1e-3 rb=0,10,1000 irb=1e-5,1e-3,0.1@rbm=10;rb=500 "
               "rbm=1,10,100@rb=500"),
        ("dc", "re=0,5,50 rc=0,20,500 iss=1e-18,1e-15,1e-12 ns=0.8,1,2@iss=1e-15 "
               "subs=-1,1,2@iss=1e-15 extsub=0,1,1@iss=1e-15 level=1,1,1 quasimod=0,1,1@rco=50;vo=2;gamma=1e-10 "
               "rco=5,50,500@quasimod=1 vo=0.5,5,50@quasimod=1;rco=50 gamma=1e-13,1e-11,1e-8@quasimod=1;rco=50"),
        ("dc", "bvbe=2,5,20 ibvbe=1e-6,1e-4,1e-2@bvbe=5 nbvbe=0.5,1,5@bvbe=5 bvcbo=4,5,20 nbvcbo=1,5,10@bvcbo=5 "
               "cn=1,2.4,4 d=0.1,0.87,2 icrating=0.1,1,10 vceo=10,40,100 mfg=Acme,X,none p_renode=0,1,2"),
        ("dc", "p_bf=1,10,100 p_eg=0.5,1.1,1.5 p_ikf=1e-3,1e-2,1 p_is=1e-17,1e-16,1e-15 p_isc=1e-15,1e-14,1e-13 "
               "p_nc=1,2,3 p_nf=1,1.1,1.5 p_tikf1=-1e-3,0,1e-3 p_tikf2=-1e-5,0,1e-5 p_vaf=10,100,1000 "
               "p_xtb=0,1,2 p_xti=0,3,6"),
        ("dc", "i:area=0.1,2,10 i:m=0.5,2,7 i:off= i:icvbe=0.1,0.5,0.7 i:icvce=0.1,1,5"),
        ("ac", "cje=0.1p,1p,10p vje=0.4,0.75,1.2@cje=1p pe=0.4,0.75,1.2@cje=1p mje=0.2,0.33,0.6@cje=1p "
               "me=0.2,0.33,0.6@cje=1p cjc=0.1p,1p,10p vjc=0.4,0.75,1.2@cjc=1p pc=0.4,0.75,1.2@cjc=1p "
               "mjc=0.2,0.33,0.6@cjc=1p mc=0.2,0.33,0.6@cjc=1p xcjc=0,0.5,1@cjc=1p;rb=200 "
               "xcjc2=0,0.5,1@cjc=1p;rb=200"),
        ("ac", "cjs=0.1p,1p,10p ccs=0.1p,1p,10p vjs=0.4,0.75,1.2@cjs=1p ps=0.4,0.75,1.2@cjs=1p "
               "mjs=0.2,0.33,0.6@cjs=1p ms=0.2,0.33,0.6@cjs=1p xcjs=0,0.5,1@cjs=1p;subs=-1 "
               "fc=0.1,0.5,0.95@cje=1p;cjc=1p tf=1p,100p,10n tr=1n,10n,1u xtf=0.1,1,10@tf=100p "
               "vtf=0.5,2,20@tf=100p;xtf=1 itf=1e-4,1e-2,1@tf=100p;xtf=1"),
        ("ac", "ptf=0,30,90@tf=100p qco=1e-13,1e-12,1e-10@quasimod=1;rco=50 rb=10,500,5000 "
               "i:area=0.1,2,10@cje=1p;cjc=1p;tf=100p i:m=0.5,2,7@cje=1p;tf=100p "
               "i:temp=-40,60,150@cje=1p;tf=100p"),
        ("temp", "eg=0.6,1.11,1.5 xti=0,3,6 pt=0,3,6 xtb=-1,0,2 tnom=-20,27,100 t_measured=0,50,90 "
                 "tref=-10,40,80 vg=0.9,1.206,1.4@quasimod=1;rco=50"),
        ("temp", "trb1=-5e-3,1e-3,1e-2@rb=200 trb2=-5e-5,1e-5,1e-4@rb=200 trbm1=-5e-3,1e-3,1e-2@rb=200;rbm=20;irb=1e-3 "
                 "trm1=1e-3,2e-3,5e-3@rb=200;rbm=20;irb=1e-3 trbm2=-5e-5,1e-5,1e-4@rb=200;rbm=20;irb=1e-3 "
                 "trm2=1e-5,2e-5,5e-5@rb=200;rbm=20;irb=1e-3 trc1=-5e-3,1e-3,1e-2@rc=50 trc2=-5e-5,1e-5,1e-4@rc=50 "
                 "tre1=-5e-3,1e-3,1e-2@re=10 tre2=-5e-5,1e-5,1e-4@re=10"),
        ("temp", "tvaf1=-5e-3,1e-3,1e-2@vaf=20 tvaf2=-5e-5,1e-5,1e-4@vaf=20 tvar1=-5e-3,1e-3,1e-2@var=10 "
                 "tvar2=-5e-5,1e-5,1e-4@var=10 tikf1=-5e-3,1e-3,1e-2@ikf=1e-3 tikf2=-5e-5,1e-5,1e-4@ikf=1e-3 "
                 "tbvcbo1=-1e-3,1e-4,1e-3@bvcbo=5 tbvcbo2=-1e-5,1e-6,1e-5@bvcbo=5"),
        ("temp", "t_abs=-20,50,100 t_rel_gobal=-10,10,50 t_rel_local=-10,10,50 i:temp=-40,60,150"),
        ("tran", "tf=0.1n,1n,10n tr=1n,10n,100n cje=0.5p,2p,10p cjc=0.5p,2p,10p "
                 "ptf=10,45,90@tf=1n quasimod=1,1,1@rco=50;vo=2;qco=1e-12 i:icvbe=0.2,0.6,0.8 i:icvce=0.1,2,5"),
        ("noise", "kf=1e-16,1e-14,1e-12@af=1 af=0.5,1,2@kf=1e-14"),
    ],
    "BJT Gummel-Poon",
)

BJT_TYPES = Family(
    "bjt_types", "NPN", "Rb=100 Rc=5 Re=1 Is=1e-15 Bf=80 Cjs=1p Iss=1e-16", BJT_B, [], "BJT model types")


def types_netlist(stem, title, src, insts, models, ana):
    lines = [f"* {title}"]
    if any(x.startswith(".tran") for x in ana):
        lines.append("* tspice: edge_level=0 edge_tol=2e-3 nrms=0.02")
    lines += known_lines(stem)
    lines += src + insts + models + ana + [OPTS, ".end", ""]
    return stem, "\n".join(lines)


VBIC_B = dict(BJT_B)
VBIC = Family(
    "vbic", "NPN", "level=9 rbx=10 rbi=50 rcx=5 rci=10 re=1 is=1e-16 ibei=1e-18", VBIC_B,
    [
        ("dc", "is=1e-18,1e-16,1e-13 nf=0.9,1,1.5 nr=0.9,1,1.5 ibei=1e-20,1e-18,1e-16 nei=0.9,1,2 "
               "iben=1e-16,1e-14,1e-12 nen=1.5,2,3@iben=1e-14 ibci=1e-18,1e-16,1e-14 nci=0.9,1,2 "
               "ibcn=1e-16,1e-14,1e-12 ncn=1.5,2,3@ibcn=1e-14 ikf=1e-4,1e-2,1 nkf=0.3,0.5,1@ikf=1e-3"),
        ("dc", "ikr=1e-4,1e-2,1 vef=5,50,500 ver=2,20,200 rbx=1,10,1000 rbi=1,50,2000 rcx=1,20,500 "
               "rci=1,50,2000 re=0.1,5,50 rbp=1,10,1000@isp=1e-15 rs=0.1,0.5,1@isp=1e-15 "
               ""),
        ("dc", "ibeip=1e-18,1e-16,1e-14@isp=1e-15 ibenp=1e-16,1e-14,1e-12@isp=1e-15 ibcip=1e-18,1e-16,1e-14@isp=1e-15 "
               "ncip=0.9,1,2@isp=1e-15;ibcip=1e-16 ibcnp=1e-16,1e-14,1e-12@isp=1e-15 ncnp=1.5,2,3@isp=1e-15;ibcnp=1e-14 "
               "ikp=1e-5,1e-3,1e-1@isp=1e-15 wsp=0,0.5,1@isp=1e-15 gamm=1e-13,1e-11,1e-9@rci=50 "
               "vo=0.5,2,10@rci=50;gamm=1e-11 hrcf=0.5,1,5@rci=50;gamm=1e-11 qco=1e-14,1e-12,1e-10@rci=50"),
        ("dc", "avc1=0.5,2,10@avc2=30 avc2=10,30,60@avc1=2 wbe=0,0.5,1@iben=1e-14 isrr=0.5,1,2 "
               "ebbe=0.1,0.5,1@ibbe=1e-6;vbbe=3 ibbe=1e-8,1e-6,1e-4@vbbe=3 vbbe=1,3,6@ibbe=1e-6 nbbe=0.5,1,3@vbbe=3;ibbe=1e-6 "
               "vrt=0,1,5@art=0.1 art=0.01,0.1,1@vrt=1 level=9,9,4 dear=-0.1,0,0.1 qbm=0,0.5,1"),
        ("dc", "i:area=0.1,2,10 i:m=0.5,2,7 i:off= i:icvbe=0.1,0.5,0.7 i:icvce=0.1,1,5"),
        ("dc", "isp=1e-18,1e-15,1e-12 nfp=0.9,1,2@isp=1e-15"),
        ("ac", "cje=0.1p,1p,10p pe=0.4,0.75,1.2@cje=1p me=0.2,0.33,0.6@cje=1p aje=-1,-0.5,0.5@cje=1p "
               "cjc=0.1p,1p,10p pc=0.4,0.75,1.2@cjc=1p mc=0.2,0.33,0.6@cjc=1p ajc=-1,-0.5,0.5@cjc=1p "
               "cjep=0.1p,1p,10p cjcp=0.1p,1p,10p ps=0.4,0.75,1.2@cjcp=1p ms=0.2,0.33,0.6@cjcp=1p"),
        ("ac", "ajs=-1,-0.5,0.5@cjcp=1p fc=0.1,0.9,0.95@cje=1p;cjc=1p cbeo=0.1p,1p,10p cbco=0.1p,1p,10p "
               "ccso=0.1p,1p,10p tf=1p,100p,10n qtf=0,0.5,2@tf=100p xtf=0.1,1,10@tf=100p vtf=0.5,2,20@tf=100p;xtf=1 "
               "itf=1e-4,1e-2,1@tf=100p;xtf=1 tr=1n,10n,1u td=1p,20p,200p@tf=100p"),
        ("ac", "rth=0,100,1000@cth=1n cth=1p,1n,1u@rth=100 i:area=0.1,2,10@cje=1p;cjc=1p;tf=100p i:m=0.5,2,7@cje=1p;tf=100p"),
        ("temp", "ea=0.8,1.12,1.4 eaie=0.8,1.12,1.4 eaic=0.8,1.12,1.4 eais=0.8,1.12,1.4@isp=1e-15 "
                 "eane=0.8,1.12,1.4@iben=1e-14 eanc=0.8,1.12,1.4@ibcn=1e-14 eans=0.8,1.12,1.4@isp=1e-15;ibcnp=1e-14 "
                 "eap=0.8,1.12,1.4@isp=1e-15 xis=0,3,6 xii=0,3,6 xin=0,3,6@iben=1e-14 xisr=0,1,3"),
        ("temp", "xikf=-1,0,2@ikf=1e-3 xrbi=-1,0,2 xrbx=-1,0,2 xrci=-1,0,2 xrcx=-1,0,2 xre=-1,0,2 "
                 "xrs=-1,0,2@isp=1e-15 xrbp=-1,0,2@isp=1e-15 xvo=-1,0,2@rci=50;gamm=1e-11;vo=2 tavc=-1e-3,0,1e-3@avc1=2;avc2=30 "
                 "tnf=-1e-3,0,1e-3 tnom=-20,27,100"),
        ("temp", "tref=0,50,90 vers=0.8,1.2,1.5 vref=0.5,1,2 tnbbe=-1e-3,0,1e-3@vbbe=3;ibbe=1e-6 "
                 "tvbbe1=-1e-3,0,1e-3@vbbe=3;ibbe=1e-6 tvbbe2=-1e-5,0,1e-5@vbbe=3;ibbe=1e-6 dtemp=-10,10,40 "
                 "rth=10,300,3000 i:temp=-40,60,150"),
        ("tran", "tf=0.1n,1n,10n tr=1n,10n,100n cje=0.5p,2p,10p cjc=0.5p,2p,10p qtf=0,0.5,2@tf=1n "
                 "td=0.1n,0.5n,2n@tf=1n rth=10,300,3000@cth=1n"),
        ("noise", "kfn=1e-16,1e-14,1e-12 afn=0.5,1,2@kfn=1e-14 bfn=0.5,1,2@kfn=1e-14"),
    ],
    "BJT VBIC (level 9)",
)

MEXTRAM = Family(
    "mextram", "NPN", "level=504", BJT_B,
    [
        ("dc", "is=1e-18,2.2e-17,1e-15 bf=50,215,1000 ibf=1e-16,2.7e-15,1e-13 vef=10,44,200 ver=1,2.5,10 "
               "ik=1e-3,0.1,1 rcc=1,12,100 rbv=5,18,100 re=1,5,20 exmod=0,1,2 exphi=0,1,1 exavl=0,1,1"),
        ("ac", "cje=1e-14,7.3e-14,1e-12 cjc=1e-14,7.8e-14,1e-12 taue=1e-13,2e-12,1e-11 taub=1e-12,4.2e-12,2e-11"),
        ("temp", "tref=0,27,80 dta=-10,0,20 vgb=1,1.17,1.3"),
    ],
    "BJT Mextram (level 504)",
)

FET3 = lambda elem, dc, temp, ac_vg, ac_vdd, tr_vg: {
    "dc": {"src": ["Vd d 0 0", "Vg g 0 0"], "inst": elem + "{X} d g 0 {M}{I}", "ana": [dc]},
    "temp": {"src": ["Vd d 0 5", "Vg g 0 0"], "inst": elem + "{X} d g 0 {M}{I}",
             "ana": [temp, ".step temp list -40 27 125"]},
    "ac": {"src": [f"Vdd vdd 0 {ac_vdd}", f"Vg g 0 {ac_vg} AC 1"],
           "inst": elem + "{X} d{X} g 0 {M}{I}\nR{X} vdd d{X} 1k", "ana": [".ac dec 3 1k 10G"]},
    "tran": {"edge": "d", "src": [f"Vdd vdd 0 {ac_vdd}", f"Vg g 0 PULSE({tr_vg[0]} {tr_vg[1]} 50n 2n 2n 200n 500n)"],
             "inst": "Rg{X} g g{X} 100\n" + elem + "{X} d{X} g{X} 0 {M}{I}\nR{X} vdd d{X} 1k",
             "ana": [".tran 0 500n 0 0.5n"]},
    "noise": {"src": [f"Vdd vdd 0 {ac_vdd}", f"Vg g 0 {ac_vg}", "Rd vdd d 1k"],
              "inst": elem + "{X} d g 0 {M}{I}", "ana": [".noise V(d) Vg dec 5 1 100k"]},
}

JFET = Family(
    "jfet", "NJF", "vto=-2 beta=1e-3 rd=1 rs=1",
    FET3("J", ".dc Vd -1 9 2 Vg -3 0.5 0.5", ".dc Vg -3 0.5 0.25", "-1", "10", ("-3", "0")),
    [
        ("dc", "vto=-4,-1,0.5 vt0=-3,-1.5,-0.5 beta=1e-5,1e-3,1e-1 lambda=0,0.02,0.5 b=0.1,1,5 "
               "alpha=1e-5,1e-3,1e-1@vk=10 vk=2,10,50@alpha=1e-3 is=1e-16,1e-14,1e-10 n=0.8,1,2 "
               "isr=1e-14,1e-12,1e-9 nr=1,2,4@isr=1e-12 rd=0,10,1000 rs=0,10,1000"),
        ("dc", "nlev=1,2,3 gdsnoi=0.5,1,2 mfg=Acme,X,none i:area=0.1,2,10 i:m=0.5,2,7 i:off= "
               "i:ic-vds=1,2,3 i:ic-vgs=-1,-0.5,0"),
        ("ac", "cgs=0.1p,2p,20p cgd=0.1p,2p,20p pb=0.3,1,2@cgs=2p;cgd=2p m=0.2,0.5,0.8@cgs=2p;cgd=2p "
               "mj=0.2,0.4,0.6@cgs=2p;cgd=2p fc=0.1,0.5,0.95@cgs=2p;cgd=2p "
               "i:area=0.1,2,10@cgs=2p;cgd=2p i:temp=-40,60,150@cgs=2p"),
        ("temp", "betatce=-1,-0.5,0.5 vtotc=-5e-3,-2e-3,2e-3 xti=0,3,6@is=1e-12 tnom=-20,27,100 "
                 "t_measured=0,50,90 tref=-10,40,80 t_abs=-20,50,100 t_rel_gobal=-10,10,50 "
                 "t_rel_local=-10,10,50 i:temp=-40,60,150"),
        ("tran", "beta=1e-4,1e-3,1e-2"),
        ("noise", "kf=1e-16,1e-14,1e-12@af=1 af=0.5,1,2@kf=1e-14 nlev=1,2,3@kf=1e-14 gdsnoi=0.5,1,2@nlev=3"),
    ],
    "JFET NJF",
)

MESFET = Family(
    "mesfet", "NMF", "vto=-2 beta=2.5e-3 rd=1 rs=1",
    FET3("Z", ".dc Vd -1.25 6 0.5 Vg -3 0.5 0.5", ".dc Vg -3 0.5 0.25", "-1", "5", ("-3", "0")),
    [
        ("dc", "vto=-4,-1,0.5 vt0=-3,-1.5,-0.5 beta=1e-4,2.5e-3,1e-1 b=0,0.3,3 alpha=0.5,2,10 "
               "lambda=0,0.05,0.5 rd=0,10,1000 rs=0,10,1000 is=1e-16,1e-14,1e-10"),
        ("dc", "i:area=0.1,2,10 i:m=0.5,2,7 i:off= i:icvds=1,2,3 i:icvgs=-1,-0.5,0"),
        ("ac", "cgs=0.1p,2p,20p cgd=0.1p,2p,20p pb=0.3,1,2@cgs=2p;cgd=2p fc=0.1,0.5,0.95@cgs=2p;cgd=2p "
               "i:area=0.1,2,10@cgs=2p;cgd=2p"),
        ("tran", "cgs=0.5p,5p,50p beta=1e-4,1e-3,1e-2"),
        ("noise", "kf=1e-16,1e-14,1e-12@af=1 af=0.5,1,2@kf=1e-14"),
    ],
    "MESFET NMF (Statz)",
)

MOS_B = {
    "dc": {"src": ["Vd d 0 0", "Vg g 0 0", "Vb b 0 -1"], "inst": "M{X} d g 0 b {M} L=2u W=20u{I}",
           "ana": [".dc Vd 0 5 1 Vg 0 5 1"]},
    "temp": {"src": ["Vd d 0 3", "Vg g 0 0", "Vb b 0 -1"], "inst": "M{X} d g 0 b {M} L=2u W=20u{I}",
             "ana": [".dc Vg 0 5 0.25", ".step temp list -40 27 125"]},
    "ac": {"src": ["Vdd vdd 0 5", "Vg g 0 2 AC 1", "Vb b 0 -1"],
           "inst": "M{X} d{X} g 0 b {M} L=2u W=20u AD=40p AS=40p PD=24u PS=24u{I}\nR{X} vdd d{X} 10k",
           "ana": [".ac dec 3 1k 10G"]},
    "tran": {"edge": "d", "src": ["Vdd vdd 0 5", "Vg g 0 PULSE(0 5 50n 2n 2n 200n 500n)", "Vb b 0 0"],
             "inst": "Rg{X} g g{X} 1k\nM{X} d{X} g{X} 0 b {M} L=2u W=20u AD=40p AS=40p PD=24u PS=24u{I}\nR{X} vdd d{X} 10k",
             "ana": [".tran 0 500n 0 0.5n"]},
    "noise": {"src": ["Vdd vdd 0 5", "Vg g 0 2", "Vb b 0 0", "Rd vdd d 10k"],
              "inst": "M{X} d g 0 b {M} L=2u W=20u{I}", "ana": [".noise V(d) Vg dec 5 1 100k"]},
}

MOS_COMMON_DC = ("ld=0,0.2u,0.5u rd=0,10,1000 rs=0,10,1000 rsh=0,10,100#nrd=2;nrs=2 is=1e-16,1e-14,1e-10 "
                 "js=1e-6,1e-4,1e-2#ad=40p;as=40p n=1,1.5,2@is=1e-12 lmin=0,1u,1u lmax=1,1,1 wmin=0,1u,1u wmax=1,1,1 "
                 "rb=0,10,1000 rg=0,10,1000 rds=1e3,1e6,1e9")
MOS_INST = ("i:l=0.5u,2u,20u i:w=1u,20u,200u i:m=0.5,2,7 i:off= i:nrd=0,1,10@rsh=10 i:nrs=0,1,10@rsh=10 "
            "i:ad=0,40p,400p@js=1e-4 i:as=0,40p,400p@js=1e-4 i:pd=0,24u,240u@jssw=1e-9 i:ps=0,24u,240u@jssw=1e-9 "
            "i:icvds=1,2,3 i:icvgs=1,2,3 i:icvbs=-1,0,0.2")
MOS_RATING = "vds=10,30,100 ron=0.1,1,10 qg=1n,10n,100n mfg=Acme,X,none ad=0,10p,100p as=0,10p,100p pd=0,10u,100u ps=0,10u,100u nrd=0,1,5 nrs=0,1,5 nrb=0,1,5 nrg=0,1,5"
MOS_AC = ("cgso=1e-10,1e-9,1e-8 cgdo=1e-10,1e-9,1e-8 cgbo=1e-10,1e-9,1e-8 cbd=0.1p,1p,10p cbs=0.1p,1p,10p "
          "cj=1e-5,2e-4,2e-3 mj=0.2,0.5,0.8@cj=2e-4 cjsw=1e-11,1e-10,1e-9 mjsw=0.2,0.33,0.8@cjsw=1e-10 "
          "pb=0.4,0.8,1.2@cj=2e-4 fc=0.1,0.5,0.95@cj=2e-4 tox=5n,20n,100n tt=1n,10n,100n")
MOS_TEMP = "tnom=-20,27,100 t_measured=0,50,90 tref=-10,40,80 t_abs=-20,50,100 t_rel_gobal=-10,10,50 t_rel_local=-10,10,50 i:temp=-40,60,150"
MOS_NOISE = "kf=1e-28,1e-25,1e-22@af=1 af=0.5,1,2@kf=1e-25 nlev=0,1,3@kf=1e-25 gdsnoi=0.5,1,2@nlev=3;kf=1e-25"

MOS1 = Family(
    "mos1", "NMOS", "level=1 kp=50u vto=0.7", MOS_B,
    [
        ("dc", "vto=-0.5,0.7,2 vt0=0,0.5,1.5 kp=5u,50u,500u gamma=0,0.5,2 phi=0.3,0.6,1@gamma=0.5 "
               "lambda=0,0.05,0.3 u0=100,600,1500@nsub=1e16;tox=20n;kp= uo=100,600,1500@nsub=1e16;tox=20n nsub=1e14,1e16,1e18@tox=20n "
               "nss=0,1e10,1e12@nsub=1e16;tox=20n tpg=-1,0,1@nsub=1e16;tox=20n k1=0,0.25,1"),
        ("dc", MOS_COMMON_DC),
        ("dc", "wd=0,0.5u,2u level=1,1,1 jssw=1e-11,1e-9,1e-7#pd=24u;ps=24u " + MOS_RATING),
        ("dc", MOS_INST),
        ("ac", MOS_AC),
        ("temp", MOS_TEMP + " vto=0.3,0.7,1.2 kp=10u,50u,200u"),
        ("tran", "cgso=1e-9,1e-8,1e-7 cgdo=1e-9,1e-8,1e-7 tox=10n,30n,100n cbd=1p,10p,100p"),
        ("noise", MOS_NOISE),
    ],
    "MOSFET level 1",
)

MOS2 = Family(
    "mos2", "NMOS", "level=2 kp=50u vto=0.7 tox=50n", MOS_B,
    [
        ("dc", "vto=-0.5,0.7,2 vt0=0,0.5,1.5 kp=5u,50u,500u gamma=0,0.5,2 phi=0.3,0.6,1@gamma=0.5 "
               "lambda=0,0.05,0.3 u0=100,600,1500 uo=100,600,1500 nsub=1e14,1e16,1e18 nss=0,1e10,1e12@nsub=1e16 "
               "tpg=-1,0,1@nsub=1e16 tox=10n,50n,200n"),
        ("dc", "delta=0,1,5 nfs=1e10,1e11,1e12 neff=0.5,1,5@vmax=1e6 ucrit=1e3,1e4,1e5@uexp=0.2 "
               "uexp=0.05,0.2,0.5 utra=0,0.3,0.5@uexp=0.2 vmax=1e6,3e6,1e7 xj=0.1u,0.5u,1u@nsub=1e16 "
               "dw=0,0.5u,2u k1=0,0.25,1 xqc=0,0.4,1"),
        ("dc", MOS_COMMON_DC),
        ("dc", "jssw=1e-11,1e-9,1e-7#pd=24u;ps=24u pbsw=0.4,0.8,1.2 " + MOS_RATING),
        ("dc", MOS_INST),
        ("ac", MOS_AC + " xqc=0,0.4,1"),
        ("temp", MOS_TEMP + " vto=0.3,0.7,1.2 kp=10u,50u,200u"),
        ("tran", "cgso=1e-9,1e-8,1e-7 cgdo=1e-9,1e-8,1e-7 tox=10n,30n,100n xqc=0,0.4,1"),
        ("noise", MOS_NOISE),
    ],
    "MOSFET level 2",
)

MOS3 = Family(
    "mos3", "NMOS", "level=3 kp=50u vto=0.7 tox=50n", MOS_B,
    [
        ("dc", "vto=-0.5,0.7,2 vt0=0,0.5,1.5 kp=5u,50u,500u gamma=0,0.5,2 phi=0.3,0.6,1@gamma=0.5 "
               "u0=100,600,1500 uo=100,600,1500 nsub=1e14,1e16,1e18 nss=0,1e10,1e12@nsub=1e16 "
               "tpg=-1,0,1@nsub=1e16 tox=10n,50n,200n delta=0,1,5"),
        ("dc", "eta=0,0.5,2 theta=0,0.1,0.5 kappa=0.05,0.2,2 vmax=1e4,5e4,1e6 nfs=1e10,1e11,1e12 "
               "xj=0.1u,0.5u,1u@nsub=1e16 xd=10n,100n,1u alpha=0,1,5 input_delta=0,0.5,1 k1=0,0.25,1 xqc=0,0.4,1 wd=0,0.5u,2u"),
        ("dc", MOS_COMMON_DC),
        ("dc", "jssw=1e-11,1e-9,1e-7#pd=24u;ps=24u " + MOS_RATING),
        ("dc", MOS_INST),
        ("ac", MOS_AC.replace("cgso=", "cgso=").replace("tt=", "tt=") + " xqc=0,0.4,1"),
        ("temp", MOS_TEMP + " vto=0.3,0.7,1.2 kp=10u,50u,200u"),
        ("tran", "cgso=1e-9,1e-8,1e-7 cgdo=1e-9,1e-8,1e-7 tox=10n,30n,100n theta=0,0.1,0.5"),
        ("noise", MOS_NOISE),
    ],
    "MOSFET level 3",
)

MOS6 = Family(
    "mos6", "NMOS", "level=6 kc=5e-5 vto=0.7", MOS_B,
    [
        ("dc", "vto=-0.5,0.7,2 vt0=0,0.5,1.5 kc=5e-6,5e-5,5e-4 nc=0.8,1,1.5 kv=0.5,2,6 nv=0.2,0.5,1.5 "
               "nvth=0.2,0.5,1.5 gamma=0,0.5,2 gamma1=0,0.2,1 sigma=0,0.05,0.2 phi=0.3,0.6,1@gamma=0.5"),
        ("dc", "lambda=0,0.05,0.3 lambda0=0,0.05,0.3 lambda1=0,0.05,0.2 u0=100,600,1500 uo=100,600,1500 "
               "nsub=1e14,1e16,1e18@tox=20n nss=0,1e10,1e12@nsub=1e16;tox=20n tpg=-1,0,1@nsub=1e16;tox=20n "
               "tox=10n,50n,200n ld=0,0.2u,0.5u rd=0,10,1000 rs=0,10,1000"),
        ("dc", "rsh=0,10,100#nrd=2;nrs=2 is=1e-16,1e-14,1e-10 js=1e-6,1e-4,1e-2#ad=40p;as=40p lmin=0,1u,1u lmax=1,1,1 "
               "wmin=0,1u,1u wmax=1,1,1 vds=10,30,100 ron=0.1,1,10 qg=1n,10n,100n mfg=Acme,X,none ps=0,10u,100u"),
        ("dc", "i:l=0.5u,2u,20u i:w=1u,20u,200u i:off= i:nrd=0,1,10@rsh=10 i:nrs=0,1,10@rsh=10 "
               "i:ad=0,40p,400p@js=1e-4 i:as=0,40p,400p@js=1e-4 i:icvds=1,2,3 i:icvgs=1,2,3 i:icvbs=-1,0,0.2"),
        ("ac", MOS_AC.replace(" tt=1n,10n,100n", "")),
        ("temp", MOS_TEMP + " vto=0.3,0.7,1.2 kc=1e-5,5e-5,2e-4"),
        ("tran", "cgso=1e-9,1e-8,1e-7 cgdo=1e-9,1e-8,1e-7 tox=10n,30n,100n"),
    ],
    "MOSFET level 6",
)

BSIM_BENCH = {
    "dc": {"src": ["Vd d 0 0", "Vg g 0 0", "Vb b 0 -0.5"], "inst": "M{X} d g 0 b {M} L=0.5u W=5u{I}",
           "ana": [".dc Vd 0 3 0.5 Vg 0 3 0.75"]},
    "temp": {"src": ["Vd d 0 2", "Vg g 0 0", "Vb b 0 0"], "inst": "M{X} d g 0 b {M} L=0.5u W=5u{I}",
             "ana": [".dc Vg 0 3 0.2", ".step temp list -40 27 125"]},
    "ac": {"src": ["Vdd vdd 0 3", "Vg g 0 1.2 AC 1", "Vb b 0 -0.5"],
           "inst": "M{X} d{X} g 0 b {M} L=0.5u W=5u AD=5p AS=5p PD=12u PS=12u{I}\nR{X} vdd d{X} 5k",
           "ana": [".ac dec 3 1k 10G"]},
    "tran": {"edge": "d", "src": ["Vdd vdd 0 3", "Vg g 0 PULSE(0 3 20n 1n 1n 100n 250n)", "Vb b 0 0"],
             "inst": "Rg{X} g g{X} 1k\nM{X} d{X} g{X} 0 b {M} L=0.5u W=5u AD=5p AS=5p PD=12u PS=12u{I}\nR{X} vdd d{X} 5k\nC{X} d{X} 0 50f",
             "ana": [".tran 0 250n 0 0.25n"]},
    "noise": {"src": ["Vdd vdd 0 3", "Vg g 0 1.2", "Vb b 0 0", "Rd vdd d 5k"],
              "inst": "M{X} d g 0 b {M} L=0.5u W=5u{I}", "ana": [".noise V(d) Vg dec 5 1 100k"]},
}

BSIM3_BASE = ("level=8 tox=9n xj=0.2u nch=2.2e17 vth0=0.55 k1=0.6 k2=-0.02 u0=420 ua=1.8e-9 ub=1.2e-18 "
              "uc=3e-11 vsat=9e4 rdsw=600 voff=-0.09 nfactor=1.2 eta0=0.06 pclm=1.4 pdiblc1=0.3 pdiblc2=0.005 "
              "cgdo=2e-10 cgso=2e-10 cj=9e-4 cjsw=2.5e-10")

BSIM3 = Family(
    "bsim3", "NMOS", BSIM3_BASE, BSIM_BENCH,
    [
        ("dc", "vth0=0.2,0.55,0.9 vtho=0.3,0.5,0.7 k1=0.3,0.6,1 k2=-0.1,-0.02,0.05 k3=0,40,120 k3b=-5,0,5 "
               "w0=1e-7,2.5e-6,1e-5 nlx=0,1.7e-7,5e-7 dvt0=0,2.2,6 dvt1=0.2,0.53,1 dvt2=-0.1,-0.032,0"),
        ("dc", "dvt0w=0,0.5,3 dvt1w=1e6,5.3e6,1e7@dvt0w=0.5 dvt2w=-0.1,-0.032,0@dvt0w=0.5 u0=100,420,800 "
               "ua=0,1.8e-9,5e-9 ub=0,1.2e-18,5e-18 uc=-1e-10,3e-11,1e-10 vsat=4e4,9e4,2e5 a0=0.5,1,2 "
               "ags=0,0.2,1 a1=0,0.01,0.1 a2=0.5,0.8,1@a1=0.01"),
        ("dc", "b0=0,1e-7,1e-6 b1=0,1e-7,1e-6 keta=-0.1,-0.047,0 rdsw=0,600,3000 prwg=0,0.05,0.5 prwb=-0.2,0,0.2 "
               "wr=0.5,1,1.5 voff=-0.2,-0.09,0 nfactor=0.5,1.2,3 cit=0,1e-4,1e-3 cdsc=0,2.4e-4,1e-3 cdscb=-1e-4,0,1e-4"),
        ("dc", "cdscd=0,1e-4,1e-3 eta0=0,0.06,0.3 etab=-0.2,-0.07,0 dsub=0.1,0.56,1.5 pclm=0.5,1.4,4 "
               "pdiblc1=0,0.3,1 pdiblc2=0,0.005,0.05 pdiblcb=-0.1,0,0.1 drout=0.1,0.56,1.5 pscbe1=1e8,4.24e8,1e9 "
               "pscbe2=1e-7,1e-5,1e-4 pvag=0,0.2,2"),
        ("dc", "delta=0.001,0.01,0.05 alpha0=0,1e-6,1e-5 alpha1=0,0.1,1@alpha0=1e-6 beta0=10,30,50@alpha0=1e-6 "
               "lint=0,2e-8,1e-7 wint=0,3e-8,1e-7 ll=0,1e-15,1e-14 lw=0,1e-15,1e-14 lwl=0,1e-21,1e-20 "
               "lln=0.5,1,2@ll=1e-20 lwn=0.5,1,2@lw=1e-20 wl=0,1e-15,1e-14"),
        ("dc", "ww=0,1e-15,1e-14 wwl=0,1e-21,1e-20 wln=0.5,1,2@wl=1e-20 wwn=0.5,1,2@ww=1e-20 dwg=-1e-8,0,1e-8 "
               "dwb=-1e-8,0,1e-8 xj=0.05u,0.2u,0.5u nch=5e16,2.2e17,1e18 npeak=1e17,2e17,5e17 nsub=1e16,6e16,3e17 "
               "ngate=0,1e20,1e21 tox=4n,9n,20n"),
        ("dc", "gamma1=0.3,0.5,1@k1=;k2= gamma2=0.2,0.4,0.8@k1=;k2= vbx=-2,-1,-0.5 vbm=-5,-3,-1 vfb=-1.2,-0.9,-0.6 "
               "xt=5e-8,1.55e-7,5e-7 em=1e7,4.1e7,1e8 elm=1,5,10 mobmod=1,2,3 binunit=0,1,2 version=3.1,3.2,3.3 "
               "toxm=5n,9n,15n"),
        ("dc", "rsh=0,10,100#nrd=2;nrs=2 rd=0,10,100 rs=0,10,100 js=1e-6,1e-4,1e-2 jssw=1e-12,1e-10,1e-8 "
               "jsw=1e-12,1e-10,1e-8 n=0.8,1,2@js=1e-4 nj=0.8,1,2@js=1e-4 ijth=0.01,0.1,1 hdif=0,1u,5u acm=0,1,2 "
               "calcacm=0,1,1"),
        ("dc", "lvth0=-1e-8,0,1e-8 wvth0=-1e-8,0,1e-8 pvth0=-1e-15,0,1e-15 lu0=-1e-5,0,1e-5 wu0=-1e-5,0,1e-5 "
               "lk1=-1e-8,0,1e-8 wk1=-1e-8,0,1e-8 lrdsw=-1e-4,0,1e-4 lvsat=-1e-2,0,1e-2 lpclm=-1e-7,0,1e-7 "
               "lmin=1e-7,1e-7,1e-7 lmax=1e-3,1e-3,1e-3"),
        ("dc", "i:l=0.2u,0.5u,5u i:w=1u,5u,50u i:m=0.5,2,7 i:nrd=0,1,10@rsh=10 i:nrs=0,1,10@rsh=10 i:off= "
               "i:ad=0,5p,50p@js=1e-4 i:as=0,5p,50p@js=1e-4 i:pd=0,12u,120u@jssw=1e-9 i:ps=0,12u,120u@jssw=1e-9 "
               "i:nqsmod=0,1,1 i:acnqsmod=0,1,1"),
        ("ac", "capmod=0,1,2 cgso=1e-11,2e-10,1e-9 cgdo=1e-11,2e-10,1e-9 cgbo=0,1e-11,1e-9 cgsl=0,1e-11,1e-10 "
               "cgdl=0,1e-11,1e-10 ckappa=0.2,0.6,2@cgsl=1e-10;cgdl=1e-10 cf=0,1e-11,1e-10 clc=1e-8,1e-7,1e-6 "
               "cle=0.1,0.6,1.5 dlc=0,2e-8,1e-7 dwc=0,2e-8,1e-7"),
        ("ac", "cj=1e-4,9e-4,5e-3 cjsw=1e-11,2.5e-10,1e-9 cjswg=1e-11,2.5e-10,1e-9 mj=0.2,0.5,0.8 mjsw=0.1,0.33,0.6 "
               "mjswg=0.1,0.33,0.6 pb=0.5,1,1.5 pbsw=0.5,1,1.5 php=0.5,1,1.5 pbswg=0.5,1,1.5 xpart=0,0.5,1 "
               "vfbcv=-1.5,-1,-0.5@capmod=1"),
        ("ac", "noff=0.5,1,2 voffcv=-0.1,0,0.1 acde=0.4,1,1.6 moin=5,15,50 tt=1n,10n,100n acnqsmod=0,1,1 "
               "nqsmod=0,1,1 cgson12a=0,1,1 dtoxcv=0,1e-10,1e-9 elm=1,5,10@nqsmod=1 i:m=0.5,2,7 i:l=0.2u,0.5u,5u"),
        ("temp", "tnom=0,27,80 tref=-10,40,80 t_measured=0,50,90 kt1=-0.3,-0.11,0 kt1l=-1e-8,0,1e-8 kt2=-0.05,0.022,0.1 "
                 "ute=-2.5,-1.5,-0.5 ua1=0,4.31e-9,1e-8 ub1=-1e-17,-7.61e-18,0 uc1=-1e-10,-5.6e-11,0 at=1e4,3.3e4,1e5 prt=0,100,1000"),
        ("temp", "xti=0,3,6@js=1e-4 tcj=0,1e-3,5e-3 tcjsw=0,1e-3,5e-3 tcjswg=0,1e-3,5e-3 tpb=0,1e-3,5e-3 "
                 "tpbsw=0,1e-3,5e-3 tpbswg=0,1e-3,5e-3 tlev=0,1,2 tlevc=0,1,2 cta=0,1e-3,5e-3 ctp=0,1e-3,5e-3"),
        ("tran", "capmod=0,2,3 xpart=0,0.5,1 cgso=1e-10,5e-10,2e-9 nqsmod=0,1,1 cj=1e-4,9e-4,5e-3"),
        ("noise", "kf=1e-28,1e-25,1e-22@af=1 af=0.5,1,2@kf=1e-25 ef=0.5,1,1.5@kf=1e-25 noimod=1,2,3 "
                  "noia=1e19,1e20,1e21@noimod=2 noib=1e4,5e4,1e5@noimod=2 noic=-1e-12,-1.4e-12,0@noimod=2 em=1e7,4.1e7,1e8@noimod=2 "
                  "gdsnoi=0.5,1,2 nlev=0,1,3@kf=1e-25"),
    ],
    "MOSFET BSIM3v3 (level 8)",
    chunk=12,
)

BSIM4_BASE = ("level=14 toxe=3n toxp=2.5n toxm=3n epsrox=3.9 ndep=2e17 vth0=0.4 k1=0.5 k2=0 u0=0.04 ua=1e-9 "
              "ub=1e-19 vsat=1e5 rdsw=150 voff=-0.1 nfactor=1.2 eta0=0.05 pclm=1.3 cgso=2e-10 cgdo=2e-10")

BSIM4 = Family(
    "bsim4", "NMOS", BSIM4_BASE, BSIM_BENCH,
    [
        ("dc", "vth0=0.2,0.4,0.7 vtho=0.25,0.4,0.6 k1=0.2,0.5,1 k2=-0.05,0,0.05 k3=0,80,200 k3b=-5,0,5 "
               "w0=1e-7,2.5e-6,1e-5 lpe0=0,1.74e-7,5e-7 lpeb=-1e-7,0,1e-7 dvt0=0,2.2,6 dvt1=0.2,0.53,1 dvt2=-0.1,-0.032,0"),
        ("dc", "dvt0w=0,0.5,3 dvt1w=1e6,5.3e6,1e7@dvt0w=0.5 dvt2w=-0.1,-0.032,0@dvt0w=0.5 dvtp0=0,1e-7,1e-6 "
               "dvtp1=0,0.5,2@dvtp0=1e-7 u0=0.01,0.04,0.08 ua=0,1e-9,5e-9 ub=0,1e-19,5e-19 uc=-1e-10,0,1e-10 "
               "ud=0,1e14,1e15 up=0,1e-3,1e-2 lp=1e-8,1e-7,1e-6@up=1e-3"),
        ("dc", "eu=0.5,1.67,2.5@mobmod=1 mobmod=0,1,2 vsat=4e4,1e5,2e5 a0=0.5,1,2 ags=0,0.2,1 a1=0,0.01,0.1 "
               "a2=0.5,0.8,1@a1=0.01 b0=0,1e-7,1e-6 b1=0,1e-7,1e-6 keta=-0.1,-0.047,0 rdsw=0,150,1000 rdswmin=0,10,100@rdsw=150"),
        ("dc", "rdsmod=0,1,1 rsw=10,100,500@rdsmod=1 rdw=10,100,500@rdsmod=1 rswmin=0,10,50@rdsmod=1 rdwmin=0,10,50@rdsmod=1 "
               "prwg=0,1,5 prwb=-0.2,0,0.2 wr=0.5,1,1.5 voff=-0.2,-0.1,0 voffl=0,1e-9,1e-8 minv=-1,0,1 nfactor=0.5,1.2,3"),
        ("dc", "cit=0,1e-4,1e-3 cdsc=0,2.4e-4,1e-3 cdscb=-1e-4,0,1e-4 cdscd=0,1e-4,1e-3 eta0=0,0.05,0.3 "
               "etab=-0.2,-0.07,0 dsub=0.1,0.56,1.5 pclm=0.5,1.3,4 pdiblc1=0,0.39,1 pdiblc2=0,0.0086,0.05 "
               "pdiblcb=-0.1,0,0.1 drout=0.1,0.56,1.5"),
        ("dc", "pscbe1=1e8,4.24e8,1e9 pscbe2=1e-7,1e-5,1e-4 pvag=0,0.2,2 delta=0.001,0.01,0.05 fprout=0,0.2,2 "
               "pdits=0,0.1,1 pditsd=0,0.1,1@pdits=0.1 pditsl=0,1e5,1e6@pdits=0.1 lambda=0,0.1,1 vtl=1e5,2e5,1e6 "
               "lc=1e-9,5e-9,5e-8@vtl=2e5 xn=1,3,6@vtl=2e5"),
        ("dc", "alpha0=0,1e-6,1e-5 alpha1=0,0.1,1@alpha0=1e-6 beta0=10,30,50@alpha0=1e-6 agidl=0,1e-9,1e-7 "
               "bgidl=1e9,2.3e9,5e9@agidl=1e-8 cgidl=0.1,0.5,2@agidl=1e-8 egidl=0.2,0.8,1.5@agidl=1e-8 "
               "agisl=0,1e-9,1e-7 bgisl=1e9,2.3e9,5e9@agisl=1e-8 cgisl=0.1,0.5,2@agisl=1e-8 egisl=0.2,0.8,1.5@agisl=1e-8 "
               "igcmod=0,1,1"),
        ("dc", "aigc=0.01,0.0136,0.02@igcmod=1 bigc=0.001,0.00171,0.003@igcmod=1 cigc=0.05,0.075,0.1@igcmod=1 "
               "nigc=0.5,1,2@igcmod=1 pigcd=0.5,1,2@igcmod=1 poxedge=0.5,1,2@igcmod=1 aigsd=0.01,0.0136,0.02@igcmod=1 "
               "dlcig=0,1e-8,1e-7@igcmod=1 igbmod=0,1,1 aigbacc=0.01,0.0136,0.02@igbmod=1 aigbinv=0.005,0.0111,0.02@igbmod=1 "
               "nigbinv=1,3,5@igbmod=1"),
        ("dc", "toxe=1.5n,3n,6n toxp=1.5n,2.5n,5n toxm=2n,3n,5n dtox=0,0.5n,1n epsrox=3,3.9,20 ndep=5e16,2e17,1e18 "
               "nsd=1e19,1e20,1e21 ngate=0,1e20,1e21 nsub=1e16,6e16,3e17 phin=-0.1,0,0.1 xj=0.05u,0.15u,0.5u "
               "gamma1=0.2,0.5,1@k1=;k2="),
        ("dc", "lint=0,2e-8,1e-7 wint=0,2e-8,1e-7 ll=0,1e-15,1e-14 lw=0,1e-15,1e-14 wl=0,1e-15,1e-14 "
               "ww=0,1e-15,1e-14 xl=-1e-8,0,1e-8 xw=-1e-8,0,1e-8 dwg=-1e-8,0,1e-8 dwb=-1e-8,0,1e-8 "
               "k2we=0,1e-3,1e-2 kvth0we=0,1e-3,1e-2@sca=10"),
        ("dc", "mtrlmod=0,1,1 eot=1n,1.5n,3n@mtrlmod=1 vddeot=1,1.5,3@mtrlmod=1 tempmod=0,1,2 geomod=0,1,2 "
               "rgatemod=0,1,2 rbodymod=0,1,1 diomod=0,1,2 version=4.5,4.7,4.8 binunit=0,1,2 "
               "lvth0=-1e-8,0,1e-8 wvth0=-1e-8,0,1e-8"),
        ("dc", "rsh=0,10,100#nrd=2;nrs=2 jss=1e-6,1e-4,1e-2 jsws=1e-12,1e-10,1e-8 jswgs=1e-12,1e-10,1e-8 "
               "njs=0.8,1,2@jss=1e-4 ijthsfwd=0.01,0.1,1 ijthsrev=0.01,0.1,1 bvs=2,10,20 xjbvs=0.5,1,2@bvs=3 "
               "jtss=0,1e-6,1e-4 njts=5,20,40@jtss=1e-6 vtss=1,10,30@jtss=1e-6"),
        ("dc", "i:l=0.1u,0.5u,5u i:w=1u,5u,50u i:m=0.5,2,7 i:nf=1,2,4 i:delvto=-0.1,0,0.1 i:sa=0.5u,1u,5u "
               "i:sb=0.5u,1u,5u i:sca=0,10,100 i:min=0,1,1 i:nrd=0,1,10@rsh=10 i:nrs=0,1,10@rsh=10 i:off="),
        ("dc", "saref=0.5u,1u,5u@ku0=1e-8 sbref=0.5u,1u,5u@ku0=1e-8 ku0=0,1e-8,1e-7 kvsat=-0.5,0,0.5@ku0=1e-8 "
               "kvth0=0,1e-8,1e-7 stk2=0,1e-3,1e-2@kvth0=1e-8 steta0=0,1e-3,1e-2@kvth0=1e-8 lku0=0,1e-6,1e-5@ku0=1e-8 "
               "wpemod=0,1,1 scref=0.5u,1u,5u@wpemod=1;kvth0we=1e-3 ku0we=0,1e-3,1e-2@wpemod=1 i:sc=0.5u,1u,5u@wpemod=1;kvth0we=1e-3"),
        ("ac", "capmod=0,1,2 cgso=1e-11,2e-10,1e-9 cgdo=1e-11,2e-10,1e-9 cgbo=0,1e-11,1e-9 cgsl=0,1e-11,1e-10 "
               "cgdl=0,1e-11,1e-10 ckappas=0.2,0.6,2@cgsl=1e-10 ckappad=0.2,0.6,2@cgdl=1e-10 cf=0,1e-11,1e-10 "
               "clc=1e-8,1e-7,1e-6 cle=0.1,0.6,1.5 dlc=0,2e-8,1e-7"),
        ("ac", "dwc=0,2e-8,1e-7 cjs=1e-4,5e-4,5e-3 cjd=1e-4,5e-4,5e-3 cjsws=1e-11,5e-10,1e-9 cjswgs=1e-11,5e-10,1e-9 "
               "mjs=0.2,0.5,0.8 mjsws=0.1,0.33,0.6 pbs=0.5,1,1.5 pbsws=0.5,1,1.5 pbswgs=0.5,1,1.5 xpart=0,0.5,1 "
               "vfbcv=-1.5,-1,-0.5@capmod=1"),
        ("ac", "noff=0.5,1,2 voffcv=-0.1,0,0.1 acde=0.4,1,1.6 moin=5,15,50 cvchargemod=0,1,1 minvcv=-1,0,1@cvchargemod=1 "
               "voffcvl=0,1e-9,1e-8 dmcg=0,1e-7,1e-6 dmci=0,1e-7,1e-6 dmdg=0,1e-7,1e-6 xgw=0,1e-7,1e-6@rgatemod=1 "
               "rshg=0.01,0.1,10@rgatemod=1"),
        ("ac", "rgatemod=0,1,2 xrcrg1=1,12,30@rgatemod=2 xrcrg2=0.5,1,5@rgatemod=2 ngcon=1,2,2@rgatemod=1 "
               "rbodymod=0,1,1 rbpb=5,50,500@rbodymod=1 rbpd=5,50,500@rbodymod=1 rbps=5,50,500@rbodymod=1 "
               "rbdb=5,50,500@rbodymod=1 rbsb=5,50,500@rbodymod=1 trnqsmod=0,1,1 acnqsmod=0,1,1"),
        ("ac", "i:rgatemod=0,1,2 i:rbodymod=0,1,1 i:nf=1,2,4 i:geomod=0,1,2 i:rgeomod=0,1,1 i:trnqsmod=0,1,1 "
               "i:acnqsmod=0,1,1 i:ngcon=1,2,2@rgatemod=1 i:xgw=0,1e-7,1e-6@rgatemod=1 i:rbdb=5,50,500@rbodymod=1 "
               "i:ad=0,5p,50p i:pd=0,12u,120u"),
        ("temp", "tnom=0,27,80 tref=-10,40,80 kt1=-0.3,-0.11,0 kt1l=-1e-8,0,1e-8 kt2=-0.05,0.022,0.1 ute=-2.5,-1.5,-0.5 "
                 "ua1=0,1e-9,1e-8 ub1=-1e-17,-1e-18,0 uc1=-1e-10,0,1e-10 ud1=0,1e14,1e15@ud=1e14 at=1e4,3.3e4,1e5 prt=0,100,1000"),
        ("temp", "tvoff=-1e-3,0,1e-3 tvfbsdoff=-1e-3,0,1e-3 tku0=0,1e-3,1e-2@ku0=1e-8 xtis=0,3,6@jss=1e-4 "
                 "tpb=0,1e-3,5e-3 tcj=0,1e-3,5e-3 tpbsw=0,1e-3,5e-3 tcjsw=0,1e-3,5e-3 tnjts=-1,0,1@jtss=1e-6 "
                 "xtss=0,0.02,0.1@jtss=1e-6"),
        ("tran", "capmod=0,1,2 xpart=0,0.5,1 cgso=1e-10,5e-10,2e-9 trnqsmod=0,1,1 rgatemod=0,1,3 cjs=1e-4,5e-4,5e-3"),
        ("noise", "kf=1e-28,1e-25,1e-22@af=1 af=0.5,1,2@kf=1e-25 ef=0.5,1,1.5@kf=1e-25 fnoimod=0,1,1 tnoimod=0,1,2 "
                  "noia=1e40,6.25e41,1e42@fnoimod=1 noib=1e22,3.125e26,1e27@fnoimod=1 noic=1e8,8.75e9,1e10@fnoimod=1 "
                  "ntnoi=0.5,1,2 rnoia=0.3,0.577,1@tnoimod=1 rnoib=0.3,0.5164,1@tnoimod=1 tnoia=1,1.5,3@tnoimod=1 tnoib=2,3.5,5@tnoimod=1"),
    ],
    "MOSFET BSIM4 (level 14)",
    chunk=12,
)

# models turbo-spice does not implement yet: default card + a few parameters
def small_mos(name, level, title, spec_dc, base=""):
    return Family(name, "NMOS", f"level={level} {base}".strip(), BSIM_BENCH,
                  [("dc", spec_dc), ("ac", "cgso=1e-11,2e-10,1e-9 cgdo=1e-11,2e-10,1e-9")], title)


BSIM1 = small_mos("bsim1", 4, "MOSFET level 4 (BSIM1)",
                  "vfb=-1.2,-0.9,-0.6 phi=0.6,0.8,1 k1=0.3,0.6,1 k2=0,0.05,0.2 muz=300,600,800 tox=0.01,0.02,0.05 "
                  "eta=0,0.01,0.05 u0=0,0.05,0.2 u1=0,0.05,0.2 n0=0.5,1,2",
                  base="vfb=-0.9 phi=0.8 k1=0.6 k2=0.05 muz=600 tox=0.02 u0=0.05 u1=0.05 n0=1 mus=700 dl=0 dw=0 x2mz=0 x2e=0 x3e=0 x2ms=0 x3ms=0 x2u0=0 x2u1=0 x3u1=0 vdd=3")
BSIM2 = small_mos("bsim2", 5, "MOSFET level 5 (BSIM2)",
                  "vfb=-1.2,-0.9,-0.6 phi=0.6,0.8,1 k1=0.3,0.6,1 k2=0,0.05,0.2 mu0=300,600,800 tox=0.01,0.02,0.05 "
                  "ai0=0,0.01,0.1 bi0=0,0.01,0.1 vghigh=0.1,0.2,0.4 vglow=-0.3,-0.15,-0.05",
                  base="vfb=-0.9 phi=0.8 k1=0.6 k2=0.05 mu0=600 tox=0.02")
EKV = small_mos("ekv", 12, "MOSFET EKV (level 12)",
                "vto=0.3,0.5,0.8 kp=2e-5,5e-5,2e-4 gamma=0.3,0.7,1.2 phi=0.5,0.7,0.9 theta=0,0.1,0.5 "
                "ucrit=1e6,5e6,1e8 lambda=0.1,0.5,1 cox=3e-4,7e-4,2e-3 xj=5e-8,1e-7,3e-7 e0=1e10,1e12,1e13",
                base="vto=0.5 kp=5e-5 gamma=0.7 phi=0.7 cox=7e-4")
B3SOI = small_mos("b3soi", 9, "MOSFET B3SOI (level 9)",
                  "vth0=0.3,0.5,0.7 tox=3n,5n,10n tsi=5e-8,1e-7,2e-7 tbox=1e-7,3e-7,1e-6 u0=0.02,0.04,0.06 "
                  "k1=0.3,0.5,0.8 nch=1e17,3e17,1e18 vsat=5e4,8e4,1.5e5",
                  base="vth0=0.5 tox=5n tsi=1e-7 tbox=3e-7")
HISIMHV = small_mos("hisimhv", 73, "MOSFET HiSIM-HV (level 73)",
                    "tox=3n,7n,20n nsubc=1e17,3e17,1e18 vfbc=-1.2,-1,-0.8 muecb0=100,300,1000 rd=0,0.05,0.1 rs=0,0.005,0.01",
                    base="tox=7n")
HISIMHV.benches = {k: dict(v, inst=v["inst"].replace("L=0.5u", "L=2u")) for k, v in BSIM_BENCH.items()}

VDMOS_B = {
    "dc": {"src": ["Vd d 0 0", "Vg g 0 0"], "inst": "M{X} d g 0 {M}{I}", "ana": [".dc Vd -0.8 20 2.6 Vg 0 10 2.5"]},
    "temp": {"src": ["Vd d 0 10", "Vg g 0 0"], "inst": "M{X} d g 0 {M}{I}",
             "ana": [".dc Vg 0 10 0.5", ".step temp list -40 27 125"]},
    "ac": {"src": ["Vdd vdd 0 20", "Vg g 0 3.5 AC 1"], "inst": "M{X} d{X} g 0 {M}{I}\nR{X} vdd d{X} 100",
           "ana": [".ac dec 3 1k 1G"]},
    "tran": {"edge": "d", "src": ["Vdd vdd 0 20", "Vg g 0 PULSE(0 10 100n 5n 5n 500n 1.2u)"],
             "inst": "Rg{X} g g{X} 10\nM{X} d{X} g{X} 0 {M}{I}\nR{X} vdd d{X} 10", "ana": [".tran 0 1.2u 0 1.2n"]},
    "noise": {"src": ["Vdd vdd 0 20", "Vg g 0 3.5", "Rd vdd d 100"], "inst": "M{X} d g 0 {M}{I}",
              "ana": [".noise V(d) Vg dec 5 1 100k"]},
}

VDMOS = Family(
    "vdmos", "VDMOS", "vto=3 kp=5 rd=10m rs=5m rg=1 lambda=0.01", VDMOS_B,
    [
        ("dc", "vto=1,3,5 vt0=2,3,4 kp=0.1,5,50 lambda=0,0.01,0.1 theta=0,0.05,0.5 mtriode=0.5,1,3 "
               "ksubthres=0.05,0.1,0.3@subthres=0 subthres=0,1e-3,1e-1 rd=1m,10m,1 rs=1m,5m,1 rg=0.1,1,10 rb=0.01,0.1,10"),
        ("dc", "rds=1e3,1e6,1e9 is=1e-16,1e-14,1e-10 n=0.8,1,2 bv=5,10,18 ibv=1e-6,1e-3,0.1@bv=10 nbv=0.5,2,5@bv=10 "
               "a=0.5,1,2 phi=0.4,0.6,1 l=1u,10u,100u w=1u,10u,100u level=1,1,1 nlev=0,1,3"),
        ("dc", "vds=10,30,100 ron=0.1,1,10 qg=1n,10n,100n mfg=Acme,X,none lmin=0,1u,1u lmax=1,1,1 wmin=0,1u,1u wmax=1,1,1 "
               "gdsnoi=0.5,1,2 i:m=0.5,2,7 i:off= i:l=1u,10u,100u i:w=1u,10u,100u"),
        ("dc", "i:icvds=1,5,10 i:icvgs=1,5,10"),
        ("ac", "cgdmax=0.1n,1n,10n@cgdmin=10p;a=1 cgdmin=1p,10p,100p@cgdmax=1n;a=1 a=0.3,1,3@cgdmax=1n;cgdmin=10p "
               "cgs=0.1n,1n,10n cgso=0.2n,2n,5n cjo=0.1n,1n,10n cj0=0.2n,2n,5n m=0.2,0.5,0.8@cjo=1n vj=0.3,1,2@cjo=1n "
               "fc=0.1,0.5,0.95@cjo=1n tt=1n,30n,300n i:m=0.5,2,7@cgs=1n"),
        ("temp", "bex=-2.5,-1.5,0 vtotc=-1e-2,-4e-3,1e-3 trd1=-5e-3,5e-3,1e-2@rd=0.1 trd2=-5e-5,1e-5,1e-4@rd=0.1 "
                 "trs1=-5e-3,5e-3,1e-2@rs=0.1 trs2=-5e-5,1e-5,1e-4@rs=0.1 trg1=-5e-3,5e-3,1e-2@rg=10 trg2=-5e-5,1e-5,1e-4@rg=10 "
                 "trb1=-5e-3,5e-3,1e-2@rb=0.5 trb2=-5e-5,1e-5,1e-4@rb=0.5 eg=0.6,1.11,1.5 xti=0,3,6"),
        ("temp", "tksubthres1=-1e-3,1e-3,5e-3@subthres=1e-2 tksubthres2=-1e-5,1e-5,5e-5@subthres=1e-2 tnom=-20,27,100 "
                 "tref=-10,40,80 i:temp=-40,60,150"),
        ("tran", "cgdmax=0.5n,2n,10n@cgdmin=20p cgs=0.5n,2n,10n cjo=0.2n,1n,5n tt=10n,100n,1u rg=1,10,50"),
        ("tran_th", "rthetaja=1,10,100 cheatsink=1e-4,1e-3,1e-2@rthetaja=10 tambient=0,25,85@rthetaja=10 "
                    "r1=0.1,1,10 c1=1e-5,1e-4,1e-3@r1=1 r2=0.1,1,10@r1=1;c1=1e-4 c2=1e-5,1e-4,1e-3@r1=1;c1=1e-4;r2=1 "
                    "iexponent=0.5,1,2 imult=0.5,1,2 i:rthetaja=1,10,100 i:tambient=0,25,85@rthetaja=10"),
        ("tran_th", "r3=0.1,1,10@r1=1;c1=1e-4;r2=1;c2=1e-4 c3=1e-5,1e-4,1e-3@r1=1;c1=1e-4;r2=1;c2=1e-4;r3=1 "
                    "r4=0.1,1,10@r1=1;c1=1e-4 c4=1e-5,1e-4,1e-3@r1=1;c1=1e-4;r4=1 r5=0.1,1,10@r1=1;c1=1e-4 "
                    "c5=1e-5,1e-4,1e-3@r1=1;c1=1e-4;r5=1 r6=0.1,1,10@r1=1;c1=1e-4 c6=1e-5,1e-4,1e-3@r1=1;c1=1e-4;r6=1"),
        ("noise", "kf=1e-16,1e-14,1e-12@af=1 af=0.5,1,2@kf=1e-14 nlev=0,1,3@kf=1e-14 gdsnoi=0.5,1,2@nlev=3"),
    ],
    "VDMOS",
)
VDMOS.benches["tran_th"] = dict(VDMOS_B["tran"], ana=[".tran 0 1.2u 0 1.2n"])

IGBT_BASE = ("agd=5e-6 area=1e-5 bvf=1 bvn=4 cgs=1.24e-8 coxd=3.5e-8 jsne=6.5e-13 kp=0.38 mun=1.5e3 mup=4.5e2 "
             "nb=2e14 tau=7.1e-6 theta=0.02 vt=4.7 vtd=1e-3 wb=9e-5")
IGBT_B = {
    "dc": {"signals": ["Ic(Z{X})"], "src": ["Vc c 0 0", "Vg g 0 0"], "inst": "Z{X} c g 0 {M}{I}", "ana": [".dc Vc 0 15 1.5 Vg 0 15 3"]},
    "temp": {"signals": ["Ic(Z{X})"], "src": ["Vc c 0 5", "Vg g 0 0"], "inst": "Z{X} c g 0 {M}{I}",
             "ana": [".dc Vg 0 15 1", ".step temp list -40 27 125"]},
    "tran": {"edge": "c", "src": ["Vcc vcc 0 50", "Vg g 0 PULSE(0 15 1u 50n 50n 10u 25u)"],
             "inst": "Rg{X} g g{X} 10\nZ{X} c{X} g{X} 0 {M}{I}\nR{X} vcc c{X} 10", "ana": [".tran 0 25u 0 25n"]},
    "noise": {"src": ["Vcc vcc 0 20", "Vg g 0 7", "Rc vcc c 100"], "inst": "Z{X} c g 0 {M}{I}",
              "ana": [".noise V(c) Vg dec 5 1 100k"]},
}
IGBT = Family(
    "igbt", "NIGBT", IGBT_BASE, IGBT_B,
    [
        ("dc", "agd=1e-6,5e-6,9e-6 area=2e-6,1e-5,1e-4 bvf=0.5,1,2 bvn=2,4,8 jsne=1e-14,6.5e-13,1e-11 kp=0.05,0.38,2 "
               "mun=500,1500,3000 mup=100,450,1000 nb=5e13,2e14,1e15 tau=1e-7,7.1e-6,1e-4 theta=0,0.02,0.2 vt=2,4.7,7"),
        ("dc", "vtd=-1,1e-3,1 wb=3e-5,9e-5,2e-4 ksubthres=0.05,0.1,0.3 subthres=0,0.1,0.3 vds=100,600,1200 "
               "ic=1,10,100 mfg=Acme,X,none i:area=0.5,1,2 i:m=0.5,2,7 i:off= i:agd=1e-6,5e-6,9e-6 i:kp=0.1,0.38,1"),
        ("dc", "i:tau=1e-7,1e-6,1e-5 i:wb=3e-5,9e-5,2e-4 i:ic-vce=1,5,10 i:ic-vge=5,10,15"),
        ("temp", "tnom=-20,27,100 tref=-10,40,80 i:temp=-40,60,150"),
        ("tran", "cgs=1e-9,1.24e-8,1e-7 coxd=1e-9,3.5e-8,1e-7 tau=1e-7,7.1e-6,1e-4 agd=1e-6,5e-6,9e-6 wb=3e-5,9e-5,2e-4"),
        ("noise", "kf=1e-16,1e-14,1e-12 kfn=1e-16,1e-14,1e-12 afn=0.5,1,2@kfn=1e-14"),
    ],
    "IGBT NIGBT (Hefner)",
)

SW_B = {
    "tran": {"edge": "n", "src": ["V1 a 0 1", "Vc c 0 PWL(0 -2 1m 3 2m -2)"],
             "inst": "R{X} a n{X} 1k\nS{X} n{X} 0 c 0 {M}{I}", "ana": [".tran 0 2m 0 1u"]},
    "dc": {"src": ["V1 a 0 1", "Vc c 0 0"], "inst": "R{X} a n{X} 1k\nS{X} n{X} 0 c 0 {M}{I}",
           "ana": [".dc Vc -2 3 0.05"]},
}
SW = Family(
    "sw", "SW", "ron=1 roff=1e6 vt=0.5", SW_B,
    [
        ("tran", "ron=1e-3,1,100 roff=1e3,1e6,1e12 vt=-1,0.5,2 vh=-0.5,0,0.5 von=0.5,1,2@voff=0 voff=-1,0,0.5@von=1 "
                 "ilimit=1e-4,1e-2,0.1 lser=1n,1u,1m vser=0.1,0.5,2 ttol=1e-9,1e-7,1e-5 vtol=1e-3,1e-2,1e-1 level=1,1,1"),
        ("tran", "i:off= i:on="),
        ("dc", "ron=1e-3,1,100 vt=-1,0.5,2 vh=-0.5,0,0.5 von=0.5,1,2@voff=0 voff=-1,0,0.5@von=1 ilimit=1e-4,1e-3,1e-2"),
    ],
    "Voltage-controlled switch SW (level 1)",
)
SW2 = Family(
    "sw_oneway", "SW", "level=2 ron=1 roff=1e6 vt=0.5 vh=-0.1", SW_B,
    [
        ("tran", "level=2,2,2 epsilon=1e-3,0.1,1 ilimit=1e-4,1e-3,10 roff=1e3,1e6,1e12 ron=1e-3,1,100 "
                 "vh=-1,-0.5,-0.01 vser=0.1,0.5,2 vt=-1,0.5,2 i:mtol=1,2,10 i:off="),
    ],
    "Voltage-controlled switch SW (level 2)",
)
CSW_B = {
    "tran": {"edge": "n", "src": ["V1 a 0 1", "Ic 0 cc PWL(0 -2m 1m 3m 2m -2m)", "Vs cc 0 0"],
             "inst": "R{X} a n{X} 1k\nW{X} n{X} 0 Vs {M}{I}", "ana": [".tran 0 2m 0 1u"]},
}
CSW = Family(
    "csw", "CSW", "ron=1 roff=1e6 it=0.5m", CSW_B,
    [("tran", "it=-1m,0.5m,2m ih=-0.5m,0,0.5m ion=0.5m,1m,2m@ioff=0 ioff=-1m,0,0.5m@ion=1m ron=1e-3,1,100 "
              "roff=1e3,1e6,1e12 i:off= i:on=")],
    "Current-controlled switch CSW",
)

R_B = {
    "temp": {"src": ["V1 a 0 1"], "inst": "R{X} a 0 {M} 1k{I}", "ana": [".dc V1 1 2 1", ".step temp list -40 27 125"]},
    "geo": {"src": ["V1 a 0 1"], "inst": "R{X} a 0 {M} l=10u w=2u{I}", "ana": [".op"]},
    "noise": {"src": ["V1 a 0 1"], "inst": "R{X} a n {M} 1k{I}\nR2 n 0 1k", "ana": [".noise V(n) V1 dec 5 1 100k"]},
}
RES = Family(
    "res", "RES", "", R_B,
    [
        ("temp", "r=0.5,2,10 scale=0.5,2,10 tc1=-1e-2,3e-3,1e-2 tc1r=-1e-3,1e-3,5e-3 tc2=-1e-4,1e-5,1e-4 tc2r=-1e-5,2e-5,5e-5 "
                 "tce=-1,0.5,2 tnom=-20,50,100 tref=-10,40,80 t_measured=0,50,90 t_abs=-20,50,100 t_rel_gobal=-10,10,50"),
        ("temp", "t_rel_local=-10,10,50 tc=1e-3,2e-3,5e-3 i:temp=-40,60,150 i:tc1=-1e-2,1e-3,1e-2@tc1=1e-3 i:tc2=-1e-4,1e-5,1e-4 "
                 "i:tce=-1,0.5,2 i:tc=1e-3,2e-3,5e-3 i:m=0.5,2,7 i:mfactor=3,3,3 i:mfact=2,2,2"),
        ("temp", "i:noise=0,1,1 i:tol=1,5,10 i:pwr=0.1,1,10 i:ac=1k,2k,5k i:resistance=1k,2k,5k "
                 "dev=1,5,10 af=1,2,3 kf=0,1e-12,1e-10 ef=0.5,1,2 wf=0.5,1,2 lf=0.5,1,2 noise=0,1,1"),
        ("noise", "kf=1e-14,1e-12,1e-10@af=2 af=1,2,3@kf=1e-12 ef=0.5,1,2@kf=1e-12 wf=0.5,1,2@kf=1e-12;w=2u "
                  "lf=0.5,1,2@kf=1e-12;l=10u noise=0,1,1 i:noise=0,1,1"),
    ],
    "Resistor RES model",
)
RESGEO = Family("resgeo", "RES", "rsh=100", R_B, [("geo", "rsh=1,100,1e4 defw=1u,10u,100u dlr=0,1u,4u dw=0,0.5u,1u "
                "narrow=0,0.5u,1u defl=1u,10u,100u l=1u,10u,100u w=1u,10u,100u i:l=1u,10u,100u i:w=0.5u,2u,20u")],
                "Resistor RES model geometry (rsh)")
RMOD = Family("rmodel", "R", "", R_B, [("temp", "r=0.5,2,10 tc1=-1e-2,3e-3,1e-2 tnom=-20,50,100")],
              "Resistor R model type")

C_B = {
    "ac": {"src": ["V1 a 0 1 AC 1"], "inst": "C{X} a 0 {M} 1n{I}", "ana": [".ac lin 3 1e5 1e6", ".step temp list -40 27 125"]},
    "geo": {"src": ["V1 a 0 1 AC 1"], "inst": "C{X} a 0 {M} l=10u w=2u{I}", "ana": [".ac lin 3 1e5 1e6"]},
    "tran": {"src": ["V1 a 0 PULSE(-5 5 0 1u 1u 3u 8u)"], "inst": "R{X} a n{X} 1k\nC{X} n{X} 0 {M} 1n{I}",
             "ana": [".tran 0 8u 0 8n"]},
}
CAP = Family(
    "cap", "CAP", "", C_B,
    [
        ("ac", "c=0.5,2,10 scale=0.5,2,10 tc1=-1e-2,3e-3,1e-2 tc2=-1e-4,1e-5,1e-4 tnom=-20,50,100 tref=-10,40,80 "
               "t_measured=0,50,90 t_abs=-20,50,100 t_rel_gobal=-10,10,50 t_rel_local=-10,10,50 i:temp=-40,60,150 "
 ""),
        ("ac", "i:m=0.5,2,7 i:rser=0.1,10,1k i:rpar=1k,1e6,1e9 i:cpar=1p,100p,1n "
               "i:lser=1n,1u,1m i:rlshunt=1,100,1e4@c=1;tc1=0#lser=1u i:capacitance=1n,2n,5n "
               "i:v=10,50,100 i:irms=1,2,3"),
        ("ac", "i:mtbf=1,2,3 i:pppkg=1,2,4 i:trtol=1,2,7 i:noiseless="),
        ("ac", "i:type=X7R,C0G,Y5V i:mfg=A,B,C i:pn=x,y,z"),
        ("tran", "vc1=-0.1,0.05,0.2 vc2=-0.01,0.005,0.02 i:ic=-1,0,3 c=0.5,2,10"),
    ],
    "Capacitor CAP model",
)
CAPGEO = Family("capgeo", "CAP", "cj=1e-3", C_B, [("geo", "cj=1e-4,1e-3,1e-2 cjsw=1e-10,1e-9,1e-8 defw=1u,10u,100u "
                "narrow=0,0.5u,1u i:l=1u,10u,100u i:w=0.5u,2u,20u")], "Capacitor CAP model geometry (cj/cjsw)")
CMOD = Family("cmodel", "C", "", C_B, [("ac", "c=0.5,2,10 tc1=-1e-2,3e-3,1e-2 tnom=-20,50,100")],
              "Capacitor C model type")

TL_B = {
    "tran": {"src": ["V1 a 0 PULSE(0 1 0 0.2n 0.2n 5n 20n)", "Rs a i 50"],
             "inst": "O{X} i 0 o{X} 0 {M}{I}\nR{X} o{X} 0 50", "ana": [".tran 0 20n 0 0.2n"]},
}
# All LTRA instances share the input node through one 50 ohm source resistor;
# the input sees all lines in parallel, which is fine for a comparison.
LTRA = Family(
    "ltra", "LTRA", "len=0.2 R=0.5 L=2.5e-7 C=1e-10", TL_B,
    [
        ("tran", "r=0,0.5,10 l=1e-7,2.5e-7,1e-6 c=2e-11,1e-10,4e-10 len=0.05,0.2,1 "
                 "rel=0.1,1,10 abs=0.1,1,10 nl=0.1,0.25,0.5 chopabs=1e-9,1e-6,1e-3 choprel=1e-9,1e-6,1e-3 "
                 "compactabs=1e-9,1e-6,1e-3 compactrel=1e-9,1e-6,1e-3"),
        ("tran", "nocontrol= steplimit= nosteplimit= lininterp= quadinterp= mixedinterp= "
                 "truncnr= truncdontcut= halfcontrol= fullcontrol= print= noprint="),
        ("tran", "ronly=@L=0;C=1e-10;G=0 i:v1=0,0.5,1 i:i1=0,1e-3,1e-2 i:v2=0,0.5,1 i:i2=0,1e-3,1e-2"),
    ],
    "Lossy transmission line LTRA",
)
TXL = Family(
    "txl", "TXL", "R=0.5 L=2.5e-7 G=0 C=1e-10 length=0.2",
    {"tran": dict(TL_B["tran"], inst="Y{X} i 0 o{X} 0 {M}{I}\nR{X} o{X} 0 50")},
    [("tran", "r=0,0.5,10 l=1e-7,2.5e-7,1e-6 c=2e-11,1e-10,4e-10 g=0,1e-4,1e-2 length=0.05,0.2,1 len=0.05,0.3,1 "
              "i:length=0.1,0.5,1")],
    "TXL lossy line",
)
CPL = Family(
    "cpl", "CPL", "R=0.5 0.5 L=2.5e-7 5e-8 2.5e-7 G=0 0 C=1e-10 -1e-11 1e-10 length=0.2",
    {"tran": {"src": ["V1 a 0 PULSE(0 1 0 0.2n 0.2n 5n 20n)", "Rs a i 50", "Rq q 0 50"],
              "inst": "P{X} i q 0 o{X} p{X} 0 {M}{I}\nR{X} o{X} 0 50\nRp{X} p{X} 0 50", "ana": [".tran 20n"]}},
    [("tran", "length=0.05,0.2,1")],
    "CPL coupled lines",
)
URC = Family(
    "urc", "URC", "Rperl=1k Cperl=1p", {
        "tran": {"src": ["V1 a 0 PULSE(0 1 0 1n 1n 50n 100n)"], "inst": "U{X} a o{X} 0 {M} L=1m{I}\nR{X} o{X} 0 1k",
                 "ana": [".tran 0 100n 0 0.1n"]},
        "ac": {"src": ["V1 a 0 0 AC 1"], "inst": "U{X} a o{X} 0 {M} L=1m{I}\nR{X} o{X} 0 1k", "ana": [".ac dec 3 1k 10G"]},
    },
    [
        ("ac", "rperl=100,1k,10k cperl=0.1p,1p,10p k=1.2,1.5,3 fmax=1e8,1e9,1e10 rsperl=0,1,100@isperl=1e-15 "
               "isperl=1e-16,1e-15,1e-12 i:l=0.1m,1m,10m i:n=2,5,20"),
        ("tran", "rperl=100,1k,10k cperl=0.1p,1p,10p k=1.2,1.5,3 i:n=2,5,20"),
    ],
    "Uniform RC line URC",
)

# ---------------------------------------------------------------- second pass
# Parameters the hand-written groups above do not reach: the remaining BSIM3/
# BSIM4 parameters (hand-picked values), their binning (l/w/p) coefficients,
# a few stragglers, and every parameter of the models turbo-spice does not
# implement yet (values from the hand-written sweeps and base cards).

SPEC_FILE = os.path.join(HERE, "..", "..", "..", "..", "crates", "tspice-netlist", "params.json")
SPEC = json.load(open(SPEC_FILE))["families"] if os.path.exists(SPEC_FILE) else {}


def spec_names(dev):
    """Canonical model parameter names LTspice accepts for `dev`."""
    return [g[0] for g in SPEC[dev]["params"]]


def fnum(v):
    try:
        return float(v)
    except (TypeError, ValueError):
        return None


def g(x):
    return f"{x:.4g}"


def covered(fam):
    """Model parameter names already swept by a family's groups."""
    out = set()
    for _, spec in fam.groups:
        for name, _, inst, _, _ in parse_spec(spec):
            if not inst:
                out.add(name.lower())
    return out


SIM_DIR = os.path.join(HERE, "..", "..", "..", "..", "crates", "tspice-sim", "src", "devices")
SIM_SOURCES = {"mextram": ["mextram.rs"], "bsim1": ["bsim12"], "bsim2": ["bsim12"], "bsim3": ["bsim3"],
               "bsim4": ["bsim4"], "ekv": ["ekv.rs"], "b3soi": ["bsimsoi"], "hisimhv": ["hisimhv"]}
SIM_DEFAULT = [
    re.compile(r'\b(?:g|mp\(\s*\w+\s*,)\s*\(?\s*"([a-z0-9_]+)"\s*,\s*(-?[0-9][0-9.]*(?:e-?[0-9]+)?)\s*\)'),
    re.compile(r'\(\s*"([a-z0-9_]+)"\s*,\s*(-?[0-9][0-9.]*(?:e-?[0-9]+)?)\s*\)'),
    re.compile(r'\b(?:model|self)\.([a-z0-9_]+)\s*=\s*(-?[0-9][0-9.]*(?:e-?[0-9]+)?)\s*;'),
]


def sim_defaults(dev):
    """name -> default value our own device code uses when the card omits it."""
    out = {}
    for f in SIM_SOURCES.get(dev, []):
        p = os.path.join(SIM_DIR, f)
        files = [os.path.join(r, x) for r, _, fs in os.walk(p) for x in fs if x.endswith(".rs")] \
            if os.path.isdir(p) else [p]
        for path in sorted(files):
            src = open(path).read()
            for rx in SIM_DEFAULT:
                for name, v in rx.findall(src):
                    out.setdefault(name, float(v))
    return out


def typical(fam, dev):
    """name -> a representative nonzero magnitude: our device code's default,
    middle sweep value or base card."""
    t = {k: abs(v) for k, v in sim_defaults(dev).items() if v}
    for tok in fam.base.split():
        if "=" in tok:
            k, v = tok.split("=", 1)
            if fnum(v):
                t[k.lower()] = abs(fnum(v))
    for _, spec in fam.groups:
        for name, vals, inst, _, _ in parse_spec(spec):
            nums = [abs(fnum(v)) for v in vals if fnum(v)]
            if not inst and nums:
                t[name.lower()] = nums[len(nums) // 2] if len(nums) == 3 and fnum(vals[1]) else max(nums)
    return t


# values that replace the derived ones (LTspice rejects or cannot converge with those);
# HiSIM-HV ranges come from LTspice's own range warnings
OVERRIDES = {
    "hisimhv": {
        "bgtmp1": "5e-05,7.5e-05,0.0001",
        "bs2": "0.5,0.75,1",
        "clm2": "1,1.5,2",
        "clm3": "1,3,5",
        "ddltmax": "1,5.5,10",
        "eg0": "1,1.15,1.3",
        "lpext": "1e-50,5e-06,1e-05",
        "mueph0": "0.25,0.3,0.35",
        "mueph1": "2000,1.6e+04,3e+04",
        "muesr0": "1.8,2,2.2",
        "muesr1": "1e+14,5.05e+15,1e+16",
        "muetmp": "0.5,1.25,2",
        "ndep": "0,0.5,1",
        "pgd2": "0,0.75,1.5",
        "pgd3": "0,0.5,1",
        "qme3": "0,4e-10,8e-10",
        "qovsm": "0.01,0.505,1",
        "rd21": "0,0.5,1",
        "rd22": "-5,-2.5,0",
        "rdov13": "0,0.5,1",
        "vbi": "1,1.1,1.2",
        "xld": "0,2.5e-08,5e-08",
        "xqy": "0,2.5e-08,5e-08",
        "xldld": "0,1e-7,5e-7",
    },
    "b3soi": {
        "wl": "0,1e-15,1e-14",
        "ww": "0,1e-15,1e-14",
        "ll": "0,1e-15,1e-14",
        "lw": "0,1e-15,1e-14",
        "toxm": "3n,5n,10n",
        "dtoxcv": "0,1e-10,1e-9",
        "wlc": "0,1e-18,1e-16",
        "wwc": "0,1e-18,1e-16",
        "llc": "0,1e-18,1e-16",
        "lwc": "0,1e-18,1e-16",
        "xj": "5e-8,1e-7,2e-7",
        "gamma1": "0.3,0.5,0.8",
        "wwl": "0,1e-21,1e-20",
        "lwl": "0,1e-21,1e-20",
        "wwlc": "0,1e-21,1e-20",
        "lwlc": "0,1e-21,1e-20",
    },
    "bsim3": {
        "lwlc": "0,1e-21,1e-20",
        "wwlc": "0,1e-21,1e-20",
    },
    "bsim4": {
        "lwlc": "0,1e-21,1e-20",
        "wwlc": "0,1e-21,1e-20",
    },
}


def binning_groups(fam, dev, bench, per, skip=()):
    """lX/wX/pX sweeps for every binnable X not swept yet. With L=0.5u, W=5u the
    values move X by about -20%, +10% and +20% of its typical value (or +2%,
    +10%, +20% when the base card leaves X at its default)."""
    names = spec_names(dev)
    have = set(names)
    done = covered(fam) | set(skip)
    typ = typical(fam, dev)
    basecard = {t.split("=", 1)[0].lower(): t.split("=", 1)[1] for t in fam.base.split() if "=" in t}
    dims = {"l": 0.5e-6, "w": 5e-6, "p": 2.5e-12}
    toks = []
    for n in names:
        if n in done or n[0] not in dims or n[1:] not in have:
            continue
        if n in OVERRIDES.get(dev, {}):
            toks.append(f"{n}={OVERRIDES[dev][n]}")
            continue
        b = typ.get(n[1:], 0.05)
        k = 0.2 * b * dims[n[0]]
        if fnum(basecard.get(n[1:])):
            toks.append(f"{n}={g(-k)},{g(k / 2)},{g(k)}")
        else:
            # the base card leaves X at its default (often 0, and some must stay >= 0)
            toks.append(f"{n}={g(k / 10)},{g(k / 2)},{g(k)}")
    return [(bench, " ".join(toks[i:i + per])) for i in range(0, len(toks), per)]


def auto_groups(fam, dev, bench, per):
    """Every model parameter of `dev` not swept yet: mode selectors 0/1, numbers
    around a typical value (sweeps and base card), binning coefficients scaled
    from their base parameter, anything else 0, 1e-9, 1e-7."""
    names = spec_names(dev)
    have = set(names)
    done = covered(fam)
    typ = typical(fam, dev)
    dims = {"l": 2e-6, "w": 5e-6, "p": 1e-11}
    toks = []
    for n in names:
        if n in done or n in ("level", "version"):
            continue
        d = typ.get(n)
        isflag = n.endswith("mod") or (dev == "hisimhv" and n.startswith("co"))
        if n in OVERRIDES.get(dev, {}):
            vals = OVERRIDES[dev][n].split(",")
        elif n in ("tnom", "tref", "t_measured"):
            vals = ["25", "27", "30"]
        elif n == "mfg":
            vals = ["Acme", "X", "none"]
        elif isflag:
            vals = ["0", "1", "1"]
        elif d:
            vals = [g(d / 2), g(d), g(d * 2)]
        elif n[0] in dims and n[1:] in have and typ.get(n[1:]):
            k = 0.2 * typ[n[1:]] * dims[n[0]]
            vals = [g(-k), g(k / 2), g(k)]
        else:
            vals = ["0", "1e-9", "1e-7"]
        toks.append(f"{n}={','.join(vals)}")
    return [(bench, " ".join(toks[i:i + per])) for i in range(0, len(toks), per)]


BSIM_BENCH["dcx"] = dict(BSIM_BENCH["dc"], ana=[".dc Vd 0 3 1 Vg 0 3 0.75"])
BSIM_BENCH["dcbin"] = dict(BSIM_BENCH["dc"], ana=[".dc Vd 0 3 1 Vg 0 3 0.75"], chunk=20)
BSIM_BENCH["dcauto"] = dict(BSIM_BENCH["dc"], ana=[".dc Vd 0 3 1 Vg 0 3 1"], chunk=40)
HISIMHV.benches["dcauto"] = dict(HISIMHV.benches["dc"], ana=[".dc Vd 0 3 1 Vg 0 3 1"], chunk=40)
BJT_B["dcauto"] = dict(BJT_B["dc"], ana=[".dc Vb 0.3 1.3 0.25 Vc -1 5 3"], chunk=40)

BJT.groups.append(("dc", "ibe=1e-16,1e-15,1e-13 ibc=1e-16,1e-15,1e-13"))
CPL.groups.append(("tran", "dimension=2,2,2"))

BSIM3.groups += [
    ("dcx", "paramchk=0,1,1 sfvtflag=0,1,1 vfbflag=0,1,1 ld=0,1e-8,5e-8 wd=0,1e-8,5e-8 xl=-1e-8,0,1e-8 "
            "xw=-1e-8,0,1e-8 ldif=0,1e-7,1e-6@hdif=1u;acm=2 lintnoi=0,1e-8,5e-8 wmin=0,1e-7,1e-6 "
            "wmax=1e-4,1e-3,1 qg=1n,10n,100n ron=0.1,1,10 vds=10,30,100 mfg=Acme,X,none"),
    ("ac", "llc=0,1e-15,1e-14 lwc=0,1e-15,1e-14 wlc=0,1e-15,1e-14 wwc=0,1e-15,1e-14"),
    ("temp", "pta=0,1e-3,5e-3 ptp=0,1e-3,5e-3"),
]
BSIM4.groups += [
    ("dcx", "paramchk=0,1,1 permod=0,1,1 gbmin=1e-15,1e-12,1e-10 em=1e7,4.1e7,1e8 gamma2=0.2,0.4,0.8@k1=;k2= "
            "vbm=-5,-3,-1 vbx=-2,-1,-0.5@k1=;k2= vfb=-1.2,-0.9,-0.6 xt=5e-8,1.55e-7,5e-7 toxref=2n,3n,5n "
            "ntox=0.5,1,2@igcmod=1 lintnoi=0,1e-8,5e-8"),
    ("dcx", "phig=4.05,4.5,5@mtrlmod=1 epsrgate=0,11.7,20@mtrlmod=1 epsrsub=10,11.7,13@mtrlmod=1 "
            "easub=4,4.05,4.5@mtrlmod=1 ni0sub=1e10,1.45e10,2e10@mtrlmod=1 bg0sub=1,1.16,1.3@mtrlmod=1 "
            "tbgasub=4e-4,7.02e-4,1e-3@mtrlmod=1 tbgbsub=600,1108,1500@mtrlmod=1 lminvcv=0,1e-7,1e-6 "
            "lmin=0,1e-8,1e-7 lmax=1e-5,1e-3,1 wmin=0,1e-8,1e-7 wmax=1e-5,1e-3,1"),
    ("dcx", "aigs=0.01,0.0136,0.02@igcmod=1 aigd=0.01,0.0136,0.02@igcmod=1 bigs=0.001,0.00171,0.003@igcmod=1 "
            "bigd=0.001,0.00171,0.003@igcmod=1 cigs=0.05,0.075,0.1@igcmod=1 cigd=0.05,0.075,0.1@igcmod=1 "
            "bigsd=0.001,0.00171,0.003@igcmod=1 cigsd=0.05,0.075,0.1@igcmod=1 dlcigd=0,1e-8,1e-7@igcmod=1 "
            "bigbacc=0.002,0.0054,0.008@igbmod=1 cigbacc=0.002,0.0075,0.02@igbmod=1 nigbacc=0.5,1,2@igbmod=1 "
            "bigbinv=0.002,0.00949,0.02@igbmod=1 cigbinv=0.001,0.006,0.01@igbmod=1 eigbinv=0.5,1.1,2@igbmod=1"),
    ("dcx", "jsd=1e-6,1e-4,1e-2 jswd=1e-12,1e-10,1e-8 jswgd=1e-12,1e-10,1e-8 njd=0.8,1,2@jsd=1e-4 "
            "ijthdfwd=0.01,0.1,1 ijthdrev=0.01,0.1,1 bvd=2,10,20 xjbvd=0.5,1,2@bvd=3 jtsd=0,1e-6,1e-4 "
            "njtsd=5,20,40@jtsd=1e-6 vtsd=1,10,30@jtsd=1e-6 jtssws=0,1e-12,1e-9 jtsswd=0,1e-12,1e-9"),
    ("dcx", "jtsswgs=0,1e-12,1e-9 jtsswgd=0,1e-12,1e-9 njtssw=5,20,40@jtssws=1e-10 njtsswd=5,20,40@jtsswd=1e-10 "
            "njtsswg=5,20,40@jtsswgs=1e-10 njtsswgd=5,20,40@jtsswgd=1e-10 vtssws=1,10,30@jtssws=1e-10 "
            "vtsswd=1,10,30@jtsswd=1e-10 vtsswgs=1,10,30@jtsswgs=1e-10 vtsswgd=1,10,30@jtsswgd=1e-10"),
    ("dcx", "wlod=0,1e-7,1e-6@ku0=1e-8 llodku0=0,1,2@ku0=1e-8 wlodku0=0,1,2@ku0=1e-8 llodvth=0,1,2@kvth0=1e-8 "
            "wlodvth=0,1,2@kvth0=1e-8 lodk2=0.5,1,2@kvth0=1e-8;stk2=1e-3 lodeta0=0.5,1,2@kvth0=1e-8;steta0=1e-3 "
            "web=0,1e-6,1e-5@wpemod=1;kvth0we=1e-3 wec=0,1e-6,1e-5@wpemod=1;k2we=1e-3 lln=0.5,1,2@ll=1e-20 "
            "lwn=0.5,1,2@lw=1e-20 wln=0.5,1,2@wl=1e-20 wwn=0.5,1,2@ww=1e-20 qg=1n,10n,100n ron=0.1,1,10 "
            "vds=10,30,100 mfg=Acme,X,none"),
    ("ac", "cjswd=1e-11,5e-10,1e-9 cjswgd=1e-11,5e-10,1e-9 mjd=0.2,0.5,0.8@cjd=5e-4 mjswd=0.1,0.33,0.6@cjswd=5e-10 "
           "mjswgd=0.1,0.33,0.6@cjswgd=5e-10 mjswgs=0.1,0.33,0.6@cjswgs=5e-10 pbd=0.5,1,1.5@cjd=5e-4 "
           "pbswd=0.5,1,1.5@cjswd=5e-10 pbswgd=0.5,1,1.5@cjswgd=5e-10 dwj=0,1e-8,5e-8 dmcgt=0,1e-8,1e-7 "
           "lwc=0,1e-15,1e-14 wwc=0,1e-15,1e-14 ados=0.5,1,2@capmod=2 bdos=0.5,1,2@capmod=2 vfbsdoff=-0.1,0,0.1 "
           "xgl=0,1e-8,5e-8@rgatemod=1"),
    ("ac", "rbdbx0=50,100,500@rbodymod=2 rbdby0=50,100,500@rbodymod=2 rbpbx0=50,100,500@rbodymod=2 "
           "rbpbxl=0,0.5,1@rbodymod=2 rbpbxnf=0,0.5,1@rbodymod=2 rbpbxw=0,0.5,1@rbodymod=2 "
           "rbpby0=50,100,500@rbodymod=2 rbpbyl=0,0.5,1@rbodymod=2 rbpbynf=0,0.5,1@rbodymod=2 "
           "rbpbyw=0,0.5,1@rbodymod=2 rbpd0=10,50,100@rbodymod=2 rbpdl=0,0.5,1@rbodymod=2"),
    ("ac", "rbpdnf=0,0.5,1@rbodymod=2 rbpdw=0,0.5,1@rbodymod=2 rbps0=10,50,100@rbodymod=2 rbpsl=0,0.5,1@rbodymod=2 "
           "rbpsnf=0,0.5,1@rbodymod=2 rbpsw=0,0.5,1@rbodymod=2 rbsbx0=50,100,500@rbodymod=2 "
           "rbsby0=50,100,500@rbodymod=2 rbsdbxl=0,0.5,1@rbodymod=2 rbsdbxnf=0,0.5,1@rbodymod=2 "
           "rbsdbxw=0,0.5,1@rbodymod=2 rbsdbyl=0,0.5,1@rbodymod=2 rbsdbynf=0,0.5,1@rbodymod=2 rbsdbyw=0,0.5,1@rbodymod=2"),
    ("temp", "xtsd=0,0.02,0.1@jtsd=1e-6 xtssws=0,0.02,0.1@jtssws=1e-10 xtsswd=0,0.02,0.1@jtsswd=1e-10 "
             "xtsswgs=0,0.02,0.1@jtsswgs=1e-10 xtsswgd=0,0.02,0.1@jtsswgd=1e-10 tnjtsd=-1,0,1@jtsd=1e-6 "
             "tnjtssw=-1,0,1@jtssws=1e-10 tnjtsswd=-1,0,1@jtsswd=1e-10 tnjtsswg=-1,0,1@jtsswgs=1e-10 "
             "tnjtsswgd=-1,0,1@jtsswgd=1e-10 xtid=0,3,6@jsd=1e-4 tcjswg=0,1e-3,5e-3@cjswgs=5e-10 "
             "tpbswg=0,1e-3,5e-3@cjswgs=5e-10"),
]
BSIM4.groups.append(("dcx", "i:sd=0.5u,1u,2u#nf=2 i:scb=0,1e-3,1e-2@wpemod=1;kvth0we=1e-3;web=1e-6 "
                             "i:scc=0,1e-3,1e-2@wpemod=1;kvth0we=1e-3;wec=1e-6"))
RES.groups.append(("temp", "i:mfg=Acme,X,none i:pn=x,y,z"))
CAP.groups.append(("ac", "i:tc=1e-3,2e-3,5e-3"))
BSIM3.groups += binning_groups(BSIM3, "bsim3", "dcbin", 20)
BSIM4.groups += binning_groups(BSIM4, "bsim4", "dcbin", 20)
for _fam, _dev in [(MEXTRAM, "mextram"), (BSIM1, "bsim1"), (BSIM2, "bsim2"), (EKV, "ekv"), (B3SOI, "b3soi"),
                   (HISIMHV, "hisimhv")]:
    if SPEC:
        _fam.groups += auto_groups(_fam, _dev, "dcauto", 40)


FAMILIES = [DIODE, DIODEI, DIODE2, BJT, VBIC, MEXTRAM, JFET, MESFET, MOS1, MOS2, MOS3, MOS6, BSIM3, BSIM4,
            BSIM1, BSIM2, EKV, B3SOI, HISIMHV, VDMOS, IGBT, SW, SW2, CSW, RES, RESGEO, RMOD, CAP, CAPGEO, CMOD,
            LTRA, TXL, CPL, URC]


def model_types():
    """One netlist per `.model` type keyword family (polarity / aliases)."""
    out = []
    dio = ["V1 a 0 0"]
    out.append(types_netlist(
        "types_diode", "Diode model-type keywords: D, noiseless D",
        dio, ["D1 a 0 DA", "D2 a 0 DN"],
        [".model DA D(Is=1e-14 Rs=10)", ".model DN D(Is=1e-14 Rs=10 noiseless)"],
        [".dc V1 -2 1.5 0.05"]))
    out.append(types_netlist(
        "types_bjt", "BJT model types: NPN PNP LNPN LPNP, noiseless",
        ["Vb b 0 0", "Vc c 0 0", "Vs s 0 0"],
        ["Q1 c b 0 s QN", "Q2 c b 0 s QP", "Q5 c b 0 s QNN"],
        [f".model {n} {t}(Rb=100 Rc=5 Re=1 Is=1e-15 Bf=80 Cjs=1p Iss=1e-16)"
         for n, t in [("QN", "NPN"), ("QP", "PNP")]]
        + [".model QNN NPN(Rb=100 Is=1e-15 noiseless)"],
        [".dc Vb -1.2 1.2 0.1 Vc -5 5 2.5"]))
    out.append(types_netlist(
        "types_bjt_lateral", "BJT model types LNPN and LPNP (lateral, substrate on the base side)",
        ["Vb b 0 0", "Vc c 0 0", "Vs s 0 0"],
        ["Q3 c b 0 s QLN", "Q4 c b 0 s QLP"],
        [f".model {n} {t}(Rb=100 Rc=5 Re=1 Is=1e-15 Bf=80 Cjs=1p Iss=1e-16)"
         for n, t in [("QLN", "LNPN"), ("QLP", "LPNP")]],
        [".dc Vb -1.2 1.2 0.1 Vc -5 5 2.5"]))
    out.append(types_netlist(
        "types_jfet_mesfet", "JFET/MESFET polarity: NJF PJF NMF PMF",
        ["Vd d 0 0", "Vg g 0 0"],
        ["J1 d g 0 JN", "J2 d g 0 JP", "Z1 d g 0 ZN", "Z2 d g 0 ZP"],
        [".model JN NJF(vto=-2 beta=1e-3 rd=1 rs=1)", ".model JP PJF(vto=-2 beta=1e-3 rd=1 rs=1)",
         ".model ZN NMF(vto=-2 beta=2.5e-3 rd=1 rs=1)", ".model ZP PMF(vto=-2 beta=2.5e-3 rd=1 rs=1)"],
        [".dc Vd -6 6 0.5 Vg -3 3 1"]))
    mos = []
    models = []
    for lv in (1, 2, 3, 6):
        for pol in ("NMOS", "PMOS"):
            n = f"M{pol[0]}{lv}"
            nd, ng = ("d", "g") if pol == "NMOS" else ("dp", "gp")
            mos.append(f"{n} {nd} {ng} 0 0 {n}x L=2u W=20u")
            models.append(f".model {n}x {pol}(level={lv} vto={'0.7' if pol == 'NMOS' else '-0.7'})")
    out.append(types_netlist("types_mos", "MOSFET levels 1/2/3/6, NMOS and PMOS (default parameters); PMOS biased mirrored",
                             ["Vd d 0 0", "Vg g 0 0", "Edp dp 0 d 0 -1", "Egp gp 0 g 0 -1"], mos, models,
                             [".dc Vd -0.5 5 0.5 Vg 0 5 1"]))
    out.append(types_netlist(
        "mesfet_vds0", "MESFET drain current exactly at Vds=0 (and around it)",
        ["Vd d 0 0", "Vg g 0 0"], ["Z1 d g 0 ZN"], [".model ZN NMF(vto=-2 beta=2.5e-3 rd=1 rs=1)"],
        [".dc Vd -0.5 0.5 0.25 Vg -1 0 1"]))
    bs = []
    models = []
    for lv in (8, 49, 14, 54):
        for pol in ("NMOS", "PMOS"):
            n = f"M{pol[0]}{lv}"
            nd, ng = ("d", "g") if pol == "NMOS" else ("dp", "gp")
            bs.append(f"{n} {nd} {ng} 0 0 {n}x L=0.5u W=5u")
            models.append(f".model {n}x {pol}(level={lv})")
    out.append(types_netlist("types_bsim", "BSIM3 (level 8/49) and BSIM4 (14/54), NMOS and PMOS, all-default cards",
                             ["Vd d 0 0", "Vg g 0 0", "Edp dp 0 d 0 -1", "Egp gp 0 g 0 -1"], bs, models,
                             [".dc Vd -0.3 3 0.3 Vg 0 3 0.5"]))
    vd = []
    models = []
    for n, t in [("V1", "VDMOS"), ("V2", "NVDMOS"), ("V3", "PVDMOS"), ("V4", "VDMOS(pchan"), ("V5", "VDMOS(nchan"),
                 ("V6", "VDMOS(pchannel"), ("V7", "VDMOS(nchannel"), ("V8", "VDMOS(oneway"), ("V9", "VDMOS(noiseless"),
                 ("V10", "NMOS(level=1"), ("V11", "NMOS(nvdmos"), ("V12", "PMOS(pvdmos")]:
        pch = t.startswith("P") or "(p" in t
        vd.append(f"M{n} {'dp gp' if pch else 'd g'} 0 {n}x")
        if "(" in t:
            k, extra = t.split("(")
            models.append(f".model {n}x {k}({extra} vto={'-3' if 'p' in extra else '3'} kp=5 rd=10m rs=5m)")
        else:
            models.append(f".model {n}x {t}(vto={'-3' if t.startswith('P') else '3'} kp=5 rd=10m rs=5m)")
    out.append(types_netlist("types_vdmos", "VDMOS model types and channel keywords",
                             ["Vd d 0 0", "Vg g 0 0", "Edp dp 0 d 0 -1", "Egp gp 0 g 0 -1"],
                             vd[:1] + vd[3:9], models[:1] + models[3:9], [".dc Vd -0.8 10 0.8 Vg 0 10 2.5"]))
    out.append(types_netlist("types_vdmos_np", "VDMOS model types NVDMOS and PVDMOS",
                             ["Vd d 0 0", "Vg g 0 0", "Edp dp 0 d 0 -1", "Egp gp 0 g 0 -1"],
                             vd[1:3], models[1:3], [".dc Vd -0.8 10 0.8 Vg 0 10 2.5"]))
    out.append(types_netlist(
        "types_igbt", "IGBT polarity: NIGBT, PIGBT, noiseless",
        ["Vc c 0 0", "Vg g 0 0"], ["Z1 c g 0 IN", "Z2 c g 0 IP", "Z3 c g 0 IQ"],
        [f".model IN NIGBT({IGBT_BASE})", f".model IP PIGBT({IGBT_BASE})", f".model IQ NIGBT({IGBT_BASE} noiseless)"],
        [".dc Vc -15 15 1 Vg -15 15 5"]))
    out.append(types_netlist(
        "types_switch", "Switch model types: SW, VSWITCH, CSW, ISWITCH, noiseless",
        ["V1 a 0 1", "Vc c 0 PWL(0 -2 1m 3 2m -2)", "Ic 0 cc PWL(0 -2m 1m 3m 2m -2m)", "Vs cc 0 0"],
        ["R1 a n1 1k", "S1 n1 0 c 0 S1x", "R2 a n2 1k", "S2 n2 0 c 0 S2x", "R3 a n3 1k", "S3 n3 0 c 0 S3x",
         "R4 a n4 1k", "W4 n4 0 Vs W4x", "R5 a n5 1k", "W5 n5 0 Vs W5x"],
        [".model S1x SW(ron=1 roff=1e6 vt=0.5)", ".model S2x VSWITCH(ron=1 roff=1e6 von=1 voff=0)",
         ".model S3x SW(ron=1 roff=1e6 vt=0.5 noiseless)", ".model W4x CSW(ron=1 roff=1e6 it=0.5m)",
         ".model W5x ISWITCH(ron=1 roff=1e6 ion=1m ioff=0)"],
        [".tran 0 2m 0 1u"]))
    return out


def main():
    outdir = HERE
    stems = []
    for fam in FAMILIES:
        stems += emit(fam, outdir)
    for stem, text in model_types():
        write(os.path.join(outdir, "types", stem + ".cir"), text)
        stems.append(stem)
    print(f"{len(stems)} netlists", file=sys.stderr)


if __name__ == "__main__":
    main()
