#!/usr/bin/env python3
"""Build `params.json` (model-parameter and `.options` keyword tables) from
clean sources and confirm every entry against LTspice by black-box runs.

Provenance (clean-room):

* Candidate names come only from published / permissively licensed sources
  and from our own code and specs:
  - ngspice device and option tables (`src/spicelib/devices/*/*.c`
    `IFparm` arrays, `src/spicelib/analysis/cktsopt.c`). ngspice is
    Modified-BSD licensed (Copyright Regents of the University of California
    and others); only parameter *names* and alias groupings are used.
  - hand lists transcribed from published model manuals (Mextram 504, EKV 2.6,
    Hefner IGBT, SPICE2/SPICE3/HSPICE option lists), see `MANUAL_*` below;
  - string literals in our own device code (`crates/tspice-sim/src/devices`)
    and option handling (`crates/tspice-netlist/src/elab/directives.rs`);
  - identifiers in our behavioural specs (`re/docs/spec/models.md`,
    `options.md`, `_fragments/{models,options}.json`).
* Every candidate is then put to LTspice (`re/scripts/ltspice-run`) on a
  `.model` card, one name per continuation line. LTspice reports each
  unknown name with "Ignoring unknown model parameter" and each bare flag
  given a value with "Syntax error", both with the line number, so one run
  classifies a whole candidate pool for a model family. Flags are confirmed
  with a bare-word card, `.options` the same way (an unknown option is a
  syntax error on its line).
* Alias groups (ngspice redundant names, and the fallback key lists our
  device code reads) are confirmed by simulation: the canonical name and the
  alias, set to the same value, must give identical results, different
  from the result with another value.

usage:
  param_probe.py pool  --ngspice PATH      # candidate pools -> WORK/pool.json
  param_probe.py probe [family ...]        # acceptance runs -> WORK/accept.json
  param_probe.py options                   # .options runs  -> WORK/options.json
  param_probe.py aliases                   # equivalence runs -> WORK/aliases.json
  param_probe.py emit                      # -> crates/tspice-netlist/params.json

WORK defaults to /tmp/param-oracle (override with PARAM_ORACLE_DIR); the
oracle script with LTSPICE_RUN (defaults to re/scripts/ltspice-run).
"""
import concurrent.futures as cf
import glob
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
WORK = os.environ.get("PARAM_ORACLE_DIR", "/tmp/param-oracle")
RUN = os.environ.get("LTSPICE_RUN", os.path.join(ROOT, "re/scripts/ltspice-run"))
OUT = os.path.join(HERE, "params.json")
JOBS = 5

# family key, .model type, base card, ngspice device dirs (alias groups and
# primary candidates). Base cards select the level only.
FAMILIES = [
    ("diode", "D", "", ["dio"]),
    ("diode2", "D", "level=2", ["dio"]),
    ("bjt", "NPN", "", ["bjt"]),
    ("vbic", "NPN", "level=9", ["vbic"]),
    ("mextram", "NPN", "level=504", []),
    ("jfet", "NJF", "", ["jfet", "jfet2"]),
    ("mesfet", "NMF", "", ["mes"]),
    ("mos1", "NMOS", "level=1", ["mos1"]),
    ("mos2", "NMOS", "level=2", ["mos2"]),
    ("mos3", "NMOS", "level=3", ["mos3"]),
    ("bsim1", "NMOS", "level=4", ["bsim1"]),
    ("bsim2", "NMOS", "level=5", ["bsim2"]),
    ("mos6", "NMOS", "level=6", ["mos6"]),
    ("bsim3", "NMOS", "level=8", ["bsim3", "bsim3v32"]),
    ("b3soi", "NMOS", "level=9", ["bsimsoi", "bsim3soi_pd", "bsim3soi_fd", "bsim3soi_dd"]),
    ("ekv", "NMOS", "level=12", []),
    ("bsim4", "NMOS", "level=14", ["bsim4", "bsim4v7"]),
    ("hisimhv", "NMOS", "level=73", ["hisimhv1", "hisimhv2"]),
    ("vdmos", "VDMOS", "", ["vdmos"]),
    ("igbt", "NIGBT", "", []),
    ("sw", "SW", "", ["sw"]),
    ("sw_oneway", "SW", "level=2", ["sw"]),
    ("csw", "CSW", "", ["csw"]),
    ("resistor", "R", "", ["res"]),
    ("capacitor", "C", "", ["cap"]),
    ("ltra", "LTRA", "", ["ltra"]),
    ("txl", "TXL", "", ["txl"]),
    ("cpl", "CPL", "", ["cpl"]),
    ("urc", "URC", "", ["urc"]),
]

# Other selectors that must give the same table as a probed family
# (checked by `probe`, reported in params.json).
VARIANTS = [
    ("bjt", "PNP", ""), ("bjt", "LPNP", ""), ("bjt", "LNPN", ""),
    ("vbic", "NPN", "level=4"), ("mextram", "NPN", "level=2"),
    ("jfet", "PJF", ""), ("mesfet", "PMF", ""),
    ("bsim3", "NMOS", "level=7"), ("bsim3", "NMOS", "level=49"),
    ("bsim4", "NMOS", "level=54"), ("ekv", "NMOS", "level=44"), ("ekv", "NMOS", "level=55"),
    ("mos1", "PMOS", "level=1"), ("vdmos", "NVDMOS", ""), ("vdmos", "PVDMOS", ""),
    ("igbt", "PIGBT", ""), ("sw", "VSWITCH", ""), ("csw", "ISWITCH", ""),
    ("resistor", "RES", ""), ("capacitor", "CAP", ""),
]

# Mextram 504 parameter list (Mextram 504 model definition, NXP/Delft
# reports NL-UR 2000/811 and the 504.x release notes).
MANUAL_MEXTRAM = """level tref dta exmod exphi exavl exsub is ik ver vef bf ibf mlf xibi izeb nzeb
bri ibr vlr xext wavl vavl sfh re rbc rbv rcc rcblx rcbli rcv scrcv ihc axi cje vde pe xcje cbeo
cjc vdc pc xp mc xcjc cbco mtau taue taub tepi taur deg xrec aqbo ae ab aepi aex ac acbl dvgbf
dvgbr vgb vgc vgj vgzeb avgeb tvgeb dvgte dais af kf kfn kavl kc ke ftaun iss iks cjs vds ps vgs
as asub rth cth ath multi type gmin""".split()

# EKV 2.6 MOS model parameter list (Bucher, Lallement, Enz, Theodoloz,
# Krummenacher, "The EPFL-EKV MOSFET Model Equations for Simulation", 1998).
MANUAL_EKV = """cox xj dw dl vto gamma phi kp e0 ucrit tox nsub vfb uo vmax theta lambda weta
leta q0 lk iba ibb ibn tcv bex ucex ibbt avto akp agamma kf af hdif rsh rsc rdc jsw cj cjsw
pb pbsw mj mjsw js fc xqc nqs satlim ekvint np ns updatelevel tnom eg""".split()

