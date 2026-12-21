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
