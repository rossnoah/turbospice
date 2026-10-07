#!/usr/bin/env python3
"""Analyze LTspice discrete component databases (lib/cmp/standard.* and standard_*.db).

Read-only on the extract tree. Writes raw stats to re/notes/formats/component_db_dump/.

  python3 re/scripts/ltformats/analysis/component_db.py

Formats handled:
  * standard.{bjt,jft,mos}  UTF-16LE text (no BOM, LF), SPICE .model lines (+ continuations)
  * standard.dio            cp1252 text (LF), SPICE .model lines
  * standard.{cap,ind,bead,res}  MFC CArchive serialization of a CObList/CObArray of
                            CCapacitorRec / CInductorRec / CResistorRec objects
  * standard_*.db           SQLite 3 mirrors of all eight
"""
import collections
import csv
import json
import os
import re
import sqlite3
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RE_ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
CMP = os.path.join(RE_ROOT, "extract", "lib", "lib", "cmp")
OUT = os.path.join(RE_ROOT, "notes", "formats", "component_db_dump")

TEXT_KINDS = {"bjt": "utf-16le", "jft": "utf-16le", "mos": "utf-16le", "dio": "cp1252"}
# binary record layouts: (class, string field names, float32 field names)
BIN_KINDS = {
    "cap": ("CCapacitorRec", ["Mfg", "PartNo", "Type"],
            ["C", "V", "Irms", "Rser", "f4_unused", "Lser", "f6_unused"]),
    "ind": ("CInductorRec", ["Mfg", "PartNo"], ["L", "Ipk", "Rser", "Rpar", "Cpar"]),
    "bead": ("CInductorRec", ["Mfg", "PartNo"], ["L", "Ipk", "Rser", "Rpar", "Cpar"]),
    "res": ("CResistorRec", ["Mfg", "PartNo"], ["R", "f1", "f2"]),
}


# ---------------------------------------------------------------- text files
def detect_text(b):
    if b[:2] == b"\xff\xfe":
        return "utf-16le-bom"
    if len(b) > 3 and b[1] == 0 and b[3] == 0:
        return "utf-16le"
    try:
        b.decode("ascii")
        return "ascii"
    except UnicodeDecodeError:
        pass
    try:
        b.decode("utf-8")
        return "utf-8"
    except UnicodeDecodeError:
        return "cp1252"


MODEL_RE = re.compile(r"^\.model\s+(\S+)\s+(?:(ako:\S+)\s+)?([A-Za-z]+)\s*\((.*)\)\s*$", re.I | re.S)
PARAM_RE = re.compile(r"([A-Za-z_][\w.]*)\s*=\s*(\"[^\"]*\"|[^\s()=]+)")


def parse_text(path, enc):
    raw = open(path, "rb").read()
    t = raw.decode(enc)
    stmts, cur = [], None
    for line in t.split("\n"):
        s = line.rstrip("\r")
        st = s.strip()
        if st.startswith("+") and cur is not None:
            cur += " " + st[1:].strip()
            continue
        if cur is not None:
            stmts.append(cur)
            cur = None
        if st.lower().startswith(".model"):
            cur = st
    if cur is not None:
        stmts.append(cur)
    models = []
    for s in stmts:
        m = MODEL_RE.match(re.sub(r"\s+", " ", s.split(";")[0]).strip())
        if not m:
            models.append({"name": None, "type": None, "params": {}, "raw": s})
            continue
        params = {}
        flags = []
        body = m.group(4)
        for k, v in PARAM_RE.findall(body):
            params[k.lower()] = v.strip('"')
        rest = PARAM_RE.sub(" ", body).split()
        flags = [w for w in rest if w]
        models.append({"name": m.group(1), "type": m.group(3).upper(), "params": params,
                       "flags": flags, "ako": m.group(2), "trailing_comment": ";" in s, "raw": s})
    info = {
        "encoding": enc, "bom": raw[:2] == b"\xff\xfe", "bytes": len(raw),
        "crlf": t.count("\r\n"), "lf": t.count("\n"),
        "lines": len(t.split("\n")),
        "continuation_lines": sum(1 for l in t.split("\n") if l.strip().startswith("+")),
        "comment_lines": sum(1 for l in t.split("\n") if l.strip().startswith("*")),
        "non_ascii_chars": sorted(set(c for c in t if ord(c) > 127)),
    }
    return models, info


