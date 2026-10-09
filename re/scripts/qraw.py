#!/usr/bin/env python3
"""Reader for QSPICE .qraw waveform files (format: re/docs/qspice/qraw-format.md).

Clean-room: written from black-box observation of files produced by our own circuits.
Stdlib only.

Library use:
    from qraw import read_qraw
    q = read_qraw("x.qraw")
    q.names            # ['Time', 'V(in)', ...]
    q.data['V(out)']   # list of float (or complex for AC/noise-complex) for all points
    q.runs()           # list of (step_params: dict, slice) for .step files (one run if not stepped)

CLI:
    qraw.py FILE                     header summary
    qraw.py FILE --csv [VAR ...]     CSV of selected variables (default: all)
    qraw.py FILE --json              header + vectors as JSON (complex as [re, im])
"""
import json
import math
import struct
import sys


class QRaw:
    def __init__(self):
        self.header = {}        # 'Title', 'Date', 'Plotname', 'Flags', 'Command', ...
        self.flags = set()      # {'real'|'complex', 'stepped', ...}
        self.abscissa = None    # (start, stop, scale) when present
        self.params = []        # ['temp=27', ...] from '.param' header lines
        self.aliases = {}       # name -> expression from '.alias' header lines
        self.names = []
        self.kinds = []         # 'time', 'voltage', 'current', 'frequency', 'parameter', 'power', ...
        self.npoints = 0
        self.data = {}          # name -> list

    @property
    def complex(self):
        return 'complex' in self.flags

    def runs(self):
        """Split a stepped file into runs. QSPICE concatenates the runs and adds each stepped
        parameter as an extra column of kind 'parameter'; a run boundary is where any parameter
        column changes value or the abscissa restarts (decreases)."""
        n = self.npoints
        if 'stepped' not in self.flags:  # '.net' S/Z/Y/H columns are also kind 'parameter'
            return [({}, slice(0, n))]
        pcols = [nm for nm, k in zip(self.names, self.kinds) if k == 'parameter']
        x = self.data[self.names[0]] if self.names and self.kinds[0] != 'parameter' else None
        starts = [0]
        for i in range(1, n):
            new = any(self.data[p][i] != self.data[p][i - 1] for p in pcols)
            if not new and x is not None and 'stepped' in self.flags:
                xi, xp = (x[i].real, x[i - 1].real) if self.complex else (x[i], x[i - 1])
                new = xi < xp
            if new:
                starts.append(i)
        out = []
        for j, s in enumerate(starts):
            e = starts[j + 1] if j + 1 < len(starts) else n
            vals = {p: (self.data[p][s].real if self.complex else self.data[p][s]) for p in pcols}
            out.append((vals, slice(s, e)))
        return out


