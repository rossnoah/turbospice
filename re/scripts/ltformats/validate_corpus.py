#!/usr/bin/env python3
"""Parse every LTspice .asc/.asy/.plt/.raw file in the corpora and report failures, unknown records,
value-domain surprises, round-trip fidelity, symbol resolution and corpus statistics.

usage: python3 -m ltformats.validate_corpus [--out DIR] [--include-mac] [ROOT ...]
       (run from re/scripts/)

Default roots: re/extract/examples, re/extract/lib/lib, ~/Documents/LTspice
Outputs (in --out, default re/notes/formats/):
  validation_summary.txt   human-readable report
  validation.json          machine-readable stats
  failures.tsv             path <TAB> error  (empty when 100% parse)
  warnings.tsv             path <TAB> warning
  roundtrip_diffs.tsv      path <TAB> lineno <TAB> original <TAB> re-serialised
  unresolved_symbols.tsv   asc <TAB> symbol name
"""
from __future__ import annotations

import argparse
import collections
import json
import os
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from ltformats.asc import Schematic, parse_asc          # noqa: E402
from ltformats.asy import Symbol, parse_asy             # noqa: E402
from ltformats.common import Shape, Text, Window        # noqa: E402
from ltformats.plt import parse_plt                     # noqa: E402
from ltformats.raw import read_raw                      # noqa: E402
from ltformats.textio import decode, split_lines        # noqa: E402

RE_ROOT = HERE.parent.parent
LIB = RE_ROOT / 'extract/lib/lib'
MAC_LIB = RE_ROOT / ('extract/mac_pkg/Package.pkg/Payload/Applications/LTspice.app/Contents/SharedSupport/'
                     'ltspice/support/ltspice/drive_c/users/crossover/AppData/Local/LTspice')
DEFAULT_ROOTS = [RE_ROOT / 'extract/examples', LIB, Path.home() / 'Documents/LTspice']

C = collections.Counter
D = collections.defaultdict


class Stats:
    def __init__(self):
        self.files = D(C)              # ext -> outcome counter
        self.encoding = D(C)           # ext -> (encoding,newline) counter
        self.records = D(C)            # ext -> keyword counter
        self.record_files = D(C)       # ext -> keyword -> files containing
        self.domains = D(C)            # 'asc.SYMBOL.orient' -> value counter
        self.grid = D(C)               # 'asc.WIRE' -> (x%16==0 and y%16==0) counter
        self.failures, self.warnings, self.rt_diffs, self.unresolved = [], [], [], []
        self.warning_kinds = C()
        self.rt = C()
        self.hier = C()

    def dom(self, key, val):
        self.domains[key][str(val)] += 1


def strip_lineno(w):
    return re.sub(r"^line \d+: ", '', re.sub(r"'.*", "'…'", w))


def on_grid(st, key, *xy):
    for x, y in zip(xy[::2], xy[1::2]):
        st.grid[key]['16' if x % 16 == 0 and y % 16 == 0 else '8' if x % 8 == 0 and y % 8 == 0 else 'off'] += 1


def record_stats(st, ext, text):
    seen = set()
    for line in split_lines(text):
        tok = line.split()
        if tok:
            st.records[ext][tok[0]] += 1
            seen.add(tok[0])
    for k in seen:
        st.record_files[ext][k] += 1


def roundtrip(st, path, ext, text, obj):
    orig = split_lines(text)
    orig_nb = [ln for ln in orig if ln.strip()]
    new = obj.dump().rstrip('\n').split('\n')
    if orig_nb == new:
        st.rt[f'{ext}.exact'] += 1
        return
    st.rt[f'{ext}.differs'] += 1
    n = 0
    for i, (a, b) in enumerate(zip(orig_nb, new)):
        if a != b:
            st.rt_diffs.append((path, i + 1, a, b))
            n += 1
            if n >= 3:
                break
    if len(orig_nb) != len(new):
        st.rt_diffs.append((path, -1, f'{len(orig_nb)} lines', f'{len(new)} lines'))


