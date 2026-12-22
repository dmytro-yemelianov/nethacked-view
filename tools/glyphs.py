#!/usr/bin/env python3
"""Writes glyphs/looks.toml and glyphs/terrain.toml from NetHack's tables.

looks.toml has one row per look key of the contract's grammar (look.rs):
`mon:<name>`, `obj:<class>:<appearance or name>`. `body:<name>` and
`statue:<name>` have no rows: they reuse the monster's row. The objects
"corpse" and "statue" are what a pack or a hand holds, where the contract
wants an `obj:` key. The last rows are C's generic objects, seen from afar.

The `mon:` and `obj:` keys go to the contract too, crates/nethacked-scene/src/keys.txt.

terrain.toml has one row per Terrain, Feature, Trap, Ray and Blast of the
contract (scene.rs, effect.rs), with C's symbol name, its `ch` and `color`.

Inputs: --data (data/nethack-5.0 of NetHackED) and --nethack-src (NetHack's
C tree). Neither exists in CI, so `--check` (rebuild in memory, exit 1 when
the committed files differ) runs only locally.
"""
import re
import sys
from pathlib import Path

from nhdata import (ROOT, arg_parser, check_files, colors, contract_enum, generics, load_toml,
                    monster_sex, write_rows)

SIZES = {"human": "medium"}  # MZ_HUMAN is MZ_MEDIUM (permonst.h)


def looks(data, src):
    col = colors(data)
    rows, index = [], {}
    for m in load_toml(data, "monsters", "monster"):
        key = "mon:" + m["name"]
        row = {"key": key, "ch": m["glyph"], "color": col[m["color"]],
               "size": SIZES.get(m["size"], m["size"]),
               "flies": "fly" in m.get("flags1", []), "sexes": monster_sex(m)}
        if key in index:  # a were-creature: its animal form shares the name
            index[key].setdefault("also_ch", []).append(m["glyph"])
            continue
        index[key] = row
        rows.append(row)
    first = {}
    for o in load_toml(data, "objects", "object"):
        # SC01 to SC20 (the scroll labels) have an appearance and no name
        names = [o[k] for k in ("name", "appearance") if k in o]
        for n in dict.fromkeys(names):
            key = f"obj:{o['class']}:{n}"
            if key in index:
                index[key].setdefault("shares", [first[key]]).append(o.get("name", o["id"]))
                continue
            row = {"key": key, "ch": o["glyph"], "color": col[o["color"]],
                   "class": o["class"], "material": o["material"]}
            index[key], first[key] = row, o.get("name", o["id"])
            rows.append(row)
    glyph = {r["class"]: r["ch"] for r in rows if "class" in r}
    glyph["illobj"] = "]"  # defsym.h ILLOBJ_CLASS
    for desc, cls in [("strange object", "illobj")] + generics(src):
        key = f"obj:{cls}:{desc}"
        if key not in index:
            index[key] = {"key": key, "ch": glyph[cls], "color": col["gray"], "class": cls}
            rows.append(index[key])
    return rows


def parse_enum_colors(src):
    """display.h's zap_color_*, explode_color_*, altar_color_*: name -> CLR_ constant.

    The altar colours sit in a #if USE_GENERAL_ALTAR_COLORS / #else: the macro is
    defined nowhere in the tree, so the #else branch counts.
    """
    text = (Path(src) / "include/display.h").read_text()
    for p in (Path(src) / "include").glob("*.h"):
        assert "define USE_GENERAL_ALTAR_COLORS" not in p.read_text(), p
    text = re.sub(r"#if defined\(USE_GENERAL_ALTAR_COLORS\).*?#else(.*?)#endif", r"\1", text, flags=re.S)
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    hi_zap = re.search(r"#define HI_ZAP (\w+)", (Path(src) / "include/color.h").read_text()).group(1)
    out = {}
    for name, val in re.findall(r"\b((?:zap|explode|altar)_color_\w+)\s*=\s*(\w+)", text):
        out[name] = hi_zap if val == "HI_ZAP" else val
    return out


def clr(name, col):
    return col[name.removeprefix("CLR_").lower()]


