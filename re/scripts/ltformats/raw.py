"""Reader (and minimal writer) for LTspice / SPICE3 waveform files (.raw).

Supports:
  * header in UTF-16LE (what LTspice writes) or 8-bit ASCII (ngspice, LTspice -ascii on some builds)
  * 'Binary:' and 'Values:' (ASCII) data sections
  * real and complex data; LTspice mixed precision (axis float64, other vars float32),
    'double' flag (all float64), ngspice all-float64 layout (auto-detected from file size)
  * 'fastaccess' flag (column-major / transposed storage)
  * 'stepped' flag: splits runs where the sweep axis restarts
  * LTspice transient time sign-bit quirk (abs() of the time axis)

NOT verified against real LTspice 26 output yet (no samples in corpus) -- see re/docs/formats/raw.md.

    from ltformats.raw import read_raw
    r = read_raw('foo.raw')
    t = r['time']; v = r['V(out)']
    for run in r.runs(): ...
"""
from __future__ import annotations

import re
from dataclasses import dataclass, field

import array
import struct


@dataclass
class Variable:
    index: int
    name: str
    kind: str          # 'time', 'frequency', 'voltage', 'device_current', 'subckt_current', ...
    extra: list = field(default_factory=list)


@dataclass
class RawFile:
    header: dict
    variables: list
    flags: set
    npoints: int
    data: list                    # data[var_index] -> list[float] or list[complex]
    encoding: str = 'utf-16le'
    binary: bool = True
    layout: str = 'ltspice'       # 'ltspice' (axis f64, others f32) | 'double' | 'fastaccess' | 'ascii'
    warnings: list = field(default_factory=list)
    backannotation: list = field(default_factory=list)
    negative_time_points: list = field(default_factory=list)   # indices whose stored time had the sign bit set

    @property
    def plotname(self):
        return self.header.get('Plotname', '')

    @property
    def is_complex(self):
        return 'complex' in self.flags

    def index(self, name):
        low = name.lower()
        for v in self.variables:
            if v.name.lower() == low:
                return v.index
        raise KeyError(name)

    def __getitem__(self, name):
        return self.data[self.index(name)]

    def run_boundaries(self):
        """Start indices of each .step run (stepped files store runs back-to-back)."""
        if 'stepped' not in self.flags or not self.npoints:
            return [0]
        ax = self.data[0]
        key = (lambda z: z.real) if self.is_complex else (lambda z: z)
        first = key(ax[0])
        starts = [0]
        for i in range(1, self.npoints):
            if key(ax[i]) == first and key(ax[i - 1]) != first:
                starts.append(i)
        return starts

    def runs(self):
        b = self.run_boundaries() + [self.npoints]
        for s, e in zip(b, b[1:]):
            yield [col[s:e] for col in self.data]


def _detect_header_encoding(buf: bytes) -> str:
    if buf[:2] == b'\xff\xfe':
        return 'utf-16le-bom'
    return 'utf-16le' if len(buf) > 1 and buf[1] == 0 else 'latin-1'


def _read_header(buf: bytes):
    enc = _detect_header_encoding(buf)
    if enc.startswith('utf-16le'):
        start = 2 if enc.endswith('bom') else 0
        # find "Binary:\n" or "Values:\n" in UTF-16
        for marker in ('Binary:', 'Values:'):
            for nl in ('\r\n', '\n'):
                pat = (marker + nl).encode('utf-16le')
                pos = buf.find(pat, start)
                if pos >= 0 and (pos - start) % 2 == 0:
                    text = buf[start:pos].decode('utf-16le')
                    return text, marker, pos + len(pat), 'utf-16le'
        raise ValueError('no Binary:/Values: marker in UTF-16 header')
    m = re.search(rb'^(Binary|Values):[ \t]*\r?\n', buf, re.M)
    if not m:
        raise ValueError('no Binary:/Values: marker in header')
    return buf[:m.start()].decode('latin-1'), m.group(1).decode() + ':', m.end(), 'latin-1'


def _parse_header(text: str):
    hdr, variables, backanno = {}, [], []
    lines = text.replace('\r\n', '\n').split('\n')
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        if not line.strip():
            continue
        if line.startswith('Variables:'):
            while i < len(lines) and lines[i][:1] in ('\t', ' ') and lines[i].strip():
                parts = lines[i].split()
                variables.append(Variable(int(parts[0]), parts[1], parts[2] if len(parts) > 2 else '', parts[3:]))
                i += 1
            continue
        key, _, val = line.partition(':')
        val = val.strip()
        if key == 'Backannotation':
            backanno.append(val)
        else:
            hdr[key.strip()] = val
    return hdr, variables, backanno


def read_raw(path_or_bytes) -> RawFile:
    buf = path_or_bytes if isinstance(path_or_bytes, (bytes, bytearray)) else open(path_or_bytes, 'rb').read()
    text, marker, off, enc = _read_header(buf)
    hdr, variables, backanno = _parse_header(text)
    flags = set(hdr.get('Flags', '').lower().split())
    nvars = int(hdr['No. Variables'])
    npts = int(hdr['No. Points'])
    warnings = []
    if len(variables) != nvars:
        warnings.append(f'header says {nvars} variables, found {len(variables)}')
        nvars = len(variables)
    cplx = 'complex' in flags
    body = buf[off:]
    if marker == 'Values:':
        data, npts2 = _read_ascii_values(body.decode('utf-16le' if enc.startswith('utf-16') else 'latin-1'),
                                         nvars, cplx)
        if npts2 != npts:
            warnings.append(f'No. Points={npts} but {npts2} parsed')
        layout = 'ascii'
        npts = npts2
    else:
        data, layout, npts = _read_binary(body, nvars, npts, flags, cplx, warnings)
    neg = []
    if not cplx and variables and variables[0].kind == 'time':
        # LTspice may store negative times (sign bit is an in-band flag, meaning unverified): keep it, return abs()
        neg = [i for i, t in enumerate(data[0]) if t < 0 or (t == 0 and str(t).startswith('-'))]
        data[0] = [abs(t) for t in data[0]]
    rf = RawFile(hdr, variables, flags, npts, data, enc, marker == 'Binary:', layout, warnings, backanno)
    rf.negative_time_points = neg
    return rf


