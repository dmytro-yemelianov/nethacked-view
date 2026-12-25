"""Retouches of raw pictures, before `generate.py --reprocess`.

    python3 -I tools/sprites/retouch.py wash IN OUT
    python3 -I tools/sprites/retouch.py tone IN OUT R G B

`wash` makes everything that is tinted with the magenta ground (a shadow on it,
the light through a string) plain ground, and all but the largest piece. `tone` multiplies the colours of what
is not ground: an orc's bow becomes a hunter's or an elf's. Needs Pillow.
"""

import sys

GROUND = (255, 0, 255)


def magenta(p):
    return min(p[0], p[2]) - p[1] > 24


def largest(px, width):
    left, best = {i for i, p in enumerate(px) if p != GROUND}, set()
    while left:
        piece, edge = set(), [left.pop()]
        while edge:
            i = edge.pop()
            piece.add(i)
            for j in (i - 1, i + 1, *(i + d + s for d in (-width, width) for s in (-1, 0, 1))):
                if j in left:
                    left.remove(j)
                    edge.append(j)
        best = max(best, piece, key=len)
    return [p if i in best else GROUND for i, p in enumerate(px)]


def main(how, src, out, *tone):
    from PIL import Image

    im = Image.open(src).convert("RGB")
    tone = [float(t) for t in tone] or [1.0, 1.0, 1.0]
    px = [
        GROUND if magenta(p) else tuple(min(255, int(v * k)) for v, k in zip(p, tone))
        for p in im.get_flattened_data()
    ]
    im.putdata(largest(px, im.width) if how == "wash" else px)
    im.save(out)


if __name__ == "__main__":
    main(*sys.argv[1:])
