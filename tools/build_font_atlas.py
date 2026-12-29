#!/usr/bin/env python3
"""Bake UI and game TTF assets into dependency-free bitmap atlases.

Pillow is only needed when regenerating the checked-in binary atlases. Neither
the Linux game nor the GBA ROM performs TTF parsing or font rasterization.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
FONTS = ROOT / "assets" / "fonts"
ASCII = range(32, 127)


def load_font(path: Path, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(path), size)


def bake(path: Path, size: int, width: int, height: int) -> bytes:
    font = load_font(path, size)
    output = bytearray()
    for codepoint in ASCII:
        glyph = chr(codepoint)
        left, top, right, bottom = font.getbbox(glyph)
        canvas = Image.new("L", (max(4, right - left + 4), max(4, bottom - top + 4)), 0)
        ImageDraw.Draw(canvas).text((2 - left, 2 - top), glyph, font=font, fill=255)
        bounds = canvas.getbbox()
        cell = Image.new("L", (width, height), 0)
        if bounds:
            glyph_image = canvas.crop(bounds)
            scale = min(width / glyph_image.width, height / glyph_image.height)
            target = (
                max(1, round(glyph_image.width * scale)),
                max(1, round(glyph_image.height * scale)),
            )
            glyph_image = glyph_image.resize(target, Image.Resampling.LANCZOS)
            x = (width - glyph_image.width) // 2
            y = (height - glyph_image.height) // 2
            cell.paste(glyph_image, (x, y))
        mask = cell.load()
        for row in range(height):
            bits = 0
            for column in range(width):
                if mask[column, row] >= 112:
                    bits |= 1 << (width - column - 1)
            output.append(bits)
    return bytes(output)


def main() -> None:
    ui_fonts = {
        "regular": FONTS / "IBMPlexMono-Regular.ttf",
        "semibold": FONTS / "IBMPlexMono-SemiBold.ttf",
    }
    for style, path in ui_fonts.items():
        (FONTS / f"ibm_plex_mono_{style}_ui_8x12.bin").write_bytes(
            bake(path, size=14, width=8, height=12)
        )

    game_fonts = {
        "regular": FONTS / "IBMPlexMono-Regular.ttf",
        "semibold": FONTS / "IBMPlexMono-SemiBold.ttf",
    }
    for style, path in game_fonts.items():
        (FONTS / f"ibm_plex_mono_{style}_game_8x8.bin").write_bytes(
            bake(path, size=12, width=8, height=8)
        )
        (FONTS / f"ibm_plex_mono_{style}_game_5x7.bin").write_bytes(
            bake(path, size=8, width=5, height=7)
        )


if __name__ == "__main__":
    main()
