#!/usr/bin/env python3
"""Writes maps/*.json: NetHack's own special levels, one scene for each `des.map`.

Reads every `dat/*.lua` of the C tree that holds a `des.map`. Each map's characters are
read through C's `splev_chr2typ` table, extracted from src/nhlua.c (`char2typ[]`), never
copied by hand; the first row of a character wins, as in C. Then the level's `des.stair`,
`des.ladder`, `des.altar`, `des.feature` (fountain, sink, throne) and `des.door` calls
are read where their coordinates are literal and inside the map (coordinates after a
`des.map` are relative to it, sp_lev.c `get_location`).

A scene is the map plus a ring of rock one square wide (C's `wallify_map` bounds), not
the 80 x 21 level, so squares are map-relative plus (1, 1); `maps/index.json` says
so. Every square is seen and lit. What the hero does not know is hidden: a secret door
(`S`, or `state = "secret"`) is a wall, a secret corridor (`H`) is rock. The hero stands
on the up stairs or the up ladder, else on the first floor square from the top left.

Left out, and counted in `maps/index.json`'s "skipped" and "notes":
- monsters and objects (the maps are examples of the ground);
- `des.replace_terrain`, `des.region`, `des.levregion`, `des.mazewalk`, `des.terrain`,
  `des.non_diggable` and the rest: they change the ground after the map is read, or
  randomly; only the calls listed above are read;
- coordinates that are not literal numbers (`place[idx]`, `medloc`, `math.random`);
- a door whose state is random is a closed door (C rolls it at level creation);
- `themerms.lua`: its 19 maps are themed rooms drawn into a random room by Lua loops
  and `contents` functions, with no fixed surroundings;
- a map given as a Lua variable (`map = pillar`) or built by a loop.
Where `halign`/`valign` are random (`rnd_halign()`), the map is still written: its
placement does not matter for a map-relative scene.

Inputs: --nethack-src (C tree). `--data` is accepted, unused. CI has no C tree, so
`--check` (rebuild in memory, exit 1 when maps/ differs) runs only locally.
"""
import json
import re
import sys
from pathlib import Path

from nhdata import ROOT, arg_parser

OUT = ROOT / "maps"
CONTRACT = 5

# File to theme: C draws walls from five sets (display.h:353 `enum level_walls`); the set
# follows the dungeon the level belongs to (dat/dungeon.lua). First matching row wins.
THEME_RULES = [
    (r"^minetn-\d+$|^minend-\d+$|^minefill$", "mines",
     'dungeon.lua: "The Gnomish Mines" holds minetn, minend and the filler'),
    (r"^soko[1-4]-\d+$", "sokoban", 'dungeon.lua: "Sokoban" holds soko1 to soko4'),
    (r"^knox$", "knox", 'dungeon.lua: "Fort Ludios" holds knox'),
    (r"^(valley|sanctum|juiblex|baalz|asmodeus|orcus|wizard[123]|fakewiz[12]|hellfill)$",
     "gehennom", 'dungeon.lua: "Gehennom" (flags hellish) holds these levels and its filler'),
    (r".*", "main",
     'everything else: the Dungeons of Doom (castle, medusa, bigrm), the quest, Vlad\'s Tower '
     '(not hellish), the Elemental Planes, the tutorial'),
]


def theme_of(stem):
    for pat, theme, _ in THEME_RULES:
        if re.match(pat, stem):
            return theme


def chr2typ(src):
    """C's splev_chr2typ: {char: TYPE name}, the first row of a character wins."""
    text = (Path(src) / "src/nhlua.c").read_text()
    body = re.search(r"char2typ\[\] = \{(.*?)\n\};", text, re.S).group(1)
    table = {}
    for ch, typ in re.findall(r"\{\s*'((?:\\.|[^'\\]))'\s*,\s*(\w+)\s*\}", body):
        ch = {"\\0": "\0", "\\\\": "\\", "\\'": "'"}.get(ch, ch)
        if ch != "\0":
            table.setdefault(ch, typ)
    return table


