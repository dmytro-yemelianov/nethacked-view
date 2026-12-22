#!/usr/bin/env bash
# The first-person view page, in headless Chrome: builds web/view/pkg, serves web/,
# opens web/view/index.html?selftest=1 and waits for its verdict, VIEW-OK.
# The self-test runs the page's own module: init, the fixture fetches, the frame loop,
# key handling through dispatched KeyboardEvents, the picker; it reads the canvas back as
# RGB (a black frame fails, so does a JS error), and times frames of several sizes of two
# fixtures in wasm (printed as BENCH). scripts/view-page-drive.mjs drives Chrome over
# the DevTools protocol in real time.
# A screenshot goes to .reports/view-page.png.
#
# Exit 0: passed. Exit 77: skipped, with the reason on stdout, because `wasm-pack`, `node` or
# Chrome is missing. Any other: failed. Never a visible window (--headless=new).
set -eu
cd "$(dirname "${BASH_SOURCE[0]}")/.."

for tool in wasm-pack node; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "check-view-page: skipped, $tool is not installed"
    exit 77
  fi
done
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
wasm-pack build tools/sounds --release --target web --out-dir ../../web/view/pkg-sounds >/dev/null
rm -f web/view/pkg-sounds/.gitignore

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
gallery_url="http://127.0.0.1:$port/view/gallery.html?selftest=1"
sounds_url="http://127.0.0.1:$port/view/sounds.html?selftest=1"
mkdir -p .reports
if node scripts/view-page-drive.mjs "$chrome" "$url" .reports/view-page.png \
  && node scripts/view-page-drive.mjs "$chrome" "$gallery_url" .reports/gallery.png --full \
  && node scripts/view-page-drive.mjs "$chrome" "$sounds_url" .reports/sounds.png \
  && node scripts/view-page-drive.mjs "$chrome" "${url%\?*}" .reports/tap.png --tap; then
  echo "check-view-page: ok"
  exit 0
fi
echo "check-view-page: FAILED"
exit 1
