#!/usr/bin/env python3
"""Mechanical C -> Rust translation of SPICE device code (statement level).

c2rs.py PREFIX FILE.c START END [--decls]  -> Rust on stdout
Translates lines START..END (1-based, inclusive). Declarations found
in the range are hoisted to `let mut name: f64 = 0.0;` lines (printed first
with --decls). Unsupported constructs are left as `/*C2RS: ...*/` markers or
produce compile errors to be fixed by hand.
"""
import re, sys

P = sys.argv[1]
path = sys.argv[2]
start, end = int(sys.argv[3]), int(sys.argv[4])
want_decls = "--decls" in sys.argv
KW = {"type","mod","ref","in","as","fn","loop","match","move","use","box","self","super","crate","impl","trait","struct","enum","let","mut","where","while","for","if","else","return","static","const","pub","unsafe","extern","dyn","yield","async","await","try","gen","override","final","abstract","macro","virtual","priv","become","do","typeof","unsized"}
STRUCTVARS = {"here": "here", "model": "model", "pParam": "pParam", "mod": "model", "inst": "here", "modelMKS": "modelMKS", "hereMKS": "hereMKS"}

lines = open(path, encoding="latin-1").read().split("\n")
src = "\n".join(lines[start-1:end])
# drop preprocessor lines
src = src.replace("\\\n", " ")
src = "\n".join(l for l in src.split("\n") if not l.strip().startswith("#"))

TOK = re.compile(r"""
 (?P<ws>\s+)
|(?P<com>/\*.*?\*/|//[^\n]*)
|(?P<num>(?:\d+\.\d*|\.\d+|\d+)(?:[eE][+-]?\d+)?[fFlLuU]*)
|(?P<id>[A-Za-z_]\w*)
|(?P<str>"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')
|(?P<op>->|\+\+|--|\+=|-=|\*=|/=|==|!=|<=|>=|&&|\|\||<<|>>|[-+*/%<>=!&|^~?:;,.(){}\[\]])
""", re.S | re.X)

def tokenize(s):
    out = []
    pos = 0
    while pos < len(s):
        m = TOK.match(s, pos)
        if not m:
            raise SystemExit("tokenize error at: " + s[pos:pos+60])
        pos = m.end()
        k = m.lastgroup
        if k == "ws": 
            if "\n\n" in m.group(): out.append(("nl", ""))
            continue
        out.append((k, m.group()))
    return out

toks = tokenize(src)

def rid(n): return "r#"+n if n in KW else n

# ---- token-level rewriting of member access and pointer derefs ----
import json as _json
import os as _os
_STATES=set(_json.load(open(_os.environ.get('HV_STATES', _os.environ.get('HV_WORK','/tmp/hisimhv_gen')+'/hv_states.json'))))
def strip(n):
    if n.startswith('HSMHV_'):
        r=n[6:]
        return 'n'+r if r[:1].isdigit() else r
    if n.startswith('HSMHV'):
        r=n[5:]
        return 's_'+r if r in _STATES else r
    return n

