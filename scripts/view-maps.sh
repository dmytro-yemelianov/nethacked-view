#!/usr/bin/env bash
# Copies maps/*.json, assets/, and glyphs/ to web/view/, which Pages serves.
# The page-fixtures test checks the copies against the repository root.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

rm -rf web/view/maps
mkdir -p web/view/maps
cp maps/*.json web/view/maps/

rm -rf web/view/assets
mkdir -p web/view/assets
cp assets/manifest.toml web/view/assets/
if [ -f assets/art.toml ]; then
  cp assets/art.toml web/view/assets/
fi
if [ -d assets/art ] && compgen -G "assets/art/*.png" >/dev/null; then
  mkdir -p web/view/assets/art
  cp assets/art/*.png web/view/assets/art/
fi
mkdir -p web/view/assets/sounds
cp assets/sounds/* web/view/assets/sounds/
cp assets/sounds.toml web/view/assets/

rm -rf web/view/glyphs
mkdir -p web/view/glyphs/tiles
cp glyphs/looks.toml glyphs/tiles.toml web/view/glyphs/
cp glyphs/tiles/*.png web/view/glyphs/tiles/

echo "view-maps: $(ls web/view/maps | wc -l) maps, $(find web/view/assets -type f | wc -l) asset files, $(ls web/view/glyphs/tiles | wc -l) tiles"
