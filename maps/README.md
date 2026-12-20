# maps

NetHack's own special levels as scenes: one `maps/<file>[-<n>].json` for each `des.map` of
`dat/*.lua` (NetHack 5.0), written by `tools/des_maps.py`. 103 maps are written from 94 files.
`index.json` lists them (name, source file, theme, size, hero square, the calls skipped).

A scene is the map plus a ring of rock one square wide, not the 80 x 21 level: square (x, y)
of a scene is square (x - 1, y - 1) of the `des.map`. Every square is seen and lit. A secret
door is a wall and a secret corridor is rock, since the hero does not know them. The hero
stands on the up stairs or ladder, else on the first floor square from the top left.

The characters are read through C's `splev_chr2typ` table, extracted from `src/nhlua.c`. After
the map, these calls are read where their coordinates are literal and inside it: `des.stair`,
`des.ladder`, `des.altar`, `des.feature` (fountain, sink, throne) and `des.door`.

## Left out

- Monsters and objects.
- `des.replace_terrain`, `des.region`, `des.mazewalk` and every other call that changes the
  ground after the map, or at random.
- Calls with coordinates that are not literal (`place[i]`, `medloc`, `math.random`): 32 stairs,
  8 doors, 2 features and 1 altar. 8 altars with a random or relative alignment are drawn
  unaligned. A door with a random state is closed.
- `themerms.lua` (19 themed rooms placed in a random room by Lua) and three maps held in a Lua
  variable or built by code (`bigrm-13` second map, `hellfill-9`, `hellfill-10`).
- `water.lua`: the Plane of Water's map holds only water; its air bubbles are made by C code.
- The Oracle has no `des.map` (its centre is `des.room`s), so it is not here.

## Themes

Mines: `minetn-*`, `minend-*`, `minefill` (dungeon.lua, "The Gnomish Mines"). Sokoban: `soko*`.
Knox: `knox`. Gehennom: the levels of the hellish dungeon of that name and its filler. Main:
everything else. The table, with its reasons, is `THEME_RULES` in the tool.
Counts: main 66, gehennom 22, sokoban 8, mines 6, knox 1.

## Snapshots

`nethacked-view-snap maps/<name>.json --facing <0..7> --out maps/shots/<name>.png`, 640 x 400,
facing chosen as the one with the most detail. Minetown's map is a town set into a cave
the game fills in at random; here the hero stands in its outer lane.

| Map | Facing | Picture |
|---|---|---|
| Sokoban, first level (`soko4-1`) | W | ![](shots/soko4-1.png) |
| Minetown (`minetn-1`) | S | ![](shots/minetn-1.png) |
| Medusa (`medusa-1`) | NE | ![](shots/medusa-1.png) |
| The Valley of the Dead (`valley`) | E | ![](shots/valley.png) |
| Fort Ludios (`knox`) | SE | ![](shots/knox.png) |

## Regenerate

```sh
python3 tools/des_maps.py        # maps/*.json
bash scripts/view-maps.sh        # the page's copy, web/view/maps/
```

`--data DIR` is accepted and unused; `--nethack-src DIR` defaults to `../NetRust/NetHack-5.0.0`
beside this repository. `--check` rebuilds in memory and exits 1 when `maps/` differs; CI has no C
tree, so it runs only locally. The tests are `crates/nethacked-view/tests/maps.rs` and
`page_fixtures.rs`.

NetHack's levels are under the NetHack General Public License (`LICENSE`).