def rewrite(ts):
    out = []
    i = 0
    while i < len(ts):
        k, v = ts[i]
        # *(ckt->CKTstateN + here->Pxxx)  /  *(ckt->CKTrhs + ...)
        if v == "*" and i+1 < len(ts) and ts[i+1][1] == "(" and i+3 < len(ts) and ts[i+2][1] == "ckt" and ts[i+3][1] == "->":
            j = i+2
            depth = 1; k2 = i+2
            while depth:
                if ts[k2][1] == "(": depth += 1
                elif ts[k2][1] == ")": depth -= 1
                k2 += 1
            inner = ts[i+2:k2-1]
            arr = inner[2][1]
            rest = inner[4:] if len(inner) > 3 and inner[3][1] == "+" else None
            idx = rewrite(rest) if rest is not None else [("id","0")]
            m = re.match(r"CKTstate(\d)", arr)
            if m: base = "ck.st.s[%s]" % m.group(1)
            elif arr == "CKTrhsOld": base = "xo"
            elif arr == "CKTrhs": base = "ck.rhs"
            else: base = "ck." + arr
            out.append(("raw", base + "[" + "".join(t[1] if t[0] != "op" else t[1] for t in idx) + "]"))
            i = k2
            continue
        # *(here->PxxxPtr)
        if v == "*" and i+4 < len(ts) and ts[i+1][1] == "(" and ts[i+2][1] in ("here",) and ts[i+3][1] == "->" and ts[i+5][1] == ")" and ts[i+4][1].endswith("Ptr"):
            out.append(("raw", "mat[h.%s]" % strip(ts[i+4][1])))
            i += 6; continue
        if v == "*" and i+7 < len(ts) and ts[i+1][1] == "(" and ts[i+2][1] == "here" and ts[i+3][1] == "->" and ts[i+4][1].endswith("Ptr") and ts[i+5][1] == "+" and ts[i+6][1] == "1" and ts[i+7][1] == ")":
            out.append(("raw", "matim[h.%s]" % strip(ts[i+4][1])))
            i += 8; continue
        if v == "*" and i+3 < len(ts) and ts[i+1][1] == "here" and ts[i+2][1] == "->" and ts[i+3][1].endswith("Ptr"):
            out.append(("raw", "mat[h.%s]" % strip(ts[i+3][1])))
            i += 4; continue
        if k == "id" and v in STRUCTVARS and i+2 < len(ts) and ts[i+1][1] == "->":
            out.append(("raw", "%s.%s" % (STRUCTVARS[v], rid(strip(ts[i+2][1])))))
            i += 3; continue
        if k == "id" and v == "ckt" and i+2 < len(ts) and ts[i+1][1] == "->":
            f = ts[i+2][1]
            mp = {"CKTtemp": "(ck.p.temp + CONSTCtoK)", "CKTgmin": "ck.p.gmin", "CKTreltol": "ck.p.reltol",
                  "CKTabstol": "ck.p.abstol", "CKTvoltTol": "ck.p.vntol", "CKTnoncon": "ck.noncon",
                  "CKTnomTemp": "(ck.p.tnom + CONSTCtoK)", "CKTdelta": "ck.integ.map(|i| i.h[0]).unwrap_or(0.0)"}
            if f == "CKTag" and i+5 < len(ts) and ts[i+3][1] == "[":
                out.append(("raw", "ag0v" if ts[i+4][1] == "0" else "ck.integ.map(|i| i.ag[%s]).unwrap_or(0.0)" % ts[i+4][1]))
                i += 6; continue
            out.append(("raw", mp.get(f, "ck."+f)))
            i += 3; continue
        if k == "num":
            n = v.rstrip("fFlLuU")
            if re.fullmatch(r"\d+", n): n = n + ".0"
            elif re.fullmatch(r"\d+\.", n): n = n + "0"
            elif re.fullmatch(r"\d+\.[eE][+-]?\d+", n): n = n.replace(".", ".0", 1)
            elif re.fullmatch(r"\.\d+.*", n): n = "0" + n
            elif re.fullmatch(r"\d+[eE][+-]?\d+", n): pass
            out.append(("num", n)); i += 1; continue
        if k == "id" and v == "FABS": out.append(("id", "fabs")); i += 1; continue
        if k == "id" and v == "TRUE": out.append(("id", "1.0")); i += 1; continue
        if k == "id" and v == "FALSE": out.append(("id", "0.0")); i += 1; continue
        if k == "id" and v in KW and not (i > 0 and out and out[-1][1] == "."):
            pass
        out.append((k, v)); i += 1
    # fix float indices like s[0.0]
    res = []
    for t in out:
        res.append(t)
    return res

toks = [t for t in toks]
toks = rewrite(toks)

# ---- statement parser ----
class P_:
    def __init__(s, ts): s.ts = ts; s.i = 0
    def peek(s, o=0):
        j = s.i + o
        return s.ts[j][1] if j < len(s.ts) else None
    def kind(s, o=0):
        j = s.i + o
        return s.ts[j][0] if j < len(s.ts) else None
    def next(s):
        t = s.ts[s.i]; s.i += 1; return t
    def expect(s, v):
        t = s.next()
        if t[1] != v: raise SystemExit("expected %r got %r near %r" % (v, t, s.ctx()))
        return t
    def ctx(s): return " ".join(t[1] for t in s.ts[max(0,s.i-10):s.i+10])

decls = []
TYPES = {"double","int","register","unsigned","long","float","static","char","struct","const"}

def parse_block(p, stop="}"):
    stmts = []
    while p.peek() is not None and p.peek() != stop:
        st = parse_stmt(p)
        if st is not None: stmts.append(st)
    return stmts

def take_until(p, endv):
    """tokens up to (not including) top-level endv"""
    out = []; depth = 0
    while True:
        v = p.peek()
        if v is None: break
        if depth == 0 and v == endv: break
        if v in "([{": depth += 1
        if v in ")]}": depth -= 1
        out.append(p.next())
    return out

def paren(p):
    p.expect("(")
    e = take_until(p, ")")
    p.expect(")")
    return e

