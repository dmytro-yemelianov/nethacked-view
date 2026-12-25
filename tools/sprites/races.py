"""The hands of the other races and of women, made from the two pictures of a
man's arm (crates/nethacked-view/hands/README.md): wider or thinner, of another
skin, with a dwarf's hair and an orc's claws.

    python3 -I tools/sprites/races.py RAW_DIR OUT_DIR ART_BINARY

RAW_DIR has hand-skin-grip.png and hand-skin-back.png; OUT_DIR gets the
`.hand` files. Needs Pillow.
"""

import random
import subprocess
import sys
import tempfile
from pathlib import Path

CLEAR = (0, 0, 0, 0)
# The middle of the fist, the arm's middle, and how the art tool turns each.
VIEWS = {
    "grip": {"fist": (262, 170), "arm": 252, "wrist": 262, "opts": ["--turn", "-45"]},
    "back": {"fist": (268, 175), "arm": 256, "wrist": 268, "opts": ["--mirror", "--turn", "-30"]},
}
# fist and forearm: their widths to a man's; size: of the whole; tone: what red,
# green and blue are multiplied by; cover: the ramps of the art tool.
KINDS = {
    "human": dict(fist=1.0, forearm=1.0, size=0.160, tone=(1, 1, 1), cover="skin"),
    "human-f": dict(fist=0.90, forearm=0.74, size=0.146, tone=(1.08, 1.12, 1.14), cover="skin"),
    "elf": dict(fist=0.86, forearm=0.72, size=0.160, tone=(1.08, 1.27, 1.32), cover="elf"),
    "elf-f": dict(fist=0.80, forearm=0.62, size=0.148, tone=(1.14, 1.36, 1.42), cover="elf"),
    "dwarf": dict(fist=1.24, forearm=1.45, size=0.158, tone=(0.98, 0.84, 0.76), cover="skin", hair=260),
    "dwarf-f": dict(fist=1.14, forearm=1.22, size=0.150, tone=(1.04, 0.94, 0.88), cover="skin"),
    "gnome": dict(fist=0.98, forearm=0.76, size=0.132, tone=(0.86, 0.80, 0.66), cover="gnome"),
    "gnome-f": dict(fist=0.94, forearm=0.70, size=0.124, tone=(1.02, 0.96, 0.82), cover="gnome"),
    "orc": dict(fist=1.10, forearm=1.32, size=0.170, tone=(0.42, 0.80, 0.46), cover="orc", claws=True),
    "orc-f": dict(fist=0.96, forearm=0.98, size=0.156, tone=(0.50, 0.96, 0.56), cover="orc", claws=True),
}
# Where the nails of the thumb and the fingers are, and which way they point.
CLAWS = {
    "grip": [((318, 128), (-34, 6)), ((226, 160), (6, 24)), ((250, 166), (6, 24)), ((275, 166), (4, 24))],
    "back": [((366, 162), (8, -34))],
}


def is_green(p):
    return p[1] > p[0] + 6 and p[1] > p[2] + 10


def shaped(src, view, kind):
    """`src` with the fist and the forearm of the kind's widths."""
    from PIL import Image

    w, h = src.size
    out = Image.new("RGBA", src.size, CLEAR)
    get, put = src.load(), out.load()
    wrist = view["wrist"]
    for y in range(h):
        t = min(1, max(0, (y - wrist + 30) / 90))
        t = t * t * (3 - 2 * t)
        wide = kind["fist"] + (kind["forearm"] - kind["fist"]) * t
        mid = view["fist"][0] + (view["arm"] - view["fist"][0]) * t
        for x in range(w):
            sx = round(mid + (x - mid) / wide)
            if 0 <= sx < w and not is_green(get[sx, y]):
                r, g, b = get[sx, y]
                g = min(g, r)
                put[x, y] = tuple(min(255, int(v * k)) for v, k in zip((r, g, b), kind["tone"])) + (255,)
    return out


def hairy(im, view, strokes):
    """Short dark strokes down the forearm."""
    from PIL import ImageDraw

    rnd = random.Random(5)
    draw = ImageDraw.Draw(im)
    for _ in range(strokes):
        x, y = rnd.randrange(im.width), rnd.randrange(view["wrist"] + 10, im.height)
        if im.getpixel((x, y)) == CLEAR:
            continue
        end = (x + rnd.randint(-5, 5), min(im.height - 1, y + rnd.randint(14, 30)))
        if im.getpixel((min(max(end[0], 0), im.width - 1), end[1])) != CLEAR:
            draw.line([(x, y), end], fill=(112, 62, 30, 255), width=4)


def clawed(im, name, view, kind):
    from PIL import ImageDraw

    draw = ImageDraw.Draw(im)
    for (x, y), (dx, dy) in CLAWS[name]:
        x = view["fist"][0] + (x - view["fist"][0]) * kind["fist"]
        side = (-dy * 0.3, dx * 0.3)
        base = [(x + side[0], y + side[1]), (x - side[0], y - side[1])]
        draw.polygon([*base, (x + dx, y + dy)], fill=(44, 40, 30, 255))


def main(raw, out, art):
    from PIL import Image

    for name, view in VIEWS.items():
        src = Image.open(Path(raw) / f"hand-skin-{name}.png").convert("RGB")
        for who, kind in KINDS.items():
            im = shaped(src, view, kind)
            if "hair" in kind:
                hairy(im, view, kind["hair"])
            if "claws" in kind:
                clawed(im, name, view, kind)
            with tempfile.NamedTemporaryFile(suffix=".png") as f:
                im.save(f.name)
                fist = "{},{}".format(*view["fist"])
                opts = ["--fist", fist, *view["opts"], "--scale", str(kind["size"]), "--cover", kind["cover"]]
                to = Path(out) / f"{who}-{name}.hand"
                subprocess.run([art, "--mode", "hand", *opts, f.name, "--out", str(to)], check=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
