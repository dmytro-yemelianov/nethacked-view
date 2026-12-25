"""The monsters met most often, as they live: what each looks like in its own
colours (not its letter's), how it stands when it comes at the hero, and how
it strikes. A key's second picture, the blow, has the same words but the pose,
and the same seed, so that it is the same creature."""

BEAST = "prowling toward the viewer in three-quarter view, one forepaw lifted, head low"
SCURRY = "scuttling toward the viewer in three-quarter view, body low"
FIGHTER = "advancing toward the viewer in three-quarter view, knees bent, shoulders hunched, weight on the front leg"
SHAMBLE = "shambling toward the viewer in three-quarter view, one shoulder dropped, arms hanging unevenly"
BITE = "lunging at the viewer, jaws wide open, front paws off the ground"
POUNCE = "rearing up at the viewer with claws spread and mouth open"
SWING = "swinging {} down at the viewer, arm raised high, mouth open in a shout"
GRAB = "lunging at the viewer with both arms stretched forward and fingers spread"
SLITHER = "coiled, front of the body raised in an S curve"
STRIKE = "striking at the viewer, neck stretched forward, mouth wide open"

# name: (what it is, how it comes, how it strikes)
POSES = {
    "jackal": ("a lean sandy brown jackal with a dark back and big ears", BEAST, BITE),
    "fox": ("a small rusty red fox with a white throat and a bushy tail", BEAST, BITE),
    "coyote": ("a scruffy grey brown coyote", BEAST, BITE),
    "little dog": ("a small white and brown terrier dog", BEAST, BITE),
    "dog": ("a sturdy brown and white hunting dog", BEAST, BITE),
    "large dog": ("a big dark brown mastiff dog", BEAST, BITE),
    "dingo": ("a yellow tan wild dog", BEAST, BITE),
    "wolf": ("a big grey wolf with a pale muzzle", BEAST, BITE),
    "werejackal": ("a hunched man with a jackal's head and sandy fur, in torn trousers", FIGHTER, GRAB),
    "wererat": ("a hunched man with a rat's head and grey fur, in torn trousers", FIGHTER, GRAB),
    "kitten": ("a small grey tabby kitten", BEAST, POUNCE),
    "housecat": ("a grey tabby cat", BEAST, POUNCE),
    "large cat": ("a big grey tabby cat with a thick neck", BEAST, POUNCE),
    "pony": ("a stocky brown pony with a dark mane", "trotting toward the viewer in three-quarter view, one foreleg lifted", "rearing on its hind legs, front hooves kicking at the viewer"),
    "newt": ("a small olive newt with a yellow spotted back and a flat tail", SCURRY, STRIKE),
    "gecko": ("a small pale green gecko with big eyes", SCURRY, STRIKE),
    "iguana": ("a grey green iguana with a spiny crest", SCURRY, STRIKE),
    "sewer rat": ("a filthy dark brown rat with a long pink tail", SCURRY, BITE),
    "giant rat": ("a huge grey brown rat with yellow teeth and a long pink tail", SCURRY, BITE),
    "grid bug": ("a small angular beetle made of glowing violet lines", SCURRY, "leaping at the viewer with legs spread, sparks around it"),
    "giant ant": ("a big glossy brown ant", SCURRY, "rearing at the viewer with open mandibles"),
    "soldier ant": ("a big blue black ant with heavy mandibles", SCURRY, "rearing at the viewer with open mandibles"),
    "killer bee": ("a big yellow and black striped bee with blurred wings", "hovering in three-quarter view, legs hanging", "diving at the viewer, sting curved forward"),
    "giant beetle": ("a huge black beetle with a domed shell", SCURRY, "rearing at the viewer with open pincers"),
    "cave spider": ("a small grey hairy spider", SCURRY, "leaping at the viewer with front legs raised"),
    "giant spider": ("a huge dark purple brown hairy spider with red eyes", SCURRY, "rearing at the viewer, front legs raised, fangs open"),
    "centipede": ("a long orange brown centipede with many legs", SLITHER, STRIKE),
    "bat": ("a small brown bat", "in flight, wings half folded, tilted to one side", "diving at the viewer, wings spread wide, mouth open"),
    "giant bat": ("a big reddish brown bat with ragged wings", "in flight, wings half folded, tilted to one side", "diving at the viewer, wings spread wide, mouth open"),
    "lichen": ("a pale grey green clump of lichen with frilly lobes and short stalks", "leaning to one side", "stretching sticky lobes toward the viewer"),
    "brown mold": ("a lumpy mound of brown furry mold", "bulging and sagging", "bursting with a puff of brown spores"),
    "yellow mold": ("a lumpy mound of ochre yellow mold with small caps", "bulging and sagging", "bursting with a puff of yellow spores"),
    "green mold": ("a lumpy mound of dull green mold", "bulging and sagging", "bursting with a splash of green slime"),
    "red mold": ("a lumpy mound of dark rust red mold", "bulging and sagging", "bursting with a puff of glowing embers"),
    "violet fungus": ("a cluster of tall violet brown mushrooms with short tentacles", "leaning, tentacles curled", "lashing tentacles at the viewer"),
    "acid blob": ("a wobbling translucent yellow green blob of slime", "oozing forward, sagging to one side", "rearing up like a wave, dripping"),
    "gray ooze": ("a wet lumpy mass of grey ooze", "oozing forward, sagging to one side", "rearing up like a wave, dripping"),
    "floating eye": ("a single big floating eyeball with a blue iris, veined, in a leathery blue grey lid", "hovering, looking a little to the side", "hovering, wide open and staring straight at the viewer"),
    "gas spore": ("a floating grey wrinkled round spore ball with small stalks", "hovering, tilted", "swelling, cracks glowing"),
    "kobold": ("a scrawny kobold with a dog snout, small horns and brown scaly skin, in a ragged loincloth", FIGHTER, GRAB),
    "large kobold": ("a wiry kobold with a dog snout, horns and rust brown scaly skin, in ragged leather", FIGHTER, GRAB),
    "kobold leader": ("a kobold chief with a dog snout, long horns, dark brown scales and a dirty purple cloak", FIGHTER, SWING.format("a club")),
    "gnome": ("a small stout gnome with a grey beard, a brown pointed hat and a patched green coat", FIGHTER, SWING.format("a small club")),
    "gnome leader": ("a small stout gnome with a white beard, a blue pointed hat and a belted blue coat", FIGHTER, SWING.format("a dagger")),
    "gnome ruler": ("a small fat gnome with a long white beard, a small gold crown and a purple coat", FIGHTER, SWING.format("a mace")),
    "dwarf": ("a broad dwarf with a thick red beard, an iron helmet and chain mail, holding an axe low", FIGHTER, SWING.format("an axe")),
    "dwarf leader": ("a broad dwarf with a braided black beard, an iron helmet and blue plated armor, holding a pick low", FIGHTER, SWING.format("a pick")),
    "hobbit": ("a small barefoot hobbit with curly brown hair, a green waistcoat and short trousers", FIGHTER, SWING.format("a dagger")),
    "homunculus": ("a tiny winged green skinned imp with sharp teeth", "hovering in three-quarter view, legs tucked", BITE),
    "imp": ("a small dark red imp with bat wings and a pointed tail", "hopping toward the viewer in three-quarter view", GRAB),
    "leprechaun": ("a small red bearded leprechaun in a green coat and a buckled hat", "sneaking on tiptoe in three-quarter view, looking back", "snatching at the viewer with one long arm"),
    "hill orc": ("a burly orc with yellowish olive skin, tusks, fur and leather straps, holding a crude sword low", FIGHTER, SWING.format("a crude sword")),
    "Mordor orc": ("a crooked orc with dark grey skin, tusks and black rusty mail, holding a curved sword low", FIGHTER, SWING.format("a curved sword")),
    "Uruk-hai": ("a tall muscular orc with near black skin, an iron helmet and heavy mail, holding a broad sword low", FIGHTER, SWING.format("a broad sword")),
    "orc": ("a burly grey green orc with tusks, a leather harness and spiked shoulder plates", FIGHTER, SWING.format("a crude axe")),
    "rock piercer": ("a grey stone stalactite creature with a small mouth and eyes in the rock", "leaning, tip up", "toppling point first at the viewer"),
    "cockatrice": ("a brown feathered rooster with a scaly lizard tail and leathery wings", "strutting toward the viewer in three-quarter view, one foot lifted", "pecking at the viewer, wings spread"),
    "snake": ("a brown and tan patterned snake", SLITHER, STRIKE),
    "water moccasin": ("a thick dark olive snake with a white mouth", SLITHER, STRIKE),
    "water nymph": ("a pale young woman with long wet blue green hair in a long blue gown", "stepping lightly in three-quarter view, head tilted", "reaching out one hand to the viewer"),
    "wood nymph": ("a tan young woman with leaves in long brown hair in a long green gown", "stepping lightly in three-quarter view, head tilted", "reaching out one hand to the viewer"),
    "kobold zombie": ("a rotting kobold with a dog snout, grey brown skin and exposed ribs", SHAMBLE, GRAB),
    "gnome zombie": ("a rotting gnome with a torn hat, grey skin and a matted beard", SHAMBLE, GRAB),
    "orc zombie": ("a rotting orc with grey green skin, broken tusks and torn leather", SHAMBLE, GRAB),
    "dwarf zombie": ("a rotting dwarf with a matted red beard, grey skin and rusty mail", SHAMBLE, GRAB),
    "human zombie": ("a rotting man with grey green skin in torn brown clothes", SHAMBLE, GRAB),
    "ghoul": ("a gaunt pale grey ghoul with long claws and sunken eyes", SHAMBLE, GRAB),
    "human mummy": ("a man wrapped in stained yellowish bandages, one end hanging loose", SHAMBLE, GRAB),
    "gnome mummy": ("a small stout body wrapped in stained yellowish bandages", SHAMBLE, GRAB),
    "ape": ("a dark brown ape with long arms", "walking on its knuckles toward the viewer in three-quarter view", "beating down with both fists at the viewer"),
    "owlbear": ("a big brown bear with an owl's head, beak and round yellow eyes", "lumbering toward the viewer in three-quarter view, one paw lifted", "rearing up with both clawed arms spread"),
    "hill giant": ("a huge hairy giant with weathered tan skin, a brown beard and a fur loincloth, dragging a club", FIGHTER, SWING.format("a huge club")),
    "stone giant": ("a huge giant with grey stony skin and a grey beard in a hide loincloth", FIGHTER, "hurling a boulder at the viewer with both arms raised"),
    "ogre": ("a fat brutish ogre with yellowish brown skin, a bald head and a hide vest, dragging a club", FIGHTER, SWING.format("a spiked club")),
    "troll": ("a tall gaunt troll with mossy grey green skin, a long nose and long arms", FIGHTER, GRAB),
    "soldier": ("a tired soldier in a steel helmet, a dull red tunic and mail, holding a short sword low", FIGHTER, SWING.format("a short sword")),
    "watchman": ("a town guard in a kettle helmet and a dull green tunic, holding a mace low", FIGHTER, SWING.format("a mace")),
    "shopkeeper": ("a stout middle aged shopkeeper in a leather apron and rolled up sleeves", "standing with one hand on the hip, leaning to one side", "swinging a fist at the viewer, angry"),
}


def pose_subject(name, blow=False):
    """The words of a monster's picture: as it comes, or as it strikes."""
    what, comes, strikes = POSES[name]
    return f"{what[0].upper()}{what[1:]}, {strikes if blow else comes}."
