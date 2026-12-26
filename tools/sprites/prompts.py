#!/usr/bin/env python3
"""Builds prompts for monsters, objects and textures from NetHack 5.0's data.

Reads NetHackED's TOML tables and NetHack 5.0's dat/data.base encyclopedia.
Enforces a deny list so prompts never reference forbidden games, studios,
or living artists/people.
"""
import fnmatch
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
from belongings import BELONGINGS, is_long  # noqa: E402
from heroes import hero_subject  # noqa: E402
from items import ITEMS  # noqa: E402
from nhdata import load_toml  # noqa: E402
from poses import GROWTHS, POSES, pose_subject  # noqa: E402
from weapons import WEAPONS  # noqa: E402

STYLE_PATH = Path(__file__).resolve().parent / "style.txt"

FORBIDDEN_TERMS = (
    "doom",
    "heretic",
    "hexen",
    "id software",
    "raven software",
    "john carmack",
    "john romero",
    "adrian carmack",
    "sandy petersen",
    "greg frazier",
    "greg rutkowski",
    "frank frazetta",
    "wayne barlowe",
    "brom",
    "artstation",
    "trending on",
    "in the style of",
)

FLAG_DESCRIPTIONS = {
    "fly": "winged or hovering, flies in the air",
    "swim": "aquatic, adapted to swim",
    "amphibious": "amphibious",
    "nolimbs": "no limbs",
    "nohead": "no separate head",
    "nohands": "no hands",
    "humanoid": "humanoid build",
    "giant": "giant stature",
    "undead": "undead",
    "demon": "demonic",
    "thick_hide": "thick armored hide",
    "amorphous": "amorphous body",
    "wallwalk": "can pass through stone",
}

TEXTURE_DESCRIPTIONS = {
    "tex:wall:main": (
        "Dressed grey-slate dungeon stone wall masonry, courses of weathered rectangular "
        "blocks with recessed mortar joints, subtle moss and damp soot stains"
    ),
    "tex:floor:main": (
        "Worn grey dungeon flagstone floor tiles, slightly uneven square stone slabs "
        "with dark dusty grout lines, fine cracks and light scuffing"
    ),
    "tex:ceil:main": (
        "Dark grey vaulted dungeon stone ceiling slabs with heavy recessed cross-beams "
        "and dusty mortar seams"
    ),
}

FURNITURE_DESCRIPTIONS = {
    "tex:fountain": (
        "A carved grey stone dungeon fountain with a circular basin filled with glowing "
        "blue-cyan water and a slender arching central jet"
    ),
    "tex:throne": (
        "An ornate medieval golden stone throne with crimson velvet cushion and high "
        "carved gilded backrest"
    ),
    "tex:altar:unaligned": (
        "A weathered grey stone sacrificial altar block draped with a plain slate-grey "
        "cloth and a single lit wax candle on top"
    ),
    "tex:altar:chaotic": (
        "A dark carved stone altar draped with a deep crimson cloth and a single lit "
        "wax candle on top"
    ),
    "tex:altar:neutral": (
        "A weathered stone altar draped with a deep blue cloth and a single lit wax "
        "candle on top"
    ),
    "tex:altar:lawful": (
        "A pale marble-grey stone altar draped with a golden-yellow cloth and a single "
        "lit wax candle on top"
    ),
    "tex:altar:other": (
        "A mysterious dark stone altar draped with a royal purple cloth and a single "
        "lit wax candle on top"
    ),
    "tex:grave": (
        "A mossy weathered grey stone rounded headstone grave marker with a faint carved "
        "cross standing upright"
    ),
    "tex:sink": (
        "An old porcelain-grey stone dungeon washbasin sink on a pedestal with a simple "
        "curved iron faucet spout"
    ),
    "tex:ladder": (
        "An upright weathered wooden dungeon ladder with two thick side rails and "
        "horizontal tied rungs"
    ),
    "tex:web": (
        "A dense silver-grey tangled giant spider web stretched taut with radial spokes "
        "and concentric silk rings"
    ),
    "tex:portal": (
        "A glowing vertical oval arcane magic portal swirling with violet and bright "
        "lavender energy rings"
    ),
    "tex:boulder": (
        "A massive rugged round grey granite boulder rock with craggy facets, cracks, "
        "and dusty stone shading"
    ),
}

