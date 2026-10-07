#!/usr/bin/env python3
"""Self-test for raw.py using synthetic files in every supported layout (no LTspice samples exist yet).
usage: python3 -m ltformats.test_raw   (from re/scripts)"""
import math
import os
import tempfile

from ltformats.raw import read_raw, write_raw


def main():
    d = tempfile.mkdtemp()
    n = 50
    t = [i * 1e-5 for i in range(n)]
    v = [math.sin(x * 1e4) for x in t]
    i_ = [x * 1e-3 for x in v]
    vars_ = [('time', 'time'), ('V(out)', 'voltage'), ('I(R1)', 'device_current')]
    cases = {
        'tran_bin': dict(binary=True),
        'tran_double': dict(binary=True, layout='double'),
        'tran_fast': dict(binary=True, layout='fastaccess'),
        'tran_ascii': dict(binary=False),
        'tran_ascii_latin1': dict(binary=False, encoding='latin-1'),
    }
    ok = True
    for name, kw in cases.items():
        p = os.path.join(d, name + '.raw')
        write_raw(p, 'Transient Analysis', vars_, [t, v, i_], **kw)
        r = read_raw(p)
        err = max(abs(a - b) for a, b in zip(r['V(out)'], v))
        good = r.npoints == n and err < 1e-6 and r['time'] == t
        ok &= good
        print(f'{name:18s} layout={r.layout:10s} enc={r.encoding:9s} npts={r.npoints} maxerr={err:.2e} {"OK" if good else "FAIL"}')
    # complex AC
    f = [10 ** (1 + k / 10) for k in range(n)]
    h = [1 / complex(1, x / 1e3) for x in f]
    p = os.path.join(d, 'ac.raw')
    write_raw(p, 'AC Analysis', [('frequency', 'frequency'), ('V(out)', 'voltage')],
              [[complex(x, 0) for x in f], h], flags=('complex', 'forward', 'log'))
    r = read_raw(p)
    good = r.is_complex and max(abs(a - b) for a, b in zip(r['V(out)'], h)) < 1e-12
    ok &= good
    print(f'{"ac_complex":18s} layout={r.layout:10s} {"OK" if good else "FAIL"}')
    # stepped: 3 runs concatenated, with LTspice negative-time quirk
    tt = (t + t + t)
    tt = [-x if k % 7 == 3 else x for k, x in enumerate(tt)]
    p = os.path.join(d, 'step.raw')
    write_raw(p, 'Transient Analysis', vars_, [tt, v * 3, i_ * 3], flags=('real', 'forward', 'stepped'))
    r = read_raw(p)
    good = r.run_boundaries() == [0, n, 2 * n] and len(list(r.runs())) == 3 and min(r['time']) >= 0
    ok &= good
    print(f'{"stepped":18s} runs={r.run_boundaries()} neg_time={len(r.negative_time_points)} {"OK" if good else "FAIL"}')
    # ngspice-style: ASCII header, all-double data, no 'double' flag
    p = os.path.join(d, 'ngspice.raw')
    write_raw(p, 'Transient Analysis', vars_, [t, v, i_], encoding='latin-1', flags=('real',), layout=None)
    raw = open(p, 'rb').read()
    head, body = raw.split(b'Binary:\n', 1)
    import struct
    body = b''.join(struct.pack('<ddd', a, b, c) for a, b, c in zip(t, v, i_))
    open(p, 'wb').write(head + b'Binary:\n' + body)
    r = read_raw(p)
    good = r.layout == 'double' and r['V(out)'] == v
    ok &= good
    print(f'{"ngspice_double":18s} layout={r.layout:10s} {"OK" if good else "FAIL"}')
    print('ALL OK' if ok else 'FAILURES')
    return 0 if ok else 1


if __name__ == '__main__':
    raise SystemExit(main())
