// Art gallery: compares generated art, C's 16x16 tiles (each at x4 pixelated),
// and a small in-scene render from the wasm engine. Tab 2 lists all C tiles.
import init, { ViewPage, toml_to_json } from './pkg/nethacked_view_web.js';

const SW = 240, SH = 150;
const $ = (id) => document.getElementById(id);

async function decodeRgba(url, cache) {
  if (cache.has(url)) return cache.get(url);
  const resp = await fetch(url);
  if (!resp.ok) throw new Error(`art ${url}: ${resp.status}`);
  const bitmap = await createImageBitmap(await resp.blob());
  const cv = document.createElement('canvas');
  cv.width = bitmap.width;
  cv.height = bitmap.height;
  const cx = cv.getContext('2d');
  cx.drawImage(bitmap, 0, 0);
  const img = cx.getImageData(0, 0, bitmap.width, bitmap.height);
  if (bitmap.close) bitmap.close();
  const entry = { width: img.width, height: img.height, data: new Uint8Array(img.data.buffer) };
  cache.set(url, entry);
  return entry;
}

function tileKeyFor(key) {
  if (key === 'tex:wall:main') return 'terrain:wall:main:vwall';
  if (key === 'tex:floor:main') return 'terrain:floor';
  if (key.startsWith('tex:wall:')) return `terrain:wall:${key.slice(9)}:vwall`;
  if (key.startsWith('tex:')) return `terrain:${key.slice(4)}`;
  return key;
}

function sceneForKey(key) {
  const cells = [];
  const W = 5, H = 5;
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const wall = x === 0 || y === 0 || x === W - 1 || y === H - 1;
      cells.push({ terrain: { kind: wall ? 'wall' : 'floor' }, seen: true, lit: true });
    }
  }
  const sc = {
    contract: 1, seq: 1, turn: 1,
    level: { key: 1, width: W, height: H, theme: 'main' },
    cells, hero: { at: [2, 3] }, creatures: [], effects: [], hud: {},
  };
  const female = key.endsWith('#f');
  const base = female ? key.slice(0, -2) : key;
  if (base.startsWith('mon:')) {
    const look = { key: base, ch: '?', color: 7 };
    if (female) look.female = true;
    sc.creatures.push({ at: [2, 1], sense: 'seen', look });
  } else if (base.startsWith('obj:') || base.startsWith('statue:') || base.startsWith('body:')) {
    const look = { key: base, ch: '?', color: 7 };
    if (female) look.female = true;
    cells[2 * W + 2].objects = { top: look };
  }
  return sc;
}

function renderCardScene(page, key, file, rgbaCache) {
  const cv = document.createElement('canvas');
  cv.width = SW;
  cv.height = SH;
  cv.className = 'px scene-cv';
  const task = (async () => {
    page.reset();
    const img = await decodeRgba(file, rgbaCache);
    page.add_art(key, img.width, img.height, img.data);
    if (key === 'tex:wall:main' || key === 'tex:floor:main') {
      // Nothing else to upload; the wall or floor texture is already installed.
    }
    page.take(JSON.stringify(sceneForKey(key)));
    page.set_facing(2); // North
    page.render(false);
    const cx = cv.getContext('2d');
    cx.putImageData(new ImageData(new Uint8ClampedArray(page.rgba()), SW, SH), 0, 0);
  })();
  return { cv, task };
}

function buildTilesTab(tiles) {
  const root = $('tab-tiles');
  if (root.dataset.built === '1') return;
  const frag = document.createDocumentFragment();
  for (const [k, rel] of Object.entries(tiles)) {
    if (k === 'unmatched' || typeof rel !== 'string') continue;
    const card = document.createElement('div');
    card.className = 'tile-card';
    const img = document.createElement('img');
    img.src = `glyphs/${rel}`;
    img.alt = k;
    img.loading = 'lazy';
    img.className = 'px checker tile-img';
    const label = document.createElement('div');
    label.textContent = k;
    card.append(img, label);
    frag.append(card);
  }
  root.append(frag);
  root.dataset.built = '1';
}

function switchTab(which, tiles) {
  const gen = which === 'gen';
  $('tab-generated').classList.toggle('hidden', !gen);
  $('tab-tiles').classList.toggle('hidden', gen);
  $('btn-gen').classList.toggle('active', gen);
  $('btn-tiles').classList.toggle('active', !gen);
  if (!gen) buildTilesTab(tiles);
}

function canvasLit(cv) {
  const d = cv.getContext('2d').getImageData(0, 0, cv.width, cv.height).data;
  for (let i = 0; i < d.length; i += 4) if (d[i] | d[i + 1] | d[i + 2]) return true;
  return false;
}

function formatMetrics(row) {
  const parts = [];
  if (row.raw_size) parts.push(`raw ${row.raw_size}`);
  if (row.out_bytes !== undefined) parts.push(`${row.out_bytes} B`);
  if (row.palette_colors !== undefined) parts.push(`${row.palette_colors} pal`);
  if (row.opaque_pct !== undefined) parts.push(`fill ${Number(row.opaque_pct).toFixed(1)}%`);
  if (row.bbox) parts.push(`bbox ${row.bbox}`);
  if (row.magenta_residual !== undefined) parts.push(`magenta ${row.magenta_residual}`);
  if (row.seam_diff !== undefined) parts.push(`seam ${Number(row.seam_diff).toFixed(2)}`);
  if (row.interior_diff !== undefined) parts.push(`int ${Number(row.interior_diff).toFixed(2)}`);
  if (row.seam_ratio !== undefined) parts.push(`ratio ${Number(row.seam_ratio).toFixed(2)}`);
  return parts.join(' | ');
}

