# Rich procedural runtime textures

Branch `feat/proc-textures`, cut from `main` at `b32addf`.

Upgrades the engine's built-in 64 x 64 procedural textures (`Assets::builtin()`) with four
deterministic per-cell variants selected by square coordinates, beveled stone masonry, Worley
cellular rock and cobbles, damp moss near floors, riveted oak doors, and pulsing lava veins in
Gehennom — with zero extra assets and negligible render-time impact.

## What changed

- **Four seamless variants (`VARIANTS = 4`):** `Assets::tex_var(id, variant)` stores four
  deterministic 64 x 64 textures per slot. `raycast.rs` picks the wall/door variant from
  `hash(mx, my, 77) & 3`; `ground.rs` picks the floor/ceiling variant from `hash(x, y, 79) & 3`.
  Course and slab boundaries stay aligned across variants so adjacent squares join cleanly.
- **Ramp-filtered animation (`Texture::at_t`):** cycles only `RAMP_LAVA` and `RAMP_WATER`, so
  Gehennom's dark basalt stays steady while glowing lava cracks pulse.
- **New generator (`crates/nethacked-view/src/proc_tex.rs`):**
  - `main`: beveled slate ashlar masonry with damp moss patches along mortar recesses and lower
    wall courses, beveled flagstones, and timber-beamed ceiling slabs.
  - `mines`: directionally lit Worley cavern rock with gold/amber ore flecks on alternate
    variants, timber-beamed rock ceiling, and gravel floor with slate pebbles.
  - `gehennom`: dark volcanic basalt rock split by pulsing molten `RAMP_LAVA` veins, scorched
    basalt floor tiles with ember seams, and craggy red rock ceiling.
  - `knox`: warm sandstone ashlar with carved gilded trim bands, beveled checkerboard floor, and
    coffered sandstone ceiling.
  - `sokoban`: beveled warm-brown puzzle stonework, warehouse flagstones, and plank ceiling with
    iron nails.
  - Shared surfaces: cobbled `corridor`, faceted `rock`, riveted oak `door` with iron bands and
    ring handle, cylindrical shaded `bars`, furrowed bark `tree`, and fractured glacial `ice`.
- **Golden hashes (`crates/nethacked-view/tests/goldens.txt`):** updated with `UPDATE_GOLDENS=1`
  because all 11 fixtures use procedural `Assets::builtin()` walls, floors, and ceilings.
- **New unit test:** `assets::tests::procedural_variants_differ_and_gehennom_cycles_only_lava`.

## Before / after

| Theme | Before | After |
|---|---|---|
| `main` (`lit_room`, E) | ![](proc-tex/before-main.png) | ![](proc-tex/after-main.png) |
| `mines` (`mines`, W) | ![](proc-tex/before-mines.png) | ![](proc-tex/after-mines.png) |
| `gehennom` (`gehennom`, W) | ![](proc-tex/before-gehennom.png) | ![](proc-tex/after-gehennom.png) |
| `knox` (`maps/knox`, SE) | ![](proc-tex/before-knox.png) | ![](proc-tex/after-knox.png) |
| `sokoban` (`sokoban`, E) | ![](proc-tex/before-sokoban.png) | ![](proc-tex/after-sokoban.png) |

## Tuning after visual inspection

First pass showed `fbm`-based brick cracks repeating across adjacent bricks in `knox` and
`sokoban`. Gated cracks per brick (`rnd(row, col, vs + 71) > 0.72`), tightened the threshold
(`0.022 -> 0.012`), softened crack contrast (`0.42 -> 0.62`), and brightened lower-wall moss
slightly in `main`.

## Performance and checks

| Build / scene (640 x 400 wasm) | Before (`main`) | After (`feat/proc-textures`) |
|---|---|---|
| `fixtures/lit_room` | 1.23 ms/frame | **1.30 ms/frame** |
| `fixtures/shop` | 1.31 ms/frame | **1.37 ms/frame** |

- `bash scripts/check-size.sh` — ok (`proc_tex.rs` under 500 lines)
- `cargo fmt --all --check` — ok
- `cargo clippy --workspace --all-targets -- -D warnings` — ok
- `cargo test --workspace` — **89** passed (no libm calls, `goldens.txt` updated)
- `bash scripts/check-view-page.sh` — `VIEW-OK`, gallery `VIEW-OK` (`GALLERY 12 generated, 2849 C tiles`)
