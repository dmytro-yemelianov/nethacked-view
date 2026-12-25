"""Unit tests for the sprite generation pipeline (standard library only)."""
import io
import subprocess
import sys
import tomllib
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

SPRITES_DIR = Path(__file__).resolve().parent
ROOT = SPRITES_DIR.parent.parent
sys.path.insert(0, str(SPRITES_DIR))
sys.path.insert(0, str(ROOT / "tools"))

import generate  # noqa: E402
from nhdata import DEFAULT_DATA, DEFAULT_SRC  # noqa: E402
from prompts import PromptBuilder, check_prompt  # noqa: E402


class SpritePipelineTests(unittest.TestCase):
    def test_deny_list_rejects_forbidden_terms(self):
        for bad in [
            "inspired by Doom monsters",
            "in the style of Heretic",
            "Hexen dark fantasy",
            "made by id Software",
            "Raven Software aesthetic",
            "a black raven flying",
            "painted by John Carmack",
            "Some lore [by Some Author]",
        ]:
            with self.assertRaises(ValueError, msg=bad):
                check_prompt(bad, key="mon:dwarf")
        # The actual raven monster key is allowed to name itself.
        check_prompt("A small black raven.", key="mon:raven")

    def test_pilot_prompts_build_and_pass_deny_list(self):
        if not Path(DEFAULT_DATA).exists() or not Path(DEFAULT_SRC).exists():
            self.skipTest("NetHack data checkout not present")
        builder = PromptBuilder(DEFAULT_DATA, DEFAULT_SRC)
        self.assertEqual(len(generate.PILOT_KEYS), 12)
        for key in generate.PILOT_KEYS:
            prompt = builder.build(key)
            self.assertTrue(len(prompt) > 40, key)
            check_prompt(prompt, key=key)

    def test_max_images_required_outside_pilot(self):
        with self.assertRaises(SystemExit):
            generate.resolve_keys(generate.parse_args(["--keys", "mon:jackal"]))
        with self.assertRaises(SystemExit):
            generate.resolve_keys(
                generate.parse_args(["--keys", "mon:jackal", "mon:dwarf", "--max-images", "1"])
            )
        keys = generate.resolve_keys(
            generate.parse_args(["--keys", "mon:jackal", "--max-images", "1"])
        )
        self.assertEqual(keys, ["mon:jackal"])

    def test_dry_run_pilot_prints_estimate_without_network(self):
        if not Path(DEFAULT_DATA).exists() or not Path(DEFAULT_SRC).exists():
            self.skipTest("NetHack data checkout not present")
        buf = io.StringIO()
        with mock.patch.object(generate, "call_gemini") as mocked, redirect_stdout(buf):
            rc = generate.main(["--pilot", "--dry-run"])
        self.assertEqual(rc, 0)
        mocked.assert_not_called()
        out = buf.getvalue()
        self.assertIn("requested=12", out)
        self.assertIn("estimated=$", out)
        self.assertIn("0.022", out)

    def test_error_text_redacts_api_key(self):
        secret = "AIzaTEST-SECRET-12345"
        cleaned = generate.safe_error_text(f"header leaked {secret}", secret)
        self.assertNotIn(secret, cleaned)
        self.assertIn("<redacted>", cleaned)

    def test_dry_run_mflux_pilot_prints_zero_cost_without_invoking(self):
        if not Path(DEFAULT_DATA).exists() or not Path(DEFAULT_SRC).exists():
            self.skipTest("NetHack data checkout not present")
        buf = io.StringIO()
        with (
            mock.patch.object(generate, "call_gemini") as gem,
            mock.patch.object(generate, "call_mflux") as mfl,
            redirect_stdout(buf),
        ):
            rc = generate.main(["--backend", "mflux", "--pilot", "--dry-run"])
        self.assertEqual(rc, 0)
        gem.assert_not_called()
        mfl.assert_not_called()
        out = buf.getvalue()
        self.assertIn("backend=mflux", out)
        self.assertIn("estimated=$0.000", out)

    def test_parse_art_metrics(self):
        sp = generate.parse_art_metrics(
            "metrics: opaque_pct=35.9 bbox=40x64 magenta_residual=0 palette_colors=57\n"
        )
        self.assertEqual(
            sp,
            {
                "opaque_pct": 35.9,
                "bbox": "40x64",
                "magenta_residual": 0,
                "palette_colors": 57,
            },
        )
        tx = generate.parse_art_metrics(
            "seams: seam_diff=4.86 interior_diff=9.81 ratio=0.49 palette_colors=6\n"
        )
        self.assertEqual(
            tx,
            {
                "seam_diff": 4.86,
                "interior_diff": 9.81,
                "seam_ratio": 0.49,
                "palette_colors": 6,
            },
        )

    def test_seed_for_is_deterministic_and_respects_override(self):
        s1 = generate.seed_for("mon:giant ant")
        s2 = generate.seed_for("mon:giant ant")
        s3 = generate.seed_for("mon:dwarf")
        self.assertEqual(s1, s2)
        self.assertNotEqual(s1, s3)
        self.assertEqual(generate.seed_for("mon:dwarf", 123), 123)

    def test_furniture_prompts_and_modes(self):
        import manifest
        from prompts import FURNITURE_DESCRIPTIONS

        self.assertEqual(len(FURNITURE_DESCRIPTIONS), 13)
        self.assertEqual(set(FURNITURE_DESCRIPTIONS), set(manifest.FURNITURE_SCALES))
        if Path(DEFAULT_DATA).exists() and Path(DEFAULT_SRC).exists():
            builder = PromptBuilder(DEFAULT_DATA, DEFAULT_SRC)
            for key in sorted(FURNITURE_DESCRIPTIONS):
                prompt = builder.build(key)
                check_prompt(prompt, key=key)
                self.assertEqual(generate.mode_for(key), "sprite", key)
                _, _, mode = manifest.look_defaults(key, {})
                self.assertEqual(mode, "billboard", key)
        self.assertEqual(generate.mode_for("tex:wall:main"), "texture")
        self.assertEqual(generate.mode_for("tex:floor:main"), "texture")

    def test_every_hero_has_a_prompt_and_the_portrait_mode(self):
        from heroes import (
            HERO_ALLOWED, HERO_EYES, HERO_RACES, HERO_ROLES, hero_keys, hero_subject,
        )

        self.assertEqual((len(HERO_ROLES), len(HERO_RACES)), (13, 5))
        self.assertEqual(set(HERO_ALLOWED), set(HERO_ROLES))
        keys = hero_keys()
        self.assertEqual(len(keys), len(set(keys)))
        self.assertEqual(len(keys), 54)
        self.assertEqual(set(HERO_EYES), set(keys))
        # role.c: a Valkyrie is always female.
        self.assertNotIn("hero:valkyrie:human", keys)
        for key in keys:
            check_prompt(hero_subject(key), key=key)
            self.assertEqual(generate.mode_for(key), "portrait", key)
        with self.assertRaises(KeyError):
            hero_subject("hero:samurai:orc")

    def test_a_female_without_her_own_art_takes_her_kinds(self):
        import manifest

        art = {k: {"file": k} for k in ("mon:minotaur", "mon:dwarf", "mon:dwarf#f")}
        for key, want in (
            ("mon:minotaur#f", "mon:minotaur"),
            ("statue:minotaur#f", "mon:minotaur"),
            ("mon:dwarf#f", "mon:dwarf#f"),
            ("statue:dwarf#f", "mon:dwarf#f"),
            ("statue:dwarf", "mon:dwarf"),
        ):
            self.assertEqual(manifest.resolve_art(key, art)["file"], want, key)
        self.assertIsNone(manifest.resolve_art("mon:newt#f", art))

    def test_a_weapon_looks_the_same_known_or_not(self):
        import manifest

        tiles = {"obj:weapon:elven dagger": "a.png", "obj:weapon:runed dagger": "a.png",
                 "obj:weapon:dagger": "b.png",
                 "obj:potion:ruby": "c.png", "obj:potion:gain ability": "c.png"}
        art = {"obj:weapon:elven dagger": {"file": "x"}, "obj:potion:ruby": {"file": "y"}}
        manifest.share_tiles(art, tiles)
        self.assertIn("obj:weapon:runed dagger", art)
        self.assertEqual(len(art), 3)

    def test_a_shield_looks_the_same_known_or_not(self):
        import manifest

        tiles = {"obj:armor:orcish shield": "a.png", "obj:armor:red-eyed shield": "a.png",
                 "obj:armor:old gloves": "b.png", "obj:armor:gauntlets of power": "b.png"}
        art = {"obj:armor:orcish shield": {"file": "x"}, "obj:armor:old gloves": {"file": "y"}}
        manifest.share_tiles(art, tiles)
        self.assertEqual(art["obj:armor:red-eyed shield"], {"file": "x"})
        self.assertEqual(len(art), 3)

    def test_every_thing_drawn_has_its_words(self):
        from belongings import BELONGINGS
        from items import ITEMS

        with open(ROOT / "glyphs/tiles.toml", "rb") as f:
            looks = set(tomllib.load(f))
        for (cls, name), words in (ITEMS | BELONGINGS).items():
            self.assertIn(f"obj:{cls}:{name}", looks)
            check_prompt(words, key=name)

    def test_every_weapon_has_its_words(self):
        from weapons import TURNS, WEAPONS

        self.assertLessEqual(set(TURNS), set(WEAPONS))
        with open(ROOT / "glyphs/tiles.toml", "rb") as f:
            looks = set(tomllib.load(f))
        for name, words in WEAPONS.items():
            self.assertIn(f"obj:weapon:{name}", looks)
            check_prompt(words, key=name)

    def test_manifest_check_passes(self):
        res = subprocess.run(
            [sys.executable, str(SPRITES_DIR / "manifest.py"), "--check"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 0, res.stderr)


if __name__ == "__main__":
    unittest.main()
