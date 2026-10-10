#!/bin/bash
# (Re)create the local LTspice oracle runtime used by re/scripts/ltspice-run.
# re/runtime/ is gitignored; the CrossOver bottle in
# ~/Library/Application Support/LTspice/Bottles/ltspice links its LTspice.exe
# into this bundle, so the bundle must carry the Windows 26.1.1 binaries.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SRC_APP="$ROOT/re/extract/mac_pkg/Package.pkg/Payload/Applications/LTspice.app"
WIN="$ROOT/re/extract/win_x64/APPDIR:."
[ -d "$SRC_APP" ] && [ -f "$WIN/LTspice.exe" ] || { echo "extract the LTspice installers into re/extract first" >&2; exit 1; }
[ -L "$ROOT/re/runtime" ] && rm "$ROOT/re/runtime"
mkdir -p "$ROOT/re/runtime"
[ -d "$ROOT/re/runtime/LTspice.app" ] || cp -R "$SRC_APP" "$ROOT/re/runtime/"
LT="$ROOT/re/runtime/LTspice.app/Contents/SharedSupport/ltspice/support/ltspice/drive_c/Program Files/ADI/LTspice"
[ -f "$LT/LTspice-26.0.2.exe" ] || cp "$LT/LTspice.exe" "$LT/LTspice-26.0.2.exe"
cp "$WIN/LTspice.exe" "$WIN/ltspice-mcp-bridge.exe" "$WIN/reference.zip" "$WIN/LTspice.json" "$LT/"
echo "oracle runtime ready (LTspice.exe from $WIN)"