# TYP name -> (terrain, feature). None: C keeps what is under the map there
# (MAX_TYPE "see-through", MATCH_WALL): rock for a scene.
TYP = {
    "STONE": ("rock", None), "CORR": ("corridor", None), "ROOM": ("floor", None),
    "HWALL": ("wall", None), "TLCORNER": ("wall", None), "TRCORNER": ("wall", None),
    "BLCORNER": ("wall", None), "BRCORNER": ("wall", None), "CROSSWALL": ("wall", None),
    "TUWALL": ("wall", None), "TDWALL": ("wall", None), "TLWALL": ("wall", None),
    "TRWALL": ("wall", None), "DBWALL": ("wall", None), "VWALL": ("wall", None),
    "DOOR": ("door", None), "AIR": ("air", None), "CLOUD": ("cloud", None),
    "SDOOR": ("wall", None),   # a secret door looks like a wall
    "SCORR": ("rock", None),   # a secret corridor looks like rock
    "FOUNTAIN": ("floor", "fountain"), "THRONE": ("floor", "throne"), "SINK": ("floor", "sink"),
    "MOAT": ("pool", None), "POOL": ("pool", None), "LAVAPOOL": ("lava", None),
    "LAVAWALL": ("lava_wall", None), "ICE": ("ice", None), "WATER": ("water", None),
    "TREE": ("tree", None), "IRONBARS": ("bars", None),
    "MAX_TYPE": ("rock", None), "MATCH_WALL": ("rock", None),
}
WALLISH = {"wall", "door", "doorway"}


def strip_comments(text):
    """Lua comments to spaces; strings and long strings (the maps) kept."""
    out, i, n = [], 0, len(text)
    while i < n:
        if text.startswith("--[[", i):
            j = text.find("]]", i)
            j = n if j < 0 else j + 2
            out.append(re.sub(r"[^\n]", " ", text[i:j]))
            i = j
        elif text.startswith("--", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i))
            i = j
        elif text.startswith("[[", i):
            j = text.find("]]", i)
            j = n if j < 0 else j + 2
            out.append(text[i:j])
            i = j
        elif text[i] in "\"'":
            j = i + 1
            while j < n and text[j] != text[i]:
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1])
            i = j + 1
        else:
            out.append(text[i])
            i += 1
    return "".join(out)


def call_end(text, open_at):
    """Index of the `)` closing the `(` at open_at."""
    depth, i, n = 0, open_at, len(text)
    while i < n:
        c = text[i]
        if text.startswith("[[", i):
            i = text.find("]]", i) + 2
            continue
        if c in "\"'":
            i += 1
            while text[i] != c:
                i += 2 if text[i] == "\\" else 1
        elif c in "({":
            depth += 1
        elif c in ")}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unbalanced call")


def calls(text):
    """[(name, start, args)] for the des.* calls this tool reads, in file order."""
    out = []
    for m in re.finditer(r"\bdes\.(map|stair|ladder|altar|feature|door)\s*\(", text):
        end = call_end(text, m.end() - 1)
        out.append((m.group(1), m.start(), text[m.end():end]))
    return out


def map_of(args):
    """(rows, note) of a des.map's arguments, or (None, reason)."""
    m = re.match(r"\s*\[\[(.*?)\]\]\s*$", args, re.S)
    if not m:
        m = re.search(r"\bmap\s*=\s*\[\[(.*?)\]\]", args, re.S)
    if not m:
        return None, "the map is a Lua variable or built by code"
    text = re.sub(r"[0-9]", "", m.group(1))  # C: stripdigits
    text = text[1:] if text.startswith("\n") else text  # Lua drops the first newline
    rows = text.split("\n")
    if rows and rows[-1] == "":
        rows.pop()
    width = max(len(r) for r in rows)
    note = None
    if any(len(r) != width for r in rows):
        note = "rows of unequal length, padded with stone"
    return [r.ljust(width) for r in rows], note


def num(s):
    return int(s)


def coords(args, kind):
    """(x, y, rest) from a call's arguments, or None when not literal."""
    pats = [r'^\s*"(\w+)"\s*,\s*(\d+)\s*,\s*(\d+)\s*(?:,.*)?$',
            r'^\s*"(\w+)"\s*,\s*\{\s*(\d+)\s*,\s*(\d+)\s*\}\s*$']
    for p in pats:
        m = re.match(p, args, re.S)
        if m:
            return int(m.group(2)), int(m.group(3)), m.group(1)
    if args.lstrip().startswith("{"):
        c = re.search(r"\bcoord\s*=\s*\{\s*(\d+)\s*,\s*(\d+)\s*\}", args)
        if c:
            return int(c.group(1)), int(c.group(2)), args
        xs, ys = re.search(r"\bx\s*=\s*(\d+)\b", args), re.search(r"\by\s*=\s*(\d+)\b", args)
        if xs and ys:
            return int(xs.group(1)), int(ys.group(1)), args
    return None


