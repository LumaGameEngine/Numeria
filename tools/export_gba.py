#!/usr/bin/env python3
"""Pack a Numeria .nge scene and the IBM Plex Mono bitmap atlases for GBA."""
import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
FONTS = ROOT / "assets/fonts"

def main():
    ap = argparse.ArgumentParser(description="Export a compact Numeria GBA ROM project")
    ap.add_argument("scene", type=pathlib.Path, help="source .nge scene")
    ap.add_argument("--out", type=pathlib.Path, default=pathlib.Path("build/gba"))
    args = ap.parse_args()
    try:
        lines = args.scene.read_text(encoding="ascii").splitlines()
        h = lines[0].split()
        if h[0] == "NUMERIA_SCENE_1": cols, rows, base = 52, 33, 1
        elif h[0] == "NUMERIA_SCENE_2" and len(h) == 3: cols, rows, base = int(h[1]), int(h[2]), 1
        else: raise ValueError("unsupported scene header")
        if not (1 <= cols <= 52 and 1 <= rows <= 33) or len(lines) != base + rows * 3:
            raise ValueError("GBA scenes must be at most 52 x 33 cells and contain all three planes")
        glyphs = [list(row) for row in lines[base:base+rows]]
        if any(len(r) != cols or any(ord(c) < 32 or ord(c) > 126 for c in r) for r in glyphs):
            raise ValueError("glyph plane must contain printable ASCII cells")
        planes = []
        for offset in (base+rows, base+2*rows):
            p = []
            for row in lines[offset:offset+rows]:
                vals = row.split()
                if len(vals) != cols: raise ValueError("colour plane width mismatch")
                for value in vals:
                    if not re.fullmatch(r"[0-9a-fA-F]{6}", value): raise ValueError("invalid RGB colour")
                    r,g,b = (int(value[i:i+2],16) for i in (0,2,4))
                    p.append(((r>>3)<<10)|((g>>3)<<5)|(b>>3))
            planes.append(p)
        font_regular = (FONTS / "ibm_plex_mono_regular_game_5x7.bin").read_bytes()
        font_italic = (FONTS / "ibm_plex_mono_semibold_game_5x7.bin").read_bytes()
        if len(font_regular) != 95 * 7 or len(font_italic) != 95 * 7:
            raise ValueError("IBM Plex Mono game atlases must contain 95 seven-row glyphs")
        def c_font(name, data):
            rows = [data[i:i+7] for i in range(0, len(data), 7)]
            return f"static const uint8_t {name}[95][7] = {{" + ",".join("{"+",".join(map(str,row))+"}" for row in rows) + "};\n"
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / "scene_data.h").write_text(
            "#pragma once\n#include <stdint.h>\n"
            f"#define SCENE_W {cols}\n#define SCENE_H {rows}\n"
            "static const uint8_t scene_glyphs[SCENE_W*SCENE_H] = {" + ",".join(str(ord(c)) for r in glyphs for c in r) + "};\n"
            "static const uint16_t scene_fg[SCENE_W*SCENE_H] = {" + ",".join(map(str,planes[0])) + "};\n"
            "static const uint16_t scene_bg[SCENE_W*SCENE_H] = {" + ",".join(map(str,planes[1])) + "};\n"
            + c_font("glyph_5x7", font_regular)
            + c_font("glyph_italic_5x7", font_italic)
        )
        template = ROOT / "templates/gba"
        for name in ("Makefile", "main.c"):
            (args.out / name).write_bytes((template / name).read_bytes())
        print(f"Packed {cols}x{rows} cells into {args.out}; build with devkitARM/devkitPro: make -C {args.out}")
    except (OSError, ValueError, IndexError) as exc:
        print(f"GBA export failed: {exc}", file=sys.stderr); return 1
    return 0

if __name__ == "__main__": raise SystemExit(main())
