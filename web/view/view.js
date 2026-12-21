// The first-person view page: walks the fixtures with no game behind it.
// ?selftest=1 runs the page's own code (init, fetch, the frame loop, key events) and reports in #result.
import init, { ViewPage } from './pkg/nethacked_view_web.js';
import { createPresenter, litShare as litOf } from './present.js';

let W = 640, H = 400;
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

async function decodeRgba(url, cache) {
  if (cache.has(url)) return cache.get(url);
  const resp = await fetch(url);
  if (!resp.ok) throw new Error(`art ${url}: ${resp.status}`);
  const bitmap = await createImageBitmap(await resp.blob());
  const cv = document.createElement('canvas');
  cv.width = bitmap.width;
  cv.height = bitmap.height;
  const cx = cv.getContext('2d');
  cx.drawImage(bitmap, 0, 0);
  const img = cx.getImageData(0, 0, bitmap.width, bitmap.height);
  if (bitmap.close) bitmap.close();
  const entry = { width: img.width, height: img.height, data: new Uint8Array(img.data.buffer) };
  cache.set(url, entry);
  return entry;
}

function sceneKeys(scene) {
  const keys = new Set();
  const addLook = (look) => {
    if (!look) return;
    if (look.female) keys.add(`${look.key}#f`);
    keys.add(look.key);
    if (look.key.startsWith('statue:')) {
      const m = `mon:${look.key.slice(7)}`;
      if (look.female) keys.add(`${m}#f`);
      keys.add(m);
    }
  };
  for (const c of scene.creatures || []) addLook(c.look);
  for (const cell of scene.cells || []) if (cell.objects) addLook(cell.objects.top);
  if (scene.hero) {
    addLook(scene.hero.engulfed);
    addLook(scene.hero.face);
    const { main, off, gloves } = scene.hero.hands || {};
    for (const look of [main, off, gloves]) addLook(look);
  }
  for (const item of (scene.hud && scene.hud.inventory) || []) addLook(item.look);
  return keys;
}

class ArtStore {
  constructor() { this.looks = ''; this.manifest = ''; this.files = {}; this.rgba = new Map(); }

  async init() {
    const [looksResp, manResp] = await Promise.all([
      fetch('glyphs/looks.toml'),
      fetch('assets/manifest.toml'),
    ]);
    if (!looksResp.ok) throw new Error(`looks.toml: ${looksResp.status}`);
    if (!manResp.ok) throw new Error(`manifest.toml: ${manResp.status}`);
    this.looks = await looksResp.text();
    this.manifest = await manResp.text();
  }

  async attach(page) {
    page.load_looks(this.looks);
    this.files = JSON.parse(page.load_manifest(this.manifest));
    const texKeys = Object.keys(this.files).filter((k) => k.startsWith('tex:'));
    await this.uploadKeys(page, texKeys, new Set());
  }

  async reattach(page, uploaded) {
    page.load_looks(this.looks);
    page.load_manifest(this.manifest);
    const keys = [...uploaded];
    await Promise.all(keys.filter((k) => k in this.files).map((k) => this.upload(page, k)));
  }

  // One picture. Without it the engine draws the look's symbol, so a picture that
  // does not come is a warning, not the end of the page.
  async upload(page, k) {
    try {
      const img = await decodeRgba(this.files[k], this.rgba);
      page.add_art(k, img.width, img.height, img.data);
      return true;
    } catch (e) {
      console.warn(`no picture for ${k}: ${e}`);
      return false;
    }
  }

  async uploadKeys(page, keys, uploaded) {
    const todo = [];
    for (const k of keys) {
      if (uploaded.has(k) || !(k in this.files)) continue;
      todo.push(k);
    }
    await Promise.all(todo.map(async (k) => {
      if (await this.upload(page, k)) uploaded.add(k);
    }));
  }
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
  constructor(page, art) { this.page = page; this.art = art; this.scene = null; this.uploaded = new Set(); this.hud = 'bar'; this.last = Promise.resolve(); }

