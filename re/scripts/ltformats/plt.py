"""Reader for LTspice plot-settings files (.plt).

Structure (one or more sections, one per analysis type):

    [Transient Analysis]
    {
       Npanes: 2
       Active Pane: 1            (optional)
       {
          traces: 2 {524290,0,"V(out)"} {268959747,0,"I(R1)"}
          X: ('m',0,0,0.001,0.01)
          Y[0]: (' ',1,-1,0.2,1)
          ...
       },
       {
          ...
       }
    }
"""
from __future__ import annotations

import re
from dataclasses import dataclass, field

from .textio import TextInfo, decode, split_lines

_NUM = r'[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?|[-+]?inf|nan'
_AXIS = re.compile(r"^\('(.)',(-?\d+),(%s),(%s),(%s)\)$" % (_NUM, _NUM, _NUM))
_UNITAXIS = re.compile(r"^\('(.)',(-?\d+),(-?\d+),(-?\d+),(%s),(%s),(%s)\)$" % (_NUM, _NUM, _NUM))
_TRACE = re.compile(r'\{(-?\d+),(-?\d+),"((?:[^"]|"")*)"\}')
_PT = r'\((%s),(%s)\)' % (_NUM, _NUM)
_GRAPHIC = re.compile(r'^"([^"]*)" (-?\d+) (-?\d+) %s %s$' % (_PT, _PT))
_TEXT = re.compile(r'^"([^"]*)" (-?\d+) %s ;(.*)$' % _PT)

INT_KEYS = {'Npanes', 'Active Pane', 'LargePixels', 'GridStyle', 'PltReal', 'PltImag', 'PltMag', 'PltDel',
            'Representation', 'NeyeDiagPeriods', 'EyeDiagram', 'Nyquist'}
INTS_KEYS = {'Log', 'PltPhi'}
NUM_KEYS = {'Baudrate', 'EyeDiagDelay', 'EyeDiagPeriod', 'TeyeStart', 'TeyeEnd'}
GRAPHIC_KEYS = {'Line', 'Arrow', 'Circle', 'Rectangle'}


@dataclass
class Axis:
    prefix: str          # SI prefix char used for tick labels (' ', 'K', 'm', 'µ', 'n', ...; '_' = unused axis)
    flag: int            # observed 0/1 (meaning unverified: probably manual-range / "log" bit)
    lo: float
    step: float
    hi: float


@dataclass
class UnitAxis:          # Volts:/Amps:/Units: "u" -- per-quantity left axis ranges
    prefix: str
    a: int
    b: int
    c: int
    lo: float
    step: float
    hi: float


@dataclass
class Trace:
    id: int              # packed: low 16 bits = variable index, high bits = quantity/flags (see plt.md)
    axis: int            # 0 = left axis; others observed rarely
    expr: str


@dataclass
class Pane:
    traces: list = field(default_factory=list)
    props: dict = field(default_factory=dict)       # key -> parsed value (X, Y[0], Y[1], Volts, Log, ...)
    graphics: list = field(default_factory=list)    # (kind, color/style, ...) annotations


@dataclass
class PlotSection:
    name: str
    npanes: int = 0
    active_pane: int | None = None
    panes: list = field(default_factory=list)
    props: dict = field(default_factory=dict)


@dataclass
class PlotSettings:
    sections: list = field(default_factory=list)
    info: TextInfo | None = None
    warnings: list = field(default_factory=list)


class PltError(ValueError):
    pass


