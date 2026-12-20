#!/usr/bin/env python3
"""Generates sprites and textures via the Gemini image API.

Standard library only. Reads GEMINI_API_KEY from the environment, else from
macOS Keychain item `gemini-api-key`. Never logs, prints, or passes the key
in URLs or child process arguments; sends it only as `x-goog-api-key`.
"""
import argparse
import base64
import datetime as dt
import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
from nhdata import DEFAULT_DATA, DEFAULT_SRC, write_rows  # noqa: E402
from manifest import build_manifest  # noqa: E402
from prompts import PromptBuilder  # noqa: E402

DEFAULT_MODEL = "gemini-3.1-flash-image"
PRICE_PER_IMAGE_512 = 0.022  # USD at imageSize "512", ai.google.dev/gemini-api/docs/pricing
PRICE_CHECKED_DATE = "2026-12-20"
RAW_DIR = Path.home() / ".cache/nethacked-view/raw"
ART_DIR = ROOT / "assets/art"
LEDGER_PATH = ROOT / "assets/art.toml"
API_BASE = "https://generativelanguage.googleapis.com/v1beta/models"

# NetHack 5.0 renamed "gnome lord" to "gnome leader" in monsters.h / looks.toml.
PILOT_KEYS = [
    "mon:giant ant",
    "mon:jackal",
    "mon:gnome leader",
    "mon:dwarf",
    "mon:dwarf#f",
    "mon:wood nymph",
    "mon:floating eye",
    "mon:red dragon",
    "obj:weapon:long sword",
    "obj:potion:ruby",
    "tex:wall:main",
    "tex:floor:main",
]

LEDGER_HEADER = (
    "# Ledger of generated art images (tools/sprites/generate.py).\n"
    "# One [[art]] row per generated image: key, file, model, date, prompt, raw_sha256.\n"
)


def slug_for(key):
    female = key.endswith("#f")
    base = key[:-2] if female else key
    slug = re.sub(r"[^a-z0-9]+", "-", base.lower()).strip("-") or "item"
    return f"{slug}.f" if female else slug


def mode_for(key):
    return "texture" if key.startswith("tex:") else "sprite"


def read_api_key():
    env_key = os.environ.get("GEMINI_API_KEY", "").strip()
    if env_key:
        return env_key
    res = subprocess.run(
        ["security", "find-generic-password", "-s", "gemini-api-key", "-w"],
        capture_output=True,
        text=True,
        check=False,
    )
    key = res.stdout.strip()
    if res.returncode != 0 or not key:
        raise RuntimeError("GEMINI_API_KEY is unset and Keychain item 'gemini-api-key' was not found")
    return key


def safe_error_text(err, secret=None):
    msg = str(err)
    if secret:
        msg = msg.replace(secret, "<redacted>")
    return msg


def build_request_body(prompt):
    return {
        "contents": [{"parts": [{"text": prompt}]}],
        "generationConfig": {
            "responseModalities": ["IMAGE"],
            "imageConfig": {"aspectRatio": "1:1", "imageSize": "512"},
        },
    }


def extract_image_bytes(payload):
    for cand in payload.get("candidates", []):
        for part in cand.get("content", {}).get("parts", []):
            inline = part.get("inlineData") or part.get("inline_data")
            if inline and "data" in inline:
                mime = inline.get("mimeType") or inline.get("mime_type") or "image/png"
                return base64.b64decode(inline["data"]), mime
    raise RuntimeError("Gemini response contained no inlineData image")


