# Bundled fonts

Subsets compiled into `raster.wasm` (see `src/lib.rs`). Regenerate with
fontTools' `pyftsubset`:

| File | Source | License | Subset |
|---|---|---|---|
| `Arimo-Regular.ttf`, `Arimo-Bold.ttf` | Arimo 1.33 (googlefonts/arimo); Arial metrics | SIL OFL 1.1 (`OFL.txt`) | `--unicodes="U+0020-007E,U+00A0-00FF,U+0391-03A9,U+03B1-03C9,U+2009,U+2013-2014,U+2018-201D,U+2022,U+2026,U+2032-2033,U+2039-203A,U+2070-209F,U+2126,U+2190-2193,U+2206,U+2212,U+221A,U+221E,U+2248,U+2260,U+2264-2265,U+25B2,U+25BC,U+25CF" --layout-features=kern --no-hinting --desubroutinize` |
| `DejaVuSans-Symbols.ttf` | DejaVu Sans 2.37 | Bitstream Vera / public domain (`DejaVu-LICENSE.txt`) | `--unicodes="U+2190-21FF,U+2200-22FF,U+25A0-25FF" --layout-features='' --no-hinting --drop-tables+=FFTM` |

DejaVu only supplies symbols Arimo lacks (∠ in phase legends, ◇ in data flags, ▸).
