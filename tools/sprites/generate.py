#!/usr/bin/env python3
"""Generates sprites and textures via the Gemini image API or local mflux (MLX).

Standard library only. For --backend gemini, reads GEMINI_API_KEY from the
environment, else from macOS Keychain item `gemini-api-key`, and sends it only
as `x-goog-api-key`. For --backend mflux, invokes `mflux-generate` locally.
"""
import argparse
import base64
import datetime as dt
import hashlib
import json
import os
import re
import shutil
import struct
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
from heroes import HERO_EYES, hero_keys  # noqa: E402
from belongings import is_long  # noqa: E402
from manifest import build_manifest  # noqa: E402
from prompts import FURNITURE_DESCRIPTIONS, PromptBuilder  # noqa: E402
from weapons import turn_for  # noqa: E402

DEFAULT_MODEL = "gemini-3.1-flash-image"
DEFAULT_MFLUX_MODEL = "schnell"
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
    "# One [[art]] row per generated image: key, file, model, date, prompt, raw_sha256, metrics.\n"
)


def slug_for(key):
    female = key.endswith("#f")
    base = key[:-2] if female else key
    slug = re.sub(r"[^a-z0-9]+", "-", base.lower()).strip("-") or "item"
    return f"{slug}.f" if female else slug


def mode_for(key):
    if key in FURNITURE_DESCRIPTIONS:
        return "sprite"
    if key.startswith("hero:"):
        return "portrait"
    return "texture" if key.startswith("tex:") else "sprite"


def seed_for(key, override=None):
    if override is not None:
        return override
    return int(hashlib.sha256(key.encode("utf-8")).hexdigest()[:8], 16) & 0x7FFFFFFF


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


def find_mflux_bin():
    found = shutil.which("mflux-generate")
    if found:
        return found
    fallback = Path.home() / ".local/bin/mflux-generate"
    if fallback.exists():
        return str(fallback)
    raise RuntimeError("mflux-generate not found; install with: uv tool install --python 3.12 mflux")


def call_mflux(model, prompt, out_path, args, seed):
    bin_path = find_mflux_bin()
    # mflux-generate appends _1 instead of overwriting an existing output file.
    Path(out_path).unlink(missing_ok=True)
    cmd = [
        bin_path,
        "--model", model,
        "--quantize", str(args.quantize),
        "--steps", str(args.steps),
        "--seed", str(seed),
        "--width", str(args.gen_size),
        "--height", str(args.gen_size),
        "--prompt", prompt,
        "--output", str(out_path),
    ]
    if args.lora_path:
        cmd.extend(["--lora", str(args.lora_path), str(args.lora_scale)])
    res = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if res.returncode != 0:
        detail = (res.stderr or res.stdout).strip()[-400:]
        raise RuntimeError(f"mflux-generate failed: {detail}")


def png_size(path):
    data = Path(path).read_bytes()
    if len(data) < 24 or data[:8] != b"\x89PNG\r\n\x1a\n":
        return ""
    w = struct.unpack(">I", data[16:20])[0]
    h = struct.unpack(">I", data[20:24])[0]
    return f"{w}x{h}"


def parse_art_metrics(stdout):
    out = {}
    for line in stdout.splitlines():
        s = line.strip()
        if s.startswith("metrics:"):
            for tok in s.split()[1:]:
                if "=" not in tok:
                    continue
                k, v = tok.split("=", 1)
                if k == "opaque_pct":
                    out["opaque_pct"] = float(v)
                elif k == "bbox":
                    out["bbox"] = v
                elif k in ("magenta_residual", "palette_colors"):
                    out[k] = int(v)
        elif s.startswith("seams:"):
            for tok in s.split()[1:]:
                if "=" not in tok:
                    continue
                k, v = tok.split("=", 1)
                if k in ("seam_diff", "interior_diff"):
                    out[k] = float(v)
                elif k == "ratio":
                    out["seam_ratio"] = float(v)
                elif k == "palette_colors":
                    out["palette_colors"] = int(v)
    return out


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
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    bin_path = target / "release/nethacked-view-art"
    if not bin_path.exists():
        subprocess.run(
            ["cargo", "build", "--release", "-p", "nethacked-view", "--bin", "nethacked-view-art"],
            cwd=ROOT,
            check=True,
        )
    return bin_path


def post_process(bin_path, key, raw_path, out_path):
    cmd = [str(bin_path), "--mode", mode_for(key), "--size", "64", str(raw_path), "--out", str(out_path)]
    if key in HERO_EYES:
        cmd += ["--eyes", str(HERO_EYES[key])]
    _, cls, name = (key.split(":", 2) + ["", ""])[:3]
    if cls == "weapon" or is_long(cls, name):
        cmd += ["--turn", str(turn_for(name))]
    res = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if res.returncode != 0:
        raise RuntimeError(f"nethacked-view-art failed for {key}: {res.stderr.strip()}")
    if res.stdout.strip():
        print(f"  {res.stdout.strip()}")
    return parse_art_metrics(res.stdout)


def update_manifest():
    files, count = build_manifest(ROOT)
    for path, text in files.items():
        Path(path).write_text(text)
    return count


