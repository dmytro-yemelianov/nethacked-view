// The size of the picture in a window: as large as fits, of the window's own shape, every
// pixel of the engine a square of whole device pixels. So nothing is stretched, and what is
// left over is less than one such square.

// The shapes the HUD is drawn for. A narrower window (a phone held upright) gets black above
// and below, a wider one at the sides.
const NARROWEST = 8 / 5, WIDEST = 12 / 5, UPRIGHT = 2 / 3;

// `devW` x `devH`: the window in device pixels; `lines`: the least height wanted.
export function fit(devW, devH, lines, narrowest = NARROWEST) {
  const h = Math.max(1, Math.min(devH, Math.floor(devW / narrowest)));
  const w = Math.max(1, Math.min(devW, Math.floor(h * WIDEST)));
  const scale = Math.max(1, Math.floor(h / lines));
  return { w: Math.max(1, Math.floor(w / scale)), h: Math.max(1, Math.floor(h / scale)), scale };
}

// Keeps the picture the size of its stage, at the height `lines` asks for. On 'auto' it
// starts at 800 lines, goes down while a frame costs too much of the screen's own time for
// one (8.3 ms at 120 Hz), and up again when there is room.
const AUTO = [800, 600, 400], SAMPLE = 40, SLOW = 0.7, ROOM = 0.6, TRIES = 3;

export class Sizer {
  // `done(size, unit)` hears each size and one HUD unit in CSS pixels.
  constructor(page, presenter, stage, done = () => {}) {
    Object.assign(this, { page, presenter, stage, done, lines: 'auto', level: 0, costs: [], gaps: [], last: null, ups: 0, narrowest: NARROWEST });
    new ResizeObserver(() => this.apply()).observe(stage);
    // A move to a screen of another density changes no CSS size.
    window.addEventListener('resize', () => this.apply());
  }

  // The hall of heroes has a shape for an upright phone; the game's HUD has none.
  upright(on) {
    const narrowest = on ? UPRIGHT : NARROWEST;
    if (narrowest === this.narrowest) return;
    this.narrowest = narrowest;
    this.apply();
  }

  // A number of lines, or 'auto', which starts anew.
  choose(lines) { this.lines = lines; this.level = this.ups = 0; this.apply(); }

  sizeAt(lines) {
    const dpr = window.devicePixelRatio || 1, box = this.stage.getBoundingClientRect();
    return box.width && box.height ? fit(Math.floor(box.width * dpr), Math.floor(box.height * dpr), lines, this.narrowest) : null;
  }

  apply() {
    const dpr = window.devicePixelRatio || 1;
    const s = this.sizeAt(this.lines === 'auto' ? AUTO[this.level] : Number(this.lines));
    if (!s) return; // hidden
    const { page } = this;
    if (page.width() !== s.w || page.height() !== s.h) page.resize(s.w, s.h);
    this.presenter.setScale(s.scale);
    this.scale = s.scale;
    this.presenter.canvas.style.width = `${s.w * s.scale / dpr}px`;
    this.presenter.canvas.style.height = `${s.h * s.scale / dpr}px`;
    this.done(s, Math.max(1, Math.floor(s.h / 200)) * s.scale / dpr);
    this.costs = [];
    this.gaps = [];
    this.last = null;
  }

  // Told when each frame began and what it cost.
  spent(now, ms) {
    if (this.last !== null) this.gaps.push(now - this.last);
    this.last = now;
    this.costs.push(ms);
    if (this.costs.length < SAMPLE) return;
    // Nearly the worst frame: a turn with one slow frame in ten is not smooth. The screen's
    // time is the shortest common gap, as a missed frame makes a long one.
    const at = (a, p) => a.sort((x, y) => x - y)[Math.floor((a.length - 1) * p)];
    const cost = at(this.costs, 0.9), time = Math.min(17, Math.max(4, at(this.gaps, 0.1)));
    this.costs = [];
    this.gaps = [];
    if (this.lines === 'auto') this.settle(cost, time);
  }

  settle(cost, time) {
    if (cost > SLOW * time && this.level < AUTO.length - 1) {
      this.level += 1;
      this.apply();
    } else if (this.level > 0 && this.ups < TRIES) {
      // What a frame costs goes by its pixels.
      const a = this.sizeAt(AUTO[this.level]), b = this.sizeAt(AUTO[this.level - 1]);
      if (!a || cost * (b.w * b.h) / (a.w * a.h) > SLOW * ROOM * time) return;
      this.level -= 1;
      this.ups += 1; // a machine at the edge must not go to and fro for ever
      this.apply();
    }
  }
}

// Draws a page's frames: all of them while something moves, and few while all is still but the
// torches and the water.
const STILL_MS = 33;
// After a pause this long (a hidden tab) the sounds of what was missed are dropped.
const PAUSE_MS = 1000;

export class Frames {
  // `ears` (sound.js) hear what each frame brings.
  constructor(page, presenter, sizer, ears) {
    Object.assign(this, { page, presenter, sizer, ears, clock: { last: null }, drawn: -Infinity, fresh: true });
  }

  // The scene, the size or the HUD changed: the next frame is drawn.
  touch() { this.fresh = true; }

  // Returns whether it drew.
  frame(now, hud) {
    const { page } = this;
    const moving = page.busy();
    if (this.clock.last === null || now - this.clock.last > PAUSE_MS) page.sounds();
    page.tick_us(frameUs(this.clock, now));
    this.ears.hear(JSON.parse(page.sounds()));
    const size = `${page.width()}x${page.height()}`;
    if (!moving && !this.fresh && size === this.size && now - this.drawn < STILL_MS) return false;
    const t0 = performance.now();
    this.presenter.present(page, hud);
    if (moving) this.sizer.spent(now, performance.now() - t0);
    else this.sizer.last = null;
    Object.assign(this, { drawn: now, fresh: false, size });
    return true;
  }
}

// Time reaches the wasm as whole microseconds, never negative (a `u32` there wraps): the
// first frame only sets the clock, and a frame's start can be earlier than the last one's.
export function frameUs(clock, now) {
  const us = clock.last === null ? 0 : Math.round(Math.min(100, Math.max(0, now - clock.last)) * 1000);
  clock.last = now;
  return us;
}
