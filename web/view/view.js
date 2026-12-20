// The first-person view page: walks the fixtures with no game behind it.
// ?selftest=1 renders every fixture at all eight facings and reports in #result.
import init, { initSync, ViewPage } from './pkg/nethacked_view_web.js';

const W = 640, H = 400;
const DELTA = { h: [-1, 0], y: [-1, -1], k: [0, -1], u: [1, -1], l: [1, 0], n: [1, 1], j: [0, 1], b: [-1, 1] };
const MOVE_KEYS = { w: 'forward', s: 'back', a: 'left', d: 'right', arrowup: 'forward', arrowdown: 'back' };
const TURN_KEYS = { q: -1, e: 1, arrowleft: -1, arrowright: 1 };
const $ = (id) => document.getElementById(id);

async function loadScene(name) {
  const r = await fetch(`fixtures/${name}.json`);
  if (!r.ok) throw new Error(`fixture ${name}: ${r.status}`);
  return r.json();
}

// Ground the walker may step on: C's `test_move` in outline.
function passable(scene, x, y) {
  if (x < 0 || y < 0 || x >= scene.level.width || y >= scene.level.height) return false;
  const t = scene.cells[y * scene.level.width + x].terrain;
  if (!t) return false;
  const open = ['floor', 'corridor', 'doorway', 'ice', 'air'].includes(t.kind)
    || (t.kind === 'door' && t.open) || (t.kind === 'drawbridge' && t.open);
  return open && !(scene.creatures || []).some((c) => c.at[0] === x && c.at[1] === y);
}

class Walker {
  constructor(page) { this.page = page; this.scene = null; }

  async load(name) {
    this.scene = await loadScene(name);
    this.page = new ViewPage(W, H);
    this.page.take(JSON.stringify(this.scene));
    this.showWords();
  }

  showWords() {
    const w = JSON.parse(this.page.words());
    $('messages').textContent = w.messages.join(' ');
    $('status').textContent = w.status.join('  ');
  }

  // Moves the hero one square by command key, if open ground; sends a new scene.
  step(key) {
    const d = DELTA[key];
    if (!d || !this.scene) return;
    const [x, y] = this.scene.hero.at;
    if (!passable(this.scene, x + d[0], y + d[1])) return;
    this.scene.hero.at = [x + d[0], y + d[1]];
    this.scene.seq += 1;
    this.scene.turn += 1;
    this.scene.effects = [];
    this.scene.hud = { ...(this.scene.hud || {}), messages: [] };
    this.page.take(JSON.stringify(this.scene));
    this.showWords();
  }

  key(k) {
    this.page.skip_effects();
    if (k in TURN_KEYS) this.page.turn(TURN_KEYS[k]);
    else if (k in MOVE_KEYS) this.step(this.page.step(MOVE_KEYS[k]));
    else if (k in DELTA) this.step(k);
    else return false;
    return true;
  }
}

function paint(ctx, page) {
  page.render(true);
  const img = new ImageData(new Uint8ClampedArray(page.rgba()), W, H);
  ctx.putImageData(img, 0, 0);
}

async function interactive() {
  const names = await (await fetch('fixtures/index.json')).json();
  const picker = $('picker');
  for (const n of names) picker.add(new Option(n, n));
  const walker = new Walker(null);
  await walker.load(names[0]);
  const ctx = $('c').getContext('2d');
  picker.onchange = () => walker.load(picker.value);
  window.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey || e.target === picker) return;
    if (walker.key(e.key.toLowerCase()) !== false) e.preventDefault();
  });
  let last = performance.now();
  const frame = (now) => {
    walker.page.tick(Math.min(100, now - last));
    last = now;
    paint(ctx, walker.page);
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  $('result').textContent = 'VIEW-READY';
}

function nonBlack(buf) {
  for (let i = 0; i < buf.length; i++) if (buf[i] !== 0) return true;
  return false;
}

// The self-test is synchronous on purpose: it finishes before the load event, so a
// headless `--dump-dom` sees its verdict without virtual time (the bench needs a real clock).
function syncGet(url, bytes) {
  const x = new XMLHttpRequest();
  x.open('GET', url, false);
  if (bytes) x.overrideMimeType('text/plain; charset=x-user-defined');
  x.send();
  if (x.status !== 200) throw new Error(`${url}: ${x.status}`);
  if (!bytes) return x.responseText;
  const t = x.responseText, out = new Uint8Array(t.length);
  for (let i = 0; i < t.length; i++) out[i] = t.charCodeAt(i) & 0xff;
  return out;
}

function bench(json) {
  const page = new ViewPage(W, H);
  page.take(json);
  page.render(false);
  const n = 30, t0 = performance.now();
  for (let i = 0; i < n; i++) { page.tick(16); page.render(false); }
  return (performance.now() - t0) / n;
}

function selftest() {
  initSync({ module: syncGet('pkg/nethacked_view_web_bg.wasm', true) });
  const names = JSON.parse(syncGet('fixtures/index.json'));
  const json = {};
  for (const name of names) {
    json[name] = syncGet(`fixtures/${name}.json`);
    const page = new ViewPage(W, H);
    page.take(json[name]);
    for (let f = 0; f < 8; f++) {
      page.set_facing(f);
      page.tick(500);
      page.render(false);
      if (!nonBlack(page.indexed())) throw new Error(`${name} facing ${f}: a black frame`);
    }
    page.render(true);
    paint($('c').getContext('2d'), page);
  }
  const lines = ['lit_room', 'shop'].map((n) => `BENCH ${n} ${W}x${H} ${bench(json[n]).toFixed(2)} ms/frame`);
  $('bench').textContent = lines.join('\n');
  $('result').textContent = 'VIEW-OK';
}

const fail = (why) => { $('result').textContent = `VIEW-FAIL: ${why}`; };
window.addEventListener('error', (e) => fail(e.message));
window.addEventListener('unhandledrejection', (e) => fail(String(e.reason)));

try {
  if (new URLSearchParams(location.search).get('selftest')) {
    selftest();
  } else {
    await init();
    await interactive();
  }
} catch (e) {
  fail(String(e));
}
