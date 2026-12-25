"""The feet that kick, made from pictures of a standing leg
(crates/nethacked-view/hands/README.md): turned so that the toes are up and
the sole ahead, the leg bent away from the shin, the skin of every race.

    python3 -I tools/sprites/feet.py RAW_DIR OUT_DIR ART_BINARY

RAW_DIR has foot-bare.png, foot-boot.png and foot-steel.png; OUT_DIR gets the
`.hand` files. A shoe covers the bare foot's leg from where it ends.
Needs Pillow.
"""

import math
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from races import CLEAR, KINDS, is_green  # noqa: E402

SIDE = 1200
MID = SIDE // 2
# ankle: where the leg turns; turn: degrees clockwise that bring the toes up;
# bend: how much further the leg goes; top: the leg's first row; size: the
# hand's pixels to one of the picture's.
VIEWS = {
    "bare": dict(ankle=(309, 264), turn=118, bend=14, top=2, size=0.158),
    "boot": dict(ankle=(280, 344), turn=76, bend=54, top=96, size=0.200),
    "steel": dict(ankle=(284, 402), turn=90, bend=40, top=58, size=0.200),
}
# The picture's skin is pinker than the hands'.
PALER = (0.96, 1.0, 0.78)
# The low shoe is the boot up to this far above the ankle.
LOW = 26
# How far along the leg the bend is spread, and how far a bare leg goes on.
BENT = 90
LONGER = 420


def kicked(src, view, wide=1.0, high=None, longer=0):
    """The leg of `src` as it kicks, its ankle in the middle; `wide` is the
    width of the shin to the picture's, `high` where the shoe ends."""
    from PIL import Image

    out = Image.new("RGBA", (SIDE, SIDE), CLEAR)
    get, put = src.load(), out.load()
    (ax, ay), top = view["ankle"], view["top"]
    if high is not None:
        top = ay - high
    turn, bend = math.radians(view["turn"]), math.radians(view["bend"])
    step = 0.5
    # the leg's path from the ankle, upright: where it is, and which way it goes
    path, x, y = [], 0.0, 0.0
    for i in range(int((ay - top + longer) / step)):
        t = min(1, i * step / BENT)
        a = bend * t * t * (3 - 2 * t)
        path.append((x, y, a))
        x, y = x + math.sin(a) * step, y - math.cos(a) * step
    sin, cos = math.sin(turn), math.cos(turn)

    def lay(x, y, rgb):
        px, py = int(MID + x * cos - y * sin), int(MID + x * sin + y * cos)
        if 0 <= px < SIDE and 0 <= py < SIDE:
            put[px, py] = rgb + (255,)

    def row(sy, at):
        t = min(1, max(0, (ay - sy) / BENT))
        w = 1 + (wide - 1) * t
        for i in range(int(src.width / step)):
            sx = i * step
            p = get[int(sx), int(max(sy, top))]
            if not is_green(p):
                lay(*at((sx - ax) * w), (p[0], min(p[1], p[0]) if p[0] > p[2] + 8 else p[1], p[2]))

    for i, (x, y, a) in enumerate(path):
        row(ay - i * step, lambda dx, x=x, y=y, a=a: (x + dx * math.cos(a), y + dx * math.sin(a)))
    for i in range(int((src.height - ay) / step)):
        row(ay + i * step, lambda dx, i=i: (dx, i * step))
    return out


def toned(im, tone):
    bands = im.split()
    from PIL import Image

    return Image.merge("RGBA", [b.point(lambda v, k=k: min(255, int(v * k))) for b, k in zip(bands, tone)] + [bands[3]])


def main(raw, out, art):
    from PIL import Image

    def bake(im, name, size, *opts):
        with tempfile.NamedTemporaryFile(suffix=".png") as f:
            im.save(f.name)
            at = ["--fist", f"{MID},{MID}", "--scale", f"{size:.4f}", *opts]
            subprocess.run([art, "--mode", "hand", *at, f.name, "--out", str(Path(out) / f"{name}.hand")], check=True)

    src = {name: Image.open(Path(raw) / f"foot-{name}.png").convert("RGB") for name in VIEWS}
    for who, kind in KINDS.items():
        im = kicked(src["bare"], VIEWS["bare"], wide=(1 + kind["forearm"]) / 2, longer=LONGER)
        size = VIEWS["bare"]["size"] * (kind["size"] / 0.16) ** 0.5
        bake(toned(im, [k * p for k, p in zip(kind["tone"], PALER)]), f"{who}-foot", size, "--cover", kind["cover"])
    boot, steel = VIEWS["boot"], VIEWS["steel"]
    bake(kicked(src["boot"], boot), "boot", boot["size"], "--cover", "leather", "--light", "1.1")
    bake(kicked(src["boot"], boot, high=LOW), "shoe", boot["size"], "--cover", "leather", "--light", "1.1")
    bake(kicked(src["steel"], steel), "steel-boot", steel["size"], "--cover", "steel", "--light", "1.0")


if __name__ == "__main__":
    main(*sys.argv[1:])
