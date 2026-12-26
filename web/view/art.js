// The art: which pictures a scene needs, fetched once and handed to the engine.

// The files lie beside this module, wherever the page that uses it is.
const here = (path) => new URL(path, import.meta.url).href;

async function decodeRgba(url, cache) {
  if (cache.has(url)) return cache.get(url);
  const resp = await fetch(here(url));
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

// The look keys whose pictures a scene needs.
export function sceneKeys(scene) {
  const keys = new Set();
  const addLook = (look) => {
    if (!look) return;
    if (look.female) keys.add(`${look.key}#f`);
    keys.add(look.key);
    // A creature that strikes has a picture of the blow, if one is drawn.
    if (look.key.startsWith('mon:')) keys.add(`${look.key}#blow`);
    if (look.key.startsWith('statue:')) {
      const m = `mon:${look.key.slice(7)}`;
      if (look.female) keys.add(`${m}#f`);
      keys.add(m);
    }
    // A race with no portrait shows the human's of the role (engine `art_for`).
    if (look.key.startsWith('hero:')) {
      const m = look.key.replace(/:[^:]*$/, ':human');
      if (look.female) keys.add(`${m}#f`);
      keys.add(m);
    }
  };
  for (const c of scene.creatures || []) addLook(c.look);
  for (const cell of scene.cells || []) if (cell.objects) addLook(cell.objects.top);
  if (scene.hero) {
    addLook(scene.hero.engulfed);
    addLook(scene.hero.face);
    const { main, off, gloves } = scene.hero.hands || {};
    for (const look of [main, off, gloves]) addLook(look);
  }
  for (const item of (scene.hud && scene.hud.inventory) || []) addLook(item.look);
  return keys;
}

// The look keys of a hall of heroes.
export function hallKeys({ heroes }) {
  const creatures = heroes.map((h) => ({ look: h.pet }));
  const keys = sceneKeys({ creatures });
  for (const h of heroes) for (const k of sceneKeys({ hero: { face: h.face, hands: h } })) keys.add(k);
  return keys;
}

export class ArtStore {
  constructor() { this.looks = ''; this.manifest = ''; this.files = {}; this.rgba = new Map(); }

  async init() {
    const [looksResp, manResp] = await Promise.all([
      fetch(here('glyphs/looks.toml')),
      fetch(here('assets/manifest.toml')),
    ]);
    if (!looksResp.ok) throw new Error(`looks.toml: ${looksResp.status}`);
    if (!manResp.ok) throw new Error(`manifest.toml: ${manResp.status}`);
    this.looks = await looksResp.text();
    this.manifest = await manResp.text();
  }

  async attach(page) {
    page.load_looks(this.looks);
    this.files = JSON.parse(page.load_manifest(this.manifest));
    const texKeys = Object.keys(this.files).filter((k) => k.startsWith('tex:'));
    await this.uploadKeys(page, texKeys, new Set());
  }

  // One picture. Without it the engine draws the look's symbol, so a picture that
  // does not come is a warning, not the end of the page.
  async upload(page, k) {
    try {
      const img = await decodeRgba(this.files[k], this.rgba);
      page.add_art(k, img.width, img.height, img.data);
      return true;
    } catch (e) {
      console.warn(`no picture for ${k}: ${e}`);
      return false;
    }
  }

  async uploadKeys(page, keys, uploaded) {
    const todo = [];
    for (const k of keys) {
      if (uploaded.has(k) || !(k in this.files)) continue;
      todo.push(k);
    }
    await Promise.all(todo.map(async (k) => {
      if (await this.upload(page, k)) uploaded.add(k);
    }));
  }
}
