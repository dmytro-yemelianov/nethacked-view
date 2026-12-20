// The first-person view page: walks the fixtures with no game behind it.
// ?selftest=1 runs the page's own code (init, fetch, the frame loop, key events) and reports in #result.
import init, { ViewPage } from './pkg/nethacked_view_web.js';

const W = 640, H = 400;
const DELTA = { h: [-1, 0], y: [-1, -1], k: [0, -1], u: [1, -1], l: [1, 0], n: [1, 1], j: [0, 1], b: [-1, 1] };
const MOVE_KEYS = { w: 'forward', s: 'back', a: 'left', d: 'right', arrowup: 'forward', arrowdown: 'back' };
const TURN_KEYS = { q: -1, e: 1, arrowleft: -1, arrowright: 1 };
// The physical keys of W S A D Q E count on any keyboard layout (`code`, not `key`).
const KEY_CODES = { KeyW: 'w', KeyS: 's', KeyA: 'a', KeyD: 'd', KeyQ: 'q', KeyE: 'e' };
const $ = (id) => document.getElementById(id);

async function loadScene(name) {
  const r = await fetch(`${name}.json`);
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
    const scene = await loadScene(name);
    if (this.page) this.page.free();
    this.scene = scene;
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

// Time reaches the wasm as whole milliseconds, never negative (a `u32` there wraps):
// the first frame only sets the clock, a frame's start can be earlier than the
// last timestamp, and the fraction of a millisecond a frame leaves is carried.
function frameMs(clock, now) {
  let ms = 0;
  if (clock.last !== null) {
    clock.carry += Math.min(100, Math.max(0, now - clock.last));
    ms = Math.floor(clock.carry);
    clock.carry -= ms;
  }
  clock.last = now;
  return ms;
}

// Starts the page. Returns what the self-test needs to drive it.
async function interactive() {
  // Option values are paths without the extension: 'fixtures/shop', 'maps/soko1-1'.
  const fixtures = (await (await fetch('fixtures/index.json')).json()).map((n) => `fixtures/${n}`);
  const maps = (await (await fetch('maps/index.json')).json()).maps.map((m) => `maps/${m.name}`);
  const names = [...fixtures, ...maps];
  const picker = $('picker');
  for (const n of names) picker.add(new Option(n.startsWith('maps/') ? `map: ${n.slice(5)}` : n.slice(9), n));
  const walker = new Walker(null);
  await walker.load(names[0]);
  const ctx = $('c').getContext('2d');
  const app = { names, walker, picker, ctx, frames: 0, loading: Promise.resolve() };
  picker.onchange = () => {
    // The keys are the walker's, not the select's type-ahead.
    picker.blur();
    app.loading = walker.load(picker.value);
    return app.loading;
  };
  window.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const k = KEY_CODES[e.code] || e.key.toLowerCase();
    if (e.target === picker) picker.blur();
    if (walker.key(k) !== false) e.preventDefault();
  });
  const clock = { last: null, carry: 0 };
  const frame = (now) => {
    walker.page.tick(frameMs(clock, now));
    paint(ctx, walker.page);
    app.frames += 1;
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  $('result').textContent = 'VIEW-READY';
  return app;
}

const errors = [];
const fail = (why) => { errors.push(why); $('result').textContent = `VIEW-FAIL: ${why}`; };
window.addEventListener('error', (e) => fail(e.message));
window.addEventListener('unhandledrejection', (e) => fail(String(e.reason)));

const nextFrames = (app, n) => new Promise((resolve) => {
  const goal = app.frames + n;
  const poll = () => (app.frames >= goal ? resolve() : requestAnimationFrame(poll));
  poll();
});

// How much of the canvas is not black, read back as RGB.
function litShare() {
  const d = $('c').getContext('2d').getImageData(0, 0, W, H).data;
  let n = 0;
  for (let i = 0; i < d.length; i += 4) if (d[i] | d[i + 1] | d[i + 2]) n++;
  return n / (W * H);
}

const press = (target, key, code) => target.dispatchEvent(
  new KeyboardEvent('keydown', { key, code, bubbles: true, cancelable: true }));

function expect(cond, why) { if (!cond) throw new Error(why); }

async function bench(name) {
  const json = await (await fetch(`${name}.json`)).text();
  const page = new ViewPage(W, H);
  page.take(json);
  page.render(false);
  const n = 30, t0 = performance.now();
  for (let i = 0; i < n; i++) { page.tick(16); page.render(false); }
  const ms = (performance.now() - t0) / n;
  page.free();
  return ms;
}

// The self-test runs the page as a user gets it: the same init, fetches, frame
// loop and key handler; its keys are KeyboardEvents, its verdict is read back
// from the canvas.
async function selftest() {
  await init();
  const app = await interactive();
  const { walker, picker } = app;
  const c = { last: null, carry: 0 };
  const ms = [10, 26.7, 20, 5, 400].map((t) => frameMs(c, t));
  expect(ms.join() === '0,16,0,0,100', `frame times ${ms}`);
  const c2 = { last: null, carry: 0 };
  const frac = [0, 16.9, 33.8, 50.7].map((t) => frameMs(c2, t));
  expect(frac.join() === '0,16,17,17', `fractions are carried: ${frac}`);
  await nextFrames(app, 1);
  expect(walker.page.busy(), 'the first fixture\'s ray died in the first frame');
  await nextFrames(app, 4);
  expect(litShare() > 0.1, 'the first frame is black');

  // Keys, by character and by physical key (a Cyrillic layout sends 'ц' for W).
  const [x0, y0] = walker.scene.hero.at;
  press(window, 'h', 'KeyH');
  expect(walker.scene.hero.at[0] === x0 - 1, 'h did not step west');
  press(window, 'ц', 'KeyW');
  expect(walker.scene.hero.at[1] === y0 - 1, 'the W key did not step forward');
  press(window, 'e', 'KeyE');
  expect(walker.page.facing_key() === 'u', 'E did not turn');
  press(window, 'ArrowLeft', 'ArrowLeft');
  expect(walker.page.facing_key() === 'k', 'the left arrow did not turn back');

  // The picker, and keys after it (the select must not keep them).
  for (const name of app.names) {
    picker.focus();
    picker.value = name;
    await picker.onchange();
    expect(document.activeElement !== picker, `${name}: the picker keeps the keyboard`);
    press(picker, 'ц', 'KeyW');
    press(picker, 'd', 'KeyD');
    press(picker, 'a', 'KeyA');
    press(window, 's', 'KeyS');
    expect(picker.value === name, `${name}: a key changed the fixture`);
    // A fixture at all eight facings; a map once; tests/maps.rs renders every map at eight.
    const facings = name.startsWith('maps/') ? 1 : 8;
    for (let f = 0; f < facings; f++) {
      walker.page.set_facing(f);
      walker.page.tick(500);
      await nextFrames(app, 1);
      expect(litShare() > 0.1, `${name} facing ${f}: a black frame`);
    }
  }
  expect(errors.length === 0, errors.join('; '));
  const lines = [];
  for (const n of ['fixtures/lit_room', 'fixtures/shop']) lines.push(`BENCH ${n} ${W}x${H} ${(await bench(n)).toFixed(2)} ms/frame`);
  $('bench').textContent = lines.join('\n');
  $('result').textContent = 'VIEW-OK';
}

try {
  if (new URLSearchParams(location.search).get('selftest')) {
    await selftest();
  } else {
    await init();
    await interactive();
  }
} catch (e) {
  fail(String(e));
}
