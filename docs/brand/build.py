"""Build the TurboSpice brand assets into this directory.

The mark is taken from the app icon (app/src-tauri/icon-source.svg), so the logo always
matches the icon. The wordmark is Geist SemiBold, the same typeface as the Cathode brand.
Every output is flattened to plain filled paths: no fonts, masks or clip paths.

Needs: pip install fonttools uharfbuzz skia-pathops pillow, and rsvg-convert on PATH.
See README.md in this folder for setup and the full rebuild steps.
Run:   python3 docs/brand/build.py
"""

import io
import math
import re
import shutil
import subprocess
from pathlib import Path

import pathops
import uharfbuzz as hb
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.svgLib.path import parse_path
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
ICON = ROOT / "app/src-tauri/icon-source.svg"
FAVICON = ROOT / "app/public/favicon.svg"
FONT = HERE / "fonts/Geist-Variable.ttf"

BLACK, WHITE = "#0d0d0e", "#ffffff"
PREVIEW_BG = {"black": "#f1f1ee", "white": "#0d0d0e"}

SHEAR = math.tan(math.radians(13))  # the mark's italic angle, as in the icon
STEP = (50, 36)                     # each echo sits this far left and down of the shape in front
GAP = 28                            # stroke width cut around the shape in front (gap = GAP / 2)
TRACKING = -0.02                    # em
WEIGHT = 600


def path_from_svg(d):
    p = pathops.Path()
    parse_path(d, p.getPen())
    return p


def moved(p, dx, dy):
    return p.transform(1, 0, 0, 1, dx, dy)


def grown(p, width):
    """p plus a band of width/2 around its outline."""
    s = pathops.Path(p)
    s.stroke(width, pathops.LineCap.BUTT_CAP, pathops.LineJoin.ROUND_JOIN, 4)
    s.convertConicsToQuads()  # round joins come back as conics, which boolean ops reject
    return pathops.op(p, s, pathops.PathOp.UNION)


def rect(x0, y0, x1, y1):
    p = pathops.Path()
    p.moveTo(x0, y0)
    p.lineTo(x1, y0)
    p.lineTo(x1, y1)
    p.lineTo(x0, y1)
    p.close()
    return p


def mark():
    """The T with a three-stripe trail, in one colour, in icon coordinates."""
    d = re.search(r'<path fill="#fff" d="([^"]+)"', ICON.read_text()).group(1)
    t = path_from_svg(d)
    shapes = [t] + [moved(t, -STEP[0] * k, STEP[1] * k) for k in (1, 2, 3)]
    # keep the trail left of the stem and above the baseline, as in the icon
    keep = rect(-1000, 0, 540, 790)
    out = pathops.Path(t)
    for k in (1, 2, 3):
        stripe = pathops.op(shapes[k], grown(shapes[k - 1], GAP), pathops.PathOp.DIFFERENCE)
        stripe = pathops.op(stripe, keep, pathops.PathOp.INTERSECTION)
        out = pathops.op(out, stripe, pathops.PathOp.UNION)
    # italic shear about y = 545, matching the icon's placement
    return out.transform(1, 0, -SHEAR, 1, SHEAR * 545, 0)


def geist():
    font = TTFont(FONT)
    instantiateVariableFont(font, {"wght": WEIGHT}, inplace=True)
    buf = io.BytesIO()
    font.save(buf)
    return buf.getvalue(), TTFont(io.BytesIO(buf.getvalue()))


def words(text, cap, x, baseline):
    """text as one simplified path, scaled so capitals are `cap` tall, baseline at y."""
    data, tt = geist()
    face = hb.Face(hb.Blob(data))
    buf = hb.Buffer()
    buf.add_str(text)
    buf.guess_segment_properties()
    hb.shape(hb.Font(face), buf, {"kern": True, "liga": True})
    k = cap / tt["OS/2"].sCapHeight
    glyphs, order = tt.getGlyphSet(), tt.getGlyphOrder()
    out = pathops.Path()
    pen, adv = out.getPen(glyphSet=glyphs), 0  # glyphSet lets composite glyphs decompose
    for info, pos in zip(buf.glyph_infos, buf.glyph_positions):
        glyphs[order[info.codepoint]].draw(TransformPen(pen, (k, 0, 0, -k, x + (adv + pos.x_offset) * k, baseline)))
        adv += pos.x_advance + TRACKING * tt["head"].unitsPerEm
    out.simplify()
    return out