# Hefner IGBT model parameters (A. R. Hefner, D. M. Diebolt, "An
# experimentally verified IGBT model implemented in the Saber circuit
# simulator", IEEE Trans. Power Electron. 9(5), 1994; same names as the
# PSpice IGBT model).
MANUAL_IGBT = "agd area bvf bvn cgs coxd jsne kf kp mun mup nb tau theta vt vtd wb tnom".split()

# Switch and line extras commonly documented for SPICE derivatives.
MANUAL_MISC = """vt vh it ih ron roff vser ilimit epsilon level oneway noiseless rsh narrow
short tc1 tc2 tce defw defl tnom tref r c l g len rel abs nocontrol steplimit
nosteplimit lininterp quadinterp mixedinterp compactrel compactabs truncnr truncdontcut
k fmax rperl cperl isperl rsperl lumps""".split()

# SPICE2 / SPICE3 / PSpice / HSPICE `.options` names (SPICE2G6 user's guide,
# SPICE3 user's manual, PSpice reference, HSPICE reference).
MANUAL_OPTIONS = """abstol reltol vntol chgtol trtol gmin pivtol pivrel itl1 itl2 itl3 itl4 itl5
itl6 temp tnom defl defw defad defas method maxord numdgt cptime limpts limtim lvlcod lvltim
acct list node nomod nopage opts noecho keepopinfo savecurrents srcsteps gminsteps gshunt
cshunt rshunt maxstep plotwinsize baudrate delay fastaccess flagloads gfarad gfloat measdgt
noopiter ptrantau ptranmax topologycheck thev_induc sstol startup trytocompact nomarch
meascplxfmt minsteps solver maxclocks maxsteps sampleclock referencenode cshuntintern
debugtran allow_ambiguous_models trap gear modtrap expand widthlimit wordlength bypass
noinit post probe absvar relv relvar vfloor ingold dcon dcstep converge gramp vlimit
xmu lvltim maxiter nojunc autostop""".split()


# `.options` names documented in public simulator manuals, one list per
# source (transcribed from the manuals' option tables/chapters).
OPTION_MANUALS = {
    # SPICE2G6 User's Guide (Vladimirescu et al., UC Berkeley), .OPTIONS card
    "spice2g6": """acct list nomod nopage node opts gmin reltol abstol vntol trtol chgtol pivtol
        pivrel numdgt tnom itl1 itl2 itl3 itl4 itl5 itl6 cptime limtim limpts lvlcod lvltim
        method maxord defl defw defad defas""",
    # SPICE3F5 User's Manual (T. Quarles), .OPTIONS
    "spice3f5": """abstol chgtol defad defas defl defw gmin itl1 itl2 itl3 itl4 itl5 keepopinfo
        pivrel pivtol reltol temp tnom trtol vntol acct list nomod nopage node opts method
        maxord trytocompact badmos3 noopiter gminsteps srcsteps""",
    # ngspice User's Manual, chapter "Simulator Variables (.options)"
    "ngspice-manual": """abstol badmos3 chgtol defad defas defl defw gmin gminsteps gminfactor itl1
        itl2 itl3 itl4 itl5 itl6 keepopinfo maxevtiter maxopalter method maxord noopalter
        noopiter noopac pivrel pivtol ramptime reltol rshunt cshunt srcsteps temp tnom trtol
        vntol xmu interp autostop scale seed seedinfo noacct noinit norefvalue nosubckt list
        node opts acct warn maxwarns savecurrents sparse klu indverbosity newtrunc lteabstol
        ltereltol ltetrtol klu_memgrow_factor""",
    # HSPICE Reference Manual: Commands and Control Options, .OPTION index
    "hspice": """absh absi absmos abstol absv absvar absvdc acct accurate acout alt999 altcc
        altchk appendall artist aspec autostop badchr beep binprnt biaschk bkpsiz brief bypass
        bytol captab cds chgtol cmiflag co converge cptime cscal csdf cshdc cshunt custcmi dcap
        dccap dcfor dchold dcic dcon dcstep dctran defad defas defl defnrd defnrs defpd defps
        defsa defsb defsd defw delmax di diagnostic dlencsdf dv dvdt dvtr epsmin expli expmax
        fast fftout fil_quality fmax fscal ft gdcpath genk geoshrink gmax gmin gmindc gramp
        gscal gshdc gshunt hier_delim icsweep imax imin ingold interp itl1 itl2 itl3 itl4 itl5
        itlptran itlpz itrprt kcltest klim la_freq lennam limpts limtim list lscal lvltim
        macmod maxamp maxord mbypass mcbrief measdgt measfail measout meassort mentor method
        modmonte modsrh montecon mu newtol node noelck nomod nopage nopiv notop nowarn numdgt
        nxx off opfile optcon optlst opts parhier pathnum pivot pivref pivrel pivtol post
        post_version probe psf puretp putmeas pzabs pztol relh reli relin relmos relq reltol
        relv relvar relvdc resmin risetime ritol rmax rmin runlvl scale scalm sda search seed
        slopetol spmodel split_dp statfl symb timeres tnom trcon trtol unwrap vamodel verify
        vfloor vntol warnlimit wl xlscal zuken""",
    # PSpice (OrCAD) Reference Guide, .OPTIONS
    "pspice": """abstol acct advconv autoconverge chgtol cptime defad defas defl defw digdrvf
        digdrvz digerrdefault digerrlimit digfreq diginitstate digiolvl digmntymx digmntyscale
        digovrdrv digtymxscale distribution expand gmin itl1 itl2 itl4 itl5 library limpts list
        nobias node noecho nomod nooutmsg nopage noprbmsg noreuse numdgt opts pivrel pivtol
        preorder reltol rshunt stepgmin threads tnom trtol vntol width""",
    # Spectre Circuit Simulator Reference, `options` statement parameters
    "spectre": """reltol residualtol vabstol iabstol temp tnom tempeffects scale scalem gmin
        gmin_check rforce maxnotes maxwarns digits compatible approx macromodels homotopy
        limit diagnose pivrel pivabs pivotdc checklimitdest save nestlvl currents useprobes
        subcktprobelvl rawfmt rawfile audit dochecklimit vthmod""",
}


def sh(cmd):
    return subprocess.run(cmd, capture_output=True, text=True)


def idents(text):
    return set(re.findall(r"\b[a-z_][a-z0-9_]{0,23}\b", text.lower()))