def asc_stats(st, sch: Schematic):
    st.dom('asc.Version', sch.version)
    st.dom('asc.SHEET.n', sch.sheet[0])
    for w in sch.wires:
        on_grid(st, 'asc.WIRE', w.x1, w.y1, w.x2, w.y2)
    for f in sch.flags:
        on_grid(st, 'asc.FLAG', f.x, f.y)
        st.dom('asc.FLAG.name', f.name if f.name in ('0', 'COM') else ('$G_*' if f.name.startswith('$G_') else
                                                                       'bus[]' if '[' in f.name else '<label>'))
        if f.iopin:
            st.dom('asc.IOPIN.polarity', f.iopin)
    for s in sch.symbols:
        on_grid(st, 'asc.SYMBOL', s.x, s.y)
        st.dom('asc.SYMBOL.orient', s.orient)
        st.dom('asc.SYMBOL.namesep', 'double-backslash' if '\\\\' in s.name else 'backslash' if '\\' in s.name
               else 'slash' if '/' in s.name else 'none')
        for w in s.windows:
            st.dom('asc.WINDOW.id', w.id)
            st.dom('asc.WINDOW.just', w.just)
            st.dom('asc.WINDOW.size', w.size)
        for k in s.attrs:
            st.dom('asc.SYMATTR.key', k)
    for t in sch.texts:
        st.dom('asc.TEXT.just', t.just)
        st.dom('asc.TEXT.size', t.size)
        st.dom('asc.TEXT.prefix', t.text[:1])
        st.dom('asc.TEXT.multiline', '\\n' in t.text)
        if t.kind == 'directive':
            first = t.text[1:].lstrip().split(None, 1)
            st.dom('asc.TEXT.directive', first[0].lower() if first and first[0].startswith('.') else '<non-dot>')
    for sh in sch.shapes:
        st.dom(f'asc.{sh.kind}.width', sh.width)
        st.dom(f'asc.{sh.kind}.style', sh.style)
    for d in sch.dataflags:
        st.dom('asc.DATAFLAG.expr', 'empty' if not d.expr else 'nonempty')


def asy_stats(st, sym: Symbol):
    st.dom('asy.Version', sym.version)
    st.dom('asy.SymbolType', sym.symbol_type)
    for it in sym.items:
        if isinstance(it, Shape):
            st.dom(f'asy.{it.kind}.width', it.width)
            st.dom(f'asy.{it.kind}.style', it.style)
            on_grid(st, f'asy.{it.kind}', *it.coords)
        elif isinstance(it, Text):
            st.dom('asy.TEXT.just', it.just)
            st.dom('asy.TEXT.size', it.size)
        elif isinstance(it, Window):
            st.dom('asy.WINDOW.id', it.id)
            st.dom('asy.WINDOW.just', it.just)
            st.dom('asy.WINDOW.size', it.size)
    for k in sym.attrs:
        st.dom('asy.SYMATTR.key', k)
    st.dom('asy.SYMATTR.Prefix', sym.attrs.get('Prefix', '<none>'))
    for p in sym.pins:
        on_grid(st, 'asy.PIN', p.x, p.y)
        st.dom('asy.PIN.just', p.just)
        st.dom('asy.PIN.offset', p.offset)
        for k in p.attrs:
            st.dom('asy.PINATTR.key', k)
    st.dom('asy.npins', len(sym.pins) if len(sym.pins) < 10 else '10+')


