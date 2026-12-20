#!/usr/bin/env bash
# Every tracked source file is at most 500 lines. Data (TOML, JSON, sketches)
# and docs are left out. Exit 1 names each file over the limit.
set -eu
cd "$(dirname "${BASH_SOURCE[0]}")/.."
limit=500
bad=0
while IFS= read -r f; do
  n=$(wc -l < "$f")
  if [ "$n" -gt "$limit" ]; then
    echo "check-size: $f has $n lines (limit $limit)"
    bad=1
  fi
done < <(git ls-files '*.rs' '*.py' '*.js' '*.mjs' '*.sh' '*.html')
[ "$bad" = 0 ] && echo "check-size: ok"
exit "$bad"
