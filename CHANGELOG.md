# Changelog

## Unreleased — renderer, scripting and GBA stability

- Added a bounded 16×16 ASCII-mask sprite command and a dedicated interactive Pixel Sprites Lua experiment for compact text-to-2D composition.
- Added direct 1–6 experiment selection and corrected the workstation's F2/Enter labels; compacted the experiment list to fit the new preset.
- Replaced the full-frame glyph-mask buffer with a single-pass glyph raster/composite path and switched nearest-neighbour UI sampling to integer coordinate mapping.
- Preserved Lua `on_init()` draw commands for the first update and after script restarts instead of clearing them before they can appear.
- Made entity composition non-destructive and corrected dialogue selection when choice slots are sparse or externally invalid.
- Reworked GBA presentation to draw into aligned EWRAM and DMA-copy complete frames into the hidden Mode 4 VRAM page using 16-bit writes before VBlank flips. This avoids unsupported byte writes to VRAM that can corrupt/flash adjacent pixels during input-driven redraws.

## Unreleased — itch.io readiness pass

- Replaced the GBA Mode 3 single-buffer renderer with double-buffered Mode 4 RGB332 output and VBlank page swaps to prevent tearing during full-frame redraws.
- Completed the GBA devkitARM Makefile: correct cross-linker, include paths, libgba linkage and generated ROM target; removed the VRAM macro collision.
- Added F9 scene save and F10 scene reload shortcuts. `--play` now keeps the loaded `.nge` scene as the world instead of regenerating the built-in village over it.
- Tightened Linux project exports with required entrypoint validation, a `run.sh` launcher, controls/readme and the IBM Plex Mono OFL license.
- Verified the desktop crate builds, the GBA ROM compiles with devkitARM, and the Linux project bundle is generated.

## Unreleased — Lua graphics scripts

- Added Lua drawing instructions for glyphs, colored cells, text, clears, filled rectangles and outlines.
- Added `--script path.lua`, `--help`, F6 source reload and an animated editable example script.
- Added explicit source, VM-memory, callback-instruction and per-frame draw-command limits; Lua has no filesystem or shell API.
- Replaced the interface bitmap font with IBM Plex Mono from Google Fonts and added a selectable Empty Canvas for script-driven scenes.
- Added mouse-click controls for experiment selection, viewport focus and lab header actions; retained keyboard controls.
- Added bounded Lua tone events on Linux plus a GBA hardware interaction tone, and made missing devkitARM dependencies fail with a clear build message.
- Added a default village scene and confirmed Linux release packaging and GBA C source packaging.
- Changed the game framebuffer to landscape 416×264 / 520×328 and replaced the remaining Tiny5Duo game atlases with IBM Plex Mono; removed the old font files.
- Added a WASD Lua input table and a playable dot-collection adventure with a nearby quest-giving NPC, changing delivery requests, dialogue, sound cues and F5 restart.
- Added headless `--check-script` validation that loads a script and runs one bounded update frame.
- Updated GBA controls: Start pauses/resumes and Select cycles colour, grayscale and phosphor palettes; D-pad/A/B retain movement and dialogue actions.

## 0.2.0 — Graphics Laboratory V1

- Replaced the empty scene workspace with a populated 1024×768 keyboard-controlled graphics laboratory.
- Split the application and game framebuffers; preserved 260×330 and added 325×410 game output resolutions.
- Added cached workstation chrome, panels, selection states, clipped bitmap text, a central viewport, inspector, runtime console and render graph.
- Added four selectable demonstrations: numerical terrain, animated wave simulation, playable village and glyph atlas.
- Added separated lab/preview focus, WASD village movement, tile collision, Mira interaction, and atlas arrow navigation.
- Added independent RGB, grayscale and green-phosphor game display modes.
- Added measured frame, simulation, render-stage and UI timings and runtime details to the inspector.
- Documented the laboratory controls, rendering stages, Lua limits and current research boundaries.
- Kept the dependency list unchanged.
- Replaced the hand-coded interface and game glyphs with baked regular and italic atlases from the imported Tiny5Duo fonts; the GBA exporter embeds the same game atlases.
