# Sound gallery plan

**Spec:** `docs/superpowers/specs/2026-12-22-sound-gallery-design.md`

- [x] **1. `tools/sounds` as a library.** `src/lib.rs`: `recipes(text)`,
  `read_fx(text)` (a value or a pfxr link), `bake(recipe, n)`, `near(fx, seed)`,
  `edit(text, recipe)`, `fault(key, wav)`; `src/web.rs`: the same for JS;
  `main.rs` keeps `--check`. Tests in `tests/recipes.rs`, first. The baked
  files must not change.
- [x] **2. The page.** `sounds.html`, `sounds.js`; self-test: all 75 files equal
  what wasm bakes; an edit, a bad link, undo, reset, a draft kept, the export.
  Links from `index.html` and `gallery.html`.
- [x] **3. Checks and docs.** `check-view-page.sh`, `ci.yml`, `pages.yml`,
  README, HANDOVER, `docs/reports/sound.md`.

**Review focus:** a silent or six-second sound; a damaged draft in storage; a
draft whose recipe is gone; a link with fewer than 22 numbers; phone width.
