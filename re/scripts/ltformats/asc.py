"""Reader/writer for LTspice schematic files (.asc).

Usage:
    from ltformats.asc import read_asc
    sch = read_asc('foo.asc')
    for sym in sch.symbols: print(sym.name, sym.attrs.get('InstName'))
"""
from __future__ import annotations

from dataclasses import dataclass, field

from .common import (IOPIN_POLARITIES, JUSTIFICATIONS, ORIENTATIONS, ParseError, Shape, SHAPE_NCOORD, Text,
                     Window, check_domain, ints, parse_shape, parse_text, parse_window, rest_after)
from .textio import TextInfo, decode, split_lines

KNOWN_ASC_ATTRS = {'InstName', 'Value', 'Value2', 'SpiceLine', 'SpiceLine2', 'SpiceModel', 'Type',
                   'Description', 'Prefix', 'Def_Sub', 'User1', 'ModelFile'}


@dataclass
class Wire:
    x1: int
    y1: int
    x2: int
    y2: int
    lineno: int = 0

    def dump(self):
        return f'WIRE {self.x1} {self.y1} {self.x2} {self.y2}'


@dataclass
class Flag:                  # FLAG x y name   (name '0' = ground, otherwise net label)
    x: int
    y: int
    name: str
    iopin: str | None = None  # 'In' | 'Out' | 'BiDir' from a following IOPIN at the same point
    lineno: int = 0

    def dump(self):
        s = f'FLAG {self.x} {self.y} {self.name}'
        return s if self.iopin is None else s + f'\nIOPIN {self.x} {self.y} {self.iopin}'


@dataclass
class DataFlag:              # DATAFLAG x y "expr"  -- expression probe shown on schematic after a sim
    x: int
    y: int
    expr: str
    lineno: int = 0

    def dump(self):
        return f'DATAFLAG {self.x} {self.y} "{self.expr}"'


@dataclass
class BusTap:                # BUSTAP x1 y1 x2 y2  (no occurrences in corpus; known from writer string)
    x1: int
    y1: int
    x2: int
    y2: int
    lineno: int = 0

    def dump(self):
        return f'BUSTAP {self.x1} {self.y1} {self.x2} {self.y2}'


@dataclass
class SymbolInst:            # SYMBOL name x y orient, then WINDOW* SYMATTR*
    name: str                # symbol path relative to a search root, '\\' or '/' separated, no .asy
    x: int
    y: int
    orient: str
    windows: list = field(default_factory=list)
    attrs: dict = field(default_factory=dict)      # ordered as in file
    lineno: int = 0

    def attr(self, key, default=None):
        """Attribute value with LTspice's empty-string convention applied (stored as two double quotes)."""
        v = self.attrs.get(key, default)
        return '' if v == '""' else v

    def dump(self):
        out = [f'SYMBOL {self.name} {self.x} {self.y} {self.orient}']
        out += [w.dump() for w in self.windows]
        out += [f'SYMATTR {k} {v}' for k, v in self.attrs.items()]
        return '\n'.join(out)


@dataclass
class Schematic:
    version: str = '4'
    sheet: tuple = (1, 880, 680)        # SHEET n w h
    items: list = field(default_factory=list)   # all records in file order (Wire, Flag, SymbolInst, Text, Shape...)
    info: TextInfo | None = None
    warnings: list = field(default_factory=list)

    def _of(self, cls):
        return [i for i in self.items if isinstance(i, cls)]

    wires = property(lambda s: s._of(Wire))
    flags = property(lambda s: s._of(Flag))
    dataflags = property(lambda s: s._of(DataFlag))
    bustaps = property(lambda s: s._of(BusTap))
    symbols = property(lambda s: s._of(SymbolInst))
    texts = property(lambda s: s._of(Text))
    shapes = property(lambda s: s._of(Shape))

    @property
    def directives(self):
        return [t for t in self.texts if t.kind == 'directive']

    def dump(self) -> str:
        out = [f'Version {self.version}', 'SHEET %d %d %d' % self.sheet]
        out += [i.dump() for i in self.items]
        return '\n'.join(out) + '\n'