def parse_stmt(p):
    k, v = p.kind(), p.peek()
    if k == "com":
        p.next(); return ("com", v)
    if k == "nl":
        p.next(); return ("nl",)
    if v == ";":
        p.next(); return None
    if v == "{":
        p.next(); b = parse_block(p); p.expect("}"); return ("block", b)
    if v == "if":
        p.next(); c = paren(p); s1 = parse_stmt_nc(p)
        # comments between if-body and else
        save = p.i
        coms = []
        while p.kind() in ("com","nl"):
            t = p.next()
            if t[0] == "com": coms.append(("com", t[1]))
        if p.peek() == "else":
            p.next(); s2 = parse_stmt_nc(p)
            return ("if", c, s1, s2, coms)
        p.i = save
        return ("if", c, s1, None, [])
    if v == "while":
        p.next(); c = paren(p); s = parse_stmt_nc(p); return ("while", c, s)
    if v == "for":
        p.next(); p.expect("(")
        a = take_until(p, ";"); p.expect(";")
        b = take_until(p, ";"); p.expect(";")
        c = take_until(p, ")"); p.expect(")")
        s = parse_stmt_nc(p)
        return ("for", a, b, c, s)
    if v == "goto":
        p.next(); lab = p.next()[1]; p.expect(";"); return ("goto", lab)
    if v == "return":
        p.next(); e = take_until(p, ";"); p.expect(";"); return ("return", e)
    if v == "break":
        p.next(); p.expect(";"); return ("raw", "break;")
    if k == "id" and p.peek(1) == ":" and v not in ("default",):
        p.next(); p.next(); return ("label", v)
    if k == "id" and v in TYPES:
        e = take_until(p, ";"); p.expect(";")
        names = []
        ts = [t for t in e if t[1] not in TYPES]
        # split by commas at top level
        cur = []; depth = 0
        parts = []
        for t in ts:
            if t[1] in "([": depth += 1
            if t[1] in ")]": depth -= 1
            if t[1] == "," and depth == 0: parts.append(cur); cur = []
            else: cur.append(t)
        parts.append(cur)
        inits = []
        for pt in parts:
            if not pt: continue
            if pt[0][1] == "*": continue
            nm = pt[0][1]
            if any(t[1] == "[" for t in pt[:2]): continue
            decls.append(nm)
            if len(pt) > 2 and pt[1][1] == "=":
                inits.append(("expr", [("id", nm), ("op", "=")] + pt[2:]))
        return ("seq", inits) if inits else None
    e = take_until(p, ";"); p.expect(";")
    return ("expr", e)

def parse_stmt_nc(p):
    while p.kind() in ("com", "nl"):
        p.next()
    return parse_stmt(p)

# ---- expression emission ----
def toks_str(ts):
    # drop unary plus
    nt = []
    for t in ts:
        if t[1] == "+" and (not nt or nt[-1][1] in ("(", "=", ",", "*", "/", "+", "-", "<", ">", "<=", ">=", "==", "!=", "&&", "||", "?", ":", "+=", "-=", "*=", "/=", "[", "return")):
            continue
        nt.append(t)
    ts = nt
    s = ""
    prev = None
    for k, v in ts:
        if s and (prev and (prev[0] in ("id","num","raw") and k in ("id","num","raw"))):
            s += " "
        elif s and v == "(" and prev and prev[0] in ("id",):
            pass
        elif s and v not in (")", "]", ",", ".", ";") and prev and prev[1] not in ("(", "[", ".", "!", "~") :
            s += " "
        s += v
        prev = (k, v)
    s = re.sub(r"\[(\d+)\.0\]", r"[\1]", s)
    return s

def split_top(ts, sep):
    parts = []; cur = []; depth = 0
    for t in ts:
        if t[1] in "([{": depth += 1
        if t[1] in ")]}": depth -= 1
        if depth == 0 and t[1] == sep: parts.append(cur); cur = []
        else: cur.append(t)
    parts.append(cur)
    return parts

def strip_parens(ts):
    while len(ts) >= 2 and ts[0][1] == "(" and ts[-1][1] == ")":
        depth = 0; ok = True
        for j, t in enumerate(ts):
            if t[1] == "(": depth += 1
            if t[1] == ")": depth -= 1
            if depth == 0 and j < len(ts)-1: ok = False; break
        if not ok: break
        ts = ts[1:-1]
    return ts

