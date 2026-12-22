// What a key means to the walker.

// Steps relative to the facing, by the keys' places: W A S D on any layout, the number pad
// (with or without NumLock), and the arrows, whose sides turn.
const STEPS = {
  KeyW: 'forward', KeyS: 'back', KeyA: 'left', KeyD: 'right',
  ArrowUp: 'forward', ArrowDown: 'back',
  Numpad8: 'forward', Numpad2: 'back', Numpad4: 'left', Numpad6: 'right',
  Numpad7: 'forward_left', Numpad9: 'forward_right', Numpad1: 'back_left', Numpad3: 'back_right',
};
const TURNS = { KeyQ: -1, KeyE: 1, ArrowLeft: -1, ArrowRight: 1 };
const ROWS = { ArrowUp: -1, ArrowDown: 1, PageUp: -12, PageDown: 12, Home: -999, End: 999 };

// The Latin letter of a key, its case kept. On a layout with no Latin letters (Ukrainian,
// Greek) it is the one printed at that place: `i` comes as `ш`.
export function letterOf(e) {
  if (/^[a-z]$/i.test(e.key)) return e.key;
  if (!/^\p{L}$/u.test(e.key) || !/^Key[A-Z]$/.test(e.code)) return null;
  const c = e.code[3];
  return e.key === e.key.toLowerCase() ? c.toLowerCase() : c;
}

// The action of a key: {turn}, {step}, {compass}, {inventory}; null when it means nothing.
export function walkAction(e) {
  const code = e.code || e.key;
  if (code in TURNS) return { turn: TURNS[code] };
  if (code in STEPS) return { step: STEPS[code] };
  const c = letterOf(e)?.toLowerCase();
  if (c === 'i') return { inventory: true };
  return c && 'hjklyubn'.includes(c) ? { compass: c } : null;
}

// The action of a key while the inventory is open: {close}, {rows}, {letter}. It takes them
// all, so a key that means nothing here is {}. Case counts: C's letters run a-z, A-Z.
export function modalAction(e) {
  if (e.key === 'Escape' || e.key === 'Enter') return { close: true };
  const code = e.code || e.key;
  if (code in ROWS) return { rows: ROWS[code] };
  const letter = letterOf(e);
  return letter ? { letter } : {};
}

// A held key repeats every 30 to 90 ms, as the system is set, and a step takes the eye 180 ms:
// the walker takes a repeat no sooner than this, and the next step takes over from the last.
export const REPEAT_MS = 80;
