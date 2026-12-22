"""Shared readers for the glyph and map tools: NetHack's tables, as NetHackED extracted them.

Standard library only. `tomllib` opens files with 'rb'.
"""
import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Relative to the repository root, resolved from this file, not from the current directory.
DEFAULT_DATA = str((ROOT / "../NetRust/data/nethack-5.0").resolve())
DEFAULT_SRC = str((ROOT / "../NetRust/NetHack-5.0.0").resolve())


def arg_parser(doc):
    p = argparse.ArgumentParser(description=doc)
    p.add_argument("--data", default=DEFAULT_DATA, help="NetHackED's data/nethack-5.0")
    p.add_argument("--nethack-src", default=DEFAULT_SRC, help="NetHack 5.0's C tree")
    p.add_argument("--check", action="store_true",
                   help="rebuild in memory; exit 1 when the committed files differ")
    return p


def load_toml(data, name, key):
    with open(Path(data) / f"{name}.toml", "rb") as f:
        return tomllib.load(f)[key]


def colors(data):
    return {c["id"]: c["index"] for c in load_toml(data, "colors", "color")}


def q(s):
    """A TOML basic string."""
    return json.dumps(s, ensure_ascii=True)


def toml_value(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, float):
        return f"{v:.4f}".rstrip("0").rstrip(".") or "0" if v != int(v) else f"{v:.1f}"
    if isinstance(v, str):
        return q(v)
    if isinstance(v, list):
        return "[" + ", ".join(toml_value(x) for x in v) + "]"
    raise TypeError(v)


def write_rows(header, table, rows):
    out = [header.rstrip("\n") + "\n"]
    for r in rows:
        out.append(f"\n[[{table}]]\n")
        for k, v in r.items():
            out.append(f"{k} = {toml_value(v)}\n")
    return "".join(out)


def snake(camel):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", camel).lower()


def contract_enum(root, name):
    """The variant names of a plain enum of the contract, in `snake_case`."""
    text = (Path(root) / "crates/nethacked-scene/src" / "scene.rs").read_text()
    text += (Path(root) / "crates/nethacked-scene/src" / "effect.rs").read_text()
    m = re.search(r"pub enum %s \{(.*?)\n\}" % name, text, re.S)
    body = re.sub(r"///.*", "", m.group(1))
    return [snake(v) for v in re.findall(r"^\s*([A-Z]\w*)\s*,", body, re.M)]


def generics(src):
    """The objects seen from afar: objects.h's GENERIC rows, [(description, class slug)].
    C shows a potion, a gem or a spellbook not yet seen up close as one of these."""
    text = (Path(src) / "include/objects.h").read_text()
    slug = {"SPBOOK_CLASS": "spbook"}
    return [(d, slug.get(c, c.removesuffix("_CLASS").lower()))
            for d, c in re.findall(r'^GENERIC\("([^"]+)",\s*(\w+),', text, re.M)]


def monster_sex(m):
    f2 = m.get("flags2", [])
    if "neuter" in f2:
        return "neuter"
    if "male" in f2:
        return "male"
    if "female" in f2:
        return "female"
    return "both"


def check_files(files):
    """files: {path: text}. Prints the differing paths; True when all agree."""
    bad = [p for p, t in files.items() if not Path(p).exists() or Path(p).read_text() != t]
    for p in bad:
        print(f"differs: {p}", file=sys.stderr)
    return not bad
