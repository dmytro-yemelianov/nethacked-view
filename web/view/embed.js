// The first-person view inside another page: a game's. The page gives scenes and asks for steps
// and turns; the art, the size and the frames are this module's.
import init, { ViewPage } from './pkg/nethacked_view_web.js';
import { ArtStore, sceneKeys } from './art.js';
import { createPresenter } from './present.js';
import { frameMs, Sizer } from './size.js';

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
  const clock = { last: null, carry: 0 };
  let shown = false, last = null;

  const frame = (now) => {
    if (!shown) return;
    page.tick(frameMs(clock, now));
    const t0 = performance.now();
    presenter.present(page, true);
    sizer.spent(performance.now() - t0);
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
      art.uploadKeys(page, sceneKeys(scene), uploaded);
    },
    // Frames are drawn only while it is shown.
    show(on) {
      if (on === shown) return;
      shown = on;
      if (!on) return;
      clock.last = null;
      sizer.apply();
      requestAnimationFrame(frame);
    },
    // The command key (`hjklyubn`) of a step by its name relative to the facing: `forward`,
    // `back`, `left`, `right`, `forward_left` and so on.
    step: (name) => page.step(name),
    // Turns by eighths, clockwise. No game time.
    turn: (eighths) => page.turn(eighths),
    skip: () => page.skip_effects(),
    facing: () => page.facing_key(),
    setHud: (name) => page.set_hud(name),
    choose: (lines) => sizer.choose(lines),
    pixels: () => presenter.pixels(),
    size: () => [page.width(), page.height()],
  };
}
