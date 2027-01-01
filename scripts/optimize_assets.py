#!/usr/bin/env python3
"""Generate optimized portrait, favicon, and Open Graph assets into site-assets/."""

from __future__ import annotations

import pathlib
from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC_PORTRAIT = ROOT / "assets" / "vene.png"
SRC_RULLST = ROOT / "assets" / "rullst-logo.png"
OUT_DIR = ROOT / "site-assets"


def load_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ]
    for path in candidates:
        p = pathlib.Path(path)
        if p.exists():
            return ImageFont.truetype(str(p), size)
    return ImageFont.load_default()


def build_portraits() -> None:
    im = Image.open(SRC_PORTRAIT).convert("RGBA")
    # Crop slightly around upper/center portrait framing
    w, h = im.size
    side = min(w, h)
    left = (w - side) // 2
    top = max(0, int((h - side) * 0.18))
    cropped = im.crop((left, top, left + side, top + side))

    p320 = cropped.resize((320, 320), Image.Resampling.LANCZOS)
    p320_rgb = Image.new("RGB", (320, 320), (7, 11, 21))
    p320_rgb.paste(p320, mask=p320.split()[3])
    p320_rgb.save(OUT_DIR / "vene-320.webp", format="WEBP", quality=82, method=6)
    p320_quant = p320_rgb.quantize(colors=192, method=Image.Quantize.MEDIANCUT)
    p320_quant.save(OUT_DIR / "vene-320.png", format="PNG", optimize=True)

    # Tight face crop: header logo, favicon and home-screen icon
    face = im.crop((232, 42, 702, 512)).convert("RGB")
    face.resize((128, 128), Image.Resampling.LANCZOS).save(OUT_DIR / "avatar.webp", format="WEBP", quality=84, method=6)
    face.resize((180, 180), Image.Resampling.LANCZOS).save(OUT_DIR / "touch-icon.png", format="PNG", optimize=True)
    fav = face.resize((64, 64), Image.Resampling.LANCZOS).convert("RGBA")
    mask = Image.new("L", (256, 256), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, 255, 255], radius=48, fill=255)
    fav.putalpha(mask.resize((64, 64), Image.Resampling.LANCZOS))
    fav.save(OUT_DIR / "favicon.png", format="PNG", optimize=True)

    if SRC_RULLST.exists():
        rullst = Image.open(SRC_RULLST).convert("RGBA")
        # Pad proportionally into a crisp 112x112 square for footer showcase
        rullst.thumbnail((112, 112), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (112, 112), (0, 0, 0, 0))
        offset = ((112 - rullst.width) // 2, (112 - rullst.height) // 2)
        canvas.paste(rullst, offset, rullst)
        canvas.save(OUT_DIR / "rullst-logo.webp", format="WEBP", quality=88, method=6)
        canvas.save(OUT_DIR / "rullst-logo.png", format="PNG", optimize=True)


def build_og_image() -> None:
    width, height = 1200, 630
    img = Image.new("RGB", (width, height), (7, 11, 21))
    draw = ImageDraw.Draw(img)

    # Subtle architectural grid lines matching rullst.win navy slate
    for x in range(0, width, 60):
        draw.line([(x, 0), (x, height)], fill=(18, 28, 46), width=1)
    for y in range(0, height, 60):
        draw.line([(0, y), (width, y)], fill=(18, 28, 46), width=1)

    # Lime-green & warm-orange accent bars (rullst.win palette)
    draw.rectangle([72, 72, 168, 78], fill=(176, 245, 136))
    draw.rectangle([176, 72, 224, 78], fill=(255, 173, 114))

    # Card panel
    draw.rounded_rectangle([56, 56, width - 56, height - 56], radius=24, outline=(38, 54, 74), width=2)

    # Portrait circle on the right
    portrait = Image.open(SRC_PORTRAIT).convert("RGBA")
    side = min(portrait.size)
    portrait = portrait.crop(((portrait.width - side) // 2, 0, (portrait.width + side) // 2, side))
    portrait = portrait.resize((270, 270), Image.Resampling.LANCZOS)
    mask = Image.new("L", (270, 270), 0)
    ImageDraw.Draw(mask).ellipse([0, 0, 270, 270], fill=255)
    ring_x, ring_y = 835, 180
    draw.ellipse([ring_x - 8, ring_y - 8, ring_x + 278, ring_y + 278], outline=(176, 245, 136), width=4)
    img.paste(portrait, (ring_x, ring_y), mask)

    font_eyebrow = load_font(22, bold=True)
    font_title = load_font(64, bold=True)
    font_sub = load_font(28, bold=False)
    font_meta = load_font(22, bold=True)

    draw.text((92, 110), "VENELOUIS.DE  ·  RULLST 13.1", fill=(255, 173, 114), font=font_eyebrow)
    draw.text((92, 168), "Venelouis", fill=(241, 245, 251), font=font_title)
    draw.text((92, 250), "Tech Educator · Multi-Cloud", fill=(176, 245, 136), font=load_font(34, bold=True))
    draw.text((92, 315), "Criador do Rullst (Rust), professor no", fill=(169, 183, 205), font=font_sub)
    draw.text((92, 355), "Clube Amplexo Educação e mentor ICO/ACSL.", fill=(169, 183, 205), font=font_sub)

    draw.rounded_rectangle([92, 445, 760, 520], radius=14, fill=(16, 24, 39), outline=(38, 54, 74), width=2)
    draw.text((116, 469), "58 Badges Credly  ·  ICO 2025 1º & 3º  ·  vene.win", fill=(128, 186, 255), font=font_meta)

    img.save(OUT_DIR / "og-image.png", format="PNG", optimize=True)


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    (OUT_DIR / "flags").mkdir(parents=True, exist_ok=True)
    build_portraits()
    build_og_image()
    for p in sorted(OUT_DIR.glob("*")):
        if p.is_file():
            print(f"{p.name}: {p.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
