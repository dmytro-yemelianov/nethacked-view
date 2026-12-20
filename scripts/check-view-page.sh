#!/usr/bin/env bash
# The first-person view page, in headless Chrome: builds web/view/pkg, serves web/,
# opens web/view/index.html?selftest=1 and greps the dumped DOM for VIEW-OK.
# The self-test renders every fixture at eight facings (a black frame fails, so does
# a JS error) and times a 640 x 400 frame of two fixtures in wasm (printed as BENCH).
# A screenshot goes to .reports/view-page.png.
#
# Exit 0: passed. Exit 77: skipped, with the reason on stdout, because `wasm-pack` or
# Chrome is missing. Any other: failed. Never a visible window (--headless=new).
set -eu
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if ! command -v wasm-pack >/dev/null 2>&1; then
  echo "check-view-page: skipped, wasm-pack is not installed"
  exit 77
fi
chrome=""
for c in "${CHROME:-}" "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
         google-chrome google-chrome-stable chromium chromium-browser; do
  [ -n "$c" ] || continue
  if [ -x "$c" ] || command -v "$c" >/dev/null 2>&1; then chrome="$c"; break; fi
done
if [ -z "$chrome" ]; then
  echo "check-view-page: skipped, no Chrome found (set CHROME=<binary>)"
  exit 77
fi

wasm-pack build crates/nethacked-view-web --release --target web --out-dir ../../web/view/pkg >/dev/null
rm -f web/view/pkg/.gitignore

port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
tmp=$(mktemp -d)
python3 -m http.server "$port" --bind 127.0.0.1 --directory web >"$tmp/server.log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; rm -rf "$tmp"' EXIT
for _ in $(seq 1 50); do
  python3 -c "import urllib.request; urllib.request.urlopen('http://127.0.0.1:$port/view/index.html')" 2>/dev/null && break
  sleep 0.1
done

url="http://127.0.0.1:$port/view/index.html?selftest=1"
flags=(--headless=new --disable-gpu --no-first-run --user-data-dir="$tmp/profile" --window-size=1000,800)
dom=$("$chrome" "${flags[@]}" --dump-dom "$url" 2>/dev/null || true)
mkdir -p .reports
"$chrome" "${flags[@]}" --screenshot=".reports/view-page.png" "$url" >/dev/null 2>&1 || true

echo "$dom" | grep -E "BENCH" || true
if echo "$dom" | grep -q "VIEW-OK"; then
  echo "check-view-page: ok"
  exit 0
fi
echo "check-view-page: FAILED"
echo "$dom" | grep -E "VIEW-FAIL|pending" || echo "(no verdict in the DOM)"
exit 1