def union(*paths):
    out = pathops.Path()
    for p in paths:
        out = pathops.op(out, p, pathops.PathOp.UNION)
    return out


def write_svg(name, p, colour, pad, square=False):
    x0, y0, x1, y1 = p.bounds
    w, h = x1 - x0, y1 - y0
    if square:
        side = max(w, h) + 2 * pad
        x0, y0 = x0 - (side - w) / 2, y0 - (side - h) / 2
        w = h = side
    else:
        x0, y0, w, h = x0 - pad, y0 - pad, w + 2 * pad, h + 2 * pad
    sp = SVGPathPen(None, ntos=lambda v: f"{v:.1f}".rstrip("0").rstrip("."))
    p.draw(sp)
    (HERE / name).write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x0:.1f} {y0:.1f} {w:.1f} {h:.1f}" '
        f'width="{w:.0f}" height="{h:.0f}"><path fill="{colour}" d="{sp.getCommands()}"/></svg>\n'
    )


def png(svg, out, *, w=None, h=None):
    args = ["rsvg-convert", "-o", str(HERE / out)]
    args += ["-w", str(w)] if w else []
    args += ["-h", str(h)] if h else []
    subprocess.run(args + [str(svg)], check=True)


def main():
    m = mark()
    _, mt, mr, mb = m.bounds
    cap = 0.58 * 540  # wordmark capitals relative to the T's height
    baseline = (mt + mb) / 2 + cap / 2
    word_logo = words("TurboSpice", cap, mr + 70, baseline)
    word_alone = words("TurboSpice", cap, 0, cap)
    logo = union(m, word_logo)

    for tone, colour in (("black", BLACK), ("white", WHITE)):
        write_svg(f"turbospice-logo-{tone}.svg", logo, colour, pad=0.16 * (mb - mt))
        write_svg(f"turbospice-mark-{tone}.svg", m, colour, pad=0.12 * (mb - mt), square=True)
        write_svg(f"turbospice-wordmark-{tone}.svg", word_alone, colour, pad=0.3 * cap)
        png(HERE / f"turbospice-logo-{tone}.svg", f"turbospice-logo-{tone}.png", h=512)
        png(HERE / f"turbospice-mark-{tone}.svg", f"turbospice-mark-{tone}.png", w=512, h=512)
        png(HERE / f"turbospice-wordmark-{tone}.svg", f"turbospice-wordmark-{tone}.png", h=512)

        # wide preview card, logo centred on the matching background
        card = Image.new("RGB", (4385, 1024), PREVIEW_BG[tone])
        png(HERE / f"turbospice-logo-{tone}.svg", ".preview.png", h=620)
        art = Image.open(HERE / ".preview.png")
        card.paste(art, ((card.width - art.width) // 2, (card.height - art.height) // 2), art)
        card.save(HERE / f"preview-{'light' if tone == 'black' else 'dark'}.png")
        (HERE / ".preview.png").unlink()

    # app icon and favicons come straight from the app's sources
    shutil.copy(ICON, HERE / "turbospice-app-icon.svg")
    png(ICON, "turbospice-app-icon-1024.png", w=1024, h=1024)
    for size in (16, 32, 64):
        png(FAVICON, f"favicon-{size}.png", w=size, h=size)
    for size in (180, 512):
        png(ICON, f"favicon-{size}.png", w=size, h=size)
    png(FAVICON, ".fav48.png", w=48, h=48)
    small = [Image.open(HERE / f) for f in ("favicon-16.png", "favicon-32.png", ".fav48.png", "favicon-64.png")]
    small[-1].save(HERE / "favicon.ico", sizes=[(i.width, i.height) for i in small], append_images=small[:-1])
    (HERE / ".fav48.png").unlink()


if __name__ == "__main__":
    main()
