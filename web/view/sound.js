// Plays what the engine says the hero hears (`ViewPage.sounds`): the files of assets/sounds, made
// by tools/sounds. A browser gives no sound before the first key or click, so the files are
// fetched then. Without them, or without WebAudio, all is silent and nothing fails.
const VARIANTS = 3, VOICES = 8, DEFAULT = { on: true, volume: 0.6 };
const file = (key, n) => new URL(`assets/sounds/${key}-${n}.wav`, import.meta.url).href;

function recall(place) {
  try {
    return JSON.parse(localStorage.getItem(place)) ?? {};
  } catch { return {}; }
}

export class Ears {
  // `place`: where in localStorage the switch and the volume are kept; without it, nowhere.
  constructor(keys, place = null) {
    Object.assign(this, { keys, place, ...DEFAULT, files: new Map(), loaded: 0, played: 0, voices: 0, ctx: null, armed: false, loading: null });
    if (place) this.take(recall(place));
  }

  take({ on, volume }) {
    if (typeof on === 'boolean') this.on = on;
    if (Number.isFinite(volume)) this.volume = Math.min(1, Math.max(0, volume));
  }

  // `{ on, volume }`, either or both.
  set(choice) {
    this.take(choice);
    if (this.place) {
      try {
        localStorage.setItem(this.place, JSON.stringify({ on: this.on, volume: this.volume }));
      } catch { /* a private window: kept for this visit only */ }
    }
    if (this.armed) this.arm();
  }

  // Arms at the first key or click anywhere on the page.
  listen() {
    if (navigator.userActivation?.hasBeenActive) this.arm();
    // A finger's `pointerdown` is no leave to play: its `pointerup` and `click` are.
    for (const what of ['keydown', 'pointerdown', 'pointerup', 'click']) {
      window.addEventListener(what, () => this.arm(), { capture: true });
    }
  }

  // The user did something, so the browser lets sound start. Files come once, and only when
  // the sound is on.
  arm() {
    this.armed = true;
    if (!this.on) return this.loading;
    try {
      this.ctx ??= new AudioContext();
    } catch { return null; }
    // A phone stops the sound when a call comes in; the next touch starts it again.
    if (this.ctx.state !== 'running') this.ctx.resume().catch(() => {});
    this.loading ??= Promise.all(this.keys.flatMap((key) => Array.from({ length: VARIANTS }, (_, i) => this.load(key, i + 1))));
    return this.loading;
  }

  async load(key, n) {
    try {
      const r = await fetch(file(key, n));
      if (!r.ok) return;
      const sound = await this.ctx.decodeAudioData(await r.arrayBuffer());
      this.files.set(key, [...(this.files.get(key) ?? []), sound]);
      this.loaded += 1;
    } catch { /* not there: silent */ }
  }

  running() { return this.ctx?.state === 'running'; }

  // Plays the sounds of one frame: `[{ key, gain, pan }]`.
  hear(list) {
    if (!this.on || !this.running()) return;
    for (const { key, gain, pan } of list) {
      const variants = this.files.get(key);
      if (variants && this.voices < VOICES) this.play(variants, gain, pan);
    }
  }

  play(variants, gain, pan) {
    const { ctx } = this;
    const source = new AudioBufferSourceNode(ctx, {
      buffer: variants[Math.floor(Math.random() * variants.length)],
      playbackRate: 0.95 + Math.random() * 0.1,
    });
    source.connect(new GainNode(ctx, { gain: gain * this.volume }))
      .connect(new StereoPannerNode(ctx, { pan }))
      .connect(ctx.destination);
    source.onended = () => { this.voices -= 1; };
    source.start();
    this.voices += 1;
    this.played += 1;
  }
}
