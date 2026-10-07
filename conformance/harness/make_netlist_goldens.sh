#!/bin/bash
# Regenerate conformance/golden/netlist/*.net from conformance/circuits/schematic/*.asc
# with real LTspice (-netlist). Needs the local oracle (re/scripts/ltspice-run).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
CONF="$(dirname "$HERE")"
WORK="$(mktemp -d)"
cp "$CONF"/circuits/schematic/* "$WORK"/
python3 "$HERE/netlist_oracle.py" run-files "$WORK"/*.asc
mkdir -p "$CONF/golden/netlist"
for f in "$WORK"/*.net; do
  cp "$f" "$CONF/golden/netlist/"
done
rm -rf "$WORK"
ls "$CONF/golden/netlist" | wc -l
