#!/usr/bin/env python3
"""Writes glyphs/tiles/*.png and glyphs/tiles.toml from NetHack's 16 x 16 tiles.

Reads win/share/monsters.txt, objects.txt and other.txt of the C tree (a palette
header, then `# tile N (name)` blocks of 16 rows of 16 palette characters).

Transparency: each file's first palette line is `. = (71, 108, 108)`, palette entry
[0] (tiletext.c:50, "Tile palette Feb 9, 2022"), the colour C's tile tools keep
as the background. A pixel whose palette character is `.` is written with alpha 0,
and every other pixel with alpha 255. (`1 = (72, 108, 108)` is a different, opaque
colour.)

Files: `mon-<slug>.png`, `mon-<slug>.f.png` (the female tile; its key has the
engine's `#f` suffix: `mon:giant ant#f`), `obj-<slug>.png`, `oth-<slug>.png`.
A slug taken twice gets `-2`. tiles.toml maps each look key or terrain row to its
file, and lists under [unmatched] each tile no key claims, with the reason.

Inputs: --data and --nethack-src. CI has neither, so `--check` (rebuild in memory,
exit 1 when a committed file differs) runs only locally.
"""
import re
import struct
import sys
import zlib
from pathlib import Path

from nhdata import ROOT, arg_parser, contract_enum, generics, load_toml, q

OUT = ROOT / "glyphs"


def parse_tiles(path):
    palette, tiles, cur = {}, [], None
    for line in Path(path).read_text().splitlines():
        m = re.match(r"^# tile (\d+) \((.*)\)$", line)
        if m:
            cur = {"n": int(m.group(1)), "desc": m.group(2), "rows": []}
            tiles.append(cur)
            continue
        m = re.match(r"^(\S) = \((\d+),\s*(\d+),\s*(\d+)\)$", line)
        if m and cur is None:
            palette[m.group(1)] = tuple(int(m.group(i)) for i in (2, 3, 4))
        elif cur is not None and re.match(r"^  \S{16}$", line):
            cur["rows"].append(line[2:])
    for t in tiles:
        assert len(t["rows"]) == 16, (path, t["n"])
    return palette, tiles


def png(palette, rows):
    raw = bytearray()
    for r in rows:
        raw.append(0)
        for ch in r:
            if ch == ".":
                raw += b"\0\0\0\0"
            else:
                raw += bytes(palette[ch]) + b"\xff"

    def chunk(tag, body):
        c = struct.pack(">I", len(body)) + tag + body
        return c + struct.pack(">I", zlib.crc32(tag + body))

    head = struct.pack(">IIBBBBB", 16, 16, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head)
            + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b""))


