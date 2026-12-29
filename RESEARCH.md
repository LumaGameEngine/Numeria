# Numeria Graphics Laboratory V1

## Research target

Explore how readable and expressive a small CPU-rendered 2D scene can be when its visual data is represented by glyphs, digits and per-cell colour. The laboratory compares a few concrete scene generators in one fixed presentation path, so palette and glyph changes can be observed without a full editor or GPU renderer obscuring the result.

## Scene and framebuffer

The game scene stores a glyph and RGB foreground/background colours per cell. Standard mode is 52×33 cells, rasterized into a 416×264 landscape framebuffer. Extended mode is 65×41 cells at 520×328. The renderer reuses framebuffer and glyph-mask allocations and maps the game output into a separate laboratory UI framebuffer. The laboratory interface uses its own colors and is unaffected by game palette processing. `.nge` scenes can be saved with F9 and reloaded with F10; `--play path/to/scene.nge` uses the loaded scene as the gameplay world's base layer.

## Experiments

### Numerical terrain

A continuous combination of sine and cosine fields generates elevation values. Quantized values select glyph density and colour bands, providing a compact terrain-like scalar-field view.

### Wave simulation

Two time-varying mathematical fields generate digit and symbol patterns. Animation advances while the preview is focused, making keyboard focus an explicit pause/resume boundary.

### Playable village

A static character grid contains a player, buildings, trees, paths, water and Mira. The player moves over passable tiles, scenery blocks movement, and E opens proximity dialogue. This is a small test scene for input, grid collision and interaction, not a general entity/physics system.

### Glyph atlas

The atlas shows printable ASCII glyphs with numeric identifiers. Arrow navigation selects the current glyph. IBM Plex Mono regular and semibold are baked to printable-ASCII 8×12 UI, 8×8 desktop scene, and 5×7 GBA atlases. Runtime targets consume static bitmap data, with no TTF parsing on device. The Empty Canvas experiment leaves the cell scene blank so script output is visible without a generated preset.

## Rendering stages

The application reports measured times from the implemented CPU pipeline:

1. Scene glyph resolution and glyph-mask generation.
2. Foreground/background layer composition into the game framebuffer.
3. RGB, grayscale, or green-phosphor palette processing.
4. Integer nearest-neighbour presentation into the laboratory viewport.

The inspector's total render time sums the first three measured stages. FPS is derived from elapsed frame intervals; simulation and UI times are separately sampled. These are runtime observations, not fixed benchmark claims.

## Runtime and controls

The main loop is capped at 60 updates per second by minifb. Tab switches laboratory and preview focus. Arrow keys navigate the experiment list or glyph atlas; WASD and E are gameplay-only. F1 cycles the three game palette modes; F2 changes experiment; F3 reveals diagnostics; F5 regenerates the active experiment and restarts Lua; F6 reloads Lua; F9 saves the active scene; F10 reloads it; R toggles game resolution. Focus separation prevents simultaneous menu and player movement.

Lua 5.4 is embedded through the existing `mlua` dependency with filesystem, shell, package and debug libraries omitted. Scripts can issue bounded glyph, colored-cell, text, clear, filled-rectangle and rectangle-outline drawing instructions through `numeria.graphics`. Use `--script path.lua` to choose a file; F6 reloads it from disk and F5 restarts its callbacks. The default script is an editable animated example. The runtime caps source size at 256 KiB, memory at 8 MiB, instructions at 100,000 per callback and draw commands at 4096 per frame.

## Current boundaries

This laboratory is a research workbench with four built-in generators and scene persistence; it is not yet a full visual scene editor, general-purpose font editor, sprite/animation system, physics engine or AI framework. Village collision is tile-based. Lua currently controls scene graphics through bounded draw instructions, rather than arbitrary entity control. The GBA sample uses a separate freestanding C runtime: double-buffered Mode 4 at 240×160, RGB332 palette indices, and VBlank-synchronised page swaps. Lua scripts are not translated or executed on GBA, project-authored entities/dialogues are not exported, and GBA save data is not persistent. Linux project exports include a launcher and font license but require a compatible X11 desktop environment.