# ------------------------------------------------------------------ pool
NG_ENTRY = re.compile(r'\b(IOP\w*|IP\w*)\s*\(\s*"([A-Za-z0-9_]+)"\s*,\s*([A-Za-z0-9_]+)\s*,\s*(IF_\w+)')


def ngspice_tables(ng):
    """dir -> {"model": [(name, id, type, redundant)], "inst": [...]}"""
    out = {}
    for f in sorted(glob.glob(os.path.join(ng, "src/spicelib/devices/*/*.c"))):
        d = os.path.basename(os.path.dirname(f))
        src = open(f, errors="replace").read()
        for m in re.finditer(r"IFparm\s+(\w+)\s*\[\s*\]\s*=\s*\{(.*?)\n\s*\}\s*;", src, re.S):
            kind = "model" if m.group(1).endswith("mPTable") else "inst"
            for e in NG_ENTRY.finditer(m.group(2)):
                mac, name, ident, typ = e.groups()
                line_start = m.group(2).rfind("\n", 0, e.start()) + 1
                commented = "/" in m.group(2)[line_start:e.start()]
                out.setdefault(d, {"model": [], "inst": []})[kind].append(
                    (name.lower(), ident, typ, mac.endswith("R"), commented))
    return out


def ngspice_options(ng):
    src = open(os.path.join(ng, "src/spicelib/analysis/cktsopt.c")).read()
    return {m.group(1).lower(): m.group(2) for m in
            re.finditer(r'\{\s*"([A-Za-z0-9_]+)"\s*,\s*OPT\w*\s*,\s*IF_SET\s*\|\s*IF_(\w+)', src)}


def sim_literals():
    out = set()
    for f in glob.glob(os.path.join(ROOT, "crates/tspice-sim/src/devices/**/*.rs"), recursive=True):
        out |= set(re.findall(r'"([a-z_][a-z0-9_]{0,23})"', open(f).read()))
    return out


def sim_alias_hints():
    """Name lists our device code treats as one parameter: fallback key
    lists (`&["vaf", "va"]`) and `NAME_MAP` renames."""
    groups = []
    for f in glob.glob(os.path.join(ROOT, "crates/tspice-sim/src/devices/**/*.rs"), recursive=True):
        src = open(f).read()
        for m in re.finditer(r'&\[\s*("[a-z0-9_]+"(?:\s*,\s*"[a-z0-9_]+")+)\s*,?\s*\]', src):
            groups.append(re.findall(r'"([a-z0-9_]+)"', m.group(1)))
        for m in re.finditer(r'mp\(\s*\w+\s*,\s*"([a-z0-9_]+)"\s*,\s*mp\(\s*\w+\s*,\s*"([a-z0-9_]+)"', src):
            groups.append([m.group(1), m.group(2)])
        for m in re.finditer(r"const NAME_MAP[^=]*=\s*&\[(.*?)\];", src, re.S):
            groups += [list(t) for t in re.findall(r'\(\s*"([a-z0-9_]+)"\s*,\s*"([a-z0-9_]+)"\s*\)', m.group(1))]
    return groups


def spec_idents(files):
    out = set()
    for f in files:
        p = os.path.join(ROOT, f)
        if os.path.exists(p):
            out |= idents(open(p).read())
    return out


def cmd_pool(args):
    ng = args[args.index("--ngspice") + 1]
    tabs = ngspice_tables(ng)
    head = sh(["git", "-C", ng, "log", "-1", "--format=%H %cs"]).stdout.strip()
    model = {}

    def add(name, src):
        if re.fullmatch(r"[a-z_][a-z0-9_]*", name) and name != "level":
            model.setdefault(name, set()).add(src)

    for d, t in tabs.items():
        for name, _, _, _, _ in t["model"]:
            add(name, f"ngspice:{d}")
        for name, _, _, _, _ in t["inst"]:
            add(name, f"ngspice-inst:{d}")
    for n in MANUAL_MEXTRAM:
        add(n, "manual:mextram")
    for n in MANUAL_EKV:
        add(n, "manual:ekv")
    for n in MANUAL_IGBT:
        add(n, "manual:igbt")
    for n in MANUAL_MISC:
        add(n, "manual:misc")
    for n in sim_literals():
        add(n, "sim")
    for n in spec_idents(["re/docs/spec/models.md", "re/docs/spec/_fragments/models.json",
                          "re/docs/spec/answers.md", "re/docs/spec/elements.md"]):
        add(n, "spec")
    # alias groups: ngspice ids shared by several settable names, per dir
    groups = {}
    for d, t in tabs.items():
        by = {}
        for name, ident, typ, red, com in t["model"]:
            if not com:
                by.setdefault(ident, []).append(name)
        groups[d] = [sorted(set(v), key=v.index) for v in by.values() if len(set(v)) > 1]
    flags = {d: sorted({n for n, _, typ, _, _ in t["model"] if typ == "IF_FLAG"}) for d, t in tabs.items()}
    opts = {}
    for n, k in ngspice_options(ng).items():
        opts.setdefault(n, set()).add("ngspice:cktsopt")
    for n in MANUAL_OPTIONS:
        opts.setdefault(n, set()).add("manual:options")
    for src, names in OPTION_MANUALS.items():
        for n in names.split():
            opts.setdefault(n, set()).add("manual:" + src)
    d = open(os.path.join(ROOT, "crates/tspice-netlist/src/elab/directives.rs")).read()
    for n in re.findall(r'"([a-z_][a-z0-9_]*)"', d):
        opts.setdefault(n, set()).add("netlist")
    for n in spec_idents(["re/docs/spec/options.md", "re/docs/spec/_fragments/options.json"]):
        opts.setdefault(n, set()).add("spec")
    pool = {
        "ngspice": head,
        "model": {k: sorted(v) for k, v in sorted(model.items())},
        "ngspice_alias_groups": groups,
        "ngspice_flags": flags,
        "sim_alias_hints": sim_alias_hints(),
        "options": {k: sorted(v) for k, v in sorted(opts.items())},
    }
    os.makedirs(WORK, exist_ok=True)
    json.dump(pool, open(os.path.join(WORK, "pool.json"), "w"), indent=0)
    print(f"pool: {len(model)} model names, {len(opts)} option names (ngspice {head})")


# ------------------------------------------------------------------ oracle
def run_oracle(path):
    for f in glob.glob(os.path.splitext(path)[0] + ".*"):
        if not f.endswith(".cir"):
            os.remove(f)
    sh([RUN, path])
    log = os.path.splitext(path)[0] + ".log"
    if not os.path.exists(log):
        return ""
    raw = open(log, "rb").read()
    if raw[:2] in (b"\xff\xfe",) or (len(raw) > 1 and raw[1:2] == b"\x00"):
        return raw.decode("utf-16-le", errors="replace")
    return raw.decode("latin-1")