def parse_args(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--backend", choices=["gemini", "mflux"], default="gemini")
    p.add_argument("--pilot", action="store_true", help="generate the fixed 12-image pilot set")
    p.add_argument("--heroes", action="store_true", help="every hero's portrait, all 54")
    p.add_argument("--keys", nargs="+", help="explicit look or texture keys to generate")
    p.add_argument("--max-images", type=int, help="required cap for any run other than --pilot")
    p.add_argument("--model", help=f"model name (default {DEFAULT_MODEL} / {DEFAULT_MFLUX_MODEL})")
    p.add_argument("--quantize", type=int, choices=[4, 8], default=4, help="mflux quantization bits")
    p.add_argument("--steps", type=int, default=4, help="mflux inference steps")
    p.add_argument("--gen-size", type=int, default=512, help="mflux square generation resolution")
    p.add_argument("--seed", type=int, help="fixed mflux seed (default: deterministic per-key hash)")
    p.add_argument("--lora-path", help="optional local or Hugging Face LoRA path for mflux")
    p.add_argument("--lora-scale", type=float, default=1.0, help="LoRA scale for mflux")
    p.add_argument("--force", action="store_true", help="regenerate images that already exist")
    p.add_argument("--reprocess", action="store_true", help="redo the images from the kept raw files")
    p.add_argument("--dry-run", action="store_true", help="validate prompts and print estimate only")
    p.add_argument("--data", default=DEFAULT_DATA, help="NetHackED data/nethack-5.0 directory")
    p.add_argument("--nethack-src", default=DEFAULT_SRC, help="NetHack 5.0 C source directory")
    return p.parse_args(argv)


def resolve_keys(args):
    if args.pilot:
        return list(PILOT_KEYS)
    if args.heroes:
        args.keys = hero_keys()
    if not args.keys:
        raise SystemExit("error: specify --pilot, --heroes or --keys KEY...")
    if args.max_images is None:
        raise SystemExit("error: --max-images N is required for any run other than --pilot")
    if len(args.keys) > args.max_images:
        raise SystemExit(
            f"error: requested {len(args.keys)} images, exceeding --max-images {args.max_images}"
        )
    return list(args.keys)


def ledger_model_name(args, model):
    if args.backend == "mflux":
        return f"mflux:{model}-q{args.quantize}"
    return model


def generate_one(args, model, key, prompt, raw_path, api_key):
    if args.reprocess:
        return raw_path.read_bytes()
    if args.backend == "mflux":
        seed = seed_for(key, args.seed)
        call_mflux(model, prompt, raw_path, args, seed)
        return raw_path.read_bytes()
    img_bytes, mime = call_gemini(model, prompt, api_key)
    if mime != "image/png":
        print(f"  warning: received {mime} for {key}")
    raw_path.write_bytes(img_bytes)
    return img_bytes


def main(argv=None):
    args = parse_args(argv)
    keys = resolve_keys(args)
    model = args.model or (DEFAULT_MFLUX_MODEL if args.backend == "mflux" else DEFAULT_MODEL)
    builder = PromptBuilder(args.data, args.nethack_src)
    prompts = {k: builder.build(k) for k in keys}

    ledger = load_ledger()
    done_keys = {r["key"] for r in ledger if (ROOT / r["file"]).exists()}
    todo = keys if args.force or args.reprocess else [k for k in keys if k not in done_keys]

    if args.backend == "mflux":
        print(
            f"backend=mflux model={model}-q{args.quantize} requested={len(keys)} "
            f"to_generate={len(todo)} estimated=$0.000 (local mflux)"
        )
    else:
        est = len(todo) * PRICE_PER_IMAGE_512
        print(
            f"model={model} requested={len(keys)} to_generate={len(todo)} "
            f"estimated=${est:.3f} (${PRICE_PER_IMAGE_512:.3f}/image at 512, checked {PRICE_CHECKED_DATE})"
        )
    if args.dry_run or not todo:
        for k in todo:
            print(f"  - {k} -> assets/art/{slug_for(k)}.png [{mode_for(k)}]")
        return 0

    gemini = args.backend == "gemini" and not args.reprocess
    api_key = read_api_key() if gemini else None
    bin_path = ensure_art_bin()
    RAW_DIR.mkdir(parents=True, exist_ok=True)
    ART_DIR.mkdir(parents=True, exist_ok=True)
    today = dt.date.today().isoformat()
    recorded_model = ledger_model_name(args, model)

    for i, key in enumerate(todo, 1):
        slug = slug_for(key)
        raw_path = RAW_DIR / f"{slug}.png"
        out_path = ART_DIR / f"{slug}.png"
        print(f"[{i}/{len(todo)}] generating {key} ({recorded_model}) ...")
        img_bytes = generate_one(args, model, key, prompts[key], raw_path, api_key)
        metrics = post_process(bin_path, key, raw_path, out_path)
        row = {
            "key": key,
            "file": f"assets/art/{slug}.png",
            "model": recorded_model,
            "date": today,
            "prompt": prompts[key],
            "raw_sha256": hashlib.sha256(img_bytes).hexdigest(),
            "raw_size": png_size(raw_path),
            "raw_bytes": len(img_bytes),
            "out_bytes": out_path.stat().st_size,
        }
        if args.reprocess:
            # The image is the old one: so are its prompt, model and date.
            made = next(r for r in ledger if r["key"] == key)
            if made["raw_sha256"] != row["raw_sha256"]:
                raise SystemExit(f"error: {raw_path} is not the image the ledger has for {key}")
            row.update({k: made[k] for k in ("model", "date", "prompt")})
        row.update(metrics)
        ledger = upsert_ledger_row(ledger, row)
        save_ledger(ledger)
        update_manifest()

    print(f"done: {len(todo)} image(s) generated, ledger updated at {LEDGER_PATH}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