# ---------------------------------------------------------- MFC CArchive files
def rd_cstring(b, p):
    """MFC CString serialization (CArchive operator<<(CString))."""
    uni = False
    n = b[p]; p += 1
    if n == 0xFF:
        n = struct.unpack_from("<H", b, p)[0]; p += 2
        if n == 0xFFFE:  # unicode marker, then length again
            uni = True
            n = b[p]; p += 1
            if n == 0xFF:
                n = struct.unpack_from("<H", b, p)[0]; p += 2
                if n == 0xFFFF:
                    n = struct.unpack_from("<I", b, p)[0]; p += 4
        elif n == 0xFFFF:
            n = struct.unpack_from("<I", b, p)[0]; p += 4
    if uni:
        return b[p:p + 2 * n].decode("utf-16le"), p + 2 * n, True
    return b[p:p + n].decode("cp1252"), p + n, False


def parse_carchive(path, kind):
    cls_expect, sfields, ffields = BIN_KINDS[kind]
    b = open(path, "rb").read()
    p = 0
    cnt = struct.unpack_from("<H", b, p)[0]; p += 2
    if cnt == 0xFFFF:
        cnt = struct.unpack_from("<I", b, p)[0]; p += 4
    recs, classes, tags = [], [], collections.Counter()
    unicode_strings = 0
    for i in range(cnt):
        tag = struct.unpack_from("<H", b, p)[0]; p += 2
        tags[hex(tag)] += 1
        if tag == 0xFFFF:  # new class: schema WORD, name len WORD, name (ASCII)
            schema, ln = struct.unpack_from("<HH", b, p); p += 4
            name = b[p:p + ln].decode("ascii"); p += ln
            classes.append({"name": name, "schema": schema, "offset": p - ln - 6})
        elif not (tag & 0x8000):
            raise ValueError(f"{path}: unexpected tag {tag:#x} at {p-2}")
        rec = {}
        for f in sfields:
            s, p, u = rd_cstring(b, p)
            unicode_strings += u
            rec[f] = s
        vals = struct.unpack_from("<%df" % len(ffields), b, p); p += 4 * len(ffields)
        for f, v in zip(ffields, vals):
            rec[f] = v
        recs.append(rec)
    info = {"bytes": len(b), "count_word": cnt, "classes": classes, "tags": dict(tags),
            "parsed_bytes": p, "trailing_bytes": len(b) - p,
            "unicode_strings": unicode_strings,
            "record_layout": {"strings": sfields, "float32": ffields}}
    return recs, info


