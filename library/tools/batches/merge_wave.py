"""Merge library/models/<wave>/*.json (status ok only) into datasheet_figures.json,
in the file's one-entry-per-line style, and add identity LTSPICE_EQUIV entries.
Usage: python3 /tmp/merge_wave.py wave1"""
import json, glob, os, sys, re
wave = sys.argv[1]
R = '/Users/noah/Code/turbo-spice/library'
P = f'{R}/models/datasheet_figures.json'
lines = open(P).read().split('\n')
d = json.loads('\n'.join(lines))
have = set()
for k, v in d.items():
    if isinstance(v, list):
        for e in v:
            if isinstance(e, dict):
                if 'name' in e: have.add(e['name'].upper())
                if 'prefix' in e:
                    for r in e['rows']: have.add((e['prefix'] + r[0]).upper())
by, names, skipped = {}, [], {}
for f in sorted(glob.glob(f'{R}/models/{wave}/*.json')):
    part = os.path.basename(f)[:-5]
    try:
        j = json.load(open(f))
    except Exception as ex:
        skipped[part] = f'bad json: {ex}'; continue
    st = j.get('meta', {}).get('status')
    if st != 'ok' or not j.get('entry') or (wave == 'staging' and not j['meta'].get('verified')):
        skipped[part] = st; continue
    entries = j['entry'] if isinstance(j['entry'], list) else [j['entry']]
    took = False
    for e in entries:
        if 'prefix' in e:
            e['rows'] = [r for r in e['rows'] if (e['prefix'] + r[0]).upper() not in have]
            nms = [e['prefix'] + r[0] for r in e['rows']]
        else:
            nms = [e['name']] if e['name'].upper() not in have else []
        if not nms:
            continue
        if 'mfg' in e: e['mfg'] = e['mfg'].replace(' ', '_')
        by.setdefault(j['family'], []).append(e); names += nms; have.update(n.upper() for n in nms); took = True
    if not took:
        skipped[part] = 'duplicate'; continue
for fam, es in by.items():
    s = lines.index(f'  "{fam}": [')
    k = s + 1
    while lines[k].strip() not in (']', '],'): k += 1
    lines[k - 1] = lines[k - 1].rstrip() + ','
    new = ['    ' + json.dumps(e, ensure_ascii=False) + ',' for e in es]
    new[-1] = new[-1][:-1]
    lines[k:k] = new
open(P, 'w').write('\n'.join(lines))
json.load(open(P))
# oracle name map
p = f'{R}/tools/discrete_tests.py'; s = open(p).read()
m = re.search(r'LTSPICE_EQUIV = \{.*?\n\}', s, re.S)
block = m.group(0)
rows, cur = [], '   '
for n in names:
    item = f' "{n}": "{n}",'
    if len(cur) + len(item) > 104: rows.append(cur); cur = '   '
    cur += item
rows.append(cur)
block2 = block[:-2] + f'\n    # library {wave}\n' + '\n'.join(rows) + '\n}'
open(p, 'w').write(s.replace(block, block2))
json.dump({'merged': names, 'skipped': skipped}, open(f'/tmp/{wave}_merge.json', 'w'), indent=1)
print(len(names), 'merged;', len(skipped), 'skipped:', skipped)
