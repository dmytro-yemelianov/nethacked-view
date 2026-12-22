# Hardening: the engine and the contract

The owner's words, 2026-12-22: art can wait, make the engine stable "in
work, in contracts". This looked for what breaks before fixing anything.

## How it was looked for

- `crates/nethacked-view/tests/stress.rs`: random scenes that `Scene::check`
  allows, random calls, canvases from 0 × 0 to 320 × 200, numbers up to the
  ends of `i32` and `i64`. 1,600 seeds in release with overflow checks, 80 in
  every `cargo test`.
- Bots of NetHackED played 72 games through the T1 translator, about 56,500
  scenes, each checked by `Scene::check` and `check_pair`. 6,922 of them were
  drawn: none refused, mean 1.0 ms a frame at 640 × 400 (native, release).
- The page's self-test, now through WebGL.

## What was found and fixed

| Where | What | Kept by |
|---|---|---|
| `view.rs` `turn` | overflow on a very large turn; the angle grew for ever | `stress.rs` |
| `modal.rs` `inventory_move` | overflow on a very large move | `stress.rs` |
| Contract | the names in look keys were never fixed: the catalogue said `mon:gnome leader`, the translator, two fixtures and the contract's own example said "gnome lord" or "aligned priest". No picture, no error | `known_keys`, `Look::known`, `tests/glyphs.rs` |
| Catalogue | no look for C's generic objects (a potion, gem or spellbook seen from afar), the strange object, a corpse or a statue in the pack | the same |
| JSON | a scene of a newer contract failed on the first word this version did not know, not on its version | `wire.rs` |
| `present.js` | the palette was sent to the GPU once: a hallucinating hero's colours never turned on the screen | self-test |
| `present.js` | a lost WebGL context left the page black for good | self-test |
| `present.js` | the 2D fallback after a failed WebGL set-up asked the same canvas for a second kind of context and got none | not tested |
| `view.js` | one missing picture stopped the whole scene | self-test |
| `view.js` | a new size during a load used a freed page | self-test |
| `view-page-drive.mjs` | Chrome ran with `--disable-gpu`, so the check only ever saw the 2D fallback | the self-test asks for `webgl2` |
| wasm | a panic said only "unreachable" | the console names its place |

`CONTRACT` stays 3: no scene that was right is wrong now, and the wire form
is the same. `Scene::check` does not refuse an unknown name, because a rule
pack may bring its own monsters; the view draws those by their symbol.

## What is still open

- `Scene::check` puts no bounds on numbers or on the length of texts. The
  view survives any; a sender's mistake there goes unnoticed.
- The bots saw no doors, traps or fountains: `origin/feat/m5c` still makes
  levels by a stand-in for C's `makelevel`. Repeat the games when T1 sits on
  the real one.
- The translator sends no effects and no gas yet, so only made-up scenes
  have tested those.
- One frame in a few thousand took up to 146 ms in the replay, with four
  replays and a build sharing the machine; not looked into further.
