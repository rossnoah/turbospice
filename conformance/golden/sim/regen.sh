#!/bin/bash
# Regenerate LTspice goldens for conformance/circuits/sim/*.cir (needs the local oracle).
# Usage: conformance/golden/sim/regen.sh [name ...]   (default: all circuits)
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
CIRS="$ROOT/conformance/circuits/sim"
ORACLE="${LTSPICE_RUN:-/Users/noah/Code/turbo-spice/re/scripts/ltspice-run}"
WORK="$(mktemp -d)"
if [ $# -eq 0 ]; then
  set -- $(cd "$CIRS" && ls *.cir | sed 's/\.cir$//')
fi
run_one() {
  local n="$1"
  mkdir -p "$WORK/$n"
  cp "$CIRS/$n.cir" "$WORK/$n/"
  "$ORACLE" "$WORK/$n/$n.cir" || echo "oracle failed for $n" >&2
  mkdir -p "$HERE/$n"
  for ext in raw op.raw log; do
    [ -f "$WORK/$n/$n.$ext" ] && cp "$WORK/$n/$n.$ext" "$HERE/$n/" || true
  done
}
i=0
for n in "$@"; do
  run_one "$n" &
  i=$((i+1))
  if [ $((i % 4)) -eq 0 ]; then wait; fi
done
wait
rm -rf "$WORK"
