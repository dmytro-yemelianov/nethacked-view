# nethacked-view

A first-person view of NetHack's levels. It is a grid raycaster in Rust,
drawn at 640 × 400 into a 256-colour buffer, with floors, ceilings and
billboards.

It reads one thing: a **scene**, defined by the contract crate
`nethacked-scene`. A scene is what the hero knows, square by square. The
view knows nothing of the game. The game side, a translator from
[NetHackED](https://github.com/dmytro-yemelianov/NetHackED)'s state to a
scene, lives in NetHackED and pins this contract by a tag.

## Layout

| Path | What |
|---|---|
| `crates/nethacked-scene` | The contract, version 1 (`CONTRACT`). Its JSON form is pinned byte for byte by `tests/wire.json`. |
| `crates/nethacked-view` | The engine and its tests: `render`, `View`, the sketch notation, fixtures and goldens. The `nethacked-view-snap` binary is here too. |
| `crates/nethacked-view-web` | WebAssembly bindings for the page. |
| `web/view/` | The page. It walks the fixtures with W A S D, Q E, the arrows or `hjklyubn`. |
| `docs/design.md` | The design: the contract's tables, the engine, the art, the cards. |
| `docs/cards/` | The cards still to build, one brief each. |
| `docs/reports/` | What each finished card reported, with screenshots. |
| `HANDOVER.md`, `GEMINI.md` | Where the work stands, and the rules for an agent picking it up. |

## Run

Test everything:

```sh
cargo test --workspace
```

Render a fixture to a PNG:

```sh
cargo run -p nethacked-view --bin nethacked-view-snap -- \
  crates/nethacked-view/fixtures/shop.sketch --facing 2 --out shop.png
```

Write a fixture as scene JSON:

```sh
cargo run -p nethacked-view --bin nethacked-view-snap -- \
  crates/nethacked-view/fixtures/shop.sketch --json --out shop.json
```

Check the page. This needs wasm-pack, node and Chrome, and Chrome always
runs headless:

```sh
bash scripts/check-view-page.sh
```

Serve the page locally:

```sh
wasm-pack build crates/nethacked-view-web --release --target web --out-dir ../../web/view/pkg
python3 -m http.server --directory web 8000   # then open http://127.0.0.1:8000/view/
```

## Rules

- **Deterministic.** Same scene, same pixels, on every platform. That
  means no `rand`, no clock and no libm in anything that draws; a test
  holds this.
- **Only the contract.** The engine depends on `nethacked-scene` and on
  nothing of the game; a test holds this too.
- **Files and functions stay small.** Files are at most 500 lines
  (`scripts/check-size.sh`) and functions at most 60.

## License

The NetHack General Public License (`LICENSE`), as NetHack and NetHackED
use.
