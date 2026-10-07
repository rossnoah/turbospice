#!/usr/bin/env python3
"""Empirically determine SYMBOL orientation transforms: for each instance, transform the resolved
.asy pins with each candidate matrix and count pins landing on wire endpoints / flags.
usage: cd re/scripts && python3 -m ltformats.analysis.orientation_check"""
import collections
import os
from pathlib import Path

from ltformats.asc import read_asc
from ltformats.asy import read_asy
from ltformats.validate_corpus import LIB, RE_ROOT, SymbolIndex

# (a,b,c,d): x' = a*x + b*y ; y' = c*x + d*y   (screen coords, y down)
MATS = {'I': (1, 0, 0, 1), 'cw90': (0, -1, 1, 0), '180': (-1, 0, 0, -1), 'ccw90': (0, 1, -1, 0),
        'mirx': (-1, 0, 0, 1), 'mirx*cw90': (0, -1, -1, 0), 'miry': (1, 0, 0, -1), 'mirx*ccw90': (0, 1, 1, 0)}


def main():
    idx, cache = SymbolIndex(LIB / 'sym'), {}
    score = collections.defaultdict(collections.Counter)
    for dp, _, fn in os.walk(RE_ROOT / 'extract/examples'):
        for f in fn:
            if not f.endswith('.asc'):
                continue
            p = Path(dp) / f
            s = read_asc(p)
            pts = {(w.x1, w.y1) for w in s.wires} | {(w.x2, w.y2) for w in s.wires} | {(g.x, g.y) for g in s.flags}
            for sy in s.symbols:
                how, ap = idx.resolve(sy.name, p.parent)
                if not how:
                    continue
                if ap not in cache:
                    cache[ap] = read_asy(ap).pins
                for k, (a, b, c, d) in MATS.items():
                    score[sy.orient][k] += sum((sy.x + a * q.x + b * q.y, sy.y + c * q.x + d * q.y) in pts
                                               for q in cache[ap])
    for o in sorted(score):
        print(o, score[o].most_common(3))


if __name__ == '__main__':
    main()