class Grid:
    def __init__(self, rows, table):
        self.w, self.h = len(rows[0]), len(rows)
        self.t = [[("rock", None) for _ in range(self.w)] for _ in range(self.h)]
        self.wallish = [[False] * self.w for _ in range(self.h)]
        self.open = {}
        for y, row in enumerate(rows):
            for x, ch in enumerate(row):
                typ = table.get(ch)
                if typ is None:
                    continue  # INVALID_TYPE: C skips the square
                self.t[y][x] = TYP[typ]
                self.wallish[y][x] = TYP[typ][0] in WALLISH
        for y in range(self.h):
            for x in range(self.w):
                if self.t[y][x][0] == "door":
                    self.t[y][x] = ("doorway", None)  # D_NODOOR: C clears the door mask

    def horizontal(self, x, y):
        """sp_lev.c set_door_orientation: is the door in a wall running east to west?"""
        def w(a, b):
            return 0 <= a < self.w and 0 <= b < self.h and self.wallish[b][a]
        l, r, u, d = w(x - 1, y), w(x + 1, y), w(x, y - 1), w(x, y + 1)
        if not (l or r or u or d):
            l, r, u, d = (x - 1 < 0, x + 1 >= self.w, y - 1 < 0, y + 1 >= self.h)
        return (l or r) and not (u and d)

    def inside(self, x, y):
        return 0 <= x < self.w and 0 <= y < self.h


ALIGN = {"law": "lawful", "neutral": "neutral", "chaos": "chaotic", "noalign": "unaligned"}
DOOR_STATE = {"closed": "closed", "locked": "closed", "random": "closed", "open": "open",
              "nodoor": "doorway", "broken": "doorway", "secret": "secret"}


def apply_calls(grid, found, skipped):
    """Mutates grid; returns the up stairs/ladder square, if any."""
    up = None
    for name, args in found:
        c = coords(args, name)
        if c is None:
            skipped[f"{name}: coordinates not literal"] = skipped.get(f"{name}: coordinates not literal", 0) + 1
            continue
        x, y, rest = c
        if not grid.inside(x, y):
            skipped[f"{name}: outside the map"] = skipped.get(f"{name}: outside the map", 0) + 1
            continue
        if name in ("stair", "ladder"):
            d = rest if rest in ("up", "down") else (re.search(r'dir\s*=\s*"(\w+)"', args) or [0, None])[1]
            if d not in ("up", "down"):
                skipped[f"{name}: direction not literal"] = skipped.get(f"{name}: direction not literal", 0) + 1
                continue
            grid.t[y][x] = ("floor", {"kind": name + ("s" if name == "stair" else ""), "up": d == "up", "branch": False})
            if d == "up" and up is None:
                up = (x, y)
        elif name == "feature":
            kind = rest if rest in ("fountain", "sink", "throne") else None
            if kind is None:
                continue  # trees, graves and the like: not read
            grid.t[y][x] = ("floor", {"kind": kind})
        elif name == "altar":
            a = re.search(r'align\s*=\s*"(\w+)"', args)
            t = re.search(r'type\s*=\s*"(\w+)"', args)
            align = "other" if t and t.group(1) == "sanctum" else ALIGN.get(a.group(1)) if a else None
            if align is None:
                skipped["altar: alignment random or relative, drawn unaligned"] = \
                    skipped.get("altar: alignment random or relative, drawn unaligned", 0) + 1
                align = "unaligned"
            grid.t[y][x] = ("floor", {"kind": "altar", "align": align})
        elif name == "door":
            st = re.search(r'"(\w+)"', args if not args.lstrip().startswith("{") else
                           (re.search(r'state\s*=\s*("\w+")', args) or [0, ""])[1])
            state = DOOR_STATE.get(st.group(1)) if st else None
            if state is None or not grid.wallish[y][x]:
                why = "door: state not literal" if state is None else "door: not on a wall"
                skipped[why] = skipped.get(why, 0) + 1
                continue
            if state == "secret":
                grid.t[y][x] = ("wall", None)
            elif state == "doorway":
                grid.t[y][x] = ("doorway", None)
            else:
                grid.t[y][x] = ("door", state == "open")
    return up


