#!/bin/bash
# Convert a .raw file to FastAccess format in place with the real LTspice
# (`LTspice.exe -FastAccess file.raw`). LTspice has to parse the whole file to
# do this, so it doubles as an "LTspice can open our .raw" interop check.
#
# Usage: conformance/ltspice-fastaccess.sh file.raw
# Needs the oracle bottle described in re/scripts/ltspice-run.
set -euo pipefail
ROOT="${TSPICE_MAIN_CHECKOUT:-$(cd "$(dirname "$0")/.." && pwd)}"
[ -d "$ROOT/re/runtime" ] || ROOT="$(git -C "$(dirname "$0")" worktree list --porcelain | awk 'NR==1{print $2}')"
CX="$ROOT/re/runtime/LTspice.app/Contents/SharedSupport/ltspice"
BOTTLE="$HOME/Library/Application Support/LTspice/Bottles/ltspice"
[ -x "$CX/bin/wine" ] || { echo "ltspice-fastaccess: oracle not installed ($CX)" >&2; exit 3; }
IN="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
NAME="$(basename "$IN")"
JOB="fa_$$_$RANDOM"
WORK="$BOTTLE/drive_c/work/$JOB"
mkdir -p "$WORK"
cp "$IN" "$WORK/"
set +e
perl -e "alarm ${LTSPICE_TIMEOUT:-120}; exec @ARGV" "$CX/bin/wine" --bottle=default --workdir "C:/work/$JOB" \
  'C:/Program Files/ADI/LTspice/LTspice.exe' -FastAccess "C:\\work\\$JOB\\$NAME" >/dev/null 2>&1
RC=$?
set -e
cp "$WORK/$NAME" "$IN"
rm -rf "$WORK"
exit $RC
