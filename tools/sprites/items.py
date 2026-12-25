"""What each shield and each food looks like, for the prompts. The keys are
the objects' own names; a look that is not known yet ("red-eyed shield") is the
same object and takes the same picture. All but the wolfsbane and the garlic,
which have purple of their own, are washed (`retouch.py`)."""

SHIELD = "One {kind} seen straight from the front, standing upright, whole, {looks}"

ARMOR = {
    "small shield": SHIELD.format(kind="small round wooden shield", looks="brown oak planks, dark iron rim, round iron boss in the middle"),
    "shield of drain resistance": SHIELD.format(kind="round wooden shield", looks="dark walnut planks, bronze rim, a carved pale skull in the middle"),
    "shield of shock resistance": SHIELD.format(kind="round wooden shield", looks="light oak planks, copper rim, a yellow lightning bolt painted across it"),
    "elven shield": SHIELD.format(kind="tall leaf-shaped elven shield", looks="deep blue field with green leaf ornament, thin silver rim"),
    "Uruk-hai shield": SHIELD.format(kind="tall black iron orc shield with a pointed bottom", looks="one big white open hand print painted on it, battered dark iron rim"),
    "orcish shield": SHIELD.format(kind="crude round iron orc shield", looks="one big glowing red eye painted in the middle, rusty dark red iron, short spikes on the rim"),
    "large shield": SHIELD.format(kind="large steel kite shield of a knight", looks="polished gray steel, raised rim with rivets, a raised cross ridge"),
    "dwarvish roundshield": SHIELD.format(kind="large heavy round dwarven shield", looks="thick gray iron, gold ring of angular knotwork, big gold boss in the middle"),
    "shield of reflection": SHIELD.format(kind="polished silver mirror shield", looks="round, bright shining silver like a mirror, white highlights, fine engraved silver rim"),
}

FOOD = {
    "tripe ration": "One raw piece of pale honeycomb beef tripe, folded, tied with string",
    "egg": "One single whole white egg, upright",
    "meatball": "One single round brown roasted meatball",
    "meat stick": "One long thin stick of brown dried meat, a jerky stick, upright",
    "meat ring": "One thick ring of brown roasted meat with a round hole in the middle, a meat doughnut",
    "enormous meatball": "One gigantic round brown roasted meatball, glossy, with a rough crust",
    "glob of gray ooze": "One wet glob of gray slime, a round shiny gray blob",
    "glob of brown pudding": "One wet glob of brown jelly, a round shiny brown blob",
    "glob of green slime": "One wet glob of bright yellow-green slime, a round shiny blob",
    "glob of black pudding": "One wet glob of glossy black tar jelly with white highlights, a round shiny black blob",
    "kelp frond": "One long wavy frond of dark olive brown kelp seaweed, upright",
    "eucalyptus leaf": "One single long narrow blue-gray eucalyptus leaf with a middle vein, upright",
    "apple": "One single red apple with a short stem",
    "orange": "One single whole orange fruit, bright orange peel",
    "pear": "One single yellow pear with a short stem",
    "melon": "One single whole round watermelon with dark stripes",
    "banana": "One single yellow banana",
    "carrot": "One single orange carrot with its leafy tops, upright",
    "sprig of wolfsbane": "One sprig of purple wolfsbane flowers, hooded purple blossoms on one stem, upright",
    "clove of garlic": "One single white garlic bulb with a purple tinge",
    "slime mold": "One lumpy bright yellow slime mold growing on a small piece of brown bark",
    "lump of royal jelly": "One shiny lump of golden yellow jelly on a piece of honeycomb",
    "cream pie": "One whole round pie heaped with white whipped cream, golden crust, seen from the side",
    "candy bar": "One chocolate candy bar half out of its bright blue wrapper, no letters",
    "fortune cookie": "One single folded golden brown fortune cookie",
    "pancake": "One single thick round golden pancake, seen from the side at an angle",
    "lembas wafer": "One square flat pale golden waybread wafer lying on an open silver leaf wrapping",
    "cram ration": "One thick square hard brown biscuit with small holes, a hardtack cracker",
    "food ration": "One bundle of travel food: a loaf of brown bread, a wedge of yellow cheese and dried meat tied with string on a cloth",
    "K-ration": "One small tan cardboard army ration box, closed, plain with no letters",
    "C-ration": "One olive green army food can, closed, plain with no letters",
    "tin": "One closed plain silver tin can without a label, ribbed sides",
}

ITEMS = {("armor", n): w for n, w in ARMOR.items()} | {("food", n): w for n, w in FOOD.items()}