def _parse_value(key, val, warn, lineno):
    if key in INT_KEYS:
        return int(val)
    if key in INTS_KEYS:
        return [int(x) for x in val.split()]
    if key in NUM_KEYS:
        return float(val)
    if key in ('X', 'Y[0]', 'Y[1]'):
        m = _AXIS.match(val)
        if not m:
            raise PltError(f'line {lineno}: bad axis {val!r}')
        return Axis(m[1], int(m[2]), float(m[3]), float(m[4]), float(m[5]))
    if key in ('Volts', 'Amps', 'Units'):
        unit = None
        if key == 'Units':
            m = re.match(r'^"([^"]*)" (.*)$', val)
            if not m:
                raise PltError(f'line {lineno}: bad Units {val!r}')
            unit, val = m[1], m[2]
        m = _UNITAXIS.match(val)
        if not m:
            raise PltError(f'line {lineno}: bad {key} axis {val!r}')
        ax = UnitAxis(m[1], int(m[2]), int(m[3]), int(m[4]), float(m[5]), float(m[6]), float(m[7]))
        return (unit, ax) if key == 'Units' else ax
    if key in ('Parametric',):
        return val.strip('"')
    if key in GRAPHIC_KEYS:
        m = _GRAPHIC.match(val)
        if not m:
            raise PltError(f'line {lineno}: bad {key} {val!r}')
        return (m[1], int(m[2]), int(m[3]), (float(m[4]), float(m[5])), (float(m[6]), float(m[7])))
    if key == 'Text':
        m = _TEXT.match(val)
        if not m:
            raise PltError(f'line {lineno}: bad Text {val!r}')
        return (m[1], int(m[2]), (float(m[3]), float(m[4])), m[5])
    if key == 'StepLegend':
        m = re.match('^' + _PT + '$', val)
        if not m:
            raise PltError(f'line {lineno}: bad StepLegend {val!r}')
        return (float(m[1]), float(m[2]))
    warn(f'line {lineno}: unknown key {key!r}')
    return val


def parse_plt(text: str, info: TextInfo | None = None) -> PlotSettings:
    ps = PlotSettings(info=info)
    warn = ps.warnings.append
    depth = 0
    sec: PlotSection | None = None
    pane: Pane | None = None
    for lineno, raw in enumerate(split_lines(text), 1):
        s = raw.strip()
        if not s:
            continue
        if depth == 0:
            if s.startswith('[') and s.endswith(']'):
                sec = PlotSection(s[1:-1])
                ps.sections.append(sec)
            elif s == '{' and sec is not None:
                depth = 1
            else:
                raise PltError(f'line {lineno}: expected [Section] or {{: {raw!r}')
            continue
        if s == '{':
            if depth != 1:
                raise PltError(f'line {lineno}: unexpected {{')
            pane = Pane()
            sec.panes.append(pane)
            depth = 2
            continue
        if s in ('}', '},'):
            depth -= 1
            if depth == 0:
                if sec.npanes != len(sec.panes):
                    warn(f'section {sec.name!r}: Npanes={sec.npanes} but {len(sec.panes)} panes')
                sec = None
            pane = None
            continue
        if ':' not in s:
            raise PltError(f'line {lineno}: expected key: value: {raw!r}')
        key, val = s.split(':', 1)
        key, val = key.strip(), val.strip()
        if depth == 1:
            v = _parse_value(key, val, warn, lineno)
            if key == 'Npanes':
                sec.npanes = v
            elif key == 'Active Pane':
                sec.active_pane = v
            else:
                sec.props[key] = v
        else:
            if key == 'traces':
                m = re.match(r'^(\d+)\s*(.*)$', val)
                if not m:
                    raise PltError(f'line {lineno}: bad traces {val!r}')
                tr = [Trace(int(a), int(b), c.replace('""', '"')) for a, b, c in _TRACE.findall(m[2])]
                if len(tr) != int(m[1]):
                    warn(f'line {lineno}: traces count {m[1]} != {len(tr)} parsed')
                pane.traces = tr
            elif key in GRAPHIC_KEYS or key == 'Text':
                pane.graphics.append((key,) + _parse_value(key, val, warn, lineno))
            else:
                pane.props[key] = _parse_value(key, val, warn, lineno)
    if depth != 0:
        raise PltError('unbalanced braces at EOF')
    return ps


def read_plt(path) -> PlotSettings:
    with open(path, 'rb') as f:
        text, info = decode(f.read())
    return parse_plt(text, info)
