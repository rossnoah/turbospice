#!/usr/bin/env python3
"""Regenerate the HiSIM-HV Rust sources from the 1.2.1 C sources (conversion + patches)."""
import re, subprocess, sys, os, shutil
HERE=os.path.dirname(os.path.abspath(__file__))
G=os.environ.get('HV_WORK','/tmp/hisimhv_gen'); os.makedirs(G+'/hv',exist_ok=True)
D=os.environ['HV_SRC']  # ngspice src/spicelib/devices/hisimhv at commit 1906903fb4 (HiSIM_HV 1.2.1)
OUT=os.path.join(HERE,'../../src/devices/hisimhv')
os.makedirs(OUT, exist_ok=True)
def conv(path, a, b, decls=False):
    args=['python3', HERE+'/c2rs_hv.py', 'HSMHV', path, str(a), str(b)] + (['--decls'] if decls else [])
    r=subprocess.run(args, capture_output=True, text=True)
    if r.returncode: sys.exit('conv failed %s %s-%s: %s' % (path,a,b,r.stderr[-500:]))
    return r.stdout
def rep(s, a, b, cnt=None):
    if a not in s: sys.exit('patch target missing: '+a[:100])
    return s.replace(a, b) if cnt is None else s.replace(a, b, cnt)
# ---- defs
subprocess.run(['python3', HERE+'/gen_hv.py', D, OUT+'/defs.rs', G+'/hv_states.json'], check=True, capture_output=True)
exec(open(HERE+'/patch_defs.py').read())
# ---- eval
exec(open(HERE+'/build_eval.py').read())
exec(open(HERE+'/build_rest.py').read())
exec(open(HERE+'/fixes.py').read())
print('ok')