# Exact creature or appearance keys where a short lore hint from data.base is clean
# and helpful; otherwise keep the first two sentences after stripping citations.
SKIP_HINT_KEYS = {"obj:weapon:long sword"}


def load_styles(path=STYLE_PATH):
    sections = {}
    cur = None
    for line in Path(path).read_text().splitlines():
        s = line.strip()
        m = re.match(r"^\[(\w+)\]$", s)
        if m:
            cur = m.group(1)
            sections[cur] = []
        elif cur is not None and s:
            sections[cur].append(s)
    return {k: "\n".join(v) for k, v in sections.items()}


def parse_data_base(src):
    path = Path(src) / "dat/data.base"
    if not path.exists():
        return []
    entries, keys, body = [], [], []
    for line in path.read_text(errors="replace").splitlines():
        if line.startswith("#"):
            continue
        if not line.startswith("\t") and line.strip():
            if body:
                entries.append((keys, "\n".join(body)))
                keys, body = [], []
            keys.append(line.strip().lower())
        elif line.startswith("\t") or (body and line == ""):
            body.append(line)
    if body:
        entries.append((keys, "\n".join(body)))
    return entries


def lookup_data_base(entries, name):
    name = name.lower()
    for keys, body in entries:
        matched = False
        for k in keys:
            if k.startswith("~"):
                if fnmatch.fnmatch(name, k[1:]):
                    matched = False
                    break
            elif fnmatch.fnmatch(name, k):
                matched = True
        if matched:
            return clean_hint(body)
    return ""


def clean_hint(body):
    # Remove bracketed citations (which contain author names and book titles).
    lines = []
    for line in body.splitlines():
        s = line.strip()
        if s.startswith("[") and s.endswith("]"):
            continue
        lines.append(s)
    text = re.sub(r"\[[^\]]*\]", "", " ".join(lines))
    text = text.replace("_", "").replace("...", " ")
    text = re.sub(r"\s+", " ", text).strip()
    if not text:
        return ""
    sentences = [s.strip() for s in re.split(r"(?<=[.!?])\s+", text) if s.strip()]
    picked = []
    total = 0
    for s in sentences[:2]:
        if total and total + len(s) + 1 > 220:
            break
        if len(s) > 220 and not picked:
            cut = s[:217].rsplit(",", 1)[0]
            picked.append(cut if len(cut) > 60 else s[:217].rsplit(" ", 1)[0] + ".")
            break
        picked.append(s)
        total += len(s) + 1
    return " ".join(picked).strip()


def check_prompt(prompt, key=None):
    low = prompt.lower()
    for term in FORBIDDEN_TERMS:
        if term in low:
            raise ValueError(f"prompt for {key or '<unknown>'} contains forbidden term {term!r}")
    if key != "mon:raven" and re.search(r"\braven\b", low):
        raise ValueError(f"prompt for {key or '<unknown>'} contains forbidden term 'raven'")
    if re.search(r"\bby\s+[A-Z][a-z]+\s+[A-Z][a-z]+\b", prompt):
        raise ValueError(f"prompt for {key or '<unknown>'} appears to credit a person")
    if re.search(r"\[\s*[^\]]{3,}\s*\]", prompt):
        raise ValueError(f"prompt for {key or '<unknown>'} contains a bracketed citation")


