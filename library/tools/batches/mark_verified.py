"""Mark staged units the workflow verified (confirmed, or fixed -> ok) with
meta.verified = true. Usage: mark_verified.py <workflow output json>..."""
import json, sys
from pathlib import Path
S = Path('/Users/noah/Code/turbo-spice/library/models/staging')
n = 0
for out in sys.argv[1:]:
    res = json.load(open(out))['result']['results']
    for r in res:
        if r['status'] not in ('confirmed', 'fixed->ok'):
            continue
        f = S / f"{r['unit']}.json"
        if not f.exists():
            continue
        j = json.load(open(f))
        if j.get('meta', {}).get('status') == 'ok':
            j['meta']['verified'] = True
            json.dump(j, open(f, 'w'), indent=1)
            n += 1
print(n, 'units marked verified')
