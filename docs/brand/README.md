# TurboSpice brand

| File | Use |
|---|---|
| `turbospice-logo-{black,white}.svg/.png` | Main logo: mark + wordmark. Black on light backgrounds, white on dark. |
| `turbospice-mark-{black,white}.svg/.png` | The T on its own, for avatars and tight spaces. |
| `turbospice-wordmark-{black,white}.svg/.png` | Wordmark on its own. |
| `turbospice-app-icon.svg`, `-1024.png` | App icon (copy of `app/src-tauri/icon-source.svg`). |
| `favicon-*.png`, `favicon.ico` | Favicons. 16–64 px use the heavier small cut from `app/public/favicon.svg`. |
| `preview-{light,dark}.png` | Logo on the brand backgrounds. |

- **Wordmark:** Geist SemiBold, tracking −0.02 em, the Cathode brand's typeface. It is converted to outlines, so no font is needed to use the files. The font and its OFL licence are in `fonts/`.
- **Mark:** the icon's T with its trail drawn as three solid stripes, so it works in a single colour.
- **Colours:** black `#0d0d0e`, white `#ffffff`. Preview backgrounds are `#f1f1ee` and `#0d0d0e`.

## Rebuilding

Everything in this folder except `README.md`, `build.py` and `fonts/` is generated. Don't edit the generated files by hand. Change the sources or `build.py`, then rebuild.

### One-time setup

```sh
brew install librsvg                     # provides rsvg-convert
python3 -m venv ~/.venvs/tspice-brand
~/.venvs/tspice-brand/bin/pip install fonttools uharfbuzz skia-pathops pillow
```

### Rebuild the logo set

From the repo root:

```sh
~/.venvs/tspice-brand/bin/python docs/brand/build.py
```

The script overwrites every generated file in `docs/brand/`. Check `preview-light.png` and `preview-dark.png`, then commit.

### Sources

| What | Where |
|---|---|
| The T shape | The `<path fill="#fff">` in `app/src-tauri/icon-source.svg`. `build.py` reads it from there. |
| Small-size icon cut | `app/public/favicon.svg`, used for the 16–64 px favicons. |
| Wordmark typeface | `fonts/Geist-Variable.ttf`, set at weight 600. |
| Everything else | Constants at the top of `build.py`. |

The constants at the top of `build.py`:

| Constant | Controls |
|---|---|
| `BLACK`, `WHITE`, `PREVIEW_BG` | Logo and preview colours |
| `STEP` | How far each trail stripe sits left and down of the shape in front of it |
| `GAP` | Width of the gap between stripes (the gap is half this value) |
| `WEIGHT`, `TRACKING` | Wordmark weight and letter-spacing |
| `SHEAR` | The mark's 13° slant, which matches the icon |

The wordmark's size and spacing next to the mark are set in `main()`: `cap = 0.58 * 540` and `mr + 70`.

### If the app icon changes

The icon SVGs in `app/` are the source of truth, so edit them directly. After changing them:

1. Regenerate the app's icon set (run this in `app/`):
   ```sh
   pnpm tauri icon src-tauri/icon-source.svg -o src-tauri/icons
   ```
2. The step above builds every size from the large icon. Overwrite the three smallest with the heavier small cut:
   ```sh
   T=$(mktemp -d)
   pnpm tauri icon public/favicon.svg -o "$T"
   cp "$T"/{32x32.png,Square30x30Logo.png,Square44x44Logo.png} src-tauri/icons/
   rm -rf "$T"
   ```
3. Delete the `src-tauri/icons/android` and `src-tauri/icons/ios` folders that `tauri icon` also creates. The app doesn't ship mobile builds.
4. Rebuild this folder with `build.py`, so the logo picks up the new T.
5. Update `app/public/brand-mark.svg`, the small logo in the title bar and on the home screen. It is a copy of `app/public/favicon.svg` with three changes:
   - Change the `viewBox` to `150 150 724 724`, which crops evenly to the icon's tile.
   - Delete the `rx="185"` corner rounding, because the app's CSS rounds the box itself.
   - Shift the glyph's first `translate` left by about 31 units, so the solid T and its nearest stripe are centred. The faint outer stripe disappears at 18 px, so centring on the whole trail leaves the T looking off to the right.

   Don't zoom `favicon.svg` with CSS instead. Zooming crops the left-hand trail more than the right, so the T looks off-centre.
