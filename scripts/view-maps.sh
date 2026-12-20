#!/usr/bin/env bash
# Copies maps/*.json (tools/des_maps.py) to web/view/maps/, which Pages serves.
# The page-fixtures test checks the copy against maps/.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
rm -rf web/view/maps
mkdir -p web/view/maps
cp maps/*.json web/view/maps/
echo "view-maps: $(ls web/view/maps | wc -l) files in web/view/maps"
