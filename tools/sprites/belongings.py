"""What each potion, wand and tool looks like, for the prompts. The keys are
the looks the game tells of: what a thing is called before it is known, for a
known one too, and the name of a thing that has no other."""

FLASKS = (
    "round-bellied glass flask with a long neck and a cork",
    "small square glass bottle with a cork",
    "tall slim glass vial with a cork",
    "wide conical glass flask with a cork",
    "teardrop glass bottle with a short neck and a cork",
)
LIQUIDS = {
    "pink": "bright pink liquid",
    "orange": "bright orange liquid",
    "yellow": "bright yellow liquid",
    "emerald": "deep emerald green liquid",
    "dark green": "very dark green liquid",
    "cyan": "bright cyan liquid",
    "sky blue": "pale sky blue liquid",
    "brilliant blue": "vivid deep blue liquid",
    "magenta": "dark violet liquid",
    "purple-red": "dark wine red liquid",
    "puce": "dull brownish red liquid",
    "milky": "opaque white milk",
    "swirly": "blue and white liquid turning in a spiral swirl",
    "bubbly": "pale blue liquid full of big round bubbles",
    "smoky": "gray smoke, wisps of smoke inside",
    "cloudy": "white and gray cloudy liquid",
    "effervescent": "pale green liquid with many tiny rising bubbles",
    "black": "pitch black liquid",
    "golden": "shining liquid gold",
    "brown": "brown ale with foam on top",
    "fizzy": "yellow-green liquid with fizzing foam at the top",
    "dark": "nearly black dark purple liquid",
    "white": "plain white liquid",
    "murky": "murky brown-green swamp water with specks in it",
    "clear": "clear colorless water",
}
POTIONS = {
    look: f"One {FLASKS[i % len(FLASKS)]}, filled with {liquid}, a white highlight on the glass"
    for i, (look, liquid) in enumerate(LIQUIDS.items())
}

WAND = "One short straight magic wand standing upright, {looks}, no star"
WANDS = {
    look: WAND.format(looks=looks)
    for look, looks in {
        "glass": "clear pale blue glass rod with a round glass tip",
        "balsa": "very pale plain light wood, simple",
        "crystal": "faceted white crystal rod, a big crystal point at the tip",
        "maple": "smooth honey colored maple wood with a turned handle",
        "pine": "yellow knotty pine wood, rough",
        "redwood": "deep red polished wood with a carved handle",
        "oak": "thick brown oak wood with visible grain",
        "ebony": "polished black ebony wood with a silver ring",
        "marble": "white marble rod with gray veins",
        "tin": "plain dull light gray tin rod with ribs",
        "brass": "shining yellow brass rod with rings",
        "copper": "shining reddish copper rod with rings",
        "silver": "bright polished silver rod, engraved",
        "platinum": "pale white metal rod, a round knob at the tip",
        "iridium": "silver-white metal rod with a faint rainbow shine",
        "zinc": "bluish gray metal rod, matte",
        "aluminum": "smooth light silver-gray metal tube",
        "uranium": "dark gray metal rod glowing yellow-green at the tip",
        "iron": "black wrought iron rod, twisted",
        "steel": "polished blue-gray steel rod with a sharp tip",
        "hexagonal": "thick six-sided gray metal rod with flat faces",
        "short": "very short thick stubby gray metal rod",
        "runed": "gray metal rod carved with glowing blue runes",
        "long": "very long thin gray metal rod",
        "curved": "gray metal rod bent in a curve like a bow",
        "forked": "brown wooden rod that splits in two prongs at the top like a Y",
        "spiked": "gray metal rod with sharp spikes all around the tip",
        "jeweled": "gold rod set with red, green and blue gems",
    }.items()
}

TOOLS = {
    "large box": "One large plain closed wooden crate box, brown planks",
    "chest": "One closed wooden treasure chest with a rounded lid, iron bands and a lock",
    "ice box": "One closed white insulated ice box chest with frost on it",
    "bag": "One brown cloth sack tied at the neck with a cord",
    "key": "One old iron skeleton key, upright, ring at the top",
    "lock pick": "One thin steel lock pick with a hooked tip, upright",
    "credit card": "One blank blue plastic card with a gold chip, no letters",
    "candle": "One white wax candle, unlit, upright, wax drips",
    "brass lantern": "One brass lantern with glass panes and a carrying ring",
    "lamp": "One old brass oil lamp with a long spout and a curved handle, unlit",
    "expensive camera": "One old black box camera with a big round lens",
    "looking glass": "One hand mirror, round silver glass, ornate handle at the bottom",
    "glass orb": "One crystal ball, clear pale blue glass sphere on a small bronze stand",
    "lenses": "One pair of round wire spectacles, front view",
    "blindfold": "One folded black cloth blindfold with two loose ties",
    "towel": "One folded thick cream colored towel",
    "saddle": "One brown leather horse saddle, side view, with a stirrup",
    "leash": "One coiled brown leather leash with a metal clip",
    "stethoscope": "One old stethoscope, black tubes and a steel chest piece",
    "tinning kit": "One small gray iron hand-cranked canning machine",
    "tin opener": "One old iron can opener with a wooden handle",
    "can of grease": "One small open iron can full of yellow grease",
    "figurine": "One small gray stone figurine of a dragon on a round base",
    "magic marker": "One thick red felt marker pen, cap off, upright",
    "land mine": "One round flat dark red iron land mine with a pressure plate",
    "beartrap": "One open iron bear trap with big sharp jagged jaws",
    "whistle": "One small silver metal whistle",
    "flute": "One brown wooden flute with finger holes, upright",
    "horn": "One curved white ivory blowing horn with brass rings",
    "harp": "One small golden brown wooden hand harp with strings",
    "bell": "One small copper hand bell with a wooden handle",
    "bugle": "One coiled copper bugle",
    "drum": "One round leather drum with rope lacing, side view",
    "candelabrum": "One golden candelabrum with seven empty candle holders",
    "silver bell": "One ornate silver hand bell",
}
LONG_TOOLS = {
    "pick-axe": "One miner's pick-axe standing upright, big curved iron pick head with two points at the top, brown wooden handle",
    "grappling hook": "One iron grappling hook standing upright, four curved hooks at the top, a straight iron shaft, a ring with a rope at the bottom",
    "unicorn horn": "One long straight white spiral unicorn horn standing upright, pointed tip at the top, thick end at the bottom",
}

BELONGINGS = (
    {("potion", n): w for n, w in POTIONS.items()}
    | {("wand", n): w for n, w in WANDS.items()}
    | {("tool", n): w for n, w in (TOOLS | LONG_TOOLS).items()}
)


def is_long(cls, name):
    """Drawn upright and turned, for the hand holds it by its end."""
    return cls == "wand" or cls == "tool" and name in LONG_TOOLS