CMP = {"<", ">", "<=", ">=", "==", "!="}
def cond(ts):
    ts = strip_parens(ts)
    for op in ("||", "&&"):
        parts = split_top(ts, op)
        if len(parts) > 1:
            return (" %s " % op).join("(" + cond(pt) + ")" if op == "&&" and len(split_top(strip_parens(pt), "||"))>1 else cond(pt) for pt in parts)
    if ts and ts[0][1] == "!":
        return "!(" + cond(ts[1:]) + ")"
    depth = 0
    for t in ts:
        if t[1] in "([": depth += 1
        if t[1] in ")]": depth -= 1
        if depth == 0 and t[1] in CMP:
            return expr(ts)
    if len(ts) == 1 and ts[0][1] in ("true", "false"): return ts[0][1]
    return "truth(" + expr(ts) + ")"

def expr(ts):
    # ternary at top level
    depth = 0
    for j, t in enumerate(ts):
        if t[1] in "([": depth += 1
        if t[1] in ")]": depth -= 1
        if depth == 0 and t[1] == "?":
            # find matching ':'
            d2 = 0; q = 0
            for k in range(j+1, len(ts)):
                if ts[k][1] in "([": d2 += 1
                if ts[k][1] in ")]": d2 -= 1
                if d2 == 0 and ts[k][1] == "?": q += 1
                if d2 == 0 and ts[k][1] == ":":
                    if q == 0:
                        return "if %s { %s } else { %s }" % (cond(ts[:j]), expr(ts[j+1:k]), expr(ts[k+1:]))
                    q -= 1
    # process paren groups recursively for nested ternaries / casts / '!'
    out = []; i = 0
    while i < len(ts):
        t = ts[i]
        if t[1] == "(":
            depth = 1; k = i+1
            while depth:
                if ts[k][1] == "(": depth += 1
                elif ts[k][1] == ")": depth -= 1
                k += 1
            inner = ts[i+1:k-1]
            # cast
            if len(inner) in (1,2) and inner[0][1] in ("double","int","float","long"):
                i = k
                if inner[0][1] == "int":
                    # (int)x -> trunc
                    out.append(("raw", "/*(int)*/"))
                continue
            prev = out[-1] if out else None
            inner_s = expr(inner) if not (prev and prev[0] in ("id","raw") and not prev[1].endswith("*/")) else ", ".join(expr(a) for a in split_top(inner, ",")) if inner else ""
            out.append(("raw", "(" + inner_s + ")"))
            i = k; continue
        if t[1] == "!" and i+1 < len(ts):
            # !x -> !truth(x) for simple operands
            k = i+1
            if ts[k][1] == "(":
                depth = 1; k += 1
                while depth:
                    if ts[k][1] == "(": depth += 1
                    elif ts[k][1] == ")": depth -= 1
                    k += 1
            else:
                k += 1
                while k < len(ts) and ts[k][1] in (".", "->") :
                    k += 2
                if k < len(ts) and ts[k][1] == "(":
                    depth = 1; k += 1
                    while depth:
                        if ts[k][1] == "(": depth += 1
                        elif ts[k][1] == ")": depth -= 1
                        k += 1
            out.append(("raw", "!" + cond(ts[i+1:k])))
            i = k; continue
        out.append(t); i += 1
    return toks_str(out)