def run_many(paths):
    with cf.ThreadPoolExecutor(JOBS) as ex:
        return dict(zip(paths, ex.map(run_oracle, paths)))


MSG = re.compile(r"\((\d+)\):\s*(.*)")


def line_messages(log):
    """line number -> list of messages."""
    out = {}
    for ln in log.splitlines():
        m = MSG.search(ln)
        if m and ln.lstrip().upper().startswith("C:\\"):
            out.setdefault(int(m.group(1)), []).append(m.group(2).strip())
    return out


def card_lines(kind, base, names, fmt):
    lines = ["* param probe", f".model PROBE {kind}({base}"]
    first = len(lines) + 1
    for n in names:
        lines.append("+ " + fmt(n))
    lines.append("+ )")
    lines += ["V1 a 0 1", "R1 a 0 1", ".op", ".end"]
    return "\n".join(lines) + "\n", first


def classify(log, first, names):
    msgs = line_messages(log)
    res = {}
    for i, n in enumerate(names):
        m = msgs.get(first + i, [])
        if not m:
            res[n] = "ok"
        elif any("unknown model parameter" in x.lower() for x in m):
            res[n] = "unknown"
        elif any("syntax error" in x.lower() for x in m):
            res[n] = "syntax"
        else:
            res[n] = "other:" + m[0]
    return res


def probe_family(fam, kind, base, names):
    d = os.path.join(WORK, "accept")
    os.makedirs(d, exist_ok=True)
    tag = f"{fam}_{kind}_{base.replace('=', '')}".lower()
    # 1. value probe
    p1 = os.path.join(d, tag + "_val.cir")
    txt, first = card_lines(kind, base, names, lambda n: f"{n}=1")
    open(p1, "w").write(txt)
    return p1, first


def probe_clean(specs, names):
    """Value-probe `names` for each (fam, kind, base) in `specs`. A flag given
    a value is a syntax error and LTspice then skips checking some of the
    following lines, so syntax-error names are dropped and the run repeated
    until clean. Returns fam -> (classification, syntax names, last log)."""
    todo = {s: list(names) for s in specs}
    syntax = {s: [] for s in specs}
    final = {}
    for _ in range(8):
        if not todo:
            break
        jobs = {}
        for s, ns in todo.items():
            p, first = probe_family(s[0], s[1], s[2], ns)
            jobs[p] = (s, first, ns)
        logs = run_many(list(jobs))
        nxt = {}
        for p, (s, first, ns) in jobs.items():
            r = classify(logs[p], first, ns)
            syn = [n for n, v in r.items() if v == "syntax"]
            bad = [n for n, v in r.items() if v.startswith("other")]
            if bad:
                print(f"{s}: dropping {bad}")
                nxt[s] = [n for n in ns if n not in bad]
            elif syn:
                syntax[s] += syn
                nxt[s] = [n for n in ns if n not in syn]
            else:
                final[s] = (r, sorted(syntax[s]), logs[p], p)
        todo = nxt
    assert not todo, f"probe did not converge: {list(todo)}"
    return final


def cmd_probe(args):
    pool = json.load(open(os.path.join(WORK, "pool.json")))
    # names containing "lev" may be read as a second `level` ("Multiple
    # level parameters with different values" stops the card): probed one
    # per card below
    names = sorted(n for n in pool["model"] if "lev" not in n)
    levlike = sorted(n for n in pool["model"] if "lev" in n)
    fams = [f for f in FAMILIES if not args or f[0] in args]
    acc_path = os.path.join(WORK, "accept.json")
    acc = json.load(open(acc_path)) if os.path.exists(acc_path) else {}
    res = probe_clean([(f[0], f[1], f[2]) for f in fams], names)
    flagjobs = {}
    levjobs = {}
    for fam, kind, base, _ in fams:
        lines = ["* lev probe"] + [f".model L{i} {kind}({base} {n}=1)" for i, n in enumerate(levlike)]
        lines += ["V1 a 0 1", "R1 a 0 1", ".op", ".end"]
        q = os.path.join(WORK, "accept", f"{fam}_lev.cir")
        open(q, "w").write("\n".join(lines) + "\n")
        levjobs[fam] = q
    levlogs = run_many(list(levjobs.values()))
    for (fam, kind, base), (r, syn, log, p) in res.items():
        if "Ignoring unknown" not in log:
            print(f"{fam}: suspicious log (no unknown-parameter messages)")
        msgs = line_messages(levlogs[levjobs[fam]])
        for i, n in enumerate(levlike):
            m = msgs.get(2 + i, [])
            r[n] = "ok" if not m else ("unknown" if "unknown model parameter" in m[0].lower() else "lev:" + m[0])
        acc[fam] = {"kind": kind, "base": base, "value": sorted(n for n, v in r.items() if v == "ok"),
                    "syntax": syn,
                    "other": {n: v for n, v in r.items() if v.startswith("other")}}
    # 2. flag / string re-probe for the names that were syntax errors
    for (fam, kind, base), (r, syn, log, p) in res.items():
        if syn:
            d = os.path.dirname(p)
            lines = ["* flag probe"]
            first2 = len(lines) + 1
            for i, n in enumerate(syn):
                lines.append(f".model F{i} {kind}({base} {n})")
            first3 = len(lines) + 1
            for i, n in enumerate(syn):
                lines.append(f'.model S{i} {kind}({base} {n}="x")')
            lines += ["V1 a 0 1", "R1 a 0 1", ".op", ".end"]
            q = os.path.join(d, os.path.basename(p).replace("_val", "_flag"))
            open(q, "w").write("\n".join(lines) + "\n")
            flagjobs[q] = (fam, syn, first2, first3)
    flogs = run_many(list(flagjobs))
    for q, (fam, syn, f2, f3) in flagjobs.items():
        msgs = line_messages(flogs[q])
        acc[fam]["flag"] = sorted(n for i, n in enumerate(syn) if not msgs.get(f2 + i))
        acc[fam]["string"] = sorted(n for i, n in enumerate(syn) if not msgs.get(f3 + i))
    for fam in acc:
        acc[fam].setdefault("flag", [])
        acc[fam].setdefault("string", [])
    # 3. variants: same accepted sets?
    vs = [v for v in VARIANTS if v[0] in acc and (not args or v[0] in args)]
    vres = probe_clean(vs, names)
    for (fam, kind, base), (r, syn, _, _) in vres.items():
        ok = sorted(n for n, v in r.items() if v == "ok")
        ref = [n for n in acc[fam]["value"] if n not in levlike]
        same = ok == ref and syn == acc[fam]["syntax"]
        acc[fam].setdefault("variants", {})[f"{kind} {base}".strip()] = (
            "same" if same else {"extra": sorted(set(ok) - set(ref)),
                                 "missing": sorted(set(ref) - set(ok)),
                                 "syntax": syn})
    json.dump(acc, open(acc_path, "w"), indent=1)
    for fam in acc:
        a = acc[fam]
        print(f"{fam:10} value={len(a['value']):4} flag={len(a['flag'])} string={len(a['string'])} "
              f"syntax={len(a['syntax'])} other={len(a['other'])} variants={a.get('variants')}"[:300])


