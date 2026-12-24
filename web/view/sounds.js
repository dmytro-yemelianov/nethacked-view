// The sound gallery: hear every sound of assets/sounds.toml, change it, export the file.
// tools/sounds, as wasm, bakes a changed sound here just as it later bakes the file.
import init, { bake, edit, fault, fields, near, read_fx, recipes } from './pkg-sounds/nethacked_view_sounds.js';

const VARIANTS = [1, 2, 3], RATE = 22050, WAVES = ['sine', 'sawtooth', 'square', 'triangle'];
const GROUPS = {
  All: () => true,
  Beams: (key) => key.startsWith('beam_'),
  Blasts: (key) => key.startsWith('blast_'),
  Blows: (key) => ['hit', 'kill', 'hurt', 'kick', 'swing'].includes(key),
  Others: (key) => !['Beams', 'Blasts', 'Blows'].some((g) => GROUPS[g](key)),
};
const PFXR = 'https://achtaitaipai.github.io/pfxr/?fx=';
export const selftest = new URLSearchParams(location.search).has('selftest');
// The self-test must not touch what a person has changed.
const PLACE = selftest ? 'nethacked-sounds-selftest' : 'nethacked-sounds';
const $ = (id) => document.getElementById(id);

function make(tag, props = {}, ...children) {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...children);
  return el;
}

const button = (text, onclick, props = {}) => make('button', { type: 'button', textContent: text, onclick, ...props });

function readDrafts() {
  try {
    return JSON.parse(localStorage.getItem(PLACE)) ?? {};
  } catch { return {}; }
}

function keepDrafts() {
  const drafts = Object.fromEntries(cards.filter((c) => c.changed()).map((c) => [c.key, c.now]));
  try {
    localStorage.setItem(PLACE, JSON.stringify(drafts));
  } catch { /* a private window: kept until the page closes */ }
}

// The samples of a WAV that tools/sounds wrote: 44 bytes of header, then 16 bits each.
function samplesOf(wav) {
  const view = new DataView(wav.buffer, wav.byteOffset, wav.byteLength);
  return Float32Array.from({ length: Math.max(0, (wav.byteLength - 44) >> 1) }, (_, i) => view.getInt16(44 + 2 * i, true) / 32768);
}

const player = { ctx: null, source: null, played: 0 };
function play(wav) {
  const samples = samplesOf(wav);
  player.source?.stop();
  player.source = null;
  if (!samples.length) return;
  const ctx = (player.ctx ??= new AudioContext());
  if (ctx.state !== 'running') ctx.resume().catch(() => {});
  const buffer = new AudioBuffer({ length: samples.length, sampleRate: RATE });
  buffer.copyToChannel(samples, 0);
  player.source = new AudioBufferSourceNode(ctx, { buffer });
  player.source.connect(new GainNode(ctx, { gain: Number($('volume').value) })).connect(ctx.destination);
  player.source.start();
  player.played += 1;
}

function draw(canvas, samples) {
  const { width: w, height: h } = canvas, cx = canvas.getContext('2d');
  cx.clearRect(0, 0, w, h);
  cx.fillStyle = '#8cf';
  const per = samples.length / w;
  for (let x = 0; per > 0 && x < w; x++) {
    let low = 0, high = 0;
    for (let i = Math.floor(x * per); i < (x + 1) * per && i < samples.length; i++) {
      low = Math.min(low, samples[i]);
      high = Math.max(high, samples[i]);
    }
    cx.fillRect(x, (1 - high) * h / 2, 1, Math.max(1, (high - low) * h / 2));
  }
}

export class Card {
  constructor(recipe, shipped, draft) {
    this.key = recipe.key;
    this.shipped = shipped; // the files the game plays
    this.was = { fx: recipe.fx, peak: recipe.peak };
    this.now = { ...this.was };
    this.past = [];
    this.inputs = [];
    this.build();
    if (draft) this.restore(draft);
    this.show();
  }

