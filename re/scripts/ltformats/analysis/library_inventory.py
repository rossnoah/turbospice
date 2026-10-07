#!/usr/bin/env python3
"""Inventory the LTspice model/symbol library (re/extract/lib/lib/{sym,sub,cmp}).

Read-only on the extract tree. Writes raw stats to re/notes/formats/:
  library_files.csv      per-file: path, ext, size, encoding, line_ending, encrypted_marker,
                         n_subckt, n_model, n_lib_sections, models_by_type
  library_models.csv     every .model / .subckt definition (file, kind, name, type)
  symbol_refs.csv        per-symbol: SymbolType, Prefix, SpiceModel, Value, Value2, ModelFile,
                         resolved model file, dangling flag, definition-found flag
  library_inventory.json aggregate stats

Encrypted files are only DETECTED (marker header) and counted; their content is not
interpreted.

  python3 re/scripts/ltformats/analysis/library_inventory.py
"""
import collections
import csv
import json
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RE_ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
LIB = os.path.join(RE_ROOT, "extract", "lib", "lib")
OUT = os.path.join(RE_ROOT, "notes", "formats")


# ------------------------------------------------------------------ decoding
def decode(b):
    """Return (text, encoding_label)."""
    if b.startswith(b"\xef\xbb\xbf"):
        return b[3:].decode("utf-8", "replace"), "utf-8-bom"
    if b.startswith(b"\xff\xfe"):
        return b[2:].decode("utf-16le", "replace"), "utf-16le-bom"
    if b.startswith(b"\xfe\xff"):
        return b[2:].decode("utf-16be", "replace"), "utf-16be-bom"
    if len(b) >= 4:
        sample = b[:4096]
        odd_nul = sample[1::2].count(0) / max(1, len(sample[1::2]))
        even_nul = sample[0::2].count(0) / max(1, len(sample[0::2]))
        if odd_nul > 0.9 and even_nul < 0.1:
            return b.decode("utf-16le", "replace"), "utf-16le"
        if even_nul > 0.9 and odd_nul < 0.1:
            return b.decode("utf-16be", "replace"), "utf-16be"
    if b"\x00" in b:
        return b.decode("latin-1"), "binary"
    try:
        return b.decode("ascii"), "ascii"
    except UnicodeDecodeError:
        pass
    try:
        return b.decode("utf-8"), "utf-8"
    except UnicodeDecodeError:
        return b.decode("cp1252", "replace"), "cp1252"


def line_ending(t):
    crlf = t.count("\r\n")
    lf = t.count("\n") - crlf
    cr = t.count("\r") - crlf
    kinds = [k for k, n in (("CRLF", crlf), ("LF", lf), ("CR", cr)) if n]
    if not kinds:
        return "none"
    return kinds[0] if len(kinds) == 1 else "mixed(" + "+".join(kinds) + ")"


def entropy(b):
    if not b:
        return 0.0
    c = collections.Counter(b)
    n = len(b)
    return -sum(v / n * math.log2(v / n) for v in c.values())


BINARY_HDR = b"\r\n<Binary File>\r\n\r\n\x1a"

ENC_MARKERS = [
    ("ltspice_encrypted", re.compile(r"^\*\s*LTspice Encrypted File", re.I | re.M)),
    ("cadence_cdnenc", re.compile(r"\$CDNENCSTART", re.I)),
    ("begin_encrypted", re.compile(r"BEGIN\s+ENCRYPT", re.I)),
    ("protect", re.compile(r"^\s*\.protect\b", re.I | re.M)),
    ("pspice_encrypted", re.compile(r"^\s*\$\s*encrypted|^\s*\*\$\s*ENCRYPT", re.I | re.M)),
    ("encrypted_word", re.compile(r"encrypt", re.I)),
]

