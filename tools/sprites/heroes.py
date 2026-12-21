"""The hero portraits: who they are, what they wear, where their eyes are."""

# The hero's portraits: roles and races from NetHack 5.0's src/role.c
# (`roles[]`, `races[]`, with the races each role allows). The dress is
# ours, close to what src/u_init.c gives the role where that shows on a
# head and shoulders. `hero_keys` lists every hero the game allows.
HERO_ROLES = {
    "archeologist": "archeologist in a battered brown fedora hat and a leather jacket",
    "barbarian": "barbarian with wild long hair, a scarred face and a fur collar over ring mail",
    "caveman": "stone age cave dweller with matted hair, face paint and a rough animal hide",
    "healer": "healer in a white hooded robe with a plain serene face and a stethoscope round the neck",
    "knight": "noble knight in polished steel plate with an open visor helmet",
    "monk": "martial arts monk with a shaved head and an orange cloth robe",
    "priest": "temple priest in a white and gold hooded vestment with a silver pendant",
    "rogue": "rogue in a dark leather hood with a sly narrow look",
    "ranger": "ranger in a green hooded cloak with a quiver strap across the chest",
    "samurai": "samurai in a horned lacquered kabuto helmet and red laced armor",
    "tourist": "tourist in a loud flowered shirt and a straw sun hat with a camera strap",
    "valkyrie": "norse shield maiden with braided blonde hair and a winged steel helmet",
    "wizard": "wizard in a tall pointed blue hat with stars and a blue robe",
}
HERO_RACES = {
    "human": "human",
    "elf": "slender elf with long pointed ears",
    "dwarf": "stocky dwarf with a broad nose and a weathered face",
    "gnome": "small gnome with a big round nose and large ears",
    "orc": "green-skinned orc with lower tusks and a heavy brow",
}
HERO_ALLOWED = {
    "archeologist": ("human", "dwarf", "gnome"),
    "barbarian": ("human", "orc"),
    "caveman": ("human", "dwarf", "gnome"),
    "healer": ("human", "gnome"),
    "knight": ("human",),
    "monk": ("human",),
    "priest": ("human", "elf"),
    "rogue": ("human", "orc"),
    "ranger": ("human", "elf", "gnome", "orc"),
    "samurai": ("human",),
    "tourist": ("human",),
    "valkyrie": ("human", "dwarf"),
    "wizard": ("human", "elf", "gnome", "orc"),
}


def hero_keys():
    out = []
    for role, races in HERO_ALLOWED.items():
        for race in races:
            if role != "valkyrie":
                out.append(f"hero:{role}:{race}")
            out.append(f"hero:{role}:{race}#f")
    return out


def hero_subject(key):
    female = key.endswith("#f")
    _, role, race = (key[:-2] if female else key).split(":")
    if race not in HERO_ALLOWED[role]:
        raise KeyError(f"{key}: the game has no such hero")
    sex = "woman" if female else "man"
    beard = " with a thick braided beard" if race == "dwarf" and not female else ""
    return f"Portrait of a {sex}, a {HERO_RACES[race]}{beard}: a {HERO_ROLES[role]}."


# The row of the eyes in each portrait as generated, on its 64 x 64 grid,
# read off the images. `nethacked-view-art --eyes` moves that row to the
# same place in every portrait, so that the bar's window and the wounds fit
# them all. A regenerated portrait needs its row read again.
HERO_EYES = {
    "hero:archeologist:human": 28,
    "hero:archeologist:human#f": 23,
    "hero:archeologist:dwarf": 27,
    "hero:archeologist:dwarf#f": 27,
    "hero:archeologist:gnome": 27,
    "hero:archeologist:gnome#f": 28,
    "hero:barbarian:human": 27,
    "hero:barbarian:human#f": 27,
    "hero:barbarian:orc": 25,
    "hero:barbarian:orc#f": 25,
    "hero:caveman:human": 27,
    "hero:caveman:human#f": 29,
    "hero:caveman:dwarf": 26,
    "hero:caveman:dwarf#f": 25,
    "hero:caveman:gnome": 30,
    "hero:caveman:gnome#f": 29,
    "hero:healer:human": 23,
    "hero:healer:human#f": 22,
    "hero:healer:gnome": 22,
    "hero:healer:gnome#f": 26,
    "hero:knight:human": 28,
    "hero:knight:human#f": 29,
    "hero:monk:human": 25,
    "hero:monk:human#f": 23,
    "hero:priest:human": 23,
    "hero:priest:human#f": 22,
    "hero:priest:elf": 23,
    "hero:priest:elf#f": 25,
    "hero:rogue:human": 27,
    "hero:rogue:human#f": 25,
    "hero:rogue:orc": 28,
    "hero:rogue:orc#f": 24,
    "hero:ranger:human": 20,
    "hero:ranger:human#f": 22,
    "hero:ranger:elf": 22,
    "hero:ranger:elf#f": 23,
    "hero:ranger:gnome": 23,
    "hero:ranger:gnome#f": 26,
    "hero:ranger:orc": 21,
    "hero:ranger:orc#f": 24,
    "hero:samurai:human": 31,
    "hero:samurai:human#f": 29,
    "hero:tourist:human": 27,
    "hero:tourist:human#f": 27,
    "hero:valkyrie:human#f": 30,
    "hero:valkyrie:dwarf#f": 25,
    "hero:wizard:human": 30,
    "hero:wizard:human#f": 31,
    "hero:wizard:elf": 32,
    "hero:wizard:elf#f": 32,
    "hero:wizard:gnome": 33,
    "hero:wizard:gnome#f": 32,
    "hero:wizard:orc": 30,
    "hero:wizard:orc#f": 32,
}