# ------------------------------------------------------------------ options
def cmd_options(args):
    pool = json.load(open(os.path.join(WORK, "pool.json")))
    names = sorted(n for n in pool["options"] if len(n) > 1)
    d = os.path.join(WORK, "options")
    os.makedirs(d, exist_ok=True)

    def batch(fmt, tag, subset):
        chunks = [subset[i:i + 400] for i in range(0, len(subset), 400)]
        jobs = {}
        for k, ch in enumerate(chunks):
            lines = ["* option probe"]
            first = len(lines) + 1
            lines += [".options " + fmt(n) for n in ch]
            lines += ["V1 a 0 1", "R1 a 0 1", ".op", ".end"]
            p = os.path.join(d, f"{tag}{k}.cir")
            open(p, "w").write("\n".join(lines) + "\n")
            jobs[p] = (ch, first)
        logs = run_many(list(jobs))
        res = {}
        for p, (ch, first) in jobs.items():
            msgs = line_messages(logs[p])
            for i, n in enumerate(ch):
                res[n] = msgs.get(first + i, [])
        return res

    val = batch(lambda n: f"{n}=1", "val", names)
    bare = batch(lambda n: n, "bare", names)
    # options that only take one of a few words (spec tables: "enum: a, b")
    enums = {}
    spec = os.path.join(ROOT, "re/docs/spec/options.md")
    if os.path.exists(spec):
        for m in re.finditer(r"^\| *([a-z_0-9]+) *\|[^|\n]*\| *enum: *([a-z_0-9]+)", open(spec).read(), re.M):
            enums[m.group(1)] = m.group(2)
    rej = [n for n in names if val[n] and bare[n] and n in enums]
    enum_ok = batch(lambda n: f"{n}={enums[n]}", "enum", rej) if rej else {}
    for n in rej:
        if not enum_ok[n]:
            val[n] = []
    # a word value parses for every valued option; it fails at run time
    # ("No such parameter defined") unless the option takes text, so each
    # valued option gets its own run
    valued = [n for n in names if not val[n]]
    jobs = {}
    for n in valued:
        p = os.path.join(d, f"word_{n}.cir")
        open(p, "w").write(f"* option word probe\nV1 a 0 1\nR1 a 0 1\n.options {n}=xyzzy\n.op\n.end\n")
        jobs[p] = n
    wlogs = run_many(list(jobs))
    word = {n: "No such parameter defined" not in wlogs[p] for p, n in jobs.items()}
    out = {}
    for n in names:
        v_ok, b_ok = not val[n], not bare[n]
        if not (v_ok or b_ok):
            continue
        if b_ok and not v_ok:
            kind = "flag"
        elif v_ok and not b_ok:
            kind = "text" if word[n] else "number"
        else:
            kind = "number-or-flag"
        out[n] = kind
    json.dump(out, open(os.path.join(WORK, "options.json"), "w"), indent=1)
    print(f"{len(out)} options accepted out of {len(names)} candidates")
    for k in ("flag", "text", "number", "number-or-flag"):
        print(k, sorted(n for n, v in out.items() if v == k))


# ------------------------------------------------------------------ aliases
# Per-family transient bench: `{k}` numbers the copy, `{M}` is its model.
# Output node o{k}; `.temp 60` so that tnom-like names have an effect.
_PULSE = "PULSE({lo} {hi} 0 1n 1n 50n 100n)"
BENCH = {
    "diode": ("cjo=5p", "V{k} a{k} 0 " + _PULSE.format(lo=-2, hi=1) + "\nR{k} a{k} o{k} 100\nD{k} o{k} 0 {M}"),
    "bjt": ("bf=100 cje=1p cjc=1p cjs=10p tf=1n",
            "V{k} a{k} 0 " + _PULSE.format(lo=0, hi=1) + "\nRb{k} a{k} b{k} 1k\nVc{k} c{k} 0 5\n"
            "Rc{k} c{k} o{k} 1k\nQ{k} o{k} b{k} 0 {M}"),
    "jfet": ("cgs=1p cgd=1p",
             "V{k} g{k} 0 " + _PULSE.format(lo=-2, hi=0) + "\nVd{k} d{k} 0 5\nRd{k} d{k} o{k} 1k\n"
             "J{k} o{k} g{k} 0 {M}"),
    "mesfet": ("cgs=1p cgd=1p",
               "V{k} g{k} 0 " + _PULSE.format(lo=-2, hi=0) + "\nVd{k} d{k} 0 5\nRd{k} d{k} o{k} 1k\n"
               "Z{k} o{k} g{k} 0 {M}"),
    "mos": ("tox=2e-8",
            "V{k} g{k} 0 " + _PULSE.format(lo=0, hi=2) + "\nVd{k} d{k} 0 3\nRd{k} d{k} o{k} 1k\n"
            "M{k} o{k} g{k} 0 0 {M} L=10u W=10u AD=20p AS=20p PD=40u PS=40u"),
    "vdmos": ("cgs=1n cgdmax=1n cgdmin=0.1n",
              "V{k} s{k} 0 " + _PULSE.format(lo=0, hi=5) + "\nRg{k} s{k} g{k} 100\nVd{k} d{k} 0 10\n"
              "Rd{k} d{k} o{k} 10\n"
              "M{k} o{k} g{k} 0 {M}"),
    "igbt": ("",
             "V{k} g{k} 0 " + _PULSE.format(lo=0, hi=10) + "\nVd{k} d{k} 0 10\nRd{k} d{k} o{k} 10\n"
             "Z{k} o{k} g{k} 0 {M}"),
    "resistor": ("rsh=100 tc1=0.01", "V{k} a{k} 0 1\nR{k} a{k} o{k} {M} l=10u\nRl{k} o{k} 0 1k"),
    "resistor_value": ("tc1=0.01", "V{k} a{k} 0 1\nR{k} a{k} o{k} {M} 1k\nRl{k} o{k} 0 1k"),
    # DC sweep of a shared gate source (floating-body SOI does not settle
    # in the transient bench)
    "mosdc": ("", "Vd{k} d{k} 0 3\nRd{k} d{k} o{k} 1k\nM{k} o{k} g 0 0 {M} L=10u W=10u"),
    "capacitor": ("tc1=0.01", "V{k} a{k} 0 " + _PULSE.format(lo=0, hi=1) + "\nR{k} a{k} o{k} 1k\n"
                  "C{k} o{k} 0 {M} 1n"),
    "ltra": ("R=0.1 L=1e-7 C=1e-11 len=1", "V{k} a{k} 0 " + _PULSE.format(lo=0, hi=1) +
             "\nR{k} o{k} 0 50\nO{k} a{k} 0 o{k} 0 {M}"),
    "txl": ("R=1 L=1e-7 G=0 C=1e-11 length=1", "V{k} a{k} 0 " + _PULSE.format(lo=0, hi=1) +
            "\nRs{k} a{k} i{k} 50\nR{k} o{k} 0 50\nY{k} i{k} 0 o{k} 0 {M}"),
    "cpl": ("R=0.5 L=2.5e-7 G=0 C=1e-10 length=0.2", "V{k} a{k} 0 " + _PULSE.format(lo=0, hi=1) +
            "\nRs{k} a{k} i{k} 50\nR{k} o{k} 0 50\nP{k} i{k} 0 o{k} 0 {M}"),
}
BENCH_OF = {"diode": "diode", "bjt": "bjt", "vbic": "bjt", "mextram": "bjt", "jfet": "jfet",
            "mesfet": "mesfet", "vdmos": "vdmos", "igbt": "igbt", "resistor": "resistor",
            "capacitor": "capacitor", "ltra": "ltra", "txl": "txl", "cpl": "cpl"}
