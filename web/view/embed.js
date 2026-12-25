// The first-person view inside another page: a game's. The page gives scenes and asks for steps
// and turns; the art, the size and the frames are this module's.
import init, { ViewPage, sound_keys } from './pkg/nethacked_view_web.js';
import { ArtStore, hallKeys, sceneKeys } from './art.js';
import { createPresenter } from './present.js';
import { Frames, Sizer } from './size.js';
import { Ears } from './sound.js';

// `text` in the engine's letters, as a canvas of one pixel to a pixel; the page gives its size
// and, by `color`, its ink; null when a letter has no glyph. For a page's own buttons, after
// `firstPerson` is there.
export function letters(text, color) {
  const box = document.createElement('canvas'), bits = ViewPage.letters(text);
  if (!bits.length) return null;
  Object.assign(box, { width: bits.length / 8, height: 8 });
  const g = box.getContext('2d');
  g.fillStyle = color;
  bits.forEach((on, i) => { if (on) g.fillRect(i % box.width, Math.floor(i / box.width), 1, 1); });
  return box;
}

// `canvas` is centred by the page in `stage`, whose size it takes.
// `done(size, unit)` hears each new size and one HUD unit in CSS pixels.
export async function firstPerson(canvas, stage, done) {
  const art = new ArtStore();
  await Promise.all([init(), art.init()]);
  const page = new ViewPage(640, 400);
  await art.attach(page);
  const presenter = createPresenter(canvas);
  const sizer = new Sizer(page, presenter, stage, done);
  const uploaded = new Set();
  const ears = new Ears(JSON.parse(sound_keys()));
  ears.listen();
  const frames = new Frames(page, presenter, sizer, ears);
  let shown = false, last = null, hud = true, heard = () => {};

  // The engine's pixel under a pointer event.
  const under = (e) => {
    const r = canvas.getBoundingClientRect();
    return [Math.floor((e.clientX - r.left) / r.width * page.width()), Math.floor((e.clientY - r.top) / r.height * page.height())];
  };

  const frame = (now) => {
    if (!shown) return;
    if (frames.frame(now, hud)) heard(page.eye());
    requestAnimationFrame(frame);
  };

  return {
    // Takes a scene as JSON text. A `seq` that does not go on is another game. It throws what
    // the contract refuses; the scene before it stays. Pictures come when they come: until
    // then the engine draws symbols.
    take(json) {
      const scene = JSON.parse(json);
      if (last && scene.seq <= last) page.reset();
      page.take(json);
      last = scene.seq;
      frames.touch();
      art.uploadKeys(page, sceneKeys(scene), uploaded);
    },
    // Frames are drawn only while it is shown.
    show(on) {
      if (on === shown) return;
      shown = on;
      if (!on) return;
      frames.clock.last = null;
      frames.touch();
      sizer.apply();
      requestAnimationFrame(frame);
    },
    // The command key (`hjklyubn`) of a step by its name relative to the facing: `forward`,
    // `back`, `left`, `right`, `forward_left` and so on.
    step: (name) => page.step(name),
    // Turns by eighths, clockwise. No game time.
    turn: (eighths) => page.turn(eighths),
    // Looks down at what lies underfoot, or up again. No game time; a step looks up by itself.
    lookDown(on) { page.look_down(on); frames.touch(); },
    // Frames a square of the scene, `[x, y]`, and looks at it; without `look` the picture stands
    // still, as it must under a pointer. null looks ahead again.
    mark(at, look = true) { page.set_mark(...(at ?? [-1, -1]), look); frames.touch(); },
    // The square under a pointer event as `[x, y]`; null for none.
    squareAt(e) { const at = page.square_at(...under(e)); return at.length ? [...at] : null; },
    skip: () => page.skip_effects(),
    // The hero dies now, for about a second: the words are not there yet, so a game takes no key.
    dying: () => page.dying(),
    // `f([x, y, angle])` hears where the eye is at each frame drawn: a game's own map goes along.
    onFrame(f) { heard = f; },
    facing: () => page.facing_key(),
    // Looks the way of a command key at once, as after a step by the compass.
    face(key) {
      const i = 'hykulnjb'.indexOf(key); // C's order: W NW N NE E SE S SW
      if (i >= 0 && page.facing_key() !== key) page.set_facing(i);
      frames.touch();
    },
    // The sound: `{ on, volume }`, either or both, the volume 0 to 1. On at 0.6 unless told; the
    // game keeps the player's choice.
    setSound: (choice) => ears.set(choice),
    setHud: (name) => { page.set_hud(name); frames.touch(); },
    // Whether the HUD has the engine's small map: a game may lay its own there.
    setMap: (on) => { page.set_map(on); frames.touch(); },
    // The game's words in the engine's pixels: the message, and the lines of a menu, a text or
    // the keys (`heads`: the numbers of the lines that are headings). A sheet covers the message.
    // `list`, for a list to pick from: `{ pick, things }`, the number of the line the player is
    // on, and for each line the inventory letter of its thing ('' for none), whose picture the
    // engine draws. A list longer than the frame scrolls to `pick`.
    words(said, sheet = [], heads = [], list = null) {
      const lines = sheet.map((l, i) => (heads.includes(i) ? `\t${l}` : l || ' ')).join('\n');
      if (list) page.set_list(said, lines, list.pick, list.things.join('\n'));
      else page.set_words(said, lines);
      frames.touch();
    },
    sheetRows: (cols) => page.sheet_rows(cols),
    // The number of the sheet's line under a pointer event; -1 for none.
    sheetLine: (e) => page.sheet_line(...under(e)),
    // The hall of heroes, where a game begins (engine `Hall`): `{ title, heroes, hints }` before
    // hero `chosen`; null closes it.
    hall(hall, chosen = 0) {
      sizer.upright(Boolean(hall));
      page.set_hall(hall ? JSON.stringify(hall) : '', chosen);
      frames.touch();
      if (hall) art.uploadKeys(page, hallKeys(hall), uploaded);
    },
    // The eye goes into the chosen picture; the time it takes, in ms.
    hallEnter: () => page.hall_enter(),
    // The number of the hero under a pointer event; -1 for none.
    hallAt: (e) => page.hall_at(...under(e)),
    // The picture alone, for a small window: no bar, compass or map.
    bare(on) { hud = !on; frames.touch(); },
    choose: (lines) => sizer.choose(lines),
    pixels: () => presenter.pixels(),
    size: () => [page.width(), page.height()],
  };
}