MODEL_RE = re.compile(r"^[ \t]*\.model[ \t]+(\S+)[ \t]+(?:ako:\S+[ \t]+)?([A-Za-z][A-Za-z0-9_]*)", re.I | re.M)
SUBCKT_RE = re.compile(r"^[ \t]*\.subckt[ \t]+(\S+)", re.I | re.M)
LIBSEC_RE = re.compile(r"^[ \t]*\.lib[ \t]+([^\s'\"]+)[ \t]*$", re.I | re.M)  # section header (no file)
INC_RE = re.compile(r"^[ \t]*\.(inc|include|lib)[ \t]+(\S+)", re.I | re.M)


def scan_netlist(t):
    models = [(m.group(1), m.group(2).upper()) for m in MODEL_RE.finditer(t)]
    subckts = [m.group(1) for m in SUBCKT_RE.finditer(t)]
    return models, subckts


# -------------------------------------------------------------------- main
def main():
    os.makedirs(OUT, exist_ok=True)
    files = []
    for dp, dn, fn in os.walk(LIB):
        dn.sort()
        for f in sorted(fn):
            files.append(os.path.join(dp, f))

    rows = []
    model_defs = []  # (relpath, kind, name, type)
    agg = {"by_dir_ext": collections.Counter(), "enc": collections.Counter(),
           "eol": collections.Counter(), "enc_by_top": collections.defaultdict(collections.Counter)}
    for p in files:
        rel = os.path.relpath(p, LIB)
        parts = rel.split(os.sep)
        top = parts[0]
        sub2 = parts[1] if len(parts) > 2 else "(root)"
        ext = os.path.splitext(p)[1].lower().lstrip(".") or "(none)"
        b = open(p, "rb").read()
        agg["by_dir_ext"][(top, ext)] += 1
        row = {"path": rel, "top": top, "subdir": sub2, "ext": ext, "size": len(b)}
        if top == "cmp" or ext in ("db", "pdf"):
            row.update(encoding="n/a", line_ending="n/a", encrypted_marker="", n_subckt=0,
                       n_model=0, n_lib_sections=0, models_by_type="", entropy=round(entropy(b), 3))
            rows.append(row)
            continue
        if b.startswith(BINARY_HDR):
            # ADI/LTspice opaque "<Binary File>" container: header text then a 0x1A byte and
            # an opaque payload. Detected and counted only.
            payload = b[len(BINARY_HDR):]
            row.update(encoding="ltspice-binary", line_ending="n/a",
                       encrypted_marker="ltspice_binary_file", entropy=round(entropy(payload), 3),
                       n_subckt=0, n_model=0, n_lib_sections=0, models_by_type="", _includes=[],
                       _text=None)
            agg["enc"][(top, "ltspice-binary")] += 1
            rows.append(row)
            continue
        t, enc = decode(b)
        row["encoding"] = enc
        row["line_ending"] = line_ending(t)
        agg["enc"][(top, enc)] += 1
        agg["eol"][(top, row["line_ending"])] += 1
        marker = ""
        if top == "sub":
            for name, rx in ENC_MARKERS:
                if rx.search(t):
                    marker = name
                    break
        row["encrypted_marker"] = marker
        row["entropy"] = round(entropy(b), 3)
        if top == "sub":
            models, subckts = scan_netlist(t)
            row["n_subckt"] = len(subckts)
            row["n_model"] = len(models)
            row["n_lib_sections"] = len(LIBSEC_RE.findall(t))
            row["models_by_type"] = ";".join(f"{k}:{v}" for k, v in
                                             sorted(collections.Counter(ty for _, ty in models).items()))
            for n in subckts:
                model_defs.append((rel, "subckt", n, ""))
            for n, ty in models:
                model_defs.append((rel, "model", n, ty))
            row["_includes"] = [m.group(2).strip("\"'") for m in INC_RE.finditer(t)
                                if not LIBSEC_RE.match(m.group(0)) or "." in m.group(2)]
        else:
            row.update(n_subckt=0, n_model=0, n_lib_sections=0, models_by_type="")
        row["_text"] = t if top == "sym" else None
        rows.append(row)

    # --------------------------------------------------------------- write files csv
    cols = ["path", "top", "subdir", "ext", "size", "encoding", "line_ending", "encrypted_marker",
            "entropy", "n_subckt", "n_model", "n_lib_sections", "models_by_type"]
    with open(os.path.join(OUT, "library_files.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=cols, extrasaction="ignore")
        w.writeheader()
        for r in rows:
            w.writerow(r)
    with open(os.path.join(OUT, "library_models.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["path", "kind", "name", "type"])
        w.writerows(model_defs)

    subrows = [r for r in rows if r["top"] == "sub"]
    S = {}
    S["files_total"] = len(rows)
    S["files_by_dir_ext"] = {f"{a}/*.{b}": n for (a, b), n in sorted(agg["by_dir_ext"].items())}
    S["bytes_by_top"] = {t: sum(r["size"] for r in rows if r["top"] == t) for t in ("sym", "sub", "cmp")}
    S["encoding_by_top"] = {f"{a}:{b}": n for (a, b), n in sorted(agg["enc"].items())}
    S["line_ending_by_top"] = {f"{a}:{b}": n for (a, b), n in sorted(agg["eol"].items())}
    S["sub_by_subdir"] = dict(collections.Counter(r["subdir"] if r["subdir"] != "(root)" else "(root)"
                                                  for r in subrows))
    S["sub_contrib_vendors"] = dict(collections.Counter(
        r["path"].split(os.sep)[2] for r in subrows if r["subdir"] == "Contrib" and len(r["path"].split(os.sep)) > 3))
    mk = collections.Counter(r["encrypted_marker"] or "(plain)" for r in subrows)
    S["sub_encryption_markers"] = dict(mk)
    enc_rows = [r for r in subrows if r["encrypted_marker"] in ("ltspice_encrypted", "ltspice_binary_file")]
    S["sub_marker_by_ext"] = {m: dict(collections.Counter(r["ext"] for r in subrows if r["encrypted_marker"] == m))
                              for m in mk}
    S["sub_marker_bytes"] = {m: sum(r["size"] for r in subrows if (r["encrypted_marker"] or "(plain)") == m)
                             for m in mk}
    S["sub_marker_by_subdir"] = {m: dict(collections.Counter(
        "/".join(r["path"].split(os.sep)[1:3]) if r["subdir"] == "Contrib" else r["subdir"]
        for r in subrows if (r["encrypted_marker"] or "(plain)") == m)) for m in mk}
    ent = [r["entropy"] for r in subrows if r["encrypted_marker"] == "ltspice_binary_file"]
    S["binary_file_payload_entropy_bits_per_byte"] = {"min": min(ent), "max": max(ent),
                                                      "mean": round(sum(ent) / len(ent), 3)} if ent else {}
    S["sub_encrypted_files"] = len(enc_rows)
    S["sub_encrypted_bytes"] = sum(r["size"] for r in enc_rows)
    S["sub_bytes"] = sum(r["size"] for r in subrows)
    S["sub_encrypted_by_ext"] = dict(collections.Counter(r["ext"] for r in enc_rows))
    S["sub_encrypted_by_subdir"] = dict(collections.Counter(
        "/".join(r["path"].split(os.sep)[1:3]) if r["subdir"] == "Contrib" else r["subdir"] for r in enc_rows))
    S["sub_encrypted_with_visible_defs"] = sum(1 for r in enc_rows if r["n_subckt"] or r["n_model"])
    S["sub_no_definitions_plain"] = [r["path"] for r in subrows
                                     if not r["encrypted_marker"] and r["n_subckt"] == 0 and r["n_model"] == 0
                                     and r["ext"] in ("sub", "lib")]
    S["sub_binary_files"] = [r["path"] for r in subrows if r.get("encoding") == "binary"]
    # definitions
    kinds = collections.Counter(k for _, k, _, _ in model_defs)
    S["definitions"] = dict(kinds)
    S["model_types"] = dict(collections.Counter(ty for _, k, _, ty in model_defs if k == "model").most_common())
    for kind in ("subckt", "model"):
        byname = collections.defaultdict(set)
        occ = collections.Counter()
        for path, k, n, _ in model_defs:
            if k == kind:
                byname[n.upper()].add(path)
                occ[n.upper()] += 1
        S[f"{kind}_unique_names_ci"] = len(byname)
        multi = {n: sorted(v) for n, v in byname.items() if len(v) > 1}
        S[f"{kind}_names_in_multiple_files"] = len(multi)
        S[f"{kind}_names_dup_within_a_file"] = sum(1 for n, c in occ.items() if c > len(byname[n]))
        S[f"{kind}_multi_file_examples"] = dict(sorted(multi.items(), key=lambda kv: -len(kv[1]))[:15])
    S["files_defining_subckt"] = sum(1 for r in subrows if r["n_subckt"])
    S["files_defining_model"] = sum(1 for r in subrows if r["n_model"])
    S["subckt_count_by_ext"] = dict(collections.Counter(r["ext"] for r in subrows for _ in range(r["n_subckt"])))
    S["model_count_by_ext"] = dict(collections.Counter(r["ext"] for r in subrows for _ in range(r["n_model"])))
    plain = [r for r in subrows if not r["encrypted_marker"] and r.get("encoding") != "binary"
             and (r["n_subckt"] or r["n_model"])]
    S["sub_plain_usable_files"] = len(plain)

    # include/lib file references from sub files
    sub_index = collections.defaultdict(list)
    for r in rows:
        if r["top"] == "sub":
            sub_index[os.path.basename(r["path"]).lower()].append(r["path"])
    inc_total = inc_dangling = 0
    inc_dangling_list = []
    for r in subrows:
        for inc in r.get("_includes", []):
            inc_total += 1
            if os.path.basename(inc.replace("\\", "/")).lower() not in sub_index:
                inc_dangling += 1
                inc_dangling_list.append((r["path"], inc))
    S["sub_include_refs"] = inc_total
    S["sub_include_refs_unresolved"] = inc_dangling
    S["sub_include_unresolved_examples"] = inc_dangling_list[:25]

    # ------------------------------------------------------------- symbols
    defs_by_file = collections.defaultdict(set)
    for path, k, n, _ in model_defs:
        defs_by_file[path].add(n.upper())
    all_defs = collections.defaultdict(set)
    for path, k, n, _ in model_defs:
        all_defs[n.upper()].add(path)
    enc_paths = set(r["path"] for r in enc_rows)
    marker_by_path = {r["path"]: r["encrypted_marker"] for r in enc_rows}

    symrows = []
    for r in rows:
        if r["top"] != "sym" or r["ext"] != "asy":
            continue
        t = r["_text"]
        attrs = {}
        stype = ""
        npins = 0
        for line in t.splitlines():
            if line.startswith("SymbolType "):
                stype = line.split(None, 1)[1].strip()
            elif line.startswith("SYMATTR "):
                parts = line.split(None, 2)
                attrs[parts[1]] = parts[2].strip() if len(parts) > 2 else ""
            elif line.startswith("PIN "):
                npins += 1
        relsym = os.path.relpath(os.path.join(LIB, r["path"]), os.path.join(LIB, "sym"))
        sd = relsym.split(os.sep)
        mf = attrs.get("ModelFile", "")
        sm = attrs.get("SpiceModel", "")
        v2 = attrs.get("Value2", "")
        # Two conventions:
        #  (a) ModelFile=<file>, SpiceModel=<subckt> (or Value=<subckt>)       [Contrib, newer]
        #  (b) SpiceModel=<file.sub|.lib>, Value2=<subckt> [params]           [ADI/LTC parts]
        ref_style = ""
        eff_file, target = "", ""
        if mf:
            ref_style = "ModelFile"
            eff_file = mf
            target = (sm or (v2.split()[0] if v2 else "") or attrs.get("Value", "")).upper()
        elif re.search(r"\.(sub|lib|cir|mod|txt)$", sm, re.I):
            ref_style = "SpiceModel=file"
            eff_file = sm
            target = (v2.split()[0] if v2 else attrs.get("Value", "")).upper()
        elif sm:
            ref_style = "SpiceModel=name"
        resolved = ""
        dangling = ""
        def_found = ""
        if eff_file:
            base = os.path.basename(eff_file.replace("\\", "/")).lower()
            cands = sub_index.get(base, [])
            if cands:
                resolved = ";".join(cands)
                dangling = "0"
                if any(c in enc_paths for c in cands):
                    def_found = "opaque(" + ",".join(sorted(set(
                        marker_by_path[c] for c in cands if c in enc_paths))) + ")"
                elif target:
                    def_found = "1" if any(target in defs_by_file[c] for c in cands) else "0"
            else:
                dangling = "1"
        elif ref_style == "SpiceModel=name":
            def_found = "global_name_defs:" + str(len(all_defs.get(sm.upper(), ())))
        symrows.append({
            "path": relsym.replace(os.sep, "/"),
            "subdir": sd[0] if len(sd) > 1 else "(root)",
            "subdir2": "/".join(sd[:2]) if len(sd) > 2 else (sd[0] if len(sd) > 1 else "(root)"),
            "encoding": r["encoding"], "line_ending": r["line_ending"],
            "SymbolType": stype, "n_pins": npins,
            "Prefix": attrs.get("Prefix", ""), "SpiceModel": attrs.get("SpiceModel", ""),
            "Value": attrs.get("Value", ""), "Value2": attrs.get("Value2", ""),
            "ModelFile": mf, "ref_style": ref_style, "effective_model_file": eff_file,
            "target_subckt": target, "resolved_modelfile": resolved, "modelfile_dangling": dangling,
            "definition_found_in_modelfile": def_found,
            "has_SpiceLine": int("SpiceLine" in attrs), "has_SpiceLine2": int("SpiceLine2" in attrs),
            "Description": attrs.get("Description", "")[:100],
            "attrs": ";".join(sorted(attrs)),
        })
    scol = list(symrows[0].keys())
    with open(os.path.join(OUT, "symbol_refs.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=scol)
        w.writeheader()
        w.writerows(symrows)

    Y = {}
    Y["symbols"] = len(symrows)
    Y["by_subdir"] = dict(collections.Counter(s["subdir"] for s in symrows).most_common())
    Y["by_subdir2_contrib"] = dict(collections.Counter(s["subdir2"] for s in symrows
                                                       if s["subdir"] == "Contrib").most_common())
    Y["by_SymbolType"] = dict(collections.Counter(s["SymbolType"] for s in symrows))
    Y["by_Prefix"] = dict(collections.Counter(s["Prefix"] or "(none)" for s in symrows).most_common())
    Y["by_Prefix_root_only"] = dict(collections.Counter(
        s["Prefix"] or "(none)" for s in symrows if s["subdir"] == "(root)").most_common())
    Y["by_encoding"] = dict(collections.Counter(s["encoding"] for s in symrows))
    Y["by_line_ending"] = dict(collections.Counter(s["line_ending"] for s in symrows))
    Y["attr_presence"] = dict(collections.Counter(a for s in symrows for a in s["attrs"].split(";") if a).most_common())
    Y["with_ModelFile"] = sum(1 for s in symrows if s["ModelFile"])
    Y["with_SpiceModel"] = sum(1 for s in symrows if s["SpiceModel"])
    Y["X_prefix_with_SpiceModel_no_ModelFile"] = sum(
        1 for s in symrows if s["Prefix"].upper().startswith("X") and s["SpiceModel"] and not s["ModelFile"])
    Y["X_prefix_no_SpiceModel_no_ModelFile"] = sum(
        1 for s in symrows if s["Prefix"].upper().startswith("X") and not s["SpiceModel"] and not s["ModelFile"])
    Y["modelfile_ext"] = dict(collections.Counter(
        os.path.splitext(s["effective_model_file"])[1].lower() for s in symrows if s["effective_model_file"]))
    Y["modelfile_with_path_component"] = sum(1 for s in symrows if re.search(r"[\\/]", s["effective_model_file"]))
    unref_files = [r for r in subrows]
    Y["sub_files_by_marker_referenced"] = {}
    Y["ref_style"] = dict(collections.Counter(s["ref_style"] or "(none)" for s in symrows))
    Y["ref_style_by_prefix_X"] = dict(collections.Counter(s["ref_style"] or "(none)" for s in symrows
                                                          if s["Prefix"].upper().startswith("X")))
    Y["modelfile_dangling"] = sum(1 for s in symrows if s["modelfile_dangling"] == "1")
    Y["modelfile_dangling_by_style"] = dict(collections.Counter(s["ref_style"] for s in symrows
                                                                if s["modelfile_dangling"] == "1"))
    Y["modelfile_dangling_list"] = [(s["path"], s["effective_model_file"]) for s in symrows
                                    if s["modelfile_dangling"] == "1"]
    Y["modelfile_ambiguous_multiple_matches"] = sum(1 for s in symrows if ";" in s["resolved_modelfile"])
    Y["definition_check"] = dict(collections.Counter(s["definition_found_in_modelfile"] or "(n/a)" for s in symrows))
    Y["definition_missing_examples"] = [(s["path"], s["target_subckt"], s["effective_model_file"])
                                        for s in symrows if s["definition_found_in_modelfile"] == "0"][:30]
    distinct_mf = set(os.path.basename(s["effective_model_file"].replace("\\", "/")).lower()
                      for s in symrows if s["effective_model_file"])
    Y["distinct_modelfiles_referenced"] = len(distinct_mf)
    unref = [r["path"] for r in subrows if os.path.basename(r["path"]).lower() not in distinct_mf]
    Y["sub_files_not_referenced_by_any_symbol_modelfile"] = len(unref)
    Y["sub_files_not_referenced_by_marker"] = dict(collections.Counter(
        r["encrypted_marker"] or "(plain)" for r in subrows if os.path.basename(r["path"]).lower() not in distinct_mf))
    # special prefixes
    builtin = collections.Counter()
    for s in symrows:
        p = s["Prefix"]
        if p and not p.upper().startswith("X"):
            builtin[p] += 1
    Y["non_X_prefixes"] = dict(builtin.most_common())
    Y["A_device_symbols"] = [(s["path"], s["Value"], s["SpiceModel"]) for s in symrows if s["Prefix"].upper() == "A"][:80]
    Y["A_device_count"] = sum(1 for s in symrows if s["Prefix"].upper() == "A")
    Y["A_device_values"] = dict(collections.Counter(s["Value"] or s["SpiceModel"] for s in symrows
                                                    if s["Prefix"].upper() == "A").most_common())
    Y["root_symbols"] = sorted((s["path"], s["Prefix"], s["Value"] or s["SpiceModel"]) for s in symrows
                               if s["subdir"] == "(root)")
    S["symbols"] = Y
    with open(os.path.join(OUT, "library_inventory.json"), "w") as fh:
        json.dump(S, fh, indent=1, ensure_ascii=False, default=str)
    print(json.dumps({k: v for k, v in S.items() if k not in ("symbols",) and not k.endswith("examples")},
                     indent=1, default=str)[:6000])


if __name__ == "__main__":
    main()
