# Numeria — Release Notes

## 0.1.0 Alpha — graphics and runtime update

This update expands Numeria's compact text-based workflow with a first step toward drawing reusable 2D forms from text data, improves the laboratory controls and reduces rendering work.

### Added

- **Pixel Sprites** experiment with a paired Lua sample.
- `numeria.graphics.sprite(x, y, mask, glyph, r, g, b)` for bounded ASCII masks up to 16×16 cells. `#`, `1` and `X` draw; `.`, `0` and spaces are transparent.
- Direct experiment selection with number keys 1–6 while the laboratory has focus.
- GBA sample rendering through an aligned EWRAM buffer and 16-bit DMA to the hidden Mode 4 page.

### Improved

- Desktop glyph rendering now rasterises and composites in one pass without a full-frame intermediate glyph mask.
- Nearest-neighbour viewport sampling uses integer coordinate mapping.
- The Graphics Laboratory list fits all six experiments and labels F2 as next experiment; Enter is labelled as preview focus.
- GBA frames are copied to the hidden page before page flips at VBlank, avoiding direct byte writes to VRAM during redraws.

### Fixed

- Lua drawing commands queued by `on_init()` are retained for the first update and after script restarts.
- Moving runtime entities are composited over a fresh base scene, preventing old glyphs from remaining at previous positions.
- Dialogue navigation now handles sparse choice slots and clamps invalid selections safely.
- Incomplete scene storage is cleared before rendering so stale pixels do not leak from an earlier frame.

### Packages

- Linux x86_64 desktop ZIP: run `./run.sh` for Dot Courier or `./numeria` for the Graphics Laboratory.
- Source ZIP: includes the updated engine, Lua samples, documentation and export tools.
- Experimental GBA ROM: Dot Courier sample.

There is no prebuilt Windows `.exe` in this release. The Windows PowerShell exporter is included in the source package; Windows availability should only be advertised after a native Windows build is produced and checked.

Numeria remains experimental. The GBA ROM has been built with devkitPro, but visual validation on a GBA device or emulator is still needed.
