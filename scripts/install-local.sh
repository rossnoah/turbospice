#!/bin/bash
# Install (or update) the TurboSpice CLI + MCP server for this user.
#   - builds the release `tspice` binary and copies it to ~/.local/bin
#   - copies the bundled symbol/model library to ~/.local/lib/turbo-spice/library
#     (tspice looks for it at ../lib/turbo-spice/library relative to itself)
#   - registers the MCP server with Claude Code (user scope) if not already present
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"
cargo build --release -p tspice-cli --manifest-path "$ROOT/Cargo.toml"
mkdir -p "$HOME/.local/bin" "$HOME/.local/lib/turbo-spice"
install -m 755 "$ROOT/target/release/tspice" "$HOME/.local/bin/tspice"
rsync -a --delete "$ROOT/library/" "$HOME/.local/lib/turbo-spice/library/"
if command -v claude >/dev/null && ! claude mcp list 2>/dev/null | grep -q '^tspice:'; then
  claude mcp add --scope user tspice -- "$HOME/.local/bin/tspice" mcp
fi
echo "Installed $("$HOME/.local/bin/tspice" --version) to ~/.local/bin/tspice"
