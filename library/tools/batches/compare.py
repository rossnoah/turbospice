"""Datasheet-check score of our models vs LTspice's own models (oracle) for the parts in a merge list."""
import json, sys
sys.path.insert(0, '/Users/noah/Code/turbo-spice/library/tools')
import discrete_tests as d
from pathlib import Path
from collections import defaultdict
R = Path('/Users/noah/Code/turbo-spice')
W = json.load(open(sys.argv[1]))['merged']
tr = json.load(open(R / 'library/models/test_results.json'))
oc = json.load(open(R / 'library/models/oracle_compare.json'))
fam = {t.p['name']: t.family for t in d.all_tests()}
agg = defaultdict(lambda: [0, 0, 0, 0, 0, 0])
for p in W:
    if p not in tr: continue
    a = agg[fam.get(p, '?')]; a[0] += 1; a[4] += tr[p]['pass']
    lv = oc.get(p, {}).get('values', {})
    a[5] += bool(lv)
    for name, kind, vals, cond in d.parse_checks((R / f'conformance/circuits/library/{p}.cir').read_text()):
        y = lv.get(name.lower())
        if y is None: continue
        x = tr[p]['values'].get(name.lower())
        a[1] += d.judge(kind, vals, x); a[2] += d.judge(kind, vals, y); a[3] += 1
tot = [sum(v[i] for v in agg.values()) for i in range(6)]
for k, v in list(agg.items()) + [('TOTAL', tot)]:
    if v[3]:
        print(f"{k:8s} parts={v[0]:4d} pass-all={v[4]:4d} with-oracle={v[5]:4d}  ours {v[1]}/{v[3]} ({100*v[1]/v[3]:.0f}%)  ltspice {v[2]}/{v[3]} ({100*v[2]/v[3]:.0f}%)")
