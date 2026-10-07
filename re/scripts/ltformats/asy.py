"""Reader/writer for LTspice symbol files (.asy)."""
from __future__ import annotations

from dataclasses import dataclass, field

from .common import (JUSTIFICATIONS, PIN_JUSTIFICATIONS, SHAPE_NCOORD, ParseError, Shape, Text, Window,
                     check_domain, ints, parse_shape, parse_text, parse_window, rest_after)
from .textio import TextInfo, decode, split_lines

KNOWN_ASY_ATTRS = {'Prefix', 'Description', 'SpiceModel', 'Value', 'Value2', 'ModelFile', 'InstName',
                   'SpiceLine', 'SpiceLine2', 'Def_Sub', 'Type'}


@dataclass
class Pin:                   # PIN x y just offset, then PINATTR PinName / SpiceOrder
    x: int
    y: int
    just: str                # NONE|LEFT|RIGHT|TOP|BOTTOM|VLEFT|VRIGHT|VTOP|VBOTTOM (case-insensitive)
    offset: int              # label offset from pin point
    attrs: dict = field(default_factory=dict)
    lineno: int = 0

    @property
    def name(self):
        return self.attrs.get('PinName')

    @property
    def order(self):
        v = self.attrs.get('SpiceOrder')
        return int(v) if v is not None and v.strip().lstrip('-').isdigit() else None

    def dump(self):
        return '\n'.join([f'PIN {self.x} {self.y} {self.just} {self.offset}'] +
                         [f'PINATTR {k} {v}' for k, v in self.attrs.items()])


@dataclass
class SymAttr:
    key: str
    value: str
    lineno: int = 0

    def dump(self):
        return f'SYMATTR {self.key} {self.value}'


@dataclass
class Symbol:
    version: str = '4'
    symbol_type: str = 'CELL'
    items: list = field(default_factory=list)      # Shape, Text, Window, SymAttr, Pin in file order
    attrs: dict = field(default_factory=dict)      # SYMATTR key -> value (ordered)
    info: TextInfo | None = None
    warnings: list = field(default_factory=list)

    shapes = property(lambda s: [i for i in s.items if isinstance(i, Shape)])
    texts = property(lambda s: [i for i in s.items if isinstance(i, Text)])
    windows = property(lambda s: [i for i in s.items if isinstance(i, Window)])
    pins = property(lambda s: [i for i in s.items if isinstance(i, Pin)])

    def attr(self, key, default=None):
        """Attribute value with LTspice's empty-string convention applied (stored as two double quotes)."""
        v = self.attrs.get(key, default)
        return '' if v == '""' else v

    @property
    def is_block(self):
        return self.symbol_type.upper() == 'BLOCK'

    def dump(self) -> str:
        out = [f'Version {self.version}', f'SymbolType {self.symbol_type}']
        out += [i.dump() for i in self.items]
        return '\n'.join(out) + '\n'


def parse_asy(text: str, info: TextInfo | None = None, strict: bool = True) -> Symbol:
    sym = Symbol(info=info)
    warn = sym.warnings.append
    cur_pin: Pin | None = None
    seen_version = seen_type = False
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
                sym.version, seen_version = tok[1], True
            elif kw == 'SymbolType':
                if len(tok) != 2:
                    raise ParseError('SymbolType: expected 2 tokens', lineno, line)
                if tok[1].upper() not in ('CELL', 'BLOCK'):
                    warn(f'line {lineno}: unusual SymbolType {tok[1]}')
                if seen_type:
                    warn(f'line {lineno}: duplicate SymbolType')
                sym.symbol_type, seen_type = tok[1], True
            elif kw in SHAPE_NCOORD:
                sym.items.append(parse_shape(tok, lineno, line))
            elif kw == 'TEXT':
                t = parse_text(tok, lineno, line)
                check_domain(warn, 'justification', t.just, JUSTIFICATIONS, lineno)
                sym.items.append(t)
            elif kw == 'WINDOW':
                w = parse_window(tok, lineno, line)
                if w.size is None:
                    warn(f'line {lineno}: WINDOW without font size')
                check_domain(warn, 'justification', w.just, JUSTIFICATIONS, lineno)
                sym.items.append(w)
            elif kw == 'SYMATTR':
                if len(tok) < 2:
                    raise ParseError('SYMATTR: missing key', lineno, line)
                if tok[1] not in KNOWN_ASY_ATTRS:
                    warn(f'line {lineno}: unknown SYMATTR key {tok[1]!r}')
                a = SymAttr(tok[1], rest_after(line, 2) or '', lineno)
                if a.key in sym.attrs:
                    warn(f'line {lineno}: duplicate SYMATTR {a.key}')
                sym.attrs[a.key] = a.value
                sym.items.append(a)
            elif kw == 'PIN':
                if len(tok) != 5:
                    raise ParseError('PIN: expected 5 tokens', lineno, line)
                x, y = ints(tok[1:3], lineno, line)
                check_domain(warn, 'pin justification', tok[3], PIN_JUSTIFICATIONS, lineno, ci=True)
                cur_pin = Pin(x, y, tok[3], ints(tok[4:5], lineno, line)[0], lineno=lineno)
                sym.items.append(cur_pin)
            elif kw == 'PINATTR':
                if cur_pin is None:
                    raise ParseError('PINATTR before any PIN', lineno, line)
                if len(tok) < 3:
                    raise ParseError('PINATTR: expected key value', lineno, line)
                if tok[1] not in ('PinName', 'SpiceOrder'):
                    warn(f'line {lineno}: unknown PINATTR key {tok[1]!r}')
                cur_pin.attrs[tok[1]] = rest_after(line, 2)
            else:
                raise ParseError(f'unknown record {kw!r}', lineno, line)
        except ParseError as e:
            if strict:
                raise
            warn(f'ERROR {e}')
    if not seen_version:
        warn('missing Version')
    if not seen_type:
        warn('missing SymbolType')
    orders = [p.order for p in sym.pins]
    if None in orders:
        warn('pin without SpiceOrder')
    elif len(set(orders)) != len(orders):
        warn('duplicate SpiceOrder')
    return sym


def read_asy(path, strict: bool = True) -> Symbol:
    with open(path, 'rb') as f:
        text, info = decode(f.read())
    return parse_asy(text, info, strict)