def monster_subject(key, mon, db_entries):
    female = key.endswith("#f")
    name = mon["name"]
    sex_note = "female " if female else ""
    size = "medium" if mon["size"] == "human" else mon["size"]
    color = mon["color"].replace("_", " ")
    mclass = mon["class"]
    flags = list(mon.get("flags1", [])) + list(mon.get("flags2", []))
    traits = [FLAG_DESCRIPTIONS[f] for f in flags if f in FLAG_DESCRIPTIONS]
    # Keep gnome leader/dwarf looking like sturdy equipped subterranean folk.
    parts = [f"A {sex_note}{name} ({size} {color} {mclass})."]
    if traits:
        parts.append("Features: " + ", ".join(traits) + ".")
    if female and "humanoid" in flags:
        parts.append("Clearly female proportions and face, fully clothed and armored.")
    if mclass == "nymph":
        parts.append(
            "Wearing a modest full-length green woven forest tunic, leafy woodland cloak, "
            "and leather boots, completely clothed from shoulders to knees."
        )
    hint = "" if key in SKIP_HINT_KEYS else lookup_data_base(db_entries, name)
    if hint and name != "jackal" and not (female and name == "dwarf"):
        parts.append(f"Lore hint: {hint}")
    return " ".join(parts)


def object_subject(key, obj, db_entries):
    _, cls, app = key.split(":", 2)
    color = obj["color"].replace("_", " ")
    material = obj["material"].replace("_", " ")
    if cls == "potion":
        subject = f"A {color} {app} potion inside a corked {material} dungeon flask."
    else:
        subject = f"A {color} {material} {app} ({cls})."
    parts = [subject]
    hint = "" if key in SKIP_HINT_KEYS else lookup_data_base(db_entries, app)
    if hint and cls != "potion":
        parts.append(f"Lore hint: {hint}")
    return " ".join(parts)


def index_monsters(data):
    out = {}
    for m in load_toml(data, "monsters", "monster"):
        out.setdefault(m["name"], m)
    return out


def index_objects(data):
    out = {}
    for o in load_toml(data, "objects", "object"):
        for k in ("name", "appearance"):
            if k in o:
                out.setdefault((o["class"], o[k]), o)
    return out


class PromptBuilder:
    def __init__(self, data, nethack_src):
        self.styles = load_styles()
        self.monsters = index_monsters(data)
        self.objects = index_objects(data)
        self.db = parse_data_base(nethack_src)

    def build(self, key):
        if key in FURNITURE_DESCRIPTIONS:
            prompt = f"{FURNITURE_DESCRIPTIONS[key]}.\n\n{self.styles['object']}"
        elif key.startswith("tex:"):
            desc = TEXTURE_DESCRIPTIONS.get(key)
            if not desc:
                raise KeyError(f"no texture prompt description for {key}")
            style = self.styles["texture"]
            if key.startswith("tex:wall:"):
                style = style.replace("top down, flat orthographic view", "front-on flat orthographic view")
            prompt = f"{desc}.\n\n{style}"
        elif key.startswith("hero:"):
            prompt = f"{hero_subject(key)}\n\n{self.styles['portrait']}"
        elif key.startswith("mon:"):
            name, _, which = key[4:].partition("#")
            if name in POSES and which != "f":
                style = "growth" if name in GROWTHS else "creature"
                prompt = f"{pose_subject(name, which == 'blow')}\n\n{self.styles[style]}"
            else:
                subject = monster_subject(key, self.monsters[name], self.db)
                prompt = f"{subject}\n\n{self.styles['sprite']}"
        elif key.startswith("obj:"):
            _, cls, app = key.split(":", 2)
            obj = self.objects[(cls, app)]
            if cls == "weapon":
                prompt = f"{WEAPONS[obj['name']]}.\n\n{self.styles['weapon']}"
            elif (cls, app) in BELONGINGS:
                style = "long" if is_long(cls, app) else "object"
                prompt = f"{BELONGINGS[cls, app]}.\n\n{self.styles[style]}"
            elif (cls, obj["name"]) in ITEMS:
                prompt = f"{ITEMS[cls, obj['name']]}.\n\n{self.styles['object']}"
            else:
                subject = object_subject(key, obj, self.db)
                prompt = f"{subject}\n\n{self.styles['object']}"
        else:
            raise ValueError(f"unsupported prompt key {key}")
        check_prompt(prompt, key=key)
        return prompt
