// The first-person view page: walks the fixtures with no game behind it.
// ?selftest=1 runs the page's own code (init, fetch, the frame loop, key events) and reports in #result.
import init, { ViewPage, sound_keys } from './pkg/nethacked_view_web.js';
import { ArtStore, sceneKeys } from './art.js';
import { modalAction, walkAction, REPEAT_MS } from './keys.js';
import { createPresenter } from './present.js';
import { Frames, frameUs, Sizer } from './size.js';
import { Ears } from './sound.js';

const DELTA = { h: [-1, 0], y: [-1, -1], k: [0, -1], u: [1, -1], l: [1, 0], n: [1, 1], j: [0, 1], b: [-1, 1] };
const $ = (id) => document.getElementById(id);

async function loadScene(name) {
  const r = await fetch(`${name}.json`);
  if (!r.ok) throw new Error(`fixture ${name}: ${r.status}`);
  return r.json();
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
    this.changed?.();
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
    this.changed?.();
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

const fullScreen = () => (document.fullscreenElement
  ? document.exitFullscreen()
  : document.documentElement.requestFullscreen()).catch((e) => console.warn(`no full screen: ${e}`));

// The menu's switch and volume. Returns which keys are theirs while they have the focus: a
// pointer leaves them at once, the keyboard keeps them until another key.
function soundControls(ears) {
  const sound = $('sound'), volume = $('volume');
  sound.checked = ears.on;
  volume.value = ears.volume;
  sound.onchange = () => ears.set({ on: sound.checked });
  volume.oninput = () => ears.set({ volume: volume.valueAsNumber });
  for (const c of [sound, volume]) c.onpointerup = () => c.blur();
  return (e) => ((e.target === sound || e.target === volume) && e.key === 'Tab')
    || (e.target === sound && e.key === ' ')
    || (e.target === volume && /^(Arrow|Page|Home|End)/.test(e.key));
}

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
  const ears = new Ears(JSON.parse(sound_keys()), 'nethacked-view.sound');
  ears.listen();
  const sizer = new Sizer(page, presenter, $('stage'), (s, unit) => {
    $('frame').style.setProperty('--u', `${unit}px`);
    $('size').textContent = `${s.w}x${s.h}`;
  });
  sizer.apply();
  const frames = new Frames(page, presenter, sizer, ears);
  walker.changed = () => frames.touch();
  const app = { names, walker, sizer, art, picker, resSelect, fxSelect, hudSelect, presenter, ears, frames: 0, loading: Promise.resolve() };
  picker.onchange = () => {
    // The keys are the walker's, not the select's type-ahead.
    picker.blur();
    app.loading = walker.load(picker.value);
    return app.loading;
  };
  resSelect.onchange = () => {
    resSelect.blur();
    sizer.choose(resSelect.value);
  };
  fxSelect.onchange = () => {
    fxSelect.blur();
    presenter.setFx(fxSelect.value);
    frames.touch();
  };
  hudSelect.onchange = () => {
    hudSelect.blur();
    walker.setHud(hudSelect.value);
  };
  const soundsOwn = soundControls(ears);
  $('full').onclick = () => { $('full').blur(); fullScreen(); };
  $('stage').ondblclick = fullScreen;
  $('stage').onclick = () => { $('menu').open = false; };
  $('menu').ontoggle = () => document.activeElement?.blur();
  window.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
    if (soundsOwn(e)) return;
    if ([picker, resSelect, fxSelect, hudSelect, $('sound'), $('volume')].includes(e.target)) e.target.blur();
    if (walker.key(e, performance.now())) e.preventDefault();
    else if (e.key === 'Escape') $('menu').open = false;
  });
  const frame = (now) => {
    if (frames.frame(now, true)) app.frames += 1;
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
    await selftest(await interactive(), { ViewPage, sceneKeys, frameUs, errors });
    $('result').textContent = 'VIEW-OK';
  } else {
    await init();
    await interactive();
  }
} catch (e) {
  fail(String(e));
}