def call_gemini(model, prompt, api_key, timeout=120):
    url = f"{API_BASE}/{model}:generateContent"
    data = json.dumps(build_request_body(prompt)).encode("utf-8")
    req = urllib.request.Request(
        url,
        data=data,
        method="POST",
        headers={"Content-Type": "application/json", "x-goog-api-key": api_key},
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            payload = json.loads(resp.read().decode("utf-8"))
    except urllib.error.HTTPError as e:
        detail = ""
        try:
            detail = e.read().decode("utf-8", errors="replace")[:400]
        except Exception:
            pass
        raise RuntimeError(f"Gemini HTTP {e.code}: {safe_error_text(detail, api_key)}") from None
    except urllib.error.URLError as e:
        raise RuntimeError(f"Gemini request failed: {safe_error_text(e.reason, api_key)}") from None
    return extract_image_bytes(payload)


def load_ledger(path=LEDGER_PATH):
    if not path.exists():
        return []
    with open(path, "rb") as f:
        return tomllib.load(f).get("art", [])


def save_ledger(rows, path=LEDGER_PATH):
    ordered = sorted(rows, key=lambda r: r["key"])
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(write_rows(LEDGER_HEADER, "art", ordered))


def upsert_ledger_row(rows, row):
    kept = [r for r in rows if r["key"] != row["key"]]
    kept.append(row)
    return kept


def ensure_art_bin():
    bin_path = ROOT / "target/release/nethacked-view-art"
    if not bin_path.exists():
        subprocess.run(
            ["cargo", "build", "--release", "-p", "nethacked-view", "--bin", "nethacked-view-art"],
            cwd=ROOT,
            check=True,
        )
    return bin_path


def post_process(bin_path, key, raw_path, out_path):
    cmd = [str(bin_path), "--mode", mode_for(key), "--size", "64", str(raw_path), "--out", str(out_path)]
    res = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if res.returncode != 0:
        raise RuntimeError(f"nethacked-view-art failed for {key}: {res.stderr.strip()}")
    if res.stdout.strip():
        print(f"  {res.stdout.strip()}")


def update_manifest():
    files, count = build_manifest(ROOT)
    for path, text in files.items():
        Path(path).write_text(text)
    return count


def parse_args(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--pilot", action="store_true", help="generate the fixed 12-image pilot set")
    p.add_argument("--keys", nargs="+", help="explicit look or texture keys to generate")
    p.add_argument("--max-images", type=int, help="required cap for any run other than --pilot")
    p.add_argument("--model", default=DEFAULT_MODEL, help=f"Gemini image model (default {DEFAULT_MODEL})")
    p.add_argument("--force", action="store_true", help="regenerate images that already exist")
    p.add_argument("--dry-run", action="store_true", help="validate prompts and print estimate only")
    p.add_argument("--data", default=DEFAULT_DATA, help="NetHackED data/nethack-5.0 directory")
    p.add_argument("--nethack-src", default=DEFAULT_SRC, help="NetHack 5.0 C source directory")
    return p.parse_args(argv)


def resolve_keys(args):
    if args.pilot:
        return list(PILOT_KEYS)
    if not args.keys:
        raise SystemExit("error: specify --pilot or --keys KEY...")
    if args.max_images is None:
        raise SystemExit("error: --max-images N is required for any run other than --pilot")
    if len(args.keys) > args.max_images:
        raise SystemExit(
            f"error: requested {len(args.keys)} images, exceeding --max-images {args.max_images}"
        )
    return list(args.keys)


def main(argv=None):
    args = parse_args(argv)
    keys = resolve_keys(args)
    builder = PromptBuilder(args.data, args.nethack_src)
    prompts = {k: builder.build(k) for k in keys}

    ledger = load_ledger()
    done_keys = {r["key"] for r in ledger if (ROOT / r["file"]).exists()}
    todo = keys if args.force else [k for k in keys if k not in done_keys]

    est = len(todo) * PRICE_PER_IMAGE_512
    print(
        f"model={args.model} requested={len(keys)} to_generate={len(todo)} "
        f"estimated=${est:.3f} (${PRICE_PER_IMAGE_512:.3f}/image at 512, checked {PRICE_CHECKED_DATE})"
    )
    if args.dry_run or not todo:
        for k in todo:
            print(f"  - {k} -> assets/art/{slug_for(k)}.png [{mode_for(k)}]")
        return 0

    api_key = read_api_key()
    bin_path = ensure_art_bin()
    RAW_DIR.mkdir(parents=True, exist_ok=True)
    ART_DIR.mkdir(parents=True, exist_ok=True)
    today = dt.date.today().isoformat()

    for i, key in enumerate(todo, 1):
        slug = slug_for(key)
        raw_path = RAW_DIR / f"{slug}.png"
        out_path = ART_DIR / f"{slug}.png"
        print(f"[{i}/{len(todo)}] generating {key} ...")
        img_bytes, mime = call_gemini(args.model, prompts[key], api_key)
        if mime != "image/png":
            print(f"  warning: received {mime} for {key}")
        raw_path.write_bytes(img_bytes)
        raw_sha = hashlib.sha256(img_bytes).hexdigest()
        post_process(bin_path, key, raw_path, out_path)
        ledger = upsert_ledger_row(
            ledger,
            {
                "key": key,
                "file": f"assets/art/{slug}.png",
                "model": args.model,
                "date": today,
                "prompt": prompts[key],
                "raw_sha256": raw_sha,
            },
        )
        save_ledger(ledger)
        update_manifest()

    print(f"done: {len(todo)} image(s) generated, ledger updated at {LEDGER_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
