#!/bin/bash
# Generate LTspice golden outputs for the conformance corpus.
#
# For every conformance/circuits/**/<name>.cir that has no golden yet, or whose
# source hash changed, run the real LTspice (re/scripts/ltspice-run) and store
# the outputs in conformance/golden/<same relative path>/:
#
#   <name>.cir         copy of the exact source that was simulated
#   <name>.raw         waveform (and <name>.op.raw when LTspice writes one)
#   <name>.log         LTspice log (UTF-8 on the oracle)
#   <name>.db          .meas SQLite database (0 bytes when there is no .meas)
#   SOURCE.sha256      hash of the .cir plus the include files it references
#
# Usage: conformance/generate-goldens.sh [-f] [-j N] [-n] [filter...]
#   -f        regenerate everything that matches the filters
#   -j N      parallel oracle runs (default 5; keep it at 4-6)
#   -n        dry run: list what would be (re)generated
#   filter    substrings of the relative path, e.g. `meas/` or `sources/pulse`
#
# The oracle only exists on dev machines with LTspice installed (see CLAUDE.md).
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
CIRC="$HERE/circuits"
GOLD="$HERE/golden"
WORK="$HERE/work/goldens"

FORCE=0
JOBS=5
DRY=0
while getopts "fj:n" opt; do
  case $opt in
    f) FORCE=1 ;;
    j) JOBS="$OPTARG" ;;
    n) DRY=1 ;;
    *) sed -n '2,22p' "$0"; exit 2 ;;
  esac
done
shift $((OPTIND - 1))
FILTERS=("$@")

# Locate the oracle. A git worktree has the script but not re/runtime, so
# fall back to the main checkout (first entry of `git worktree list`).
find_oracle() {
  if [ -n "${LTSPICE_RUN:-}" ]; then echo "$LTSPICE_RUN"; return; fi
  local root
  root="$(cd "$HERE/.." && pwd)"
  if [ -d "$root/re/runtime" ]; then echo "$root/re/scripts/ltspice-run"; return; fi
  root="$(git -C "$HERE" worktree list --porcelain 2>/dev/null | awk 'NR==1{print $2}')"
  if [ -n "$root" ] && [ -d "$root/re/runtime" ]; then echo "$root/re/scripts/ltspice-run"; return; fi
  echo ""
}
ORACLE="$(find_oracle)"

sha() { shasum -a 256 | awk '{print $1}'; }

# Hash of a circuit plus any .include/.inc/.lib files it references (same dir).
source_hash() {
  local cir="$1" dir
  dir="$(dirname "$cir")"
  {
    cat "$cir"
    grep -iE '^[[:space:]]*\.(inc|include|lib)[[:space:]]' "$cir" 2>/dev/null |
      awk '{print $2}' | tr -d '"' | while read -r f; do
        [ -f "$dir/$f" ] && cat "$dir/$f"
      done
  } | sha
}

needs_run() {
  local cir="$1" rel out
  rel="${cir#"$CIRC"/}"; rel="${rel%.cir}"
  if [ ${#FILTERS[@]} -gt 0 ]; then
    local hit=0
    for f in "${FILTERS[@]}"; do [[ "$rel" == *"$f"* ]] && hit=1; done
    [ $hit -eq 1 ] || return 1
  fi
  out="$GOLD/$rel"
  [ $FORCE -eq 1 ] && return 0
  [ -f "$out/SOURCE.sha256" ] || return 0
  [ "$(cat "$out/SOURCE.sha256")" = "$(source_hash "$cir")" ] && return 1
  return 0
}

run_one() {
  local cir="$1" rel stem out tmp
  rel="${cir#"$CIRC"/}"; rel="${rel%.cir}"
  stem="$(basename "$rel")"
  out="$GOLD/$rel"
  tmp="$WORK/$rel"
  rm -rf "$tmp"; mkdir -p "$tmp"
  cp "$cir" "$tmp/"
  # sibling include and data files travel with the circuit
  find "$(dirname "$cir")" -maxdepth 1 -type f \( -iname '*.lib' -o -iname '*.inc' -o -iname '*.sub' -o -iname '*.mod' -o -iname '*.wav' -o -iname '*.pwl' \) \
    -exec cp {} "$tmp/" \; 2>/dev/null || true
  if ! "$ORACLE" "$tmp/$stem.cir" >/dev/null 2>&1; then
    echo "FAIL  $rel (oracle exit status; see $tmp/$stem.log)"
    return 0
  fi
  if [ ! -f "$tmp/$stem.raw" ] && [ ! -f "$tmp/$stem.op.raw" ]; then
    echo "FAIL  $rel (no .raw written):"
    sed 's/^/      /' "$tmp/$stem.log" 2>/dev/null | tail -5
    return 0
  fi
  rm -rf "$out"; mkdir -p "$out"
  for ext in raw op.raw log db; do
    [ -f "$tmp/$stem.$ext" ] && cp "$tmp/$stem.$ext" "$out/"
  done
  # other outputs named after the circuit: `.wave` files (<stem>*.wav),
  # `.fra` results (<stem>.fra_*.raw), state files (<stem>.state)
  for f in "$tmp/$stem".*.wav "$tmp/$stem".wav "$tmp/$stem".fra_*.raw "$tmp/$stem".state; do
    [ -f "$f" ] && cp "$f" "$out/"
  done
  cp "$cir" "$out/$stem.cir"
  source_hash "$cir" > "$out/SOURCE.sha256"
  rm -rf "$tmp"
  echo "ok    $rel"
}
export -f run_one source_hash sha
export CIRC GOLD WORK ORACLE

TODO=()
while IFS= read -r cir; do
  if needs_run "$cir"; then TODO+=("$cir"); fi
done < <(find "$CIRC" -name '*.cir' -type f | sort)

if [ ${#TODO[@]} -eq 0 ]; then
  echo "goldens are up to date"
  exit 0
fi
if [ $DRY -eq 1 ]; then
  printf '%s\n' "${TODO[@]#"$CIRC"/}"
  exit 0
fi
if [ -z "$ORACLE" ] || [ ! -x "$ORACLE" ]; then
  echo "generate-goldens: LTspice oracle not found (set LTSPICE_RUN)" >&2
  exit 3
fi
echo "running LTspice on ${#TODO[@]} circuit(s), $JOBS at a time"
printf '%s\0' "${TODO[@]}" | xargs -0 -P "$JOBS" -I{} bash -c 'run_one "$1"' _ {}
rmdir "$WORK" 2>/dev/null || true
du -sh "$GOLD" | awk '{print "golden size: " $1}'
