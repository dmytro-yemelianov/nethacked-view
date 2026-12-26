"""Retouches of raw pictures, before `generate.py --reprocess`.

    python3 -I tools/sprites/retouch.py wash IN OUT
    python3 -I tools/sprites/retouch.py cut IN OUT
    python3 -I tools/sprites/retouch.py tone IN OUT R G B

`wash` makes the ground plain, and all but the largest piece: what is joined to
the picture's edges and has the ground's hue, and all that is tinted magenta (a
shadow, the light through a string). `cut` is for what is violet itself: it goes
by the ground's own hue alone, and makes the violet a little greyer, or it would
be taken for a fringe of the ground later. `tone` multiplies the colours of what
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


def hue(p):
    s = sum(p) or 1
    return p[0] / s, p[1] / s, p[2] / s


def ground(px, width, near=0.085):
    """The pixels that are the ground: of its hue and joined to the edge, or
    very near its hue wherever they are."""
    high = len(px) // width
    rim = [x + y * width for y in (0, high - 1) for x in range(width)]
    rim += [x + y * width for x in (0, width - 1) for y in range(high)]
    hues = sorted(hue(px[i]) for i in rim)
    mid = tuple(sorted(h[c] for h in hues)[len(hues) // 2] for c in range(3))

    def like(i, near=near):
        return sum(px[i]) > 45 and sum((a - b) ** 2 for a, b in zip(hue(px[i]), mid)) < near**2

    seen = set(rim)
    edge = list(seen)
    while edge:
        i = edge.pop()
        x = i % width
        for j in (i - 1 if x else -1, i + 1 if x < width - 1 else -1, i - width, i + width):
            if 0 <= j < len(px) and j not in seen and like(j):
                seen.add(j)
                edge.append(j)
    return seen | {i for i in range(len(px)) if like(i, near * 0.35)}


def greyer(p):
    return (p[0], max(p[1], min(p[0], p[2]) - 20), p[2])


def main(how, src, out, *tone):
    from PIL import Image

    im = Image.open(src).convert("RGB")
    px = list(im.get_flattened_data())
    if how == "tone":
        tone = [float(t) for t in tone]
        px = [
            GROUND if magenta(p) else tuple(min(255, int(v * k)) for v, k in zip(p, tone))
            for p in px
        ]
    else:
        off = ground(px, im.width)
        if how == "cut":
            px = [greyer(p) for p in px]
        px = [GROUND if i in off or magenta(p) else p for i, p in enumerate(px)]
        px = largest(px, im.width)
    im.putdata(px)
    im.save(out)


if __name__ == "__main__":
    main(*sys.argv[1:])
