// The page's self-test (?selftest=1), run by scripts/check-view-page.sh in headless Chrome.
import { litShare as litOf } from './present.js';
import { REPEAT_MS } from './keys.js';
import { firstPerson } from './embed.js';
import { sceneKeys } from './art.js';
import { fit } from './size.js';
import { Ears } from './sound.js';

const $ = (id) => document.getElementById(id);

const nextFrames = (app, n) => new Promise((resolve) => {
  const goal = app.frames + n;
  const poll = () => (app.frames >= goal ? resolve() : requestAnimationFrame(poll));
  poll();
});

// How much of the canvas is not black, read back as RGB.
function litShare(app) {
  return litOf(app.presenter.pixels());
}

const press = (target, key, code, repeat = false) => target.dispatchEvent(
  new KeyboardEvent('keydown', { key, code, repeat, bubbles: true, cancelable: true }));

function expect(cond, why) { if (!cond) throw new Error(why); }

async function bench({ ViewPage, sceneKeys }, art, name, w, h) {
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

// embed.js as a game uses it: scenes as text, a hidden stage, a second game.
async function embedded() {
  const stage = document.createElement('div'), canvas = document.createElement('canvas');
  stage.style.cssText = 'position:fixed;inset:0;display:none';
  stage.append(canvas);
  document.body.append(stage);
  const view = await firstPerson(canvas, stage);
  const scene = await (await fetch('fixtures/hands.json')).json();
  const at = (seq, turn) => JSON.stringify({ ...scene, seq, turn });
  view.take(at(5, 50));
  view.take(at(6, 51));
  stage.style.display = 'block';
  view.show(true);
  await new Promise((resolve) => setTimeout(resolve, 200));
  expect(view.size()[0] > 640, `the embedded view did not take its stage's size: ${view.size()}`);
  expect(litOf(view.pixels()) > 0.1, 'the embedded view is black');
  expect(view.facing() === 'k' && view.step('forward') === 'k' && view.step('left') === 'h', 'steps are off');
  view.turn(2);
  expect(view.step('forward') === 'l', 'a step does not follow the turn');
  view.face('b');
  expect(view.facing() === 'b' && view.step('back') === 'u', 'the view does not face as told');
  view.face('l');
  const frame = async () => { await new Promise((r) => setTimeout(r, 120)); return view.pixels(); };
  const differ = (a, b) => a.some((v, i) => v !== b[i]);
  const whole = await frame();
  view.setMap(false);
  const mapless = await frame();
  expect(differ(whole, mapless), 'the small map stays');
  view.bare(true);
  expect(differ(mapless, await frame()), 'the HUD stays over a bare picture');
  view.bare(false);
  let refused = false;
  try { view.take(JSON.stringify({ ...scene, contract: 99 })); } catch { refused = true; }
  expect(refused, 'a scene of another contract was taken');
  view.take(at(1, 1)); // another game
  view.show(false);
  stage.remove();
}

function setLines(app, value) {
  app.resSelect.value = value;
  app.resSelect.onchange();
}

// The view is heard: the files come after a key, a step plays, the switch silences it.
async function sounds(app) {
  const { ears, walker } = app;
  const until = async (what, why) => {
    for (let i = 0; i < 100 && !what(); i++) await new Promise((resolve) => setTimeout(resolve, 50));
    expect(what(), why);
  };
  await walker.load('fixtures/lit_room');
  press(window, 'h', 'KeyH');
  await until(() => ears.loaded === 81, `${ears.loaded} of 81 sounds came`);
  await until(() => ears.running(), 'the sound did not start');
  await nextFrames(app, 2);
  await until(() => !walker.page.busy(), 'the step does not end');
  await nextFrames(app, 1);
  let before = ears.played;
  press(window, 'l', 'KeyL');
  await nextFrames(app, 2);
  expect(ears.played === before + 1, `a step played ${ears.played - before} sounds`);
  $('sound').click();
  expect(!ears.on, 'the switch did not turn the sound off');
  before = ears.played;
  press(window, 'h', 'KeyH');
  await nextFrames(app, 2);
  expect(ears.played === before, 'a step is heard with the sound off');
  $('sound').click();
  $('volume').value = '0.3';
  $('volume').dispatchEvent(new Event('input'));
  const again = new Ears(['no_such'], 'nethacked-view.sound');
  expect(again.on && again.volume === 0.3, 'the choice was not kept');
  // Files that are not there are silence, not an error.
  await again.arm();
  again.hear([{ key: 'no_such', gain: 1, pan: 0 }]);
  expect(again.loaded === 0 && again.played === 0, 'a missing file played');
  for (const junk of ['{', 'null', '{"on":3,"volume":"loud"}', '{"volume":1e999}']) {
    localStorage.setItem('nethacked-view.sound', junk);
    const e = new Ears([], 'nethacked-view.sound');
    expect(e.on === true && e.volume === 0.6, `junk was believed: ${junk}`);
  }
  again.set({ volume: 7 });
  expect(again.volume === 1, 'the volume is over 1');
  localStorage.removeItem('nethacked-view.sound');
  // The keyboard works the switch and the volume, and then walks again.
  $('menu').open = true;
  await nextFrames(app, 2);
  const facing = walker.page.facing_key();
  $('sound').focus();
  expect(press($('sound'), ' ', 'Space') && document.activeElement === $('sound'), 'the switch lost its key');
  $('volume').focus();
  expect(press($('volume'), 'ArrowRight', 'ArrowRight') && document.activeElement === $('volume'), 'the volume lost its key');
  expect(walker.page.facing_key() === facing, 'the volume turned the hero');
  press($('volume'), 'e', 'KeyE');
  expect(walker.page.facing_key() !== facing && document.activeElement !== $('volume'), 'the volume keeps the keyboard');
  $('menu').open = false;
}

// Keys on other layouts, the number pad, a held key, a door, a steed.
async function controls(app) {
  const { walker } = app;
  await walker.load('fixtures/lit_room');
  const at = () => walker.scene.hero.at.join();
  const near = (dx, dy, from) => [from[0] + dx, from[1] + dy].join();
  const moves = (key, code, dx, dy) => {
    const from = walker.scene.hero.at;
    press(window, key, code);
    expect(at() === near(dx, dy, from), `${key} (${code}) went from ${from} to ${at()}`);
  };
  walker.page.set_facing(2); // north
  moves('р', 'KeyH', -1, 0); // a Ukrainian h
  moves('д', 'KeyL', 1, 0);
  moves('8', 'Numpad8', 0, -1);
  moves('ArrowDown', 'Numpad2', 0, 1); // NumLock off
  moves('7', 'Numpad7', -1, -1);
  moves('3', 'Numpad3', 1, 1);
  press(window, 'ш', 'KeyI');
  expect(walker.page.inventory_open(), 'a Ukrainian i did not open the inventory');
  press(window, 'ш', 'KeyI', true);
  expect(walker.page.inventory_open(), 'a held i closed it again');
  press(window, 'Escape', 'Escape');
  expect(!walker.page.inventory_open(), 'Escape did not close it');

  // A held turn key: a repeat inside the turn's time does nothing, one after it turns.
  const facing = () => walker.page.facing_key();
  press(window, 'e', 'KeyE');
  for (let i = 0; i < 5; i++) press(window, 'e', 'KeyE', true);
  expect(facing() === 'u', `a held E spun to ${facing()}`);
  await new Promise((resolve) => setTimeout(resolve, REPEAT_MS + 20));
  press(window, 'e', 'KeyE', true);
  expect(facing() === 'l', 'a held E stopped turning');

  // Keys that mean nothing are the browser's, and cut no effect short.
  expect(press(window, 'F5', 'F5') && press(window, 'Shift', 'ShiftLeft'), 'the page ate a key');

  // The rider takes the steed along; nobody passes a door aslant.
  const [x, y] = walker.scene.hero.at;
  const { scene } = walker;
  const steed = { at: [x, y], sense: 'seen', look: { key: 'mon:pony', ch: 'u', color: 3 }, ridden: true };
  walker.scene = { ...scene, seq: scene.seq + 1, hero: { ...scene.hero, riding: true }, creatures: [steed] };
  walker.page.take(JSON.stringify(walker.scene));
  moves('h', 'KeyH', -1, 0);
  expect(walker.scene.creatures[0].at.join() === at(), 'the steed stayed behind');
  const i = (y - 1) * walker.scene.level.width + x;
  walker.scene.cells = walker.scene.cells.map((c, n) => (n === i
    ? { terrain: { kind: 'door', open: true, wall: 'east_west' }, seen: true } : c));
  const before = at();
  press(window, 'u', 'KeyU');
  expect(at() === before, 'the walker went through a door aslant');
}

// The picture fills the window, its pixels square, and a new size turns nobody round.
async function sizes(app) {
  for (const [w, h] of [[1920, 1080], [3024, 1964], [1000, 800], [390, 844], [3440, 1440], [200, 90], [5120, 2880], [3, 2]]) {
    for (const lines of [200, 400, 800, 1200]) {
      const s = fit(w, h, lines), what = `${w}x${h} at ${lines}: ${JSON.stringify(s)}`;
      expect(s.w >= 1 && s.h >= 1 && s.w * s.scale <= w && s.h * s.scale <= h, `${what} does not fit`);
      const shape = w / h, full = shape >= 1.6 && shape <= 2.4;
      if (full) expect(w - s.w * s.scale < s.scale && h - s.h * s.scale < s.scale, `${what} leaves a gap`);
    }
  }
  const { walker, presenter } = app;
  walker.page.set_facing(4);
  for (const lines of ['200', '400', '800']) {
    setLines(app, lines);
    await nextFrames(app, 2);
    const box = presenter.canvas.getBoundingClientRect(), stage = $('stage').getBoundingClientRect();
    const { width, height } = presenter.canvas, dpr = window.devicePixelRatio;
    expect(Math.abs(box.width / box.height - walker.page.width() / walker.page.height()) < 0.01, `${lines}: stretched`);
    expect(Math.abs(width / dpr - box.width) < 1 && Math.abs(height / dpr - box.height) < 1, `${lines}: rescaled by the browser`);
    const left = Math.min(stage.width - box.width, stage.height - box.height);
    expect(left >= 0 && left <= app.sizer.scale, `${lines}: ${left} px of the window are left`);
    expect(walker.page.facing_key() === 'l', `${lines}: the size turned the hero`);
    expect(litShare(app) > 0.1, `${lines}: a black frame`);
  }
  expect(document.documentElement.scrollHeight <= window.innerHeight, 'the page scrolls');
}

// The self-test runs the page as a user gets it: the same init, fetches, frame
// loop and key handler; its keys are KeyboardEvents, its verdict is read back
// from the canvas.
export async function selftest(app, page) {
  const { frameUs, errors } = page;
  const { walker, picker, art } = app;
  const c = { last: null };
  const us = [10, 26.7, 20, 5, 400].map((t) => frameUs(c, t));
  expect(us.join() === '0,16700,0,0,100000', `frame times ${us}`);
  await nextFrames(app, 1);
  expect(walker.page.busy(), 'the first fixture\'s ray died in the first frame');
  await nextFrames(app, 4);
  expect(litShare(app) > 0.1, 'the first frame is black');

  // What people use; the 2d fallback is for a browser without it.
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

  await controls(app);
  await sizes(app);

  // The picker, and keys after it (the select must not keep them).
  setLines(app, '400');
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
  await Promise.all(['shop', 'temple', 'hands'].map((n) => walker.load(`fixtures/${n}`)));
  expect(walker.scene.hero.face, 'the last pick did not win');

  // The colours of a hallucinating hero turn on the screen, not only in the engine.
  const red = (rgba) => rgba.reduce((a, b, i) => (i % 4 ? a : a + b), 0);
  walker.scene.hero.hallucinating = true;
  walker.scene.seq += 1;
  walker.page.take(JSON.stringify(walker.scene));
  await nextFrames(app, 2);
  walker.page.tick(1300);
  await nextFrames(app, 2);
  // Crisp: each of the engine's pixels is a whole square on the screen.
  expect(red(app.presenter.pixels()) === app.sizer.scale ** 2 * red(walker.page.rgba()),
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
  setLines(app, '200');
  app.fxSelect.value = 'crt';
  app.fxSelect.onchange();
  await nextFrames(app, 2);
  expect(litShare(app) > 0.1, 'the 200 lines crt frame is black');
  app.fxSelect.value = 'crisp';
  app.fxSelect.onchange();
  expect(walker.hud === 'overlay' && $('status').textContent !== '', 'a new resolution lost the overlay');
  app.hudSelect.value = 'bar';
  app.hudSelect.onchange();
  setLines(app, 'auto');
  await nextFrames(app, 2);
  expect(sceneKeys({ creatures: [{ look: { key: 'mon:jackal' } }] }).has('mon:jackal#blow'), 'the picture of a blow is not asked for');
  await embedded();
  await sounds(app);
  const lines = [`PRESENT ${app.presenter.backend}`];
  for (const n of ['fixtures/lit_room', 'fixtures/shop']) {
    for (const [w, h] of [[320, 200], [640, 400], [1280, 800], [1920, 1200]]) {
      lines.push(`BENCH ${n} ${w}x${h} ${(await bench(page, art, n, w, h)).toFixed(2)} ms/frame`);
    }
  }
  $('bench').textContent = lines.join('\n');
}