def _read_ascii_values(text, nvars, cplx):
    toks = text.split()
    data = [[] for _ in range(nvars)]
    i = n = 0
    while i + nvars + 1 <= len(toks):
        i += 1   # point index
        for v in range(nvars):
            t = toks[i]
            i += 1
            if cplx:
                re_, im = t.split(',')
                data[v].append(complex(float(re_), float(im)))
            else:
                data[v].append(float(t))
        n += 1
    return data, n


def _read_binary(body, nvars, npts, flags, cplx, warnings):
    size = len(body)
    if cplx:
        layouts = [('double', 16 * nvars)]
    elif 'double' in flags:
        layouts = [('double', 8 * nvars)]
    else:
        # LTspice default; ngspice (all double); hypothetical all-float32 (.op plots without an axis -- unverified)
        layouts = [('ltspice', 8 + 4 * (nvars - 1)), ('double', 8 * nvars), ('float', 4 * nvars)]
    layout, rec = layouts[0]
    for name, r in layouts:
        if r * npts == size:
            layout, rec = name, r
            break
    else:
        if size != rec * npts:
            avail = size // rec
            warnings.append(f'data size {size} != {rec}*{npts}; using {avail} complete points')
            npts = min(npts, avail)
    if 'fastaccess' in flags:
        return _read_fastaccess(body, nvars, npts, cplx, layout), 'fastaccess', npts
    data = [None] * nvars
    if cplx:
        a = array.array('d', body[:rec * npts])
        for v in range(nvars):
            data[v] = [complex(a[2 * (p * nvars + v)], a[2 * (p * nvars + v) + 1]) for p in range(npts)]
    elif layout in ('double', 'float'):
        a = array.array('d' if layout == 'double' else 'f', body[:rec * npts])
        for v in range(nvars):
            data[v] = a[v::nvars].tolist()
    else:
        fmt = '<d' + 'f' * (nvars - 1)
        cols = list(zip(*struct.iter_unpack(fmt, body[:rec * npts]))) if npts else [()] * nvars
        data = [list(c) for c in cols]
    return data, layout, npts


def _read_fastaccess(body, nvars, npts, cplx, layout):
    """FastAccess: each variable's samples stored contiguously (variable-major).

    Assumption (unverified): axis is float64, other variables float32 unless 'double'."""
    data, pos = [], 0
    for v in range(nvars):
        if cplx:
            a = array.array('d', body[pos:pos + 16 * npts]); pos += 16 * npts
            data.append([complex(a[2 * i], a[2 * i + 1]) for i in range(npts)])
        else:
            w = 8 if (v == 0 or layout == 'double') else 4
            a = array.array('d' if w == 8 else 'f', body[pos:pos + w * npts]); pos += w * npts
            data.append(a.tolist())
    return data


# ---------------------------------------------------------------- writer (for fixtures / tests)
def write_raw(path, plotname, variables, data, flags=('real', 'forward'), title='* test', binary=True,
              encoding='utf-16le', layout=None, date='Thu Jan  1 00:00:00 2026', command='turbo-spice ltformats'):
    """variables: list of (name, kind).  data: list of columns.  layout: None (auto), 'double', 'fastaccess'."""
    flags = list(flags)
    if layout == 'double' and 'double' not in flags:
        flags.append('double')
    if layout == 'fastaccess' and 'fastaccess' not in flags:
        flags.append('fastaccess')
    npts = len(data[0]) if data else 0
    cplx = 'complex' in flags
    h = [f'Title: {title}', f'Date: {date}', f'Plotname: {plotname}', f'Flags: {" ".join(flags)}',
         f'No. Variables: {len(variables)}', f'No. Points: {npts:>21}', 'Offset:   0.0000000000000000e+000',
         f'Command: {command}', 'Variables:']
    h += [f'\t{i}\t{n}\t{k}' for i, (n, k) in enumerate(variables)]
    h.append('Binary:' if binary else 'Values:')
    head = ('\n'.join(h) + '\n').encode('utf-16le' if encoding == 'utf-16le' else 'latin-1')
    out = bytearray(head)
    if not binary:
        lines = []
        for p in range(npts):
            for v in range(len(variables)):
                x = data[v][p]
                s = f'{x.real:.16e},{x.imag:.16e}' if cplx else f'{x:.16e}'
                lines.append(f'{p}\t{s}' if v == 0 else f'\t{s}')
        out += ('\n'.join(lines) + '\n').encode('utf-16le' if encoding == 'utf-16le' else 'latin-1')
    elif layout == 'fastaccess':
        for v, col in enumerate(data):
            if cplx:
                out += array.array('d', [c for z in col for c in (z.real, z.imag)]).tobytes()
            else:
                out += array.array('d' if (v == 0 or 'double' in flags) else 'f', col).tobytes()
    else:
        for p in range(npts):
            for v, col in enumerate(data):
                if cplx:
                    out += struct.pack('<dd', col[p].real, col[p].imag)
                elif v == 0 or 'double' in flags:
                    out += struct.pack('<d', col[p])
                else:
                    out += struct.pack('<f', col[p])
    with open(path, 'wb') as f:
        f.write(out)
