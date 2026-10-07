"""Records shared by .asc schematics and .asy symbols (graphics, text, attribute windows)."""
from __future__ import annotations

import re
from dataclasses import dataclass, field

# ---------------------------------------------------------------- value domains
ORIENTATIONS = ('R0', 'R90', 'R180', 'R270', 'M0', 'M90', 'M180', 'M270')

# Text justifications.  LTspice matches on the first two letters, case-insensitively
# (binary has the table "LE RI BO CE VL VR VT VB IN"); anything else falls back to Top.
JUSTIFICATIONS = ('Left', 'Right', 'Center', 'Top', 'Bottom',
                  'VLeft', 'VRight', 'VCenter', 'VTop', 'VBottom', 'Invisible')
PIN_JUSTIFICATIONS = ('NONE', 'LEFT', 'RIGHT', 'TOP', 'BOTTOM', 'VLEFT', 'VRIGHT', 'VTOP', 'VBOTTOM')

# Font size index -> scale shown in the GUI combo box ("1.5(default)" is index 2).
FONT_SCALE = {0: 0.625, 1: 1.0, 2: 1.5, 3: 2.0, 4: 2.5, 5: 3.5, 6: 5.0, 7: 7.0}

LINE_WIDTHS = ('Normal', 'Wide')   # only Normal occurs in the corpus; writer only emits Normal
LINE_STYLES = {0: 'Solid', 1: 'Dash', 2: 'Dot', 3: 'DashDot', 4: 'DashDotDot'}
IOPIN_POLARITIES = ('In', 'Out', 'BiDir')
SYMBOL_TYPES = ('CELL', 'BLOCK')  # case-insensitive in practice ('Block' occurs)

# Attribute-window ids (WINDOW n ...) -> attribute name (from the attribute table in LTspice.exe).
WINDOW_IDS = {0: 'InstName', 1: 'Type', 2: 'RefName', 3: 'Value', 38: 'SpiceModel', 39: 'SpiceLine',
              40: 'SpiceLine2', 47: 'Def_Sub', 123: 'Value2', 150: 'SpiceLine3', 162: 'User1',
              163: 'User2', 164: 'User3', 165: 'User4', 166: 'User5'}

_INT = re.compile(r'^[+-]?\d+$')


class ParseError(ValueError):
    def __init__(self, msg, lineno=None, line=None):
        super().__init__(f'line {lineno}: {msg}: {line!r}' if lineno else msg)
        self.lineno, self.line = lineno, line


def ints(tokens, lineno, line):
    out = []
    for t in tokens:
        if not _INT.match(t):
            raise ParseError(f'expected integer, got {t!r}', lineno, line)
        out.append(int(t))
    return out


def rest_after(line: str, n: int) -> str | None:
    """Return the raw text after the n-th whitespace-separated token (one separating space removed).

    Used for SYMATTR/PINATTR/TEXT whose last field is free text that may contain spaces.
    Returns None if the line has fewer than n tokens followed by a separator."""
    m = re.match(r'^\s*' + r'\S+\s' * (n - 1) + r'\S+', line)
    if not m:
        return None
    rest = line[m.end():]
    if not rest:
        return None
    return rest[1:] if rest[0] in ' \t' else rest


@dataclass
class Window:          # WINDOW id x y justification [fontsize]
    id: int
    x: int
    y: int
    just: str
    size: int | None = 2   # None when the size field is missing (1 file in corpus)
    lineno: int = 0

    def dump(self):
        return f'WINDOW {self.id} {self.x} {self.y} {self.just}' + ('' if self.size is None else f' {self.size}')


@dataclass
class Shape:           # LINE/RECTANGLE/CIRCLE/ARC <width> coords... [style]
    kind: str          # 'LINE' | 'RECTANGLE' | 'CIRCLE' | 'ARC'
    width: str         # 'Normal' (or 'Wide')
    coords: list       # LINE: x1 y1 x2 y2; RECTANGLE/CIRCLE: bbox x1 y1 x2 y2; ARC: bbox(4) + start(2) + end(2)
    style: int | None = None   # None = field omitted (solid)
    lineno: int = 0

    def dump(self):
        s = f'{self.kind} {self.width} ' + ' '.join(map(str, self.coords))
        return s if self.style is None else f'{s} {self.style}'


@dataclass
class Text:            # TEXT x y just size text
    x: int
    y: int
    just: str
    size: int
    text: str          # raw text as stored (asc: starts with '!' directive or ';' comment; '\n' literal = newline)
    lineno: int = 0

    @property
    def kind(self):
        return {'!': 'directive', ';': 'comment'}.get(self.text[:1], 'plain')

    @property
    def lines(self):
        body = self.text[1:] if self.text[:1] in '!;' else self.text
        return body.split('\\n')

    def dump(self):
        return f'TEXT {self.x} {self.y} {self.just} {self.size} {self.text}'


SHAPE_NCOORD = {'LINE': 4, 'RECTANGLE': 4, 'CIRCLE': 4, 'ARC': 8}


def parse_shape(tok, lineno, line):
    kind = tok[0]
    n = SHAPE_NCOORD[kind]
    if len(tok) not in (2 + n, 3 + n):
        raise ParseError(f'{kind}: expected {2 + n} or {3 + n} tokens', lineno, line)
    vals = ints(tok[2:], lineno, line)
    return Shape(kind, tok[1], vals[:n], vals[n] if len(vals) > n else None, lineno)


def parse_window(tok, lineno, line):
    if len(tok) not in (5, 6):
        raise ParseError('WINDOW: expected 5 or 6 tokens', lineno, line)
    i, x, y = ints(tok[1:4], lineno, line)
    size = ints(tok[5:6], lineno, line)[0] if len(tok) == 6 else None
    return Window(i, x, y, tok[4], size, lineno)


def parse_text(tok, lineno, line):
    if len(tok) < 5:
        raise ParseError('TEXT: expected >=5 tokens', lineno, line)
    x, y = ints(tok[1:3], lineno, line)
    size = ints(tok[4:5], lineno, line)[0]
    txt = rest_after(line, 5)
    return Text(x, y, tok[3], size, '' if txt is None else txt, lineno)


def check_domain(warn, what, value, domain, lineno, ci=False):
    ok = (value.upper() in {d.upper() for d in domain}) if ci else (value in domain)
    if not ok:
        warn(f'line {lineno}: unusual {what} {value!r}')