  // A draft may come from an older page, or be damaged.
  restore({ fx, peak }) {
    try {
      this.now = { fx: read_fx(String(fx)), peak: peak > 0 && peak <= 1 ? peak : this.was.peak };
    } catch { /* not a sound: the recipe stays */ }
  }

  changed() { return this.now.fx !== this.was.fx || this.now.peak !== this.was.peak; }

  wav(n) { return this.changed() ? bake(this.key, this.now.fx, this.now.peak, n) : this.shipped[n - 1]; }

  // Another sound: kept, shown, and heard as the game's first variant.
  change(next, heard = true) {
    if (next.fx === this.now.fx && next.peak === this.now.peak) return;
    this.past.push(this.now);
    this.now = next;
    this.settle(heard);
  }

  settle(heard = true) {
    this.show();
    keepDrafts();
    count();
    if (heard) play(this.wav(1));
  }

  undo() {
    this.now = this.past.pop() ?? this.now;
    this.settle();
  }

  build() {
    this.canvas = make('canvas', { width: 380, height: 64 });
    this.length = make('span');
    this.fault = make('div', { className: 'fault' });
    this.wasButton = button('▶ was', () => play(this.shipped[0]), { title: 'The sound in the game now' });
    this.editButton = button('Edit', () => this.open());
    this.el = make('article', { className: 'card' },
      make('div', { className: 'head' }, make('strong', { textContent: this.key }), this.length),
      this.canvas, this.fault,
      make('div', { className: 'row' }, ...VARIANTS.map((n) => button(`▶ ${n}`, () => play(this.wav(n)), { ariaLabel: `Play ${this.key}, variant ${n}` })),
        this.wasButton, this.editButton));
  }

  open() {
    if (!this.editor) this.buildEditor();
    else this.editor.hidden = !this.editor.hidden;
    this.editButton.classList.toggle('active', !this.editor.hidden);
    this.show();
  }

  buildEditor() {
    const set = (i) => (value) => ({ ...this.now, fx: this.now.fx.split(',').with(i, String(value)).join(',') });
    const rows = JSON.parse(fields()).map(([name, min, max, step], i) => (
      name === 'waveForm' ? this.wave(set(i)) : this.slider(name, min, max, step, set(i), () => this.now.fx.split(',')[i])));
    rows.push(this.slider('peak', 0.05, 1, 0.05, (value) => ({ ...this.now, peak: value }), () => this.now.peak));
    this.paste = make('input', { className: 'paste', type: 'text', placeholder: 'Paste a pfxr link', ariaLabel: `A pfxr link for ${this.key}` });
    this.paste.onchange = () => this.take(this.paste.value);
    this.wrong = make('div', { className: 'fault' });
    this.undoButton = button('Undo', () => this.undo());
    this.resetButton = button('Reset', () => this.change({ ...this.was }));
    this.link = make('a', { target: '_blank', rel: 'noopener', textContent: 'Open in pfxr' });
    this.editor = make('div', { className: 'editor' },
      make('div', { className: 'row' }, button('Mutate', () => this.mutate()), this.undoButton, this.resetButton, this.link),
      this.paste, this.wrong, ...rows);
    this.el.append(this.editor);
  }

  wave(next) {
    const select = make('select', { ariaLabel: 'waveForm' }, ...WAVES.map((w, i) => make('option', { value: i, textContent: w })));
    select.onchange = () => this.change(next(select.value));
    this.inputs.push(() => { select.value = this.now.fx.split(',')[0]; });
    return make('label', { className: 'field' }, 'waveForm', select);
  }

