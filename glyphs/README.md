# glyphs

Every look key the game can show, and NetHack's own tiles as fallback art. All of it is
generated from NetHack 5.0's tables; nothing is typed by hand.

| File | What |
|---|---|
| `looks.toml` | One `[[look]]` row per look key (`mon:<name>`, `obj:<class>:<appearance or name>`): `ch`, `color` (0 to 15), and for a monster `size`, `flies`, `sexes`; for an object `class`, `material`. |
| `terrain.toml` | One `[[row]]` per `Terrain`, `Feature`, `Trap`, `Ray` and `Blast` of the contract, with C's symbol name (`sym`), `ch` and `color`. |
| `tiles/*.png` | NetHack's 16 x 16 tiles, RGBA, background transparent. |
| `tiles.toml` | Each look key or terrain row, and the file that draws it; `[unmatched]` lists the tiles no key claims, with the reason. |

`body:<name>` and `statue:<name>` have no rows in `looks.toml`: they reuse the monster's row
(the objects "corpse" and "statue" are left out for that reason). In `tiles.toml` a statue
uses the monster's tiles (male and `#f` female), and every `body:` the one corpse tile.

## Counts

- `looks.toml`: 1098 rows: `mon:` 380, `obj:` 718 (armor 124, weapon 107, spbook 88, scroll 66,
  tool 63, ring 56, wand 53, potion 52, gem 46, food 32, amulet 24, venom 3, coin 1, rock 1,
  ball 1, chain 1). 23 object rows are shared by objects that look alike (`shares`); the
  first object's `ch`, `color` and `material` stand for the row.
- `terrain.toml`: 79 rows: 22 terrain, 17 feature, 25 trap, 8 ray, 7 blast.
- `tiles/`: 1515 PNGs, one per tile of `monsters.txt` (789), `objects.txt` (483) and
  `other.txt` (243). 1452 are claimed by 2849 keys; 63 are `[unmatched]`.

Notes on the data:

- `size`: C's `MZ_HUMAN` is `MZ_MEDIUM`, so `human` is written `medium`.
- `sexes`: `neuter`, `male` or `female` from `M2_NEUTER`, `M2_MALE`, `M2_FEMALE`; else `both`.
  Both tiles of every species are claimed (`mon:x`, `mon:x#f`), whatever its `sexes`.
- A were-creature's human and animal forms share a name: one row, `also_ch` gives the other
  symbol, and the second tile pair is `[unmatched]`.
- Altars have one symbol (`S_altar`); the five rows differ by `display.c`'s `altarcolors`.
  Rays and blasts have four and nine symbols and one colour each (`zapcolors`, `explodecolors`).
- 5.0's tiles include 11 monsters and 2 objects that C compiles out (shimmering dragon,
  vampire mage, Cerberus, ...); `win/share/tilemap.c`'s `conditionals[]` lists them. NetHackED's
  tables rightly lack them, and their tiles are `[unmatched]`.

## Regenerate

```sh
python3 tools/glyphs.py      # looks.toml, terrain.toml
python3 tools/tiles.py       # tiles/, tiles.toml
```

Both take `--data DIR` (NetHackED's `data/nethack-5.0`) and `--nethack-src DIR` (NetHack's C
tree), with those two checkouts' paths as defaults. `--check` rebuilds in memory and exits 1
when a committed file differs. CI has neither input, so `--check` runs only locally.
Python is standard library only. The tests are `crates/nethacked-view/tests/glyphs.rs`.

## License

The tiles are NetHack's own (`win/share/*.txt`), under the NetHack General Public License
(`LICENSE`).