  // Loads and new sizes run one after the other: each needs the page the one
  // before it left. One that fails does not stop the next.
  inTurn(job) {
    const run = this.last.then(job);
    this.last = run.catch(() => {});
    return run;
  }

  load(name) { return this.inTurn(() => this.loadNow(name)); }

  resize(w, h) { return this.inTurn(() => this.resizeNow(w, h)); }

  async loadNow(name) {
    const scene = await loadScene(name);
    await this.art.uploadKeys(this.page, sceneKeys(scene), this.uploaded);
    this.scene = scene;
    this.page.reset();
    this.page.take(JSON.stringify(this.scene));
    this.showWords();
  }

  showWords() {
    const w = JSON.parse(this.page.words());
    $('messages').textContent = w.messages.join(' ');
    // The bar draws the status lines itself.
    $('status').textContent = this.hud === 'bar' ? '' : w.status.join('  ');
  }

  setHud(name) {
    this.page.set_hud(name);
    this.hud = name;
    this.showWords();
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

  async resizeNow(w, h) {
    const facing = this.page.facing_key();
    const facingIdx = ['k', 'u', 'l', 'n', 'j', 'b', 'h', 'y'].indexOf(facing);
    const next = new ViewPage(w, h);
    next.set_hud(this.hud);
    await this.art.attach(next);
    await this.art.reattach(next, this.uploaded);
    if (this.scene) next.take(JSON.stringify(this.scene));
    if (facingIdx >= 0) next.set_facing(facingIdx);
    this.page.free();
    this.page = next;
    W = w;
    H = h;
    this.showWords();
  }

  key(k, raw = k) {
    this.page.skip_effects();
    // The inventory modal takes the keys while it is open: arrows, page
    // keys and Home/End move the selection, Escape or Enter close, and any
    // letter (case counts: C's invlets run a-z, A-Z) jumps to its row. `i`
    // closes only when no row carries that letter.
    if (this.page.inventory_open()) {
      const moves = { arrowup: -1, arrowdown: 1, pageup: -12, pagedown: 12, home: -999, end: 999 };
      if (k === 'escape' || k === 'enter') this.page.inventory_toggle();
      else if (k in moves) this.page.inventory_move(moves[k]);
      else if (/^[a-zA-Z]$/.test(raw) && !this.page.inventory_jump(raw) && raw === 'i') {
        this.page.inventory_toggle();
      }
      return true;
    }
    if (k === 'i') {
      this.page.inventory_toggle();
      return true;
    }
    if (k in TURN_KEYS) this.page.turn(TURN_KEYS[k]);
    else if (k in MOVE_KEYS) this.step(this.page.step(MOVE_KEYS[k]));
    else if (k in DELTA) this.step(k);
    else return false;
    return true;
  }
}

function parseRes(value) {
  const [w, h] = value.split('x').map(Number);
  return w > 0 && h > 0 ? [w, h] : [640, 400];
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
  const art = new ArtStore();
  await art.init();
  const page = new ViewPage(W, H);
  await art.attach(page);
  // Option values are paths without the extension: 'fixtures/shop', 'maps/soko1-1'.
  const fixtures = (await (await fetch('fixtures/index.json')).json()).map((n) => `fixtures/${n}`);
  const maps = (await (await fetch('maps/index.json')).json()).maps.map((m) => `maps/${m.name}`);
  const names = [...fixtures, ...maps];
  const picker = $('picker');
  const resSelect = $('res');
  const fxSelect = $('fx');
  const hudSelect = $('hud');
  for (const n of names) picker.add(new Option(n.startsWith('maps/') ? `map: ${n.slice(5)}` : n.slice(9), n));
  const walker = new Walker(page, art);
  await walker.load(names[0]);
  const presenter = createPresenter($('c'));
  presenter.setFx(fxSelect.value);
  const app = { names, walker, art, picker, resSelect, fxSelect, hudSelect, presenter, frames: 0, loading: Promise.resolve() };
  picker.onchange = () => {
    // The keys are the walker's, not the select's type-ahead.
    picker.blur();
    app.loading = walker.load(picker.value);
    return app.loading;
  };
  resSelect.onchange = () => {
    resSelect.blur();
    const [w, h] = parseRes(resSelect.value);
    app.loading = walker.resize(w, h);
    return app.loading;
  };
  fxSelect.onchange = () => {
    fxSelect.blur();
    presenter.setFx(fxSelect.value);
  };
  hudSelect.onchange = () => {
    hudSelect.blur();
    walker.setHud(hudSelect.value);
  };
  window.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const k = KEY_CODES[e.code] || e.key.toLowerCase();
    if ([picker, resSelect, fxSelect, hudSelect].includes(e.target)) e.target.blur();
    if (walker.key(k, e.key) !== false) e.preventDefault();
  });
  const clock = { last: null, carry: 0 };
  const frame = (now) => {
    walker.page.tick(frameMs(clock, now));
    presenter.present(walker.page, true);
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
function litShare(app) {
  return litOf(app.presenter.pixels());
}

const press = (target, key, code) => target.dispatchEvent(
  new KeyboardEvent('keydown', { key, code, bubbles: true, cancelable: true }));

function expect(cond, why) { if (!cond) throw new Error(why); }

async function bench(art, name, w, h) {
  const json = await (await fetch(`${name}.json`)).text();
  const page = new ViewPage(w, h);
  await art.attach(page);
  await art.uploadKeys(page, sceneKeys(JSON.parse(json)), new Set());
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
  const { walker, picker, art } = app;
  const c = { last: null, carry: 0 };
  const ms = [10, 26.7, 20, 5, 400].map((t) => frameMs(c, t));
  expect(ms.join() === '0,16,0,0,100', `frame times ${ms}`);
  const c2 = { last: null, carry: 0 };
  const frac = [0, 16.9, 33.8, 50.7].map((t) => frameMs(c2, t));
  expect(frac.join() === '0,16,17,17', `fractions are carried: ${frac}`);
  await nextFrames(app, 1);
  expect(walker.page.busy(), 'the first fixture\'s ray died in the first frame');
  await nextFrames(app, 4);
  expect(litShare(app) > 0.1, 'the first frame is black');

  // What people use,; the 2d fallback is for a browser without it.
  expect(app.presenter.backend === 'webgl2', 'the page fell back to 2d');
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
      expect(litShare(app) > 0.1, `${name} facing ${f}: a black frame`);
    }
  }
  // The inventory modal: opens over the frozen frame, the selection moves,
  // a letter jumps, Escape closes. The inventory fixture carries the rows.
  await walker.load('fixtures/inventory');
  press(window, 'i', 'KeyI');
  expect(walker.page.inventory_open(), 'i did not open the inventory');
  await nextFrames(app, 2);
  expect(litShare(app) > 0.1, 'the modal frame is black');
  expect(walker.page.inventory_selected() === 0, 'the modal opens on row 0');
  const before = litShare(app);
  press(window, 'ArrowDown', 'ArrowDown');
  expect(walker.page.inventory_selected() === 1, 'ArrowDown did not move the selection');
  await nextFrames(app, 1);
  expect(litShare(app) !== before, 'the panel did not redraw');
  press(window, 'm', 'KeyM');
  expect(walker.page.inventory_selected() === 12, 'm did not jump to its row');
  // `i` and `s` are letters like the rest: `i` has a row here, `s` has none.
  press(window, 'i', 'KeyI');
  expect(walker.page.inventory_open(), 'i closed the modal though a row carries it');
  expect(walker.page.inventory_selected() === 8, 'i did not jump to its row');
  press(window, 's', 'KeyS');
  expect(walker.page.inventory_selected() === 8, 's moved though no row carries it');
  press(window, 'Escape', 'Escape');
  expect(!walker.page.inventory_open(), 'Escape did not close the modal');

  // The art of what the hero holds and carries is loaded, not only the floor's.
  for (const k of ['obj:weapon:long sword', 'obj:food:apple']) {
    expect(walker.uploaded.has(k), `${k}: its art was not loaded`);
  }
  await walker.load('fixtures/hands');
  expect(walker.uploaded.has('hero:valkyrie:human#f'), "the hero's portrait was not loaded");
  // The HUD's layouts: the bar is the default and takes the status lines from
  // the page; the overlay redraws the frame and outlives a new resolution.
  await walker.load('fixtures/lit_room');
  await nextFrames(app, 1);
  const bar = litShare(app);
  expect(app.hudSelect.value === 'bar' && walker.hud === 'bar', 'the bar is not the default');
  expect($('status').textContent === '', 'the page repeats the bar\'s status');
  app.hudSelect.value = 'overlay';
  app.hudSelect.onchange();
  await nextFrames(app, 2);
  expect(litShare(app) !== bar, 'the overlay did not redraw the frame');
  expect($('status').textContent !== '', 'the overlay has no status text');

  // Picks and a new size that come at once, a picture that is not there.
  art.files['mon:newt'] = 'glyphs/tiles/no-such-file.png';
  const newt = await art.upload(walker.page, 'mon:newt');
  expect(newt === false, 'a missing picture was not told');
  await Promise.all([walker.load('fixtures/shop'), walker.resize(320, 200),
    walker.load('fixtures/hands'), walker.resize(640, 400)]);
  expect(walker.page.width() === 640 && walker.scene.hero.face, 'the last pick and size did not win');

  // The colours of a hallucinating hero turn on the screen, not only in the engine.
  const red = (rgba) => rgba.reduce((a, b, i) => (i % 4 ? a : a + b), 0);
  walker.scene.hero.hallucinating = true;
  walker.scene.seq += 1;
  walker.page.take(JSON.stringify(walker.scene));
  await nextFrames(app, 2);
  walker.page.tick(1300);
  await nextFrames(app, 2);
  // Crisp at twice the size: each of the engine's pixels is four on the screen.
  expect(red(app.presenter.pixels()) === 4 * red(walker.page.rgba()),
    'the palette did not turn on the screen');

  // The GPU goes and comes back.
  const gpu = $('c').getContext('webgl2').getExtension('WEBGL_lose_context');
  gpu.loseContext();
  await nextFrames(app, 3);
  expect(litShare(app) === 0, 'the context was not lost');
  gpu.restoreContext();
  await nextFrames(app, 5);
  expect(litShare(app) > 0.1, 'no picture after the GPU came back');

  await walker.load('fixtures/lit_room');
  expect(errors.length === 0, errors.join('; '));
  // Exercise resolution and FX toggles as well.
  app.resSelect.value = '320x200';
  await app.resSelect.onchange();
  app.fxSelect.value = 'crt';
  app.fxSelect.onchange();
  await nextFrames(app, 2);
  expect(litShare(app) > 0.1, '320x200 crt frame is black');
  app.resSelect.value = '640x400';
  await app.resSelect.onchange();
  app.fxSelect.value = 'crisp';
  app.fxSelect.onchange();
  expect(walker.hud === 'overlay' && $('status').textContent !== '', 'a new resolution lost the overlay');
  app.hudSelect.value = 'bar';
  app.hudSelect.onchange();
  const lines = [`PRESENT ${app.presenter.backend}`];
  for (const n of ['fixtures/lit_room', 'fixtures/shop']) {
    lines.push(`BENCH ${n} 640x400 ${(await bench(art, n, 640, 400)).toFixed(2)} ms/frame`);
    lines.push(`BENCH ${n} 320x200 ${(await bench(art, n, 320, 200)).toFixed(2)} ms/frame`);
  }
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