# ------------------------------------------------------------------- sqlite
def dump_sqlite(path):
    con = sqlite3.connect(f"file:{path}?mode=ro", uri=True)
    schema = "\n".join(r[0] + ";" for r in con.execute(
        "select sql from sqlite_master where sql is not null"))
    tables = [r[0] for r in con.execute("select name from sqlite_master where type='table'")]
    out = {"schema": schema, "tables": {}}
    hdr = open(path, "rb").read(100)
    out["header"] = {
        "page_size": struct.unpack(">H", hdr[16:18])[0],
        "file_change_counter": struct.unpack(">I", hdr[24:28])[0],
        "page_count": struct.unpack(">I", hdr[28:32])[0],
        "text_encoding": {1: "UTF-8", 2: "UTF-16le", 3: "UTF-16be"}[struct.unpack(">I", hdr[56:60])[0]],
        "user_version": struct.unpack(">I", hdr[60:64])[0],
        "application_id": struct.unpack(">I", hdr[68:72])[0],
        "sqlite_version_number": struct.unpack(">I", hdr[96:100])[0],
    }
    for t in tables:
        cols = [r[1] for r in con.execute(f'pragma table_info("{t}")')]
        n = con.execute(f'select count(*) from "{t}"').fetchone()[0]
        coldom = {}
        for c in cols:
            q = f'"{c}"'
            nn = con.execute(f'select count(*) from "{t}" where {q} is null').fetchone()[0]
            nd = con.execute(f'select count(distinct {q}) from "{t}"').fetchone()[0]
            types = dict(con.execute(f'select typeof({q}), count(*) from "{t}" group by 1').fetchall())
            mn, mx = con.execute(f'select min({q}), max({q}) from "{t}"').fetchone()
            top = con.execute(f'select {q}, count(*) from "{t}" group by 1 order by 2 desc limit 15').fetchall()
            if isinstance(mn, str):
                mn, mx = mn[:80], mx[:80]
            coldom[c] = {"nulls": nn, "distinct": nd, "typeof": types, "min": mn, "max": mx,
                         "top": [[(v[:80] if isinstance(v, str) else v), k] for v, k in top]}
        sample = [list(r) for r in con.execute(f'select * from "{t}" limit 5')]
        out["tables"][t] = {"columns": cols, "rows": n, "domains": coldom, "sample": sample}
    rows = {}
    for t in tables:
        if t == "sqlite_sequence":
            continue
        cols = [r[1] for r in con.execute(f'pragma table_info("{t}")')]
        rows[t] = (cols, con.execute(f'select * from "{t}" order by id').fetchall())
    con.close()
    return out, rows


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0] if x is not None else None


