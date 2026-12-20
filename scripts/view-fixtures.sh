#!/usr/bin/env bash
# Rewrites web/view/fixtures/*.json from crates/nethacked-view/fixtures/*.sketch.
# The JSON is committed: the page loads it, and needs no build of the tool.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
out=web/view/fixtures
mkdir -p "$out"
rm -f "$out"/*.json
names=()
for f in crates/nethacked-view/fixtures/*.sketch; do
  n=$(basename "$f" .sketch)
  cargo run -q -p nethacked-view --bin nethacked-view-snap -- "$f" --json --out "$out/$n.json"
  names+=("\"$n\"")
done
(IFS=,; echo "[${names[*]}]") > "$out/index.json"
echo "view-fixtures: ${#names[@]} fixtures in $out"