  slider(name, min, max, step, next, value) {
    const range = make('input', { type: 'range', min, max, step, ariaLabel: name });
    const number = make('input', { type: 'number', min, max, step: 'any', ariaLabel: `${name}, number` });
    range.oninput = () => { number.value = range.value; };
    range.onchange = () => this.change(next(Number(range.value)));
    number.onchange = () => {
      const v = number.valueAsNumber;
      if (Number.isFinite(v)) this.change(next(Math.min(max, Math.max(min, v))));
      this.show(); // what was not a number, or out of range, goes back
    };
    this.inputs.push(() => { range.value = value(); number.value = value(); });
    return make('div', { className: 'field' }, make('span', { textContent: name }), range, number);
  }

  mutate() { this.change({ ...this.now, fx: near(this.now.fx, Math.floor(Math.random() * 2 ** 32)) }); }

  take(text) {
    this.wrong.textContent = '';
    if (!text.trim()) return;
    try {
      this.change({ ...this.now, fx: read_fx(text) });
      this.paste.value = '';
    } catch (e) {
      this.wrong.textContent = `Not a pfxr sound: ${e}`;
    }
  }

  show() {
    const wavs = VARIANTS.map((n) => this.wav(n)), first = samplesOf(wavs[0]);
    draw(this.canvas, first);
    this.length.textContent = `${(first.length / RATE).toFixed(2)} s`;
    const why = wavs.map((w) => fault(this.key, w)).find(Boolean);
    this.fault.textContent = why ? `The game cannot take it: ${why}` : '';
    this.el.classList.toggle('changed', this.changed());
    this.wasButton.hidden = !this.changed();
    if (!this.editor) return;
    for (const put of this.inputs) put();
    this.undoButton.disabled = this.past.length === 0;
    this.resetButton.disabled = !this.changed();
    this.link.href = PFXR + this.now.fx;
  }
}

export const cards = [];
let source = '';

export const exported = () => cards.filter((c) => c.changed()).reduce((text, c) => edit(text, c.key, c.now.fx, c.now.peak), source);

function count() {
  const changed = cards.filter((c) => c.changed());
  const bad = changed.filter((c) => c.fault.textContent).map((c) => c.key);
  $('count').textContent = bad.length ? `Mend first: ${bad.join(', ')}` : `Changed: ${changed.length}`;
  $('count').className = bad.length ? 'fault' : '';
  $('export').disabled = changed.length === 0 || bad.length > 0;
}

function download() {
  const href = URL.createObjectURL(new Blob([exported()], { type: 'application/toml' }));
  make('a', { href, download: 'sounds.toml' }).click();
  setTimeout(() => URL.revokeObjectURL(href), 10000);
}

function pick(group) {
  for (const b of $('groups').children) b.classList.toggle('active', b.textContent === group);
  for (const c of cards) c.el.hidden = !GROUPS[group](c.key);
}

async function get(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url}: ${r.status}`);
  return r;
}

export const played = () => player.played;
export { readDrafts };

const fail = (why) => { $('result').textContent = `VIEW-FAIL: ${why}`; };
window.addEventListener('error', (e) => fail(e.message));
window.addEventListener('unhandledrejection', (e) => fail(String(e.reason)));

async function run() {
  await init();
  source = await (await get('assets/sounds.toml')).text();
  const drafts = selftest ? {} : readDrafts();
  const made = await Promise.all(JSON.parse(recipes(source)).map(async (r) => {
    const files = VARIANTS.map(async (n) => new Uint8Array(await (await get(`assets/sounds/${r.key}-${n}.wav`)).arrayBuffer()));
    return new Card(r, await Promise.all(files), drafts[r.key]);
  }));
  cards.push(...made);
  $('cards').append(...cards.map((c) => c.el));
  $('groups').append(...Object.keys(GROUPS).map((g) => button(g, () => pick(g))));
  $('export').onclick = download;
  pick('All');
  count();
  if (selftest) {
    const { check } = await import('./sounds-selftest.js');
    $('bench').textContent = await check();
    $('result').textContent = 'VIEW-OK';
  } else {
    $('result').textContent = `SOUNDS-READY (${cards.length})`;
  }
}

run().catch((e) => fail(String(e)));