def emit_expr_stmt(ts, ind):
    if not ts: return []
    # x++ / x--
    if len(ts) >= 2 and ts[-1][1] in ("++", "--"):
        return [ind + "%s %s= 1.0;" % (toks_str(ts[:-1]), "+" if ts[-1][1]=="++" else "-")]
    if len(ts) >= 2 and ts[0][1] in ("++", "--"):
        return [ind + "%s %s= 1.0;" % (toks_str(ts[1:]), "+" if ts[0][1]=="++" else "-")]
    if ts[0][1] == "printf" and "--printf-msgs" in sys.argv:
        args = split_top(ts[2:-1], ",")
        fmt = args[0][0][1].replace("\\n", "").strip()
        rest = ", ".join(expr(a) for a in args[1:])
        return [ind + "msgs.push(cfmt(%s, &[%s]));" % (fmt, rest)]
    if ts[0][1] in ("fprintf",) and "--printf-msgs" in sys.argv:
        return []
    if ts[0][1] in ("printf", "fprintf", "fflush", "fclose", "fopen"):
        return [ind + "// C2RS printf: " + " ".join(t[1] for t in ts).replace("\n", " ")[:200]]
    OUTS = {"Fn_SU": [0,4], "Fn_SU2": [0,4,5], "Fn_SL": [0,4], "Fn_SL2": [0,4,5], "Fn_SZ": [0,3], "Fn_CP": [0,4],
            "Fn_DclPoly4": [0,2], "Fn_DclPoly6": [0,2], "Fn_SUPoly4": [0,3], "Fn_SUPoly4m": [0,3,4], "Fn_SUPoly6m": [0,3,4],
            "Fn_SymAdd": [0,3], "Fn_ExpLim": [0,2]}
    if ts[0][1] in OUTS and len(ts) > 1 and ts[1][1] == "(":
        args = split_top(ts[2:-1], ",")
        o = OUTS[ts[0][1]]
        outs = [expr(args[i]) for i in o]
        ins = [expr(a) for i, a in enumerate(args) if i not in o]
        return [ind + "(%s) = %s(%s);" % (", ".join(outs), ts[0][1], ", ".join(ins))]
    # DEXP(A, B, C)
    if ts[0][1] in ("DEXP", "DEXP2") and ts[1][1] == "(":
        args = split_top(ts[2:-1], ",")
        if len(args) == 2:
            return [ind + "%s = DEXP1(%s);" % (expr(args[1]), expr(args[0]))]
        return [ind + "(%s, %s) = %s(%s);" % (expr(args[1]), expr(args[2]), ts[0][1], expr(args[0]))]
    # chained assignment
    parts = split_top(ts, "=")
    if len(parts) > 2:
        rhs = expr(parts[-1])
        out = [ind + "%s = %s;" % (expr(parts[-2]), rhs)]
        for j in range(len(parts)-3, -1, -1):
            out.append(ind + "%s = %s;" % (expr(parts[j]), expr(parts[j+1])))
        return out
    # comma expressions at top level
    cs = split_top(ts, ",")
    if len(cs) > 1 and len(parts) >= 2:
        out = []
        for c in cs: out += emit_expr_stmt(c, ind)
        return out
    depth = 0
    for j, t in enumerate(ts):
        if t[1] in "([": depth += 1
        if t[1] in ")]": depth -= 1
        if depth == 0 and t[1] in ("=", "+=", "-=", "*=", "/="):
            return [ind + "%s %s %s;" % (expr(ts[:j]), t[1], expr(ts[j+1:]))]
    return [ind + expr(ts) + ";"]

def emit(st, ind):
    if st is None: return []
    k = st[0]
    if k == "com":
        c = st[1]
        if c.startswith("//"): return [ind + c]
        body = c[2:-2].replace("/*", "/ *").replace("*/", "* /")
        bl = [l.rstrip() for l in body.split("\n")]
        return [ind + "// " + l.strip() if l.strip() else ind + "//" for l in bl if True][:]
    if k == "nl": return [""]
    if k == "block":
        out = []
        for s in st[1]: out += emit(s, ind)
        return out
    if k == "seq":
        out = []
        for s in st[1]: out += emit(s, ind)
        return out
    if k == "expr": return emit_expr_stmt(st[1], ind)
    if k == "raw": return [ind + st[1]]
    if k == "goto": return [ind + "C2RS_GOTO!(%s);" % st[1]]
    if k == "label": return [ind + "// LABEL %s:" % st[1]]
    if k == "return": return [ind + "return; // C2RS: return %s" % toks_str(st[1])]
    if k == "if":
        out = [ind + "if %s {" % cond(st[1])]
        out += emit(st[2], ind + "    ")
        s2 = st[3]
        for c in st[4]: out += emit(c, ind + "    ")
        while s2 is not None:
            if s2[0] == "if":
                out.append(ind + "} else if %s {" % cond(s2[1]))
                out += emit(s2[2], ind + "    ")
                for c in s2[4]: out += emit(c, ind + "    ")
                s2 = s2[3]
            else:
                out.append(ind + "} else {")
                out += emit(s2, ind + "    ")
                s2 = None
        out.append(ind + "}")
        return out
    if k == "while":
        return [ind + "while %s {" % cond(st[1])] + emit(st[2], ind + "    ") + [ind + "}"]
    if k == "for":
        out = emit_expr_stmt(st[1], ind)
        out.append(ind + "while %s {" % cond(st[2]))
        out += emit(st[4], ind + "    ")
        out += emit_expr_stmt(st[3], ind + "    ")
        out.append(ind + "}")
        return out
    raise SystemExit("unknown stmt " + k)

p = P_(toks)
stmts = parse_block(p, stop=None)
body = []
for s in stmts: body += emit(s, "    ")
# collapse blank runs
res = []
for l in body:
    if l.strip() == "" and res and res[-1].strip() == "": continue
    res.append(l)
if want_decls:
    seen = set()
    for d in decls:
        if d in seen: continue
        seen.add(d)
        print("    let mut %s: f64 = 0.0;" % rid(d))
    print()
print("\n".join(res))
