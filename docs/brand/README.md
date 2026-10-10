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

Rebuild everything with `python3 docs/brand/build.py`. It needs `fonttools uharfbuzz skia-pathops pillow` and `rsvg-convert`. The mark is read from the app icon, so rebuild after changing the icon.
