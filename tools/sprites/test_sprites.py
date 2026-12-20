"""Unit tests for the sprite generation pipeline (standard library only)."""
import io
import subprocess
import sys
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
