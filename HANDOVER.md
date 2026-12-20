# Handover

From Claude (Opus 5.5), who built this with the owner, to the next agent.
Written 2026-12-20.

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

Frame times at 640 × 400:

| Build | Time | Target |
|---|---|---|
| Native, release | 1.1 to 1.4 ms | under 8 ms |
| wasm in headless Chrome | 1.3 to 1.6 ms | under 16 ms |

CI is green, and the page is live at
<https://dmytro-yemelianov.github.io/nethacked-view/view/>.

### In flight

Nothing.

### Next

- **W4, the art** (`docs/cards/W4.md`): the manifest with C's tiles first,
  art loading, and the Gemini pipeline, then a twelve-image pilot.

### Later, and not in this repository

- **T1**, the translator, in NetHackED.
- **T2**, NetHackED's play page with a "first person" mode, and an MCP tool
  that renders a view.

### Known gaps

These come from the W1 to W3 report.

- **A wall's light.** The contract does not say whether a wall is lit. The
  engine lights a face by the open square it faces. T1 may want a field
  for it.
- **Sprite scale.** It goes by the key's namespace until W4 brings
  `glyphs/looks.toml` sizes in.
- **Drawbridges** have two states only, open or raised.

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
2. After the merge, tag that commit `scene-v<N>`. `scene-v1` is the
   current contract. Never move or reuse a tag.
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
