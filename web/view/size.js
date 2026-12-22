// The size of the picture in a window: as large as fits, of the window's own shape, every
// pixel of the engine a square of whole device pixels. So nothing is stretched, and what is
// left over is less than one such square.

// The shapes the HUD is drawn for. A narrower window (a phone held upright) gets black above
// and below, a wider one at the sides.
const NARROWEST = 8 / 5, WIDEST = 12 / 5;

// `devW` x `devH`: the window in device pixels; `lines`: the least height wanted.
export function fit(devW, devH, lines) {
  const h = Math.max(1, Math.min(devH, Math.floor(devW / NARROWEST)));
  const w = Math.max(1, Math.min(devW, Math.floor(h * WIDEST)));
  const scale = Math.max(1, Math.floor(h / lines));
  return { w: Math.max(1, Math.floor(w / scale)), h: Math.max(1, Math.floor(h / scale)), scale };
}

// Keeps the picture the size of its stage, at the height `lines` asks for. On 'auto' it
// starts at 800 lines and goes down while the frames cost too much.
const AUTO = [800, 600, 400], SLOW_MS = 12, SAMPLE = 40;

export class Sizer {
  // `done(size, unit)` hears each size and one HUD unit in CSS pixels.
  constructor(page, presenter, stage, done = () => {}) {
    Object.assign(this, { page, presenter, stage, done, lines: 'auto', level: 0, cost: 0, frames: 0 });
    new ResizeObserver(() => this.apply()).observe(stage);
    // A move to a screen of another density changes no CSS size.
    window.addEventListener('resize', () => this.apply());
  }

  // A number of lines, or 'auto', which starts anew.
  choose(lines) { this.lines = lines; this.level = 0; this.apply(); }

  apply() {
    const auto = this.lines === 'auto';
    const dpr = window.devicePixelRatio || 1, box = this.stage.getBoundingClientRect();
    if (!box.width || !box.height) return; // hidden
    const s = fit(Math.floor(box.width * dpr), Math.floor(box.height * dpr), auto ? AUTO[this.level] : Number(this.lines));
    const { page } = this;
    if (page.width() !== s.w || page.height() !== s.h) page.resize(s.w, s.h);
    this.presenter.setScale(s.scale);
    this.scale = s.scale;
    this.presenter.canvas.style.width = `${s.w * s.scale / dpr}px`;
    this.presenter.canvas.style.height = `${s.h * s.scale / dpr}px`;
    this.done(s, Math.max(1, Math.floor(s.h / 200)) * s.scale / dpr);
    this.cost = this.frames = 0;
  }

  // Told what each frame cost.
  spent(ms) {
    this.cost += ms;
    this.frames += 1;
    if (this.frames < SAMPLE) return;
    const slow = this.cost / this.frames > SLOW_MS;
    this.cost = this.frames = 0;
    if (slow && this.lines === 'auto' && this.level < AUTO.length - 1) {
      this.level += 1;
      this.apply();
    }
  }
}

// Time reaches the wasm as whole milliseconds, never negative (a `u32` there wraps):
// the first frame only sets the clock, a frame's start can be earlier than the
// last timestamp, and the fraction of a millisecond a frame leaves is carried.
export function frameMs(clock, now) {
  let ms = 0;
  if (clock.last !== null) {
    clock.carry += Math.min(100, Math.max(0, now - clock.last));
    ms = Math.floor(clock.carry);
    clock.carry -= ms;
  }
  clock.last = now;
  return ms;
}