const errors = [];
const fail = (why) => { errors.push(why); $('result').textContent = `VIEW-FAIL: ${why}`; };
window.addEventListener('error', (e) => fail(e.message));
window.addEventListener('unhandledrejection', (e) => fail(String(e.reason)));

async function run() {
  await init();
  const [artText, tilesText, looksText, manText] = await Promise.all([
    fetch('assets/art.toml').then((r) => r.text()),
    fetch('glyphs/tiles.toml').then((r) => r.text()),
    fetch('glyphs/looks.toml').then((r) => r.text()),
    fetch('assets/manifest.toml').then((r) => r.text()),
  ]);
  const artRows = JSON.parse(toml_to_json(artText)).art || [];
  const tiles = JSON.parse(toml_to_json(tilesText));
  const page = new ViewPage(SW, SH);
  page.load_looks(looksText);
  const manFiles = JSON.parse(page.load_manifest(manText));
  const rgbaCache = new Map();

  // Preload generated wall/floor textures for context in scene cards.
  for (const tk of ['tex:wall:main', 'tex:floor:main']) {
    if (tk in manFiles) {
      const img = await decodeRgba(manFiles[tk], rgbaCache);
      page.add_art(tk, img.width, img.height, img.data);
    }
  }

  $('btn-gen').textContent = `Generated (${artRows.length})`;
  const tileEntries = Object.entries(tiles).filter(([k, v]) => k !== 'unmatched' && typeof v === 'string');
  $('btn-tiles').textContent = `C tiles (${tileEntries.length})`;
  $('btn-gen').onclick = () => switchTab('gen', tiles);
  $('btn-tiles').onclick = () => switchTab('tiles', tiles);

  const root = $('tab-generated');
  const wait = [];
  if (artRows.length === 0) {
    const empty = document.createElement('p');
    empty.textContent = 'No generated art yet.';
    root.append(empty);
  }
  for (const row of artRows) {
    const card = document.createElement('div');
    card.className = 'card';
    const head = document.createElement('div');
    head.className = 'card-head';
    head.innerHTML = '';
    const keySpan = document.createElement('span');
    keySpan.textContent = row.key;
    const modelSpan = document.createElement('span');
    modelSpan.className = 'model';
    modelSpan.textContent = row.model;
    head.append(keySpan, modelSpan);

    const media = document.createElement('div');
    media.className = 'media';

    const genShot = document.createElement('div');
    genShot.className = 'shot';
    const genImg = document.createElement('img');
    genImg.src = row.file;
    genImg.alt = row.key;
    genImg.className = 'px checker gen-img';
    wait.push(new Promise((res, rej) => { genImg.onload = res; genImg.onerror = () => rej(row.file); }));
    genShot.append(genImg, document.createTextNode('Generated (x4)'));

    const tileShot = document.createElement('div');
    tileShot.className = 'shot';
    const tKey = tileKeyFor(row.key);
    if (typeof tiles[tKey] === 'string') {
      const tileImg = document.createElement('img');
      tileImg.src = `glyphs/${tiles[tKey]}`;
      tileImg.alt = tKey;
      tileImg.className = 'px checker tile-img';
      tileShot.append(tileImg, document.createTextNode('C tile (x4)'));
    } else {
      tileShot.append(document.createTextNode('no C tile'));
    }

    const sceneShot = document.createElement('div');
    sceneShot.className = 'shot';
    const { cv, task } = renderCardScene(page, row.key, row.file, rgbaCache);
    // Run sequentially so the single ViewPage state is not clobbered.
    await task;
    sceneShot.append(cv, document.createTextNode('In scene'));

    media.append(genShot, tileShot, sceneShot);
    const metricsText = formatMetrics(row);
    const prompt = document.createElement('pre');
    prompt.className = 'prompt';
    prompt.textContent = row.prompt;
    if (metricsText) {
      const mDiv = document.createElement('div');
      mDiv.className = 'metrics';
      mDiv.textContent = metricsText;
      card.append(head, media, mDiv, prompt);
    } else {
      card.append(head, media, prompt);
    }
    root.append(card);
  }
  await Promise.all(wait);
  page.free();

  if (new URLSearchParams(location.search).get('selftest')) {
    const cards = root.querySelectorAll('.card');
    if (cards.length !== artRows.length) throw new Error(`cards=${cards.length} expected=${artRows.length}`);
    for (const c of cards) {
      const img = c.querySelector('img.gen-img');
      if (!img || !img.complete || img.naturalWidth === 0) throw new Error(`broken image: ${img?.src}`);
      const cv = c.querySelector('canvas.scene-cv');
      if (!cv || !canvasLit(cv)) throw new Error('blank scene canvas');
    }
    switchTab('tiles', tiles);
    const tileCards = $('tab-tiles').querySelectorAll('.tile-card').length;
    if (tileCards < 1000) throw new Error(`too few tile cards: ${tileCards}`);
    switchTab('gen', tiles);
    if (errors.length > 0) throw new Error(errors.join('; '));
    $('bench').textContent = `GALLERY ${artRows.length} generated, ${tileCards} C tiles`;
    $('result').textContent = 'VIEW-OK';
  } else {
    $('result').textContent = `GALLERY-READY (${artRows.length} generated)`;
  }
}

run().catch((e) => fail(String(e)));
