"""Encoding / line-ending detection for LTspice text files (.asc, .asy, .plt, .net, .log).

LTspice writes either 8-bit "ANSI" text (Windows-1252 in practice) or UTF-16LE.
UTF-16LE files written by LTspice usually have NO byte-order mark.  A handful of
library symbols are UTF-8 (written by third-party tools); LTspice itself never
writes UTF-8 as far as the corpus shows.
"""
from __future__ import annotations

from dataclasses import dataclass

# Windows-1252 leaves 0x81 0x8D 0x8F 0x90 0x9D undefined; map them like Windows does (to C1 controls).
_CP1252_HOLES = {0x81, 0x8D, 0x8F, 0x90, 0x9D}


@dataclass
class TextInfo:
    encoding: str      # 'ascii' | 'cp1252' | 'utf-8' | 'utf-8-bom' | 'utf-16le' | 'utf-16le-bom'
    newline: str       # 'crlf' | 'lf' | 'cr' | 'mixed' | 'none'
    final_newline: bool
    bom: bool


def _decode_cp1252(b: bytes) -> str:
    if any(x in _CP1252_HOLES for x in b):
        return ''.join(chr(x) if x in _CP1252_HOLES else bytes([x]).decode('cp1252') for x in b)
    return b.decode('cp1252')


def looks_utf16le(b: bytes) -> bool:
    """LTspice's heuristic is believed to be: 2nd byte is NUL.  We require several NULs at odd offsets."""
    if len(b) < 4:
        return False
    probe = b[:512]
    odd = probe[1::2]
    return odd.count(0) >= max(1, int(len(odd) * 0.6))


def decode(b: bytes) -> tuple[str, TextInfo]:
    bom = False
    if b[:2] == b'\xff\xfe':
        enc, text, bom = 'utf-16le-bom', b[2:].decode('utf-16le', errors='replace'), True
    elif b[:3] == b'\xef\xbb\xbf':
        enc, text, bom = 'utf-8-bom', b[3:].decode('utf-8', errors='replace'), True
    elif looks_utf16le(b):
        enc, text = 'utf-16le', b[: len(b) // 2 * 2].decode('utf-16le', errors='replace')
    else:
        try:
            text = b.decode('ascii')
            enc = 'ascii'
        except UnicodeDecodeError:
            try:
                text = b.decode('utf-8')
                enc = 'utf-8'
            except UnicodeDecodeError:
                text = _decode_cp1252(b)
                enc = 'cp1252'
    crlf = text.count('\r\n')
    lf = text.count('\n') - crlf
    cr = text.count('\r') - crlf
    kinds = [k for k, n in (('crlf', crlf), ('lf', lf), ('cr', cr)) if n]
    newline = kinds[0] if len(kinds) == 1 else ('none' if not kinds else 'mixed')
    return text, TextInfo(enc, newline, text.endswith(('\n', '\r')), bom)


def read_text(path) -> tuple[str, TextInfo]:
    with open(path, 'rb') as f:
        return decode(f.read())


def split_lines(text: str) -> list[str]:
    """Split on CRLF / LF / CR.  A trailing newline does not create an empty last line."""
    lines = text.replace('\r\n', '\n').replace('\r', '\n').split('\n')
    if lines and lines[-1] == '':
        lines.pop()
    return lines


def encode(text: str, encoding: str = 'cp1252', newline: str = '\n') -> bytes:
    """Encode the way LTspice does: ANSI if representable, else UTF-16LE without BOM."""
    if newline != '\n':
        text = text.replace('\n', newline)
    if encoding in ('auto',):
        try:
            return text.encode('cp1252')
        except UnicodeEncodeError:
            return text.encode('utf-16le')
    if encoding.startswith('utf-16le'):
        return (b'\xff\xfe' if encoding.endswith('bom') else b'') + text.encode('utf-16le')
    return text.encode('cp1252' if encoding in ('ascii', 'cp1252') else encoding)