def terrain(data, src):
    col = colors(data)
    sym = {s["id"]: s for s in load_toml(data, "map_symbols", "map_symbol")}
    ec = parse_enum_colors(src)

    def row(key, sid, note=None, **extra):
        s = sym.get(sid)
        r = {"key": key, "sym": sid}
        if s is None:
            r.update(ch="", color=0, note=note or f"C has no symbol {sid}")
        else:
            r.update(ch=s["symbol"], color=col[s.get("color", "no_color")])
        r.update(extra)
        if note and s is not None:
            r["note"] = note
        return r

    rows = [row("terrain:rock", "S_stone"),
            row("terrain:wall", "S_vwall", note="one of eleven shapes, S_vwall to S_trwall",
                shapes=["S_vwall", "S_hwall", "S_tlcorn", "S_trcorn", "S_blcorn", "S_brcorn",
                        "S_crwall", "S_tuwall", "S_tdwall", "S_tlwall", "S_trwall"]),
            row("terrain:doorway", "S_ndoor"),
            row("terrain:door:open:north_south", "S_vodoor"),
            row("terrain:door:open:east_west", "S_hodoor"),
            row("terrain:door:closed:north_south", "S_vcdoor"),
            row("terrain:door:closed:east_west", "S_hcdoor"),
            row("terrain:bars", "S_bars"), row("terrain:tree", "S_tree"),
            row("terrain:floor", "S_room", also=["S_darkroom", "S_engroom"]),
            row("terrain:corridor", "S_corr", also=["S_litcorr", "S_engrcorr"]),
            row("terrain:pool", "S_pool"), row("terrain:ice", "S_ice"),
            row("terrain:lava", "S_lava"), row("terrain:lava_wall", "S_lavawall"),
            row("terrain:drawbridge:open:north_south", "S_vodbridge"),
            row("terrain:drawbridge:open:east_west", "S_hodbridge"),
            row("terrain:drawbridge:closed:north_south", "S_vcdbridge"),
            row("terrain:drawbridge:closed:east_west", "S_hcdbridge"),
            row("terrain:air", "S_air"), row("terrain:cloud", "S_cloud"),
            row("terrain:water", "S_water")]
    for up in ("up", "down"):
        rows.append(row(f"feature:stairs:{up}", "S_%sstair" % ("up" if up == "up" else "dn")))
        rows.append(row(f"feature:stairs:{up}:branch", "S_br%sstair" % ("up" if up == "up" else "dn")))
    for up in ("up", "down"):
        rows.append(row(f"feature:ladder:{up}", "S_%sladder" % ("up" if up == "up" else "dn")))
        rows.append(row(f"feature:ladder:{up}:branch", "S_br%sladder" % ("up" if up == "up" else "dn")))
    for a in ("unaligned", "chaotic", "neutral", "lawful", "other"):
        r = row(f"feature:altar:{a}", "S_altar",
                note="C has one symbol for all altars; display.c altarcolors[] sets the colour")
        r["color"] = clr(ec[f"altar_color_{a}"], col)
        rows.append(r)
    rows += [row("feature:grave", "S_grave"), row("feature:throne", "S_throne"),
             row("feature:sink", "S_sink"), row("feature:fountain", "S_fountain")]
    root = ROOT
    for t in contract_enum(root, "Trap"):
        rows.append(row(f"trap:{t}", "S_" + t))
    beams = ["S_vbeam", "S_hbeam", "S_lslant", "S_rslant"]
    zap = {"magic_missile": "missile", "fire": "fire", "cold": "frost", "sleep": "sleep",
           "death": "death", "lightning": "lightning", "poison_gas": "poison_gas", "acid": "acid"}
    for r in contract_enum(root, "Ray"):
        rows.append({"key": f"ray:{r}", "sym": beams[0], "syms": beams,
                     "ch": "".join(sym[b]["symbol"] for b in beams),
                     "color": clr(ec[f"zap_color_{zap[r]}"], col),
                     "note": "four symbols by direction; display.c zapcolors[] sets the colour"})
    expl = ["S_expl_" + p for p in ("tl", "tc", "tr", "ml", "mc", "mr", "bl", "bc", "br")]
    for b in contract_enum(root, "Blast"):
        rows.append({"key": f"blast:{b}", "sym": expl[0], "syms": expl,
                     "ch": "".join(sym[e]["symbol"] for e in expl),
                     "color": clr(ec[f"explode_color_{b}"], col),
                     "note": "nine symbols for the 3 x 3 squares; display.c explodecolors[] sets the colour"})
    return rows


HEAD_L = ("# The look keys of the contract (look.rs), from NetHack 5.0's tables.\n"
          "# GENERATED by tools/glyphs.py; do not edit by hand.\n"
          "# `shares` lists the objects that look alike (one key); `also_ch` is a were-creature's animal form.\n")
HEAD_T = ("# One row per Terrain, Feature, Trap, Ray and Blast of the contract, with C's symbol.\n"
          "# GENERATED by tools/glyphs.py; do not edit by hand.\n")


def build(data, src):
    rows = looks(data, src)
    return {str(ROOT / "glyphs/looks.toml"): write_rows(HEAD_L, "look", rows),
            str(ROOT / "crates/nethacked-scene/src/keys.txt"):
                "".join(k + "\n" for k in sorted(r["key"] for r in rows)),
            str(ROOT / "glyphs/terrain.toml"): write_rows(HEAD_T, "row", terrain(data, src))}


def main():
    a = arg_parser(__doc__).parse_args()
    files = build(a.data, a.nethack_src)
    if a.check:
        sys.exit(0 if check_files(files) else 1)
    for p, t in files.items():
        Path(p).parent.mkdir(exist_ok=True)
        Path(p).write_text(t)
        print(f"{p}: {t.count('[[') or t.count(chr(10))} rows")


if __name__ == "__main__":
    main()