for _f in ("mos1", "mos2", "mos3", "mos6", "bsim1", "bsim2", "bsim3", "ekv", "bsim4", "hisimhv"):
    BENCH_OF[_f] = "mos"
BENCH_OF["b3soi"] = "mosdc"

# two test values per name (default 1 and 2)
VALUES = {
    "tnom": (0, 60), "tref": (0, 60), "t_measured": (0, 60),
    "cjo": ("1p", "10p"), "cj0": ("1p", "10p"), "cj": ("1p", "10p"),
    "m": (0.3, 0.6), "mj": (0.3, 0.6), "ikf": ("1m", "10m"), "ik": ("1m", "10m"),
    "bv": (1, 1.5), "vb": (1, 1.5), "vaf": (10, 50), "va": (10, 50), "var": (2, 20),
    "ise": ("1e-13", "1e-12"), "c2": ("1e-13", "1e-12"), "isc": ("1e-13", "1e-12"),
    "c4": ("1e-13", "1e-12"), "vje": (0.6, 0.9), "pe": (0.6, 0.9), "mje": (0.3, 0.5),
    "me": (0.3, 0.5), "vjc": (0.6, 0.9), "pc": (0.6, 0.9), "mjc": (0.3, 0.5), "mc": (0.3, 0.5),
    "cjs": ("1p", "10p"), "ccs": ("1p", "10p"), "vjs": (0.3, 1.5), "ps": (0.3, 1.5),
    "mjs": (0.3, 0.5), "ms": (0.3, 0.5), "xti": (2, 5), "pt": (2, 5),
    "vto": (-1, -2), "vt0": (-1, -2), "uo": (300, 600), "u0": (300, 600),
    "vth0": (0.4, 0.6), "vtho": (0.4, 0.6), "lvth0": (0.5, 1), "lvtho": (0.5, 1),
    "wvth0": (0.5, 1), "wvtho": (0.5, 1), "pvth0": (5, 10), "pvtho": (5, 10), "ksubthres": (0.1, 0.3), "subthres": (0.1, 0.3),
    "eais": (1.0, 1.3), "eaic": (1.0, 1.3), "narrow": ("0.2u", "0.5u"), "dw": ("0.2u", "0.5u"),
    "tc1": (0.01, 0.03), "tc1r": (0.01, 0.03), "tc2": ("1e-4", "3e-4"), "tc2r": ("1e-4", "3e-4"),
    "lint": ("0.1u", "0.5u"), "ld": ("0.1u", "0.5u"), "wint": ("0.5u", "2u"), "wd": ("0.5u", "2u"),
    "nch": ("1e17", "4e17"), "npeak": ("1e17", "4e17"), "nj": (1, 2), "jsw": ("1e-9", "1e-8"),
    "jssw": ("1e-9", "1e-8"), "igmod": (0, 1), "igbmod": (0, 1),
    "defw": ("1u", "3u"), "pbsw": (0.6, 0.9), "php": (0.6, 0.9), "r": (2, 5), "scale": (2, 5),
    "cgs": ("1n", "3n"), "cgso": ("1n", "3n"), "w": ("1u", "3u"), "l": ("1e-7", "2e-7"), "len": (1, 2), "length": (1, 2),
}
# Pairs suggested by differential failures of our own conformance circuits
# (turbo-spice treated them as two parameters, LTspice's golden output
# behaves as one: coverage/models bsim3_ac2, res_temp1, vdmos_ac1).
BENCH_FOR = {("resistor", "r"): "resistor_value"}
EXTRA_FOR = {("bsim3", "pbsw"): "cjsw=5e-10"}
CONFORMANCE_HINTS = {
    "bsim3": [["pbsw", "php"]],
    "resistor": [["r", "scale"]],
    "vdmos": [["cgs", "cgso"]],
}
MOS_VTO = {"mos1", "mos2", "mos3", "mos6", "vdmos"}


def candidate_groups(pool, fam, dirs, accepted):
    """Union of ngspice alias groups, our code's fallback key lists, and
    0/o spelling twins, restricted to names LTspice accepts for `fam`."""
    raw = []
    for d in dirs:
        raw += pool["ngspice_alias_groups"].get(d, [])
    raw += pool["sim_alias_hints"]
    raw += CONFORMANCE_HINTS.get(fam, [])
    raw += [[n, n.replace("0", "o")] for n in accepted if "0" in n]
    raw += [[n, n.replace("o", "0")] for n in accepted if "o" in n]
    parent = {}

    def find(x):
        while parent.get(x, x) != x:
            x = parent[x]
        return x
    for g in raw:
        g = [n for n in dict.fromkeys(g) if n in accepted]
        for n in g[1:]:
            a, b = find(g[0]), find(n)
            if a != b:
                parent[b] = a
    groups = {}
    for n in accepted:
        groups.setdefault(find(n), []).append(n)
    return [sorted(g) for g in groups.values() if len(g) > 1]


def values_for(fam, name):
    v = VALUES.get(name, (1, 2))
    if name in ("vto", "vt0") and fam in MOS_VTO:
        v = (0.5, 1) if fam != "vdmos" else (2, 3)
    return v


MEAS = re.compile(r"^(m\d+[ab]):.*?=\s*([-+0-9.eE]+)", re.M)


