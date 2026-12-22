// The self-test of sounds.html (`?selftest=1`), through the page's own controls.
import { bake, recipes } from './pkg-sounds/nethacked_view_sounds.js';
import { Card, cards, exported, played, readDrafts } from './sounds.js';

const $ = (id) => document.getElementById(id);
const must = (ok, why) => { if (!ok) throw new Error(why); };
const same = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);
const press = (card, text) => [...card.el.querySelectorAll('button')].find((b) => b.textContent === text).click();
const put = (input, value) => {
  input.value = value;
  for (const what of ['input', 'change']) input.dispatchEvent(new Event(what, { bubbles: true }));
};
const lit = (cv) => cv.getContext('2d').getImageData(0, 0, cv.width, cv.height).data.some((x) => x);

export async function check() {
  const source = await (await fetch('assets/sounds.toml')).text();
  must(cards.length === 25, `${cards.length} cards`);
  const t = performance.now();
  for (const c of cards) {
    must(lit(c.canvas), `${c.key}: no wave`);
    c.shipped.forEach((wav, i) => must(same(wav, bake(c.key, c.was.fx, c.was.peak, i + 1)), `${c.key}-${i + 1}: not as baked`));
  }
  const ms = ((performance.now() - t) / 75).toFixed(1);
  must(exported() === source && $('export').disabled, 'an export with nothing changed');

  const hit = cards.find((c) => c.key === 'hit');
  const field = (name) => hit.el.querySelector(`[aria-label="${name}"]`);
  press(hit, '▶ 1');
  must(played() === 1, 'play did not play');
  press(hit, 'Edit');
  put(field('frequency'), 400);
  must(hit.now.fx.split(',')[6] === '400' && played() === 2, 'the slider did not change the sound');
  must(!same(hit.wav(1), hit.shipped[0]) && hit.el.classList.contains('changed'), 'the change is not heard');
  must($('count').textContent === 'Changed: 1' && !$('export').disabled, 'the change is not counted');
  put(field('peak, number'), 9);
  must(hit.now.peak === 1 && field('peak').value === '1', 'a number out of range');
  const out = JSON.parse(recipes(exported())).find((r) => r.key === 'hit');
  must(out.fx === hit.now.fx && out.peak === 1, 'the export has another sound');

  const again = new Card({ key: 'hit', ...hit.was }, hit.shipped, readDrafts().hit);
  must(again.now.fx === hit.now.fx && again.now.peak === 1, 'the draft is not kept');
  must(!new Card({ key: 'hit', ...hit.was }, hit.shipped, { fx: 'x' }).changed(), 'a damaged draft');

  const before = hit.now.fx;
  put(hit.paste, 'https://example.com/?fx=1,2');
  must(hit.now.fx === before && hit.wrong.textContent, 'a bad link was taken');
  put(hit.paste, `https://achtaitaipai.github.io/pfxr/?fx=${cards[0].was.fx}`);
  must(hit.now.fx === cards[0].was.fx && !hit.wrong.textContent, 'a good link was not taken');
  press(hit, 'Undo');
  must(hit.now.fx === before, 'undo');
  press(hit, 'Mutate');
  must(hit.now.fx !== before, 'mutate');
  for (const [name, value] of [['sustainTime', 2], ['volume', 0]]) {
    put(field(name), value);
    must(hit.fault.textContent && $('export').disabled, `${name} ${value} would be exported`);
  }
  press(hit, 'Reset');
  must(exported() === source && !readDrafts().hit, 'reset');

  const shown = () => cards.filter((c) => !c.el.hidden).length;
  const groups = [...$('groups').children].map((b) => { b.click(); return shown(); });
  must(groups[0] === 25 && groups.slice(1).reduce((a, b) => a + b) === 25, `groups ${groups}`);
  $('groups').firstChild.click();
  must(document.documentElement.scrollWidth <= innerWidth, 'wider than the window');
  return `SOUNDS ${cards.length} sounds, 75 files as baked here, ${ms} ms each`;
}
