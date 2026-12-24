# Handover

From Claude (Opus 5.5) and Antigravity, who built this with the owner, to
the next agent. Updated 2026-12-22.

## What this is

This repository is a first-person view of NetHack's levels, in Rust and
WebAssembly.

The view reads one thing, a **scene**: what the hero knows, square by
square. The crate `nethacked-scene` defines the scene; it is the contract.
The view knows nothing of the game.

The game is [NetHackED](https://github.com/dmytro-yemelianov/NetHackED),
a Rust reimplementation of NetHack 5.0. Later, its card T1 will translate
the game's state into a scene, and it will pin this repository's contract
by a tag.

The owner asked for this in these words: "do not follow the display we
have; write the contract, build the 3D engine side, and the NetHack side's
translator comes later". So the contract is written in its own terms, not
in terms of screen cells or characters.

## Read in this order

1. `README.md`: the layout and the commands.
2. This file.
3. `docs/design.md`, especially these sections:
   - "Decisions already made" and "The owner's answers";
   - "The contract";
   - "The engine";
   - "Art".
4. `crates/nethacked-scene/src/`: the contract itself. It is short.
5. The card you are given, in `docs/cards/`.

## Where it stands

### Done

| Card | What | Commits here |
|---|---|---|
| Contract | `nethacked-scene` `CONTRACT` 1: the scene, looks, effects, checks, and the wire form, pinned byte for byte | `af0cda7`, `241d59e`, `2160efb` |
| W1 | The engine core: palette and 32 colour maps, a DDA raycaster, floor and ceiling casting, billboards, procedural 64 × 64 textures, an ASCII font, the sketch notation, 11 fixtures, `nethacked-view-snap` | `847130c` |
| W2 | `View`: facing, steps, tweens, the effect queue (capped at 1.5 s), hero states, the HUD | `d24b1a5` |
| W3 | The page: `nethacked-view-web` (wasm-bindgen), `web/view/`, and a headless page check | `23e4094` |
| Review | A find-then-refute review found 33 defects. Two were refuted; the other 31 are fixed, each with a test (`docs/reports/RV.md`) | `0386a20` → `43f22b3` |
| Repository | Moved here with its history; workspace, NGPL, CI, Pages | `3c23d02` |
| G1 | The glyph catalogue: `glyphs/looks.toml` (1,098 look keys), `glyphs/terrain.toml` (79 rows), 1,515 of C's tiles as PNG with `glyphs/tiles.toml` | see `docs/reports/G1-M1.md` |
| M1 | 103 example maps from 94 of C's special levels, as scenes in `maps/`, in the page's picker, with five shots | the same |
| W4 (PR #2) | Manifest (`assets/manifest.toml`), art loading, `nethacked-view-art` post-processor + metrics, wasm loading + `gallery.html`, Gemini + local `mflux` pipeline, 12/12 pilot (3 Nano Banana, 9 `mflux:schnell-q4`, $0 API spend) (`docs/reports/W4.md`) | `b32addf` |
| Proc-tex (PR #3) | Rich procedural runtime textures (`proc_tex.rs`, `VARIANTS = 4`, beveled masonry, Worley rock/cobbles, moss, pulsing lava veins via `Texture::at_t`, riveted oak doors) (`docs/reports/proc-tex.md`) | `fba1985` |
| Main proc-art (PR #4) | Dropped `tex:wall:main` and `tex:floor:main` PNG overrides so `main` uses procedural textures; added prompts/scales/billboard mode for 14 furniture sprites | `3e35fd0` |
| WebGL2 (PR #5) | `web/view/present.js` Cartesian indexed-framebuffer WebGL2 presenter (`R8` + 256×1 RGBA palette, `NEAREST`, ×2/×4 integer scale, matching `pixel-ssh` and `retro-pixel-factory`), 2D fallback, `Res` (`640x400`/`320x200`) and `FX` (`Crisp`/`Grid`/`CRT`) selectors | `a506bf9` |
| Art bulk (PR #7) | 386 sprites and furniture images by `mflux:schnell-q4` (log `.reports/mflux-bg.log`, $0 API spend), ledger `assets/art.toml` (396 rows), manifest at 2,632 entries; the 15 worst `magenta_residual` sprites regenerated with `--seed 7`, of which 13 kept and 2 reverted (`mon:Death`, `mon:black unicorn`, the originals scored better); `tex:portal` re-run at `--seed 42` (1,458 → 649, residual inherent: the subject itself is violet/magenta) | `5665349` |
| Floor fix (PR #6) | Floor stones centred on the square, not on a grout crossing (`the_middle_of_a_floor_square_is_not_grout`), goldens updated | `7a85bb0` |
| Contract 2 (PR #8) | `CONTRACT` 2: `Hero.hands` (`main`, `off`, `gloves`, decl.h:94-96) and `Hud.inventory` (`InvItem`: letter, text, look, obj.h:71), scene checks for both, wire.json regenerated, maps and fixtures re-run | `bbe51a9`, tagged `scene-v2` |
| W5 (PR #9) | The hero's hands in the first-person view: `hands.rs` draws a fist composed of drawn parts, held items and gloves from `Hero.hands` in the engine's own pixels; `hands main|off|gloves` sketch directive; fixture `hands.sketch` (12 fixtures) (`docs/reports/W5.md`) | `d28945d` |
| W6 (PR #10) | The inventory modal in the engine's own pixels: `modal.rs` over a frozen frame, keys through the wasm API, `--inventory` in the snap binary; fixture `inventory.sketch`, two modal goldens (`docs/reports/W6.md`) | `474c621` |
| W7 (PR #12) | The status bar, a second HUD layout (`bar.rs`, `trim.rs`), beside the overlay (`docs/reports/W7.md`) | `aba0b88` |
| W8 (PR #13) | The hero's portrait in the bar, 54 heroes, wounds by life lost; `Hero.face` (`docs/reports/W8.md`) | `4725e8d` |
| W9 (PR #14) | `Hud.hunger`, `Hud.burden`, `Hud.conditions`, as badges on the bar; completes `CONTRACT` 3 (`docs/reports/W9.md`) | `cb76064`, tagged `scene-v3` |
| Bar by default | The owner's choice of 2026-12-22; the overlay stays in the page's selector and `--hud overlay` | `5fb2ea7` |
| Hardening | Random allowed scenes against the view, real bot games against the contract, the key vocabulary in the contract crate, the page's WebGL path tested for the first time (`docs/reports/hardening.md`) | `5003aa1` |
| Page fills the window, wide field of view, controls | `9200fbc` | `docs/reports/fullscreen.md` |
| Contract 5 | `CONTRACT` 5: `Look.state` (`ItemState`, `item.rs`): what the hero knows of an object's state. `dress.rs` paints it over any picture on the floor, in the hand and in the pack; the example is `fixtures/items.sketch`. What the game says is on a parchment scroll (`scroll.rs`) | this pull request |
| Contract 6 | `CONTRACT` 6: `Effect::Kick`, the hero's kick at a next square and what is worn on the feet. `foot.rs` draws the leg; the example is `fixtures/kick.sketch` | PR #40 |
| Contract 7 | `CONTRACT` 7: `Effect::Swing`, the hero's blow with either hand. `swing.rs` moves the hand; the example is `fixtures/swing.sketch` | PR #41 |
| Contract 8 | `CONTRACT` 8: `Effect::Lunge`, a creature's blow at the hero or at another, by its `track`. `motion::lunge` moves the creature; the example is `fixtures/lunge.sketch` | this pull request |

Frame times in headless Chrome (wasm):

| Scene | `640 × 400` | `320 × 200` |
|---|---|---|
| `fixtures/lit_room` | 1.35 ms | 0.34 ms |
| `fixtures/shop` | 1.41 ms | 0.38 ms |

CI is green on `origin/main` (`5665349`), and the page is live at
<https://dmytro-yemelianov.github.io/nethacked-view/view/>.

### In flight

1. **T2, first person on NetHackED's play page**: branch `feat/view-t2`, worktree `../NetRust/.worktrees/view-t2`, on `feat/m5c` with T1 (NetHackED PR #37, merged). It loads `web/view/embed.js` from the tag `scene-v3.2`. Do **not** touch the `../NetRust` main checkout or its lanes, nor bypass `pre-push`.
2. **After the font's tag**: NetHackED's `sceneJson` sends the status in English since the font had no Ukrainian letters; with the new tag it can send the game's own language.

### Next

- **Sounds of what is not seen**: contract 6, from C's `Soundeffect` calls
  (NetHackED marks them `not modelled`). The sounds of what is seen are
  done (`docs/reports/sound.md`); `tools/sounds` pins `rfxr` in the public
  repository `fxed` by commit.
- **The owner's ear**: `web/view/sounds.html` (`docs/reports/sound.md`) plays
  and changes the sounds; its export goes to `assets/sounds.toml`.
- NetHackED's play page: a switch for the sound, by `embed.js` `setSound`.
- Art, later (the owner, 2026-12-21): first-person item sprites (hand and
  weapon in one image); the inventory icons; the sword's and the
  shield's art.
- Optional rendering card: software mipmaps (`64 -> 32 -> 16 -> 8`) to compare distant floor/wall filtering at `640 × 400`.
- An MCP tool in NetHackED that renders a view (the second half of T2).

### Local tools & accounts

- Machine: Apple M5, 24 GB RAM (~34 GiB free disk before background run; 386 raw PNGs add ~100 MB).
- `mflux 0.25.0` at `/Users/dmytro/.local/bin/mflux-generate` (`FLUX.1-schnell` q4 cache is 9.0 GB in `~/.cache/huggingface/hub`).
- `wasm-pack` 0.13.1 by cargo at `~/.cargo/bin` (native arm64, rustc 1.88 rejects 0.14's deps). The old Homebrew binary was x86_64 and broken on this machine (its Rosetta `cc` cannot load the arm64-only CommandLineTools, `libxcrun` dlopen fails); it is kept at `/opt/homebrew/bin/wasm-pack.x86_64.bak`.
- Gemini API key in Keychain item `gemini-api-key` is valid, but image models return HTTP 429 (no free tier).

### Known gaps

These come from the W1 to W3 report.

- **A wall's light.** The contract does not say whether a wall is lit. The
  engine lights a face by the open square it faces. T1 may want a field
  for it.
- **Sprite scale.** It goes by the key's namespace until W4 brings
  `glyphs/looks.toml` sizes in.
- **Drawbridges** have two states only, open or raised, and NetHackED's
  `Tile::Drawbridge` lacks an explicit axis (T1 infers it from `sq` /
  horizontal wall neighbours).
- **T1 gaps:** `Hero.underwater`, `Hero.riding`, `Creature.ridden` are
  currently `false`; `Scene.effects` is empty (`RayDrawn` / `ExplosionDrawn`
  not yet translated); `Tile::Door` collapses `Locked`/`Closed` and
  `Broken`/`NoDoor`; `ItemRecord` has no public `is_statue` helper (T1 checks
  `ItemDefinition::Vanilla("STATUE")`, not display name).

These come from the G1 and M1 report.

- **Doors** cannot be locked in the contract, so a locked door is drawn
  closed.
- **No looks for some tiles.** The contract has no look for engulfing,
  boomerangs or "valid position", so their tiles are `[unmatched]`.
- **Maps are cropped.** A map scene is the map plus a ring of rock, not
  the whole 80 × 21 level. So map square (x, y) is scene square
  (x + 1, y + 1).
- **No surroundings.** Where C sets a map into a random fill (Minetown,
  Medusa), the scene shows rock around it.

## What not to break

Each of these has a test that fails if it breaks.

- **Only the contract.** The engine depends on `nethacked-scene` and on no
  crate of the game (test `the_view_depends_on_no_crate_of_the_game`).
  - Never feed the engine NetHack glyphs, characters or screen cells.
  - If the engine needs something, the contract says it.
- **Deterministic pixels.** The same scene gives the same bytes on every
  platform, natively and in wasm.
  - So nothing that draws uses `rand`, a clock, `HashMap` order or libm.
  - Trigonometry comes from `nethacked_scene::trig` and tables (test
    `no_drawing_code_calls_libm`).
  - `crates/nethacked-view/tests/goldens.txt` holds hashes for each
    fixture at each of eight facings. When one moves, say which and why.
- **The wire form.** The scene's JSON is pinned by
  `crates/nethacked-scene/tests/wire.json`. A change to it is a change to
  the contract (below).
- **What the hero knows.** A square is seen, remembered or unknown, and
  the engine draws each differently:
  - a remembered square is darker than the same square seen, at every
    distance;
  - unknown ground is an opaque black block;
  - detected creatures and warnings draw through walls, as C does
    (`display.c:1039-1056`).
- **Sizes.** The view is 640 × 400, sprites are 64 × 64, and the palette
  has 256 colours. Art is matched to the palette once, when it loads.
- **Female pictures.** A look with `female: true` tries the art key
  `<key>#f` first, then `<key>`. C keeps two pictures only for monsters and
  statues (`display.h:499-511`, `:535-537`), and so does the contract.

## Changing the contract

The contract is the one interface between two repositories. To change it:

1. Raise `CONTRACT` in `crates/nethacked-scene`, and update `wire.json`
   and the design's contract tables, in one pull request.
2. After the merge, tag that commit `scene-v<N>`. `scene-v1` and
   `scene-v2` are the contract's versions so far. Never move or reuse a tag.
3. NetHackED then moves its pin, in the same pull request as its
   translator's change.

Adding a field with a default (`#[serde(default)]`) that old scenes still
parse is still a new version, because the wire form changes.

## Facts come from C, never from memory

The data comes from NetHack 5.0's C source:

- the names, sizes and colours of monsters and objects;
- the map symbols;
- the special levels.

On the owner's machine, NetHackED is checked out beside this repository as
`../NetRust`. Two parts of it are inputs here:

- **`../NetRust/data/nethack-5.0/*.toml`** are NetHackED's tables,
  extracted from C. They hold 383 monster species and 463 objects. Of the
  species, 41 are neuter, 50 have one sex, and 292 have both, so there
  are 292 female pictures.
- **`../NetRust/NetHack-5.0.0/`** is the C tree, and it is in no public
  repository. Use `win/share/*.txt` (the tiles), `dat/*.lua` (the special
  levels), `dat/data.base` (the encyclopedia), and `include/` and `src/`.

Both are read-only. Never write anything under `../NetRust`: it is another
project, with its own agents at work. When code relies on a C fact, cite
it in a comment as `file.c:line`.

## Gemini: the key and the spending

- **The key.**
  - Read `GEMINI_API_KEY` from the environment. If it is unset, read the
    macOS Keychain item `gemini-api-key`, which holds the owner's key:
    `security find-generic-password -s gemini-api-key -w`, with its output
    captured.
  - Never print, log or commit the key.
  - Never put it in a process's arguments or in a URL (`?key=`). Send it
    only as the `x-goog-api-key` header.
- **The model and price,** as checked on 2026-12-20:
  - `gemini-3.1-flash-image` at `imageSize` `"512"` costs $0.022 an
    image.
  - Image models have no free tier.
  - Check `ai.google.dev/gemini-api/docs/pricing` again before any large
    run.
- **The limit.** The pilot (twelve images, about $0.27) is approved.
  Anything bigger waits for the owner's approval of the pilot. Every run
  takes `--max-images`.
- **Where images go.** Raw images go to `~/.cache/nethacked-view/raw/`,
  never into the repository. Only the processed 64 × 64 PNGs and their
  ledger are committed.

## Checks

CI (`.github/workflows/ci.yml`) runs these on every push and pull request:

```sh
bash scripts/check-size.sh          # files at most 500 lines
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/check-view-page.sh     # the page in headless Chrome
```

Run them before each commit. Some rules have no check:

- functions are at most 60 lines;
- no `unsafe`;
- comments and docs are plain, short English.

When you change a sketch under `crates/nethacked-view/fixtures/`, run
`scripts/view-fixtures.sh`. The test `page_fixtures` fails until you do.

## Working rules

- **Branches and merges.** Each card is a branch and a pull request into
  `main`. CI must be green before the merge, and the owner decides who
  merges.
- **Browsers are headless.** Page checks run with `--headless=new` only;
  never open a visible browser window. Stop a server you started by its
  PID, never by name (no `pkill` or `killall`).
- **Tests.** Never weaken a test to make it pass. If a test must change,
  say which and why, in the commit message.
- **Generated files.** Regenerate them with their tool, never by hand.
  Every generator has a `--check`.
- **Reports.** `.reports/` is ignored, so use it for scratch. A report
  worth keeping goes in `docs/reports/`.
- **The owner's calls.** These belong to the owner:
  - the full art run;
  - a contract version;
  - anything in NetHackED;
  - anything that spends money.

## The history

The commits came from NetHackED's branch `feat/view`, which stays there
unmerged as an archive. The reports in `docs/reports/` cite NetHackED's
hashes:

| NetHackED | Here | What |
|---|---|---|
| `10b18ed5` | `af0cda7` | the contract and the design |
| `2aa4f5e3` | `241d59e` | the design: one ASCII font |
| `56f37f2b` | `2160efb` | the owner's answers |
| `9403dc3c` | `847130c` | W1 |
| `fb71bc70` | `d24b1a5` | W2 |
| `2fa2646b` | `23e4094` | W3 |
| `611c33ea` | `0386a20` | review: the contract |
| `f045a48f` | `7d3ccae` | review: the engine and `View` |
| `36cd62b0` | `5a79183` | review: the wire test moved |
| `779b4245` | `43f22b3` | review: the page |

The shots in `docs/reports/shots/` are W3's: a lit room, a shop and
Gehennom, each at two facings.
