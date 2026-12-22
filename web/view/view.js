// The first-person view page: walks the fixtures with no game behind it.
// ?selftest=1 runs the page's own code (init, fetch, the frame loop, key events) and reports in #result.
import init, { ViewPage } from './pkg/nethacked_view_web.js';
import { modalAction, walkAction, REPEAT_MS } from './keys.js';
import { createPresenter } from './present.js';
import { fit } from './size.js';

const DELTA = { h: [-1, 0], y: [-1, -1], k: [0, -1], u: [1, -1], l: [1, 0], n: [1, 1], j: [0, 1], b: [-1, 1] };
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

// Whether the walker may step from one square to the next: C's `test_move` in outline.
function passable(scene, from, to) {
  const { width, height } = scene.level;
  if (to[0] < 0 || to[1] < 0 || to[0] >= width || to[1] >= height) return false;
  const at = ([x, y]) => scene.cells[y * width + x].terrain;
  const t = at(to);
  if (!t) return false;
  // Nobody goes through a door aslant, in or out; a doorway with no door is free.
  const aslant = from[0] !== to[0] && from[1] !== to[1];
  if (aslant && (t.kind === 'door' || at(from)?.kind === 'door')) return false;
  const open = ['floor', 'corridor', 'doorway', 'ice', 'air'].includes(t.kind)
    || (t.kind === 'door' && t.open) || (t.kind === 'drawbridge' && t.open);
  return open && !(scene.creatures || []).some((c) => !c.ridden && c.at[0] === to[0] && c.at[1] === to[1]);
}

class Walker {
  constructor(page, art) { this.page = page; this.art = art; this.scene = null; this.uploaded = new Set(); this.hud = 'bar'; this.last = Promise.resolve(); this.acted = -Infinity; }

  // Loads run one after the other, so the last pick wins. One that fails does
  // not stop the next.
  load(name) {
    const run = this.last.then(() => this.loadNow(name));
    this.last = run.catch(() => {});
    return run;
  }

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
    const d = DELTA[key], old = this.scene;
    if (!d || !old) return;
    const at = [old.hero.at[0] + d[0], old.hero.at[1] + d[1]];
    if (!passable(old, old.hero.at, at)) return;
    const next = {
      ...old,
      seq: old.seq + 1,
      turn: old.turn + 1,
      hero: { ...old.hero, at },
      // The steed goes where its rider goes.
      creatures: (old.creatures || []).map((c) => (c.ridden ? { ...c, at } : c)),
      effects: [],
      hud: { ...(old.hud || {}), messages: [] },
    };
    this.page.take(JSON.stringify(next));
    this.scene = next;
    this.showWords();
  }

  // Takes a key event at `now` ms; false when the key means nothing here.
  key(e, now) {
    const modal = this.page.inventory_open();
    const act = modal ? modalAction(e) : walkAction(e);
    if (!act) return false;
    // A held key goes on walking, turning and moving the selection, no more.
    if (e.repeat && (act.inventory || act.close || act.letter || (!modal && now - this.acted < REPEAT_MS))) return true;
    this.acted = now;
    if (modal) {
      if (act.close) this.page.inventory_toggle();
      else if (act.rows) this.page.inventory_move(act.rows);
      // A letter jumps to its row; `i` closes when no row carries it.
      else if (act.letter && !this.page.inventory_jump(act.letter) && act.letter === 'i') {
        this.page.inventory_toggle();
      }
      return true;
    }
    this.page.skip_effects();
    if (act.inventory) this.page.inventory_toggle();
    else if (act.turn) this.page.turn(act.turn);
    else this.step(act.compass || this.page.step(act.step));
    return true;
  }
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

// Keeps the picture the size of the window, at the height the menu asks for. On `Auto` it
// starts at 800 lines and goes down while the frames cost too much.
const AUTO = [800, 600, 400], SLOW_MS = 12, SAMPLE = 40;

class Sizer {
  constructor(walker, presenter, select) {
    Object.assign(this, { walker, presenter, select, level: 0, cost: 0, frames: 0 });
    new ResizeObserver(() => this.apply()).observe($('stage'));
    // A move to a screen of another density changes no CSS size.
    window.addEventListener('resize', () => this.apply());
  }