def main():
    os.makedirs(OUT, exist_ok=True)
    summary = {}
    for kind in ["bjt", "dio", "jft", "mos", "cap", "ind", "bead", "res"]:
        tpath = os.path.join(CMP, f"standard.{kind}")
        dpath = os.path.join(CMP, f"standard_{kind}.db")
        S = summary[kind] = {"text_file": os.path.basename(tpath), "db_file": os.path.basename(dpath)}
        db, dbrows = dump_sqlite(dpath)
        open(os.path.join(OUT, f"standard_{kind}.schema.sql"), "w").write(db["schema"] + "\n")
        S["db"] = db
        (table, (cols, rows)), = dbrows.items()
        S["db_table"] = table
        if kind in TEXT_KINDS:
            models, info = parse_text(tpath, TEXT_KINDS[kind])
            S["text"] = info
            S["n_models"] = len(models)
            S["types"] = dict(collections.Counter(m["type"] for m in models))
            mfg = collections.Counter(m["params"].get("mfg", "(none)") for m in models)
            S["mfg_distinct"] = len(mfg)
            S["mfg_top"] = mfg.most_common(40)
            pkeys = collections.Counter(k for m in models for k in m["params"])
            S["param_key_freq"] = pkeys.most_common(80)
            S["flags"] = dict(collections.Counter(f for m in models for f in m.get("flags", [])))
            if kind == "dio":
                S["dio_type_values"] = collections.Counter(
                    m["params"].get("type", "(none)").lower() for m in models).most_common()
            S["unparsed"] = [m["raw"][:120] for m in models if m["name"] is None]
            S["ako_models"] = [(m["name"], m["ako"]) for m in models if m.get("ako")]
            S["trailing_comment_models"] = sum(1 for m in models if m.get("trailing_comment"))
            names = [m["name"] for m in models if m["name"]]
            dupn = [n for n, c in collections.Counter(x.upper() for x in names).items() if c > 1]
            S["duplicate_names_ci"] = dupn
            # compare to db
            dbmodels = [r[1] for r in rows]
            joined = [re.sub(r"\s+", " ", m["raw"]).strip() for m in models]
            dbn = [re.sub(r"\s+", " ", x).strip() for x in dbmodels]
            S["db_rows"] = len(dbmodels)
            S["db_vs_text_exact_same_order"] = sum(1 for a, b in zip(joined, dbn) if a == b)
            dbnames = set(x.split()[1].upper() for x in dbn if len(x.split()) > 1)
            tnames = set(n.upper() for n in names if n)
            S["names_only_in_text"] = sorted(tnames - dbnames)
            S["names_only_in_db"] = sorted(dbnames - tnames)
            with open(os.path.join(OUT, f"standard_{kind}.models.csv"), "w", newline="") as fh:
                w = csv.writer(fh)
                keyp = {"bjt": ["vceo", "icrating"], "dio": ["vpk", "iave", "type"],
                        "mos": ["vds", "ron", "qg"], "jft": []}[kind]
                w.writerow(["idx", "name", "type", "mfg", "flags"] + keyp + ["n_params"])
                for i, m in enumerate(models):
                    w.writerow([i, m["name"], m["type"], m["params"].get("mfg", ""),
                                " ".join(m.get("flags", []))]
                               + [m["params"].get(k, "") for k in keyp] + [len(m["params"])])
        else:
            recs, info = parse_carchive(tpath, kind)
            S["binary"] = info
            S["n_records"] = len(recs)
            mfg = collections.Counter(r["Mfg"] or "(blank)" for r in recs)
            S["mfg_distinct"] = len(mfg)
            S["mfg_top"] = mfg.most_common(40)
            if kind == "cap":
                S["cap_type_values"] = collections.Counter(r["Type"] for r in recs).most_common()
            for f in BIN_KINDS[kind][2]:
                vals = [r[f] for r in recs]
                S.setdefault("float_fields", {})[f] = {
                    "nonzero": sum(1 for v in vals if v != 0), "min": min(vals), "max": max(vals)}
            S["db_rows"] = len(rows)
            # compare record-by-record against db (db REAL = float32 widened to double)
            dbcols = cols
            mapping = {"cap": {"C": "C", "Mfg": "Mfg", "PartNo": "Part No.", "Type": "Type",
                               "V": "Voltage", "Irms": "Irms", "Rser": "Rser", "Lser": "Lser"},
                       "ind": {"L": "L", "Mfg": "Mfg", "PartNo": "Part No.", "Ipk": "Ipk",
                               "Rser": "Rser", "Rpar": "Rpar", "Cpar": "Cpar"},
                       "res": {"R": "R", "Mfg": "Mfg", "PartNo": "Part No.",
                               "f1": "Tolerance", "f2": "Power"}}
            mp = mapping.get(kind, mapping["ind"])
            mism = collections.Counter()
            zero_to_null = collections.Counter()
            for r, row in zip(recs, rows):
                d = dict(zip(dbcols, row))
                for bf, dc in mp.items():
                    bv, dv = r[bf], d[dc]
                    if isinstance(bv, str):
                        if (bv or None) != (dv or None):
                            mism[bf] += 1
                    else:
                        if dv is None:
                            if bv == 0:
                                zero_to_null[bf] += 1
                            else:
                                mism[bf] += 1
                        elif f32(dv) != f32(bv):
                            mism[bf] += 1
            S["db_vs_binary_field_map"] = mp
            S["db_vs_binary_mismatches"] = dict(mism)
            S["db_null_where_binary_zero"] = dict(zero_to_null)
            with open(os.path.join(OUT, f"standard_{kind}.records.csv"), "w", newline="") as fh:
                w = csv.writer(fh)
                fl = BIN_KINDS[kind][1] + BIN_KINDS[kind][2]
                w.writerow(["idx"] + fl)
                for i, r in enumerate(recs):
                    w.writerow([i] + [r[f] if isinstance(r[f], str) else "%.7g" % r[f] for f in fl])
        print(kind, S.get("n_models", S.get("n_records")), "db rows", S["db_rows"])
    with open(os.path.join(OUT, "component_db_summary.json"), "w") as fh:
        json.dump(summary, fh, indent=1, ensure_ascii=False, default=str)


if __name__ == "__main__":
    main()