def cmd_aliases(args):
    pool = json.load(open(os.path.join(WORK, "pool.json")))
    acc = json.load(open(os.path.join(WORK, "accept.json")))
    d = os.path.join(WORK, "aliases")
    os.makedirs(d, exist_ok=True)
    jobs = {}
    for fam, kind, base, dirs in FAMILIES:
        if args and fam not in args:
            continue
        accepted = set(acc[fam]["value"])
        for gi, g in enumerate(candidate_groups(pool, fam, dirs, accepted)):
            if fam not in BENCH_OF:
                jobs[(fam, tuple(g))] = None
                continue
            extra, tmpl = BENCH[BENCH_FOR.get((fam, g[0]), BENCH_OF[fam])]
            extra += " " + EXTRA_FOR.get((fam, g[0]), "")
            dc = BENCH_OF[fam] == "mosdc"
            lines = [f"* alias probe {fam} {g}", ".temp 60", ".options numdgt=16 plotwinsize=0"]
            if dc:
                lines.append("Vg g 0 0")
            copies = []
            k = 0
            for vi in range(2):
                for n in g:
                    v = values_for(fam, g[0])[vi]
                    lines.append(tmpl.replace("{k}", str(k)).replace("{M}", f"M{k}"))
                    lines.append(f".model M{k} {kind}({base} {extra} {n}={v})")
                    if dc:
                        lines.append(f".meas dc m{k}a FIND V(o{k}) AT 1.5")
                        lines.append(f".meas dc m{k}b FIND V(o{k}) AT 0.8")
                    else:
                        lines.append(f".meas tran m{k}a FIND V(o{k}) AT 30n")
                        lines.append(f".meas tran m{k}b INTEG V(o{k})")
                    copies.append((vi, n, k))
                    k += 1
            lines += [".dc Vg 0 2 0.05" if dc else ".tran 0 200n 0 0.5n", ".end"]
            p = os.path.join(d, f"{fam}_{gi}.cir")
            open(p, "w").write("\n".join(lines) + "\n")
            jobs[(fam, tuple(g))] = (p, copies)
    logs = run_many([j[0] for j in jobs.values() if j])
    out_path = os.path.join(WORK, "aliases.json")
    out = json.load(open(out_path)) if os.path.exists(out_path) else {}
    for k in [k for k in out if k.split(":")[0] in {f for f, _ in jobs}]:
        del out[k]
    for (fam, g), j in jobs.items():
        key = f"{fam}:{'/'.join(g)}"
        if not j:
            out[key] = {"status": "no-bench"}
            continue
        p, copies = j
        meas = {m: float(v) for m, v in MEAS.findall(logs[p])}
        res = {}
        for vi, n, k in copies:
            a, b = meas.get(f"m{k}a"), meas.get(f"m{k}b")
            res[(vi, n)] = None if a is None or b is None else (a, b)
        if any(v is None for v in res.values()):
            out[key] = {"status": "failed", "log": p}
            continue

        def same(x, y):
            return all(abs(u - w) <= 1e-12 + 1e-9 * max(abs(u), abs(w)) for u, w in zip(x, y))
        # partition members by identical results at both values
        classes = []
        for n in g:
            for c in classes:
                if same(res[(0, c[0])], res[(0, n)]) and same(res[(1, c[0])], res[(1, n)]):
                    c.append(n)
                    break
            else:
                classes.append([n])
        observed = {n: not same(res[(0, n)], res[(1, n)]) for n in g}
        if len(classes) == 1 and observed[g[0]]:
            out[key] = {"status": "alias", "classes": classes}
        elif len(classes) == 1:
            out[key] = {"status": "unobserved", "classes": classes}
        else:
            out[key] = {"status": "split", "classes": classes,
                        "observed": [n for n in g if observed[n]]}
    json.dump(out, open(out_path, "w"), indent=1)
    for k, v in out.items():
        if k.split(":")[0] not in {f for f, _ in jobs}:
            continue
        print(k, v["status"], v.get("classes", ""), v.get("observed", ""))


# ------------------------------------------------------------------ instances
# family -> instance line ({k} numbers the line, {p} is the parameter);
# families without a model card use their own element line.
INSTANCE = {
    "diode": "D{k} a 0 PROBE {p}", "diode2": "D{k} a 0 PROBE {p}",
    "bjt": "Q{k} a a 0 PROBE {p}", "vbic": "Q{k} a a 0 PROBE {p}", "mextram": "Q{k} a a 0 PROBE {p}",
    "jfet": "J{k} a a 0 PROBE {p}", "mesfet": "Z{k} a a 0 PROBE {p}",
    "vdmos": "M{k} a a 0 PROBE {p}", "igbt": "Z{k} a a 0 PROBE {p}",
    "sw": "S{k} a 0 a 0 PROBE {p}", "sw_oneway": "S{k} a 0 a 0 PROBE {p}",
    "csw": "W{k} a 0 V1 PROBE {p}", "resistor": "R{k} a 0 PROBE 1k {p}",
    "capacitor": "C{k} a 0 PROBE 1n {p}", "ltra": "O{k} a 0 b 0 PROBE {p}",
    "txl": "Y{k} a 0 b 0 PROBE {p}", "cpl": "P{k} a 0 b 0 PROBE {p}",
    "urc": "U{k} a b 0 PROBE L=1m {p}",
    "inductor": "L{k} a 0 1u {p}", "tline": "T{k} a 0 b 0 Td=1n Z0=50 {p}",
}
for _f in ("mos1", "mos2", "mos3", "mos6", "bsim1", "bsim2", "bsim3", "b3soi", "ekv", "bsim4", "hisimhv"):
    INSTANCE[_f] = "M{k} a a 0 0 PROBE {p}"


def cmd_instances(args):
    pool = json.load(open(os.path.join(WORK, "pool.json")))
    names = sorted(n for n in pool["model"] if "lev" not in n or n == "nlev")
    fams = {f: (k, b) for f, k, b, _ in FAMILIES}
    fams["inductor"] = ("", "")
    fams["tline"] = ("", "")
    d = os.path.join(WORK, "instances")
    os.makedirs(d, exist_ok=True)

    def run(fmt, tag, subset):
        jobs = {}
        for fam, (kind, base) in fams.items():
            if args and fam not in args:
                continue
            ns = subset[fam] if isinstance(subset, dict) else subset
            if not ns:
                continue
            lines = ["* instance probe", "V1 a 0 1", "R1 a 0 1", "R2 b 0 1"]
            if kind:
                lines.append(f".model PROBE {kind}({base})")
            first = len(lines) + 1
            lines += [INSTANCE[fam].replace("{k}", str(i)).replace("{p}", fmt(n)) for i, n in enumerate(ns)]
            lines += [".op", ".end"]
            p = os.path.join(d, f"{fam}_{tag}.cir")
            open(p, "w").write("\n".join(lines) + "\n")
            jobs[p] = (fam, ns, first)
        logs = run_many(list(jobs))
        out = {}
        for p, (fam, ns, first) in jobs.items():
            msgs = line_messages(logs[p])
            out[fam] = {n: msgs.get(first + i, []) for i, n in enumerate(ns)}
        return out

    val = run(lambda n: f"{n}=1", "val", names)
    other = {f: [n for n, m in r.items() if m and not any(x.startswith("Unknown parameter") for x in m)]
             for f, r in val.items()}
    bare = run(lambda n: n, "bare", other)
    out_path = os.path.join(WORK, "instances.json")
    out = json.load(open(out_path)) if os.path.exists(out_path) else {}
    for fam, r in val.items():
        out[fam] = {"value": sorted(n for n, m in r.items() if not m),
                    "flag": sorted(n for n, m in bare.get(fam, {}).items() if not m),
                    "other": {n: r[n][0] for n in other[fam] if bare.get(fam, {}).get(n)}}
        print(f"{fam:10} value={len(out[fam]['value'])} flag={out[fam]['flag']} other={len(out[fam]['other'])}")
    json.dump(out, open(out_path, "w"), indent=1)