class SymbolIndex:
    """Symbol resolution per help 'Symbol and Library Search Paths':
    1) folder of the schematic (and its subfolders), 2) user search paths, 3) Documents/LTspice,
    4) installed lib/sym.  Names are case-insensitive, may contain '\\' or '/' sub-directories."""

    def __init__(self, libsym: Path):
        self.lib = {}
        self.base = {}
        for dp, _, fn in os.walk(libsym):
            for f in fn:
                if f.lower().endswith('.asy'):
                    p = Path(dp) / f
                    rel = p.relative_to(libsym).with_suffix('').as_posix().lower()
                    self.lib[rel] = p
                    self.base.setdefault(p.stem.lower(), []).append(p)
        self.dircache = {}

    def _local(self, d: Path):
        if d not in self.dircache:
            m = {}
            for dp, dns, fn in os.walk(d):
                if len(Path(dp).relative_to(d).parts) > 2:
                    dns[:] = []
                for f in fn:
                    if f.lower().endswith('.asy'):
                        p = Path(dp) / f
                        m.setdefault(p.relative_to(d).with_suffix('').as_posix().lower(), p)
                        m.setdefault('*/' + p.stem.lower(), p)
            self.dircache[d] = m
        return self.dircache[d]

    def resolve(self, name: str, ascdir: Path):
        key = re.sub(r'[\\/]+', '/', name).lower()
        if key.endswith('.asy'):
            key = key[:-4]
        loc = self._local(ascdir)
        if key in loc:
            return 'local', loc[key]
        if '*/' + key.rsplit('/', 1)[-1] in loc:
            return 'local-subdir', loc['*/' + key.rsplit('/', 1)[-1]]
        if key in self.lib:
            return 'lib', self.lib[key]
        b = key.rsplit('/', 1)[-1]
        if b in self.base:   # LTspice indexes every symbol under lib/sym by bare name
            return ('lib-by-name' if '/' not in key else 'lib-by-name(dir mismatch)'), self.base[b][0]
        return None, None


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument('roots', nargs='*', type=Path)
    ap.add_argument('--out', type=Path, default=RE_ROOT / 'notes/formats')
    ap.add_argument('--include-mac', action='store_true', help='also validate the macOS package copy')
    a = ap.parse_args(argv)
    roots = a.roots or list(DEFAULT_ROOTS)
    if a.include_mac:
        roots.append(MAC_LIB)
    a.out.mkdir(parents=True, exist_ok=True)
    st = Stats()
    idx = SymbolIndex(LIB / 'sym')
    block_cache = {}
    for root in roots:
        for dp, _, fn in os.walk(root):
            for f in sorted(fn):
                ext = f.rsplit('.', 1)[-1].lower()
                if ext not in ('asc', 'asy', 'plt', 'raw'):
                    continue
                path = Path(dp) / f
                b = path.read_bytes()
                if ext == 'raw':
                    try:
                        read_raw(b)
                        st.files[ext]['ok'] += 1
                    except Exception as e:     # noqa: BLE001
                        st.files[ext]['fail'] += 1
                        st.failures.append((str(path), f'{type(e).__name__}: {e}'))
                    continue
                text, info = decode(b)
                st.encoding[ext][f'{info.encoding}/{info.newline}' + ('' if info.final_newline else '/no-final-nl')] += 1
                try:
                    if ext == 'asc':
                        record_stats(st, ext, text)
                        obj = parse_asc(text, info, strict=True)
                        asc_stats(st, obj)
                        roundtrip(st, str(path), ext, text, obj)
                        for s in obj.symbols:
                            how, p = idx.resolve(s.name, path.parent)
                            st.dom('asc.SYMBOL.resolved', how)
                            if how is None:
                                st.unresolved.append((str(path), s.name))
                            elif p not in block_cache:
                                try:
                                    y = parse_asy(decode(p.read_bytes())[0])
                                    # hierarchical block = SymbolType BLOCK without Prefix (else it is a library subckt)
                                    block_cache[p] = 'hier' if y.is_block and not y.attrs.get('Prefix') else \
                                        ('block-with-prefix' if y.is_block else False)
                                except Exception:   # noqa: BLE001
                                    block_cache[p] = False
                            if how and block_cache[p] == 'block-with-prefix':
                                st.hier['BLOCK-type symbols with Prefix (netlisted as library subckt)'] += 1
                            if how and block_cache[p] == 'hier':
                                st.hier['hierarchical block instances'] += 1
                                sub = p.with_suffix('.asc')
                                alt = path.parent / (re.split(r'[\\/]', s.name)[-1] + '.asc')
                                st.hier['  sub-schematic .asc found' if sub.exists() or alt.exists() else
                                        '  no .asc (subckt must come from a .lib)'] += 1
                    elif ext == 'asy':
                        record_stats(st, ext, text)
                        obj = parse_asy(text, info, strict=True)
                        asy_stats(st, obj)
                        roundtrip(st, str(path), ext, text, obj)
                    else:
                        obj = parse_plt(text, info)
                        for sec in obj.sections:
                            st.dom('plt.section', sec.name)
                            for pane in sec.panes:
                                for k in pane.props:
                                    st.dom('plt.pane.key', k)
                            for k in sec.props:
                                st.dom('plt.section.key', k)
                    st.files[ext]['ok'] += 1
                    for w in obj.warnings:
                        st.warnings.append((str(path), w))
                        st.warning_kinds[f'{ext}: {strip_lineno(w)}'] += 1
                except Exception as e:         # noqa: BLE001
                    st.files[ext]['fail'] += 1
                    st.failures.append((str(path), f'{type(e).__name__}: {e}'))

    # ------------------------------------------------------------------ outputs
    def tsv(name, rows):
        with open(a.out / name, 'w', encoding='utf-8') as fh:
            for r in rows:
                fh.write('\t'.join(str(x).replace('\t', '\\t') for x in r) + '\n')

    tsv('failures.tsv', st.failures)
    tsv('warnings.tsv', st.warnings)
    tsv('roundtrip_diffs.tsv', st.rt_diffs)
    tsv('unresolved_symbols.tsv', st.unresolved)
    js = {k: {kk: dict(vv) for kk, vv in getattr(st, k).items()} if isinstance(getattr(st, k), dict)
          else dict(getattr(st, k)) for k in ('files', 'encoding', 'records', 'record_files', 'domains', 'grid')}
    js.update(roundtrip=dict(st.rt), hierarchy=dict(st.hier), warning_kinds=dict(st.warning_kinds),
              roots=[str(r) for r in roots], n_failures=len(st.failures), n_unresolved=len(st.unresolved))
    (a.out / 'validation.json').write_text(json.dumps(js, indent=1, ensure_ascii=False, default=str))

    lines = ['LTspice corpus validation', '=' * 25, 'roots: ' + ', '.join(map(str, roots)), '']
    total = sum(sum(c.values()) for c in st.files.values())
    ok = sum(c['ok'] for c in st.files.values())
    lines.append(f'TOTAL parsed {ok}/{total} ({100.0 * ok / max(total, 1):.2f}%)')
    for ext, c in sorted(st.files.items()):
        lines.append(f'  .{ext}: ok={c["ok"]} fail={c["fail"]}')
    lines += ['', 'Round-trip (re-serialised == original non-blank lines):']
    lines += [f'  {k}: {v}' for k, v in sorted(st.rt.items())]
    lines += ['', 'Encodings / newlines:']
    for ext, c in sorted(st.encoding.items()):
        for k, v in c.most_common():
            lines.append(f'  .{ext} {k}: {v}')
    lines += ['', 'Record keyword counts (occurrences / files):']
    for ext, c in sorted(st.records.items()):
        for k, v in c.most_common():
            lines.append(f'  .{ext} {k:<12} {v:>8} / {st.record_files[ext][k]}')
    lines += ['', 'Value domains:']
    for k in sorted(st.domains):
        c = st.domains[k]
        items = c.most_common(40)
        lines.append(f'  {k} ({len(c)} distinct): ' + ', '.join(f'{v}={n}' for v, n in items) +
                     (' ...' if len(c) > 40 else ''))
    lines += ['', 'Grid alignment (16 = multiple of 16, 8 = multiple of 8 only, off = neither):']
    for k in sorted(st.grid):
        lines.append(f'  {k}: ' + ', '.join(f'{v}={n}' for v, n in st.grid[k].most_common()))
    lines += ['', f'Hierarchy: {dict(st.hier)}', f'Unresolved symbol references: {len(st.unresolved)}']
    for (p, n), cnt in C(st.unresolved).most_common(15):
        lines.append(f'  {n}  ({Path(p).name}) x{cnt}')
    lines += ['', 'Warning kinds:']
    lines += [f'  {v:>6}  {k}' for k, v in st.warning_kinds.most_common(60)]
    lines += ['', f'Failures: {len(st.failures)}']
    lines += [f'  {p}: {e}' for p, e in st.failures[:50]]
    (a.out / 'validation_summary.txt').write_text('\n'.join(lines) + '\n', encoding='utf-8')
    print('\n'.join(lines[:12]))
    print(f'... full report: {a.out / "validation_summary.txt"}')
    return 1 if st.failures else 0


if __name__ == '__main__':
    sys.exit(main())