def cell(grid, x, y):
    """The Cell of grid square (x, y) as the contract's JSON."""
    terr, extra = grid.t[y][x]
    c = {}
    if terr in ("floor", "rock", "wall", "doorway", "corridor", "pool", "ice", "lava", "lava_wall",
                "air", "cloud", "water", "tree", "bars"):
        c["terrain"] = {"kind": terr}
    elif terr == "door":
        axis = "east_west" if grid.horizontal(x, y) else "north_south"
        c["terrain"] = {"kind": "door", "open": bool(extra), "wall": axis}
    c.update(seen=True, lit=True)
    if terr == "floor" and extra:
        f = {"kind": extra} if isinstance(extra, str) else dict(extra)
        if f["kind"] == "stairs":
            f = {"kind": "stairs", "up": f["up"], "branch": False}
        elif f["kind"] == "ladder":
            f = {"kind": "ladder", "up": f["up"], "branch": False}
        c["feature"] = f
    return c


def scene(grid, up, key, theme):
    w, h = grid.w + 2, grid.h + 2
    cells = []
    for y in range(h):
        for x in range(w):
            inner = 1 <= x <= grid.w and 1 <= y <= grid.h
            cells.append(cell(grid, x - 1, y - 1) if inner else {"terrain": {"kind": "rock"}, "seen": True, "lit": True})
    if up:
        hero = (up[0] + 1, up[1] + 1)
    else:
        spots = [(x, y) for y in range(grid.h) for x in range(grid.w)
                 if grid.t[y][x][0] in ("floor", "doorway", "corridor", "ice", "air")]
        if not spots:
            return None
        hero = (spots[0][0] + 1, spots[0][1] + 1)
    return {"contract": CONTRACT, "seq": 1, "turn": 0,
            "level": {"key": key, "width": w, "height": h, "theme": theme},
            "cells": cells, "hero": {"at": list(hero)}, "hud": {}}


def build(src):
    table = chr2typ(src)
    for typ in set(table.values()):
        assert typ in TYP, f"a map character of C's table, {typ}, has no meaning here"
    files, index, skips = {}, [], []
    for path in sorted((Path(src) / "dat").glob("*.lua")):
        raw = path.read_text()
        if "des.map" not in raw:
            continue
        stem = path.stem
        if stem == "themerms":
            skips.append({"file": stem, "reason": "19 themed rooms drawn into a random room by Lua code"})
            continue
        text = strip_comments(raw)
        found = calls(text)
        maps = [i for i, c in enumerate(found) if c[0] == "map"]
        for n, mi in enumerate(maps):
            nxt = maps[n + 1] if n + 1 < len(maps) else len(found)
            rows, note = map_of(found[mi][2])
            name = stem if len(maps) == 1 else f"{stem}-{n + 1}"
            if rows is None:
                skips.append({"file": name, "reason": note})
                continue
            grid, skipped = Grid(rows, table), {}
            up = apply_calls(grid, [(c[0], c[2]) for c in found[mi + 1:nxt]], skipped)
            theme = theme_of(stem)
            sc = scene(grid, up, 1000 + len(index), theme)
            if sc is None:
                skips.append({"file": name, "reason": "no square to stand on"})
                continue
            files[OUT / f"{name}.json"] = json.dumps(sc, separators=(",", ":")) + "\n"
            index.append({"name": name, "source": f"dat/{path.name}", "theme": theme,
                          "width": sc["level"]["width"], "height": sc["level"]["height"],
                          "hero": sc["hero"]["at"], "skipped": skipped,
                          **({"notes": note} if note else {})})
    doc = {"about": "Square (x, y) of a scene is map square (x - 1, y - 1) of the des.map: a ring of rock one square wide surrounds it.",
           "maps": index, "not_written": skips}
    files[OUT / "index.json"] = json.dumps(doc, indent=1) + "\n"
    return files, index, skips


def main():
    a = arg_parser(__doc__).parse_args()
    files, index, skips = build(a.nethack_src)
    if a.check:
        have = set(OUT.glob("*.json")) if OUT.exists() else set()
        bad = [p for p, t in files.items() if not p.exists() or p.read_text() != t]
        bad += sorted(have - set(files))
        for p in bad:
            print(f"differs: {p}", file=sys.stderr)
        sys.exit(1 if bad else 0)
    OUT.mkdir(exist_ok=True)
    for p in OUT.glob("*.json"):
        p.unlink()
    for p, t in files.items():
        p.write_text(t)
    print(f"{len(index)} maps written, {len(skips)} not written")
    for s in skips:
        print("  skipped", s["file"], "-", s["reason"])


if __name__ == "__main__":
    main()