def read_qraw(path):
    with open(path, 'rb') as f:
        buf = f.read()
    q = QRaw()
    # Header is UTF-8 text terminated by a line 'Binary:' or 'Values:'.
    bi = buf.find(b'\nBinary:\n')
    vi = buf.find(b'\nValues:\n')
    if bi < 0 and vi < 0:
        raise ValueError('not a .qraw file: no Binary:/Values: marker')
    binary = bi >= 0 and (vi < 0 or bi < vi)
    mark = bi if binary else vi
    head = buf[:mark + 1].decode('utf-8', errors='replace')
    body_start = mark + len(b'\nBinary:\n')  # same length as '\nValues:\n'
    lines = head.split('\n')
    i = 0
    nvars = 0
    while i < len(lines):
        ln = lines[i]
        if ln.startswith('Variables:'):
            i += 1
            while i < len(lines) and lines[i].startswith('\t'):
                parts = lines[i].strip('\t').split('\t')
                q.names.append(parts[1])
                q.kinds.append(parts[2] if len(parts) > 2 else '')
                i += 1
            continue
        if ln.startswith('.param '):
            q.params.append(ln[7:].strip())
        elif ln.startswith('.alias '):
            rest = ln[7:].strip()
            nm, _, expr = rest.partition(' ')
            q.aliases[nm] = expr.strip()
        elif ':' in ln:
            k, _, v = ln.partition(':')
            v = v.strip()
            q.header[k] = v
            if k == 'Flags':
                q.flags = set(v.split())
            elif k == 'No. Variables':
                nvars = int(v)
            elif k == 'No. Points':
                q.npoints = int(v)
            elif k == 'Abscissa':
                p = v.split()
                if len(p) >= 2:
                    q.abscissa = (float(p[0]), float(p[1]), p[2] if len(p) > 2 else '')
        i += 1
    if nvars and nvars != len(q.names):
        raise ValueError('variable count mismatch: header %d, listed %d' % (nvars, len(q.names)))
    nv = len(q.names)
    cols = [[] for _ in range(nv)]
    # In complex files, a leading abscissa column (frequency) is stored as one real double;
    # every other column as (re, im) doubles. Op-point files have no abscissa.
    has_x = nv > 0 and q.kinds[0] in ('time', 'frequency') or (
        nv > 0 and q.header.get('Plotname', '').startswith('DC') and 'Abscissa' in q.header)
    if binary:
        if q.complex:
            per = (8 if has_x else 16) + 16 * (nv - 1)
            fmt = '<' + ('d' if has_x else 'dd') + 'dd' * (nv - 1)
        else:
            per = 8 * nv
            fmt = '<' + 'd' * nv
        npts = q.npoints
        avail = (len(buf) - body_start) // per
        if avail < npts:  # truncated (e.g. aborted run): read what is there
            npts = avail
        st = struct.Struct(fmt)
        for p in range(npts):
            v = st.unpack_from(buf, body_start + p * per)
            if q.complex:
                j = 0
                for c in range(nv):
                    if c == 0 and has_x:
                        cols[c].append(complex(v[j], 0.0)); j += 1
                    else:
                        cols[c].append(complex(v[j], v[j + 1])); j += 2
            else:
                for c in range(nv):
                    cols[c].append(v[c])
        q.npoints = npts
    else:
        toks = buf[body_start:].decode('utf-8', errors='replace').split()
        # Each point: index, then nv values (complex as 're,im')
        k = 0
        npts = 0
        while k < len(toks) and npts < q.npoints:
            k += 1  # point index
            for c in range(nv):
                t = toks[k]; k += 1
                if q.complex:
                    if ',' in t:
                        a, b = t.split(',', 1)
                        cols[c].append(complex(float(a), float(b)))
                    else:
                        cols[c].append(complex(float(t), 0.0))
                else:
                    cols[c].append(float(t))
            npts += 1
        q.npoints = npts
    q.data = dict(zip(q.names, cols))
    return q


def _fmt(v):
    if isinstance(v, complex):
        return '%.17g,%.17g' % (v.real, v.imag)
    return '%.17g' % v


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    q = read_qraw(argv[1])
    if '--csv' in argv:
        sel = [a for a in argv[argv.index('--csv') + 1:] if not a.startswith('--')] or q.names
        print(','.join(sel))
        for i in range(q.npoints):
            print(','.join(_fmt(q.data[n][i]) for n in sel))
    elif '--json' in argv:
        enc = lambda v: [v.real, v.imag] if isinstance(v, complex) else (None if math.isnan(v) else v)
        json.dump({'header': q.header, 'flags': sorted(q.flags), 'params': q.params,
                   'aliases': q.aliases, 'names': q.names, 'kinds': q.kinds,
                   'data': {n: [enc(v) for v in q.data[n]] for n in q.names}}, sys.stdout)
    else:
        for k in ('Title', 'Plotname', 'Flags', 'Abscissa', 'No. Points', 'Command'):
            if k in q.header:
                print('%-12s %s' % (k + ':', q.header[k]))
        if q.params:
            print('params:      ' + ', '.join(q.params))
        for n, e in q.aliases.items():
            print('alias:       %s = %s' % (n, e))
        runs = q.runs()
        if len(runs) > 1:
            print('runs:        %d  %s' % (len(runs), '; '.join(
                ' '.join('%s=%g' % kv for kv in r[0].items()) for r in runs[:8])))
        for n, k in zip(q.names, q.kinds):
            col = q.data[n]
            if col:
                a = col[-1]
                print('  %-24s %-10s last=%s' % (n, k, _fmt(a)))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
