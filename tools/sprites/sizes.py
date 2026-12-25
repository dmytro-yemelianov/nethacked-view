"""How big each thing is in the world: its longest side, in squares. A square
is as high as a man and a bit, and its walls have 64 pixels; a thing's picture
is cut down to as many. None is smaller than `LEAST`, to be found on a floor."""

LEAST = 0.17
CLASSES = {
    "weapon": 0.55,
    "armor": 0.36,
    "food": 0.24,
    "potion": 0.24,
    "scroll": 0.26,
    "spbook": 0.32,
    "wand": 0.32,
    "ring": LEAST,
    "amulet": 0.2,
    "gem": LEAST,
    "coin": 0.24,
    "tool": 0.3,
    "chain": 0.3,
    "ball": 0.36,
    "venom": 0.2,
}
# By the last word of the name, or the whole of it.
SMALL = {
    "dagger": 0.32, "knife": 0.3, "athame": 0.32, "scalpel": 0.26, "stiletto": 0.3, "dart": 0.26,
    "shuriken": 0.2, "star": 0.2, "arrow": 0.4, "ya": 0.4, "bolt": 0.3, "bullwhip": 0.36,
    "sling": 0.3, "boomerang": 0.34, "hose": 0.4, "worm tooth": 0.26, "crysknife": 0.32,
    "short sword": 0.44, "scimitar": 0.5, "aklys": 0.36, "mace": 0.44, "club": 0.46,
    "axe": 0.46, "morning star": 0.46, "crossbow": 0.44,
    "helmet": 0.26, "helm": 0.26, "hat": 0.26, "cap": 0.24, "pot": 0.24, "fedora": 0.24,
    "gloves": 0.24, "gauntlets": 0.24, "boots": 0.3, "shoes": 0.26, "shirt": 0.36,
    "small shield": 0.38, "wooden shield": 0.38,
    "apple": LEAST, "orange": LEAST, "pear": 0.18, "egg": LEAST, "meatball": LEAST, "garlic": LEAST,
    "cookie": LEAST, "leaf": 0.18, "wolfsbane": 0.24, "banana": 0.2, "tin": 0.18, "meat ring": LEAST,
    "bar": 0.2, "jelly": 0.18, "whistle": LEAST, "key": 0.18, "pick": 0.18, "card": LEAST,
    "candle": 0.2, "lenses": 0.18, "marker": 0.18, "blindfold": 0.2, "opener": 0.18, "bell": 0.2,
    "grease": 0.2, "figurine": 0.24, "stethoscope": 0.24,
}
BIG = {
    "two-handed sword": 0.72, "tsurugi": 0.72, "long samurai sword": 0.72, "quarterstaff": 0.7, "staff": 0.7,
    "spear": 0.66, "javelin": 0.6, "trident": 0.68, "bow": 0.56, "yumi": 0.6, "lance": 0.85,
    "dwarvish mattock": 0.62, "broad pick": 0.62, "battle-axe": 0.6, "double-headed axe": 0.6,
    "mail": 0.46, "armor": 0.46, "scales": 0.5, "cloak": 0.46, "robe": 0.48,
    "large shield": 0.52, "roundshield": 0.5, "round shield": 0.5, "shield": 0.46,
    "enormous meatball": 0.45, "melon": 0.28, "ration": 0.26, "pie": 0.26,
    "chest": 0.46, "large box": 0.46, "ice box": 0.5, "bag": 0.34, "saddle": 0.4, "drum": 0.34, "harp": 0.4,
    "pick-axe": 0.5, "unicorn horn": 0.4, "flute": 0.3, "beartrap": 0.4, "land mine": 0.32, "orb": 0.26,
    "candelabrum": 0.36, "grappling hook": 0.4, "lantern": 0.28,
}
NAMES = SMALL | BIG
# C's objects.h: the polearms have a pole of the same length.
POLES = (
    "partisan", "ranseur", "spetum", "glaive", "halberd", "bardiche", "voulge", "fauchard", "guisarme",
    "bill-guisarme", "lucern hammer", "bec de corbin", "naginata", "polearm", "poleaxe", "hilted", "fork",
    "pole cleaver", "pole sickle", "pruning hook", "beaked polearm", "hooked polearm", "crescent",
)


def size_of(key):
    """The longest side of `obj:<class>:<name>`, in squares."""
    _, cls, name = (key.split(":", 2) + ["", ""])[:3]
    if cls == "weapon" and any(p in name for p in POLES):
        return 0.85
    for known in sorted(NAMES, key=len, reverse=True):
        if name == known or name.endswith(" " + known):
            return NAMES[known]
    return CLASSES.get(cls, 0.35)