  // The menu's choice, or a new start for `Auto`.
  choose() { this.level = 0; this.apply(); }

  apply() {
    const auto = this.select.value === 'auto';
    const dpr = window.devicePixelRatio || 1, box = $('stage').getBoundingClientRect();
    const s = fit(Math.floor(box.width * dpr), Math.floor(box.height * dpr), auto ? AUTO[this.level] : Number(this.select.value));
    const { page } = this.walker;
    if (page.width() !== s.w || page.height() !== s.h) page.resize(s.w, s.h);
    this.presenter.setScale(s.scale);
    this.scale = s.scale;
    this.presenter.canvas.style.width = `${s.w * s.scale / dpr}px`;
    this.presenter.canvas.style.height = `${s.h * s.scale / dpr}px`;
    $('frame').style.setProperty('--u', `${Math.max(1, Math.floor(s.h / 200)) * s.scale / dpr}px`);
    $('size').textContent = `${s.w}x${s.h}`;
    this.cost = this.frames = 0;
  }

  // Told what each frame cost.
  spent(ms) {
    this.cost += ms;
    this.frames += 1;
    if (this.frames < SAMPLE) return;
    const slow = this.cost / this.frames > SLOW_MS;
    this.cost = this.frames = 0;
    if (slow && this.select.value === 'auto' && this.level < AUTO.length - 1) {
      this.level += 1;
      this.apply();
    }
  }
}

const fullScreen = () => (document.fullscreenElement
  ? document.exitFullscreen()
  : document.documentElement.requestFullscreen()).catch((e) => console.warn(`no full screen: ${e}`));

// Starts the page. Returns what the self-test needs to drive it.
async function interactive() {
  const art = new ArtStore();
  await art.init();
  const page = new ViewPage(640, 400);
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
  const sizer = new Sizer(walker, presenter, resSelect);
  sizer.apply();
  const app = { names, walker, sizer, art, picker, resSelect, fxSelect, hudSelect, presenter, frames: 0, loading: Promise.resolve() };
  picker.onchange = () => {
    // The keys are the walker's, not the select's type-ahead.
    picker.blur();
    app.loading = walker.load(picker.value);
    return app.loading;
  };
  resSelect.onchange = () => {
    resSelect.blur();
    sizer.choose();
  };
  fxSelect.onchange = () => {
    fxSelect.blur();
    presenter.setFx(fxSelect.value);
  };
  hudSelect.onchange = () => {
    hudSelect.blur();
    walker.setHud(hudSelect.value);
  };
  $('full').onclick = () => { $('full').blur(); fullScreen(); };
  $('stage').ondblclick = fullScreen;
  $('stage').onclick = () => { $('menu').open = false; };
  $('menu').ontoggle = () => document.activeElement?.blur();
  window.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
    if ([picker, resSelect, fxSelect, hudSelect].includes(e.target)) e.target.blur();
    if (walker.key(e, performance.now())) e.preventDefault();
    else if (e.key === 'Escape') $('menu').open = false;
  });
  const clock = { last: null, carry: 0 };
  const frame = (now) => {
    walker.page.tick(frameMs(clock, now));
    const t0 = performance.now();
    presenter.present(walker.page, true);
    sizer.spent(performance.now() - t0);
    app.frames += 1;
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  $('result').textContent = 'VIEW-READY';
  return app;
}

const errors = [];
const fail = (why) => { errors.push(why); $('menu').open = true; $('result').textContent = `VIEW-FAIL: ${why}`; };
window.addEventListener('error', (e) => fail(e.message));
window.addEventListener('unhandledrejection', (e) => fail(String(e.reason)));

try {
  if (new URLSearchParams(location.search).get('selftest')) {
    await init();
    const { selftest } = await import('./selftest.js');
    await selftest(await interactive(), { ViewPage, sceneKeys, frameMs, errors });
    $('result').textContent = 'VIEW-OK';
  } else {
    await init();
    await interactive();
  }
} catch (e) {
  fail(String(e));
}
