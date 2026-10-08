# LTspice waveform window: measured look (black-box)

Measured from local window captures of LTspice 26.1.1 under Wine at 2x
(Retina; the captures stay local and are not committed). Pixel values are device pixels in a 2x capture;
CSS px = device px / 2. These numbers drive the "LTspice style" plot theme
(`app/src/waveform/prefs.ts` `LTSPICE_STYLE`, REVIEW-2 G-12). Re-measure with
`app/scripts/ltspice-style-shot.mjs` (renders our style at the same size).

## Colours (default palette)

| Element | Value | Note |
|---|---|---|
| Background | `#000000` | |
| Frame and tick marks | `#afafaf` | solid, 1 device px |
| Tick labels | `#afafaf` | the same grey as the frame, not white |
| Major grid | `#646464` | dashed 3 on / 3 off device px |
| Trace order | green, blue, red, … | `#00ff00`, `#0000ff`, `#ff0000` sRGB (the captures show them display-P3 converted) |
| Trace width | 1 device px | at 2x too |

## Layout (one pane, client area 1506 × 386 CSS px)

| Item | Device px (2x) | CSS px |
|---|---|---|
| Frame top below the pane top | 35 | 17.5 |
| Frame right from the pane right (no right axis) | 40 | 20 |
| Frame bottom above the pane bottom | 55 | 27.5 |
| Frame left | widest y label + gaps (`16V`: 65) | label-fitted |
| Tick mark length, outside the frame | 16 | 8 |
| Gap between a y label's ink and its tick | about 4 | 2 |
| Gap from the frame to the x label top | 21 | 10.5 |
| Tick label and trace-name digit height | 20 | 10 (Arial Bold 14 px) |

- The left margin follows the widest y tick label (`16V` gives a narrow
  margin, `-800mV` a wide one); stacked panes share it.
- Trace names sit centred in the 17.5 px band above the frame, in their
  trace colour, spread over equal columns of the frame width (four traces:
  centres at 1/8, 3/8, 5/8, 7/8 of the frame).
- No step key and no axis titles. A stepped trace keeps its own colour
  for its name (V(out) green); its steps are drawn in the trace colour
  order: step 1 green, step 2 blue, step 3 red (`13`, `.step param Rx list`
  with three values).
- The x labels are centred on their ticks; the first and last may overhang
  the frame (`0ms` centred on the frame's left edge).