def slugify(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-") or "x"


class Out:
    def __init__(self):
        self.files, self.claims, self.unmatched, self.taken = {}, {}, {}, set()

    def add(self, prefix, name, palette, rows, female=False):
        base = f"{prefix}-{slugify(name)}"
        slug, i = base, 2
        while slug + (".f" if female else "") in self.taken:
            slug, i = f"{base}-{i}", i + 1
        stem = slug + (".f" if female else "")
        self.taken.add(stem)
        rel = f"tiles/{stem}.png"
        self.files[rel] = png(palette, rows)
        return rel

    def claim(self, key, rel):
        if key in self.claims:
            return False
        self.claims[key] = rel
        return True

    def drop(self, rel, why):
        self.unmatched[rel] = why


def compiled_out(share, kind):
    """Names with a tile that C compiles out (kind MON_GLYPH or OBJ_GLYPH): tilemap.c's
    conditionals[] lists them, as monsters.h and objects.h leave them out."""
    text = (share / "tilemap.c").read_text()
    body = re.search(r"conditionals\[\] = \{(.*?)\n\};", text, re.S).group(1)
    pat = r"\{\s*" + kind + r"\s*,\s*\w+\s*,\s*\"([^\"]+)\"\s*\}"
    return set(re.findall(pat, body))


def do_monsters(out, share, data):
    pal, tiles = parse_tiles(share / "monsters.txt")
    names = {m["name"] for m in load_toml(data, "monsters", "monster")}
    absent = compiled_out(share, "MON_GLYPH")
    for t in tiles:
        name, _, sex = t["desc"].rpartition(",")
        sex = sex.strip()
        rel = out.add("mon", name, pal, t["rows"], female=(sex == "female"))
        tag = f"monsters.txt tile {t['n']} ({t['desc']})"
        if name in absent and name not in names:
            out.drop(rel, f"{tag}: C compiles this out (win/share/tilemap.c conditionals[])")
            continue
        if name not in names or sex not in ("male", "female"):
            out.drop(rel, f"{tag}: monsters.toml (NetHackED's extraction of 383) has no species of that name")
            continue
        suffix = "#f" if sex == "female" else ""
        ok = out.claim(f"mon:{name}{suffix}", rel)
        out.claim(f"statue:{name}{suffix}", rel)
        if not ok:
            out.drop(rel, f"{tag}: a second species of the same name (a were-creature's animal form)")


def do_objects(out, share, data, src):
    pal, tiles = parse_tiles(share / "objects.txt")
    absent = compiled_out(share, "OBJ_GLYPH")
    generic = {f"{d} / generic {d}": c for d, c in generics(src)} | {"strange object": "illobj"}
    by, seen_afar = {}, []
    for o in load_toml(data, "objects", "object"):
        by.setdefault((o.get("appearance"), o.get("name")), []).append(o)
    for t in tiles:
        d = t["desc"]
        rel = out.add("obj", d.replace(" / ", " "), pal, t["rows"])
        tag = f"objects.txt tile {t['n']} ({d})"
        if d == "corpse":
            for m in load_toml(data, "monsters", "monster"):
                out.claim(f"body:{m['name']}", rel)
            out.claim("obj:food:corpse", rel)  # in a pack or a hand
            continue
        if d == "statue":
            out.claim("obj:rock:statue", rel)  # in a pack; on a square it is statue:<name>
            continue
        if d in generic:
            seen_afar.append((f"obj:{generic[d]}:{d.split(' / ')[0]}", rel, tag))
            continue
        app, _, name = d.partition(" / ") if " / " in d else (None, "", d)
        cands = by.get((app, name)) or by.get((name, None)) or by.get((None, name))
        if d in absent and not cands:
            out.drop(rel, f"{tag}: C compiles this out (win/share/tilemap.c conditionals[])")
            continue
        if not cands:
            out.drop(rel, f"{tag}: objects.toml (463) lacks it; no look key")
            continue
        o = cands.pop(0)
        for n in dict.fromkeys(o[k] for k in ("name", "appearance") if k in o):
            out.claim(f"obj:{o['class']}:{n}", rel)
    # The real object of the same words (the iron chain) keeps its own tile.
    for key, rel, tag in seen_afar:
        if not out.claim(key, rel):
            out.drop(rel, f"{tag}: {key} has a tile of its own")


THEMES = ("main", "mines", "gehennom", "knox", "sokoban")
SHAPES = {"vertical": "vwall", "horizontal": "hwall", "tlcorn": "tlcorn", "trcorn": "trcorn",
          "blcorn": "blcorn", "brcorn": "brcorn", "cross wall": "crwall", "tuwall": "tuwall",
          "tdwall": "tdwall", "tlwall": "tlwall", "trwall": "trwall"}
FIXED = {
    "stone": "terrain:rock", "no door": "terrain:doorway",
    "vertical open door": "terrain:door:open:north_south",
    "horizontal open door": "terrain:door:open:east_west",
    "vertical closed door": "terrain:door:closed:north_south",
    "horizontal closed door": "terrain:door:closed:east_west",
    "iron bars": "terrain:bars", "tree": "terrain:tree", "floor of a room": "terrain:floor",
    "dark part of a room": "terrain:floor:dark", "corridor": "terrain:corridor",
    "lit corridor": "terrain:corridor:lit", "engraving in a room": "engraving:room",
    "engraving in a corridor": "engraving:corridor",
    "staircase up": "feature:stairs:up", "staircase down": "feature:stairs:down",
    "branch staircase up": "feature:stairs:up:branch",
    "branch staircase down": "feature:stairs:down:branch",
    "ladder up": "feature:ladder:up", "ladder down": "feature:ladder:down",
    "branch ladder up": "feature:ladder:up:branch", "branch ladder down": "feature:ladder:down:branch",
    "unaligned altar": "feature:altar:unaligned", "chaotic altar": "feature:altar:chaotic",
    "neutral altar": "feature:altar:neutral", "lawful altar": "feature:altar:lawful",
    "other altar": "feature:altar:other", "grave": "feature:grave", "throne": "feature:throne",
    "sink": "feature:sink", "fountain": "feature:fountain", "pool": "terrain:pool",
    "ice": "terrain:ice", "molten lava": "terrain:lava", "wall of lava": "terrain:lava_wall",
    "vertical open drawbridge": "terrain:drawbridge:open:north_south",
    "horizontal open drawbridge": "terrain:drawbridge:open:east_west",
    "vertical closed drawbridge": "terrain:drawbridge:closed:north_south",
    "horizontal closed drawbridge": "terrain:drawbridge:closed:east_west",
    "air": "terrain:air", "cloud": "terrain:cloud", "water": "terrain:water",
    "anti-magic field": "trap:anti_magic_trap", "dig beam": "effect:dig",
    "flash beam": "effect:flash", "poison cloud": "gas:poison_cloud",
}
RAYS = {"missile": "magic_missile", "fire": "fire", "frost": "cold", "sleep": "sleep",
        "death": "death", "lightning": "lightning", "poison gas": "poison_gas", "acid": "acid"}
BEAMS = ["vbeam", "hbeam", "lslant", "rslant"]
BLASTS = {"dark": "dark", "noxious": "noxious", "muddy": "muddy", "wet": "wet",
          "magical": "magical", "fiery": "fiery", "frosty": "frosty"}
POS = {"top left": "tl", "top center": "tc", "top right": "tr", "middle left": "ml",
       "middle center": "mc", "middle right": "mr", "bottom left": "bl",
       "bottom center": "bc", "bottom right": "br"}


def terrain_key(d, traps):
    if d in FIXED:
        return FIXED[d]
    m = re.match(r"^(\w+) walls (.*)$", d)
    if m and m.group(1) in THEMES:
        key = f"terrain:wall:{m.group(1)}:{SHAPES[m.group(2)]}"
        return key
    if d.replace(" ", "_") in traps:
        return "trap:" + d.replace(" ", "_")
    m = re.match(r"^(.*) zap \d (\d)$", d)
    if m:
        return f"ray:{RAYS[m.group(1)]}:{BEAMS[int(m.group(2))]}"
    m = re.match(r"^explosion (\w+) (.*)$", d)
    if m:
        return f"blast:{BLASTS[m.group(1)]}:{POS[m.group(2)]}"
    m = re.match(r"^(shield|warning) (\d)$", d) or re.match(r"^(shield)(\d)$", d)
    if m:
        return f"{'effect:shield' if m.group(1) == 'shield' else 'warning'}:{m.group(2)}"
    return None


def do_other(out, share, root):
    pal, tiles = parse_tiles(share / "other.txt")
    traps = set(contract_enum(root, "Trap"))
    for t in tiles:
        d = t["desc"]
        rel = out.add("oth", d, pal, t["rows"])
        key = terrain_key(d, traps)
        if key is None or not out.claim(key, rel):
            out.drop(rel, f"other.txt tile {t['n']} ({d}): the contract has no row for it")
    # the main vertical wall is the row `terrain:wall`
    out.claims["terrain:wall"] = out.claims["terrain:wall:main:vwall"]


def build(data, src):
    out, share = Out(), Path(src) / "win/share"
    do_monsters(out, share, data)
    do_objects(out, share, data, src)
    do_other(out, share, ROOT)
    lines = ["# Each look key or terrain row, and the tile file (under glyphs/) that draws it.\n",
             "# GENERATED by tools/glyphs.py's sibling tools/tiles.py; do not edit by hand.\n",
             "# A key ending in #f is the female picture (the engine's art lookup).\n\n"]
    for k, v in out.claims.items():
        lines.append(f"{q(k)} = {q(v)}\n")
    lines.append("\n# Tiles no key claims; their PNGs are written all the same.\n[unmatched]\n")
    for k, v in sorted(out.unmatched.items()):
        lines.append(f"{q(k)} = {q(v)}\n")
    files = {OUT / r: b for r, b in out.files.items()}
    files[OUT / "tiles.toml"] = "".join(lines).encode()
    return files, out


def main():
    a = arg_parser(__doc__).parse_args()
    files, out = build(a.data, a.nethack_src)
    if a.check:
        have = {p for p in (OUT / "tiles").glob("*.png")} | ({OUT / "tiles.toml"} if (OUT / "tiles.toml").exists() else set())
        bad = [p for p, b in files.items() if not p.exists() or p.read_bytes() != b]
        bad += sorted(have - set(files))
        for p in bad:
            print(f"differs: {p}", file=sys.stderr)
        sys.exit(1 if bad else 0)
    (OUT / "tiles").mkdir(parents=True, exist_ok=True)
    for p in (OUT / "tiles").glob("*.png"):
        p.unlink()
    for p, b in files.items():
        p.write_bytes(b)
    print(f"{len(out.files)} tiles, {len(out.claims)} keys, {len(out.unmatched)} unmatched")


if __name__ == "__main__":
    main()