# ------------------------------------------------------------------ emit
# our device code per family: the canonical name of an alias group is the
# member this code reads
SIM_FILES = {
    "diode": ["diode.rs", "junction.rs"], "diode2": ["diode.rs"], "bjt": ["bjt.rs"],
    "vbic": ["vbic.rs"], "mextram": ["mextram.rs"], "jfet": ["jfet.rs"], "mesfet": ["mesfet.rs"],
    "mos1": ["mos.rs", "mos_eq.rs", "mos_charge.rs"], "mos2": ["mos.rs", "mos_eq.rs", "mos_charge.rs"],
    "mos3": ["mos.rs", "mos_eq.rs", "mos_charge.rs"], "mos6": ["mos.rs", "mos_eq.rs", "mos_charge.rs"],
    "bsim1": ["bsim12/"], "bsim2": ["bsim12/"], "bsim3": ["bsim3/"], "bsim4": ["bsim4/"],
    "b3soi": ["bsimsoi/"], "ekv": ["ekv.rs"], "hisimhv": ["hisimhv/"], "vdmos": ["vdmos.rs"],
    "igbt": ["igbt.rs"], "sw": ["switch.rs"], "sw_oneway": ["switch.rs"], "csw": ["switch.rs"],
    "resistor": ["passive.rs"], "capacitor": ["passive.rs"], "ltra": ["ltra.rs"], "txl": ["txl.rs"],
    "cpl": ["cpl.rs"], "urc": ["urc.rs"],
}


def family_literals(fam):
    base = os.path.join(ROOT, "crates/tspice-sim/src/devices")
    files = [os.path.join(base, "mod.rs"), os.path.join(base, "bsim_common.rs")]
    for f in SIM_FILES.get(fam, []):
        files += glob.glob(os.path.join(base, f, "**/*.rs"), recursive=True) if f.endswith("/") else [os.path.join(base, f)]
    out = set()
    for f in files:
        if os.path.exists(f):
            out |= set(re.findall(r'"([a-z_][a-z0-9_]*)"', open(f).read()))
    return out


def cmd_emit(args):
    pool = json.load(open(os.path.join(WORK, "pool.json")))
    acc = json.load(open(os.path.join(WORK, "accept.json")))
    ali = json.load(open(os.path.join(WORK, "aliases.json")))
    inst = json.load(open(os.path.join(WORK, "instances.json")))
    opts = json.load(open(os.path.join(WORK, "options.json")))
    fams = {}
    evidence = {}
    for fam, kind, base, dirs in FAMILIES:
        a = acc[fam]
        primary = {}
        for d in dirs:
            for g in pool["ngspice_alias_groups"].get(d, []):
                for i, n in enumerate(g):
                    primary.setdefault(n, i)
        lits = family_literals(fam)
        groups = []
        for key, r in ali.items():
            f, members = key.split(":", 1)
            if f != fam:
                continue
            evidence[key] = r["status"]
            if r["status"] in ("alias", "unobserved"):
                groups.append(members.split("/"))
            elif r["status"] == "split":
                groups += [c for c in r["classes"] if len(c) > 1]
        grouped = {n for g in groups for n in g}
        params = []
        for g in groups:
            read = [n for n in g if n in lits]
            cands = read or g
            canon = sorted(cands, key=lambda n: (primary.get(n, 99), n))[0]
            params.append([canon] + sorted(n for n in g if n != canon))
        params += [[n] for n in a["value"] if n not in grouped]
        params.sort()
        fams[fam] = {"model": kind, "base": base,
                     "variants": sorted(a.get("variants", {})),
                     "params": params, "flags": a["flag"],
                     "instance": inst.get(fam, {}).get("value", [])}
    for fam in ("inductor", "tline"):
        fams[fam] = {"model": "", "base": "", "variants": [], "params": [], "flags": [],
                     "instance": inst[fam]["value"]}
    accepted = {n for f in fams.values() for g in f["params"] for n in g} | \
        {n for f in fams.values() for n in f["flags"] + f["instance"]}
    found = {}
    for n in sorted(accepted):
        tags = sorted({t.split(":")[0].replace("ngspice-inst", "ngspice") for t in pool["model"].get(n, [])})
        if "ngspice" not in tags:
            found.setdefault("+".join(tags), []).append(n)
    doc = {
        "about": "LTspice-accepted .model parameter names (canonical first, then aliases), "
                 "bare model flags, instance parameter names and .options keywords. Generated "
                 "by crates/tspice-netlist/param_probe.py: candidates from ngspice tables "
                 "(Modified BSD), published model manuals, our device code and specs; every "
                 "name confirmed by black-box LTspice runs.",
        "oracle": "LTspice 26.1.1",
        "ngspice": pool["ngspice"],
        "families": fams,
        "alias_evidence": dict(sorted(evidence.items())),
        "names_not_in_ngspice": found,
        "options": dict(sorted(opts.items())),
        "option_sources": {n: [t for t in pool["options"].get(n, []) if t != "spec"] or ["spec"]
                           for n in sorted(opts)},
    }
    txt = json.dumps(doc, indent=1)
    # one line per short list
    txt = re.sub(r"\[\s*((?:\"[^\"]*\",?\s*)+)\]",
                 lambda m: "[" + ", ".join(re.findall(r"\"[^\"]*\"", m.group(1))) + "]", txt)
    open(OUT, "w").write(txt + "\n")
    print("wrote", OUT, sum(len(f["params"]) for f in fams.values()), "parameter groups")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    {"pool": cmd_pool, "probe": cmd_probe, "options": cmd_options, "aliases": cmd_aliases,
     "instances": cmd_instances, "emit": cmd_emit}[cmd](sys.argv[2:])