def parse_asc(text: str, info: TextInfo | None = None, strict: bool = True) -> Schematic:
    sch = Schematic(info=info)
    warn = sch.warnings.append
    cur_sym: SymbolInst | None = None
    last_flag: Flag | None = None
    seen_version = seen_sheet = False
    for lineno, line in enumerate(split_lines(text), 1):
        tok = line.split()
        if not tok:
            warn(f'line {lineno}: blank line')
            continue
        kw = tok[0]
        try:
            if kw == 'Version':
                if len(tok) != 2:
                    raise ParseError('Version: expected 2 tokens', lineno, line)
                if seen_version:
                    warn(f'line {lineno}: duplicate Version')
                sch.version, seen_version = tok[1], True
                if tok[1] not in ('4', '4.1', '3'):
                    warn(f'line {lineno}: unusual Version {tok[1]}')
            elif kw == 'SHEET':
                if len(tok) != 4:
                    raise ParseError('SHEET: expected 4 tokens', lineno, line)
                sch.sheet, seen_sheet = tuple(ints(tok[1:], lineno, line)), True
            elif kw in ('WIRE', 'BUSTAP'):
                if len(tok) != 5:
                    raise ParseError(f'{kw}: expected 5 tokens', lineno, line)
                sch.items.append((Wire if kw == 'WIRE' else BusTap)(*ints(tok[1:], lineno, line), lineno))
                cur_sym = None
            elif kw == 'FLAG':
                if len(tok) != 4:
                    raise ParseError('FLAG: expected 4 tokens', lineno, line)
                x, y = ints(tok[1:3], lineno, line)
                last_flag = Flag(x, y, tok[3], None, lineno)
                sch.items.append(last_flag)
                cur_sym = None
            elif kw == 'IOPIN':
                if len(tok) != 4:
                    raise ParseError('IOPIN: expected 4 tokens', lineno, line)
                x, y = ints(tok[1:3], lineno, line)
                check_domain(warn, 'IOPIN polarity', tok[3], IOPIN_POLARITIES, lineno)
                if last_flag is None or (last_flag.x, last_flag.y) != (x, y) or last_flag.iopin:
                    raise ParseError('IOPIN not preceded by FLAG at same point', lineno, line)
                last_flag.iopin = tok[3]
            elif kw == 'DATAFLAG':
                rest = rest_after(line, 3)
                if len(tok) < 4 or rest is None or not (rest.startswith('"') and rest.endswith('"')):
                    raise ParseError('DATAFLAG: expected x y "expr"', lineno, line)
                x, y = ints(tok[1:3], lineno, line)
                sch.items.append(DataFlag(x, y, rest[1:-1], lineno))
                cur_sym = None
            elif kw == 'SYMBOL':
                if len(tok) != 5:
                    raise ParseError('SYMBOL: expected 5 tokens', lineno, line)
                x, y = ints(tok[2:4], lineno, line)
                check_domain(warn, 'orientation', tok[4], ORIENTATIONS, lineno)
                cur_sym = SymbolInst(tok[1], x, y, tok[4], lineno=lineno)
                sch.items.append(cur_sym)
            elif kw == 'WINDOW':
                if cur_sym is None:
                    raise ParseError('WINDOW outside SYMBOL', lineno, line)
                w = parse_window(tok, lineno, line)
                check_domain(warn, 'justification', w.just, JUSTIFICATIONS, lineno)
                if cur_sym.attrs:
                    warn(f'line {lineno}: WINDOW after SYMATTR')
                cur_sym.windows.append(w)
            elif kw == 'SYMATTR':
                if cur_sym is None:
                    raise ParseError('SYMATTR outside SYMBOL', lineno, line)
                if len(tok) < 2:
                    raise ParseError('SYMATTR: missing key', lineno, line)
                val = rest_after(line, 2) or ''
                if tok[1] not in KNOWN_ASC_ATTRS:
                    warn(f'line {lineno}: unknown SYMATTR key {tok[1]!r}')
                if tok[1] in cur_sym.attrs:
                    warn(f'line {lineno}: duplicate SYMATTR {tok[1]}')
                cur_sym.attrs[tok[1]] = val
            elif kw == 'TEXT':
                t = parse_text(tok, lineno, line)
                check_domain(warn, 'justification', t.just, JUSTIFICATIONS, lineno)
                if t.text[:1] not in ('!', ';'):
                    warn(f'line {lineno}: TEXT without !/; prefix')
                sch.items.append(t)
                cur_sym = None
            elif kw in SHAPE_NCOORD:
                sch.items.append(parse_shape(tok, lineno, line))
                cur_sym = None
            else:
                raise ParseError(f'unknown record {kw!r}', lineno, line)
        except ParseError as e:
            if strict:
                raise
            warn(f'ERROR {e}')
    if not seen_version:
        warn('missing Version')
    if not seen_sheet:
        warn('missing SHEET')
    return sch


def read_asc(path, strict: bool = True) -> Schematic:
    with open(path, 'rb') as f:
        text, info = decode(f.read())
    return parse_asc(text, info, strict)
