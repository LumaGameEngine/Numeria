# Numeria Engine

<div align="center">

**1995 graphics. Modern engineering.**

*Type a world. Play it.*

**Flouzy Software — Research Engine 02**

[![Rust](https://img.shields.io/badge/Rust-Orange-orange?logo=rust&logoColor=white)](Cargo.toml)
[![Lua](https://img.shields.io/badge/Lua-5.4-2C2D72?logo=lua&logoColor=white)](LUA_GRAPHICS_GUIDE.md)
[![NGE-V1](https://img.shields.io/badge/NGE--V1-Character%20Graphics-2563eb)](RESEARCH.md)
[![CPU First](https://img.shields.io/badge/CPU--First-Renderer-16a34a)](docs/ENGINE_RUNTIME.md)
[![Platform](https://img.shields.io/badge/Linux-x86__64%20%7C%20GBA-64748b)](docs/GBA_EXPORT.md)
[![Itch.io](https://img.shields.io/badge/Download-Itch.io-fa5c5c?logo=itchdotio&logoColor=white)](https://princeflouz.itch.io/numeria-engine)
[![Status](https://img.shields.io/badge/Status-0.1.0%20Alpha-f59e0b)](CHANGELOG.md)

</div>

## Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <a href="screenshots/Numeria1.png">
        <img src="screenshots/Numeria1.png" alt="Numeria Glyph Atlas and Graphics Laboratory" width="100%">
      </a>
      <sub><b>Graphics Laboratory</b><br>Glyph atlas, live viewport and render graph</sub>
    </td>
    <td width="50%" align="center">
      <a href="screenshots/Numeria2.png">
        <img src="screenshots/Numeria2.png" alt="Numeria light terrain simulation" width="100%">
      </a>
      <sub><b>Numerical Terrain</b><br>Animated world rendering from Lua</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <a href="screenshots/Numeria3.png">
        <img src="screenshots/Numeria3.png" alt="Numeria playable village scene" width="75%">
      </a>
      <br>
      <sub><b>Playable Village</b><br>Character-grid scenes, dialogue and experimental runtime</sub>
    </td>
  </tr>
</table>

## Overview

While everyone was making graphics more realistic, we decided to go backwards.

Numeria is an independent, lightweight experimental 2D game engine from Flouzy Software. It explores how ordinary characters, numbers and mathematical structures can become interactive graphical worlds.

Instead of relying on complex textures or dedicated graphics hardware, Numeria uses a CPU-based renderer that turns a compact scene grid into coloured pixels. A character can represent a player, obstacle, object or non-playable character; together, those symbols can form a playable environment.

The project studies graphics, computation, memory, compression and interactive software. Its philosophy is simple:

> **Use old technology to create something new.**

## Engine philosophy

Numeria is designed around CPU-first graphics, modest hardware requirements, a small dependency footprint, portable scene data and room for experimentation. It is not intended to replace conventional game engines. It explores alternative ways to represent, process and interact with graphical information.

## NGE-V1 graphics

NGE-V1 builds 2D scenes from character cells. Each cell stores a glyph and foreground/background colours. The CPU renderer resolves those cells through baked bitmap fonts into a framebuffer; palette effects are applied as a separate stage.

Rendering features include:

- Character- and number-based scene data.
- Regular and semibold bitmap glyphs.
- Colour, grayscale and green-phosphor display modes.
- Classic 8×8 and detailed 8×12 desktop glyphs.
- Fixed logical game resolutions, independent from the laboratory UI.
- Nearest-neighbour presentation and a compact render graph.

| Mode | Scene grid | Pixel output |
|---|---:|---:|
| Standard, classic glyphs | 52 × 33 cells | 416 × 264 |
| Extended, classic glyphs | 65 × 41 cells | 520 × 328 |
| Standard, detailed glyphs | 52 × 33 cells | 416 × 396 |
| Extended, detailed glyphs | 65 × 41 cells | 520 × 492 |
| Graphics Laboratory | — | 1280 × 640 |

Press **R** to switch between the standard and extended scene grids. **F7** selects detailed 8×12 glyphs; it does not change the scene's cell coordinates.

## Graphics Laboratory

The laboratory is Numeria's research workspace. It pairs each experiment with its own Lua example, so selecting a preset also loads the matching script. The interface includes a live game viewport, inspector, runtime console, performance details and render graph.

Six experiments are included:

1. **Empty Canvas** — editable `main.lua` starter.
2. **Numerical Terrain** — animated height values and density glyphs.
3. **Wave Simulation** — two animated wave fields.
4. **Playable Village** — movement, collision, Mira's dialogue and delivery tasks.
5. **Glyph Atlas** — printable ASCII glyphs and character codes.
6. **Pixel Sprites** — compact ASCII masks rendered as layered 2D character art.

Use **1–6** to select an experiment while the laboratory has focus, or use **Up/Down**. **F2** selects the next experiment. Clicks can also select an experiment or focus the viewport.

## Lua scripting and text-to-2D graphics

Lua scripts can draw into the active scene grid. Each preset has a matching example under `projects/default/scripts/`. The graphics API includes glyphs, cells, text, rectangles and bounded sprite masks. For example:

```lua
local g = numeria.graphics

g.clear(" ", 220, 220, 205, 20, 24, 28)
g.text(2, 1, "A SCRIPTED SCENE", 123, 196, 193)
g.sprite(12, 8, "..##..\n.####.\n######\n##..##", "#", 245, 185, 107)
```

The `sprite` mask accepts equal-width ASCII rows up to 16×16 cells. `#`, `1` and `X` draw the chosen glyph; `.`, `0` and spaces are transparent. This is a compact character-cell drawing tool, not the unreleased NGE-V2 sprite-synthesis system.

Scripts may define `on_init()`, `on_update(dt, input)` and `on_shutdown()`. The runtime bounds source size, Lua memory, callback instructions and draw commands per frame. Lua scripts do not receive filesystem, operating-system, package-loading or shell access. See [LUA_GRAPHICS_GUIDE.md](LUA_GRAPHICS_GUIDE.md) for the full API and examples.

### Controls

| Key | Action |
|---|---|
| F1 | Cycle colour, grayscale and green-phosphor modes |
| F2 | Select the next experiment |
| F3 | Toggle timing diagnostics |
| F4 | Mute or enable sound effects |
| F5 | Restart the experiment and Lua script |
| F6 | Reload the selected Lua script |
| F7 | Toggle detailed 8×12 glyphs |
| F9 | Save the current scene |
| F10 | Reload the scene and restart its runtime |
| 1–6 | Select an experiment while the lab has focus |
| Tab | Switch between experiment navigation and preview input |
| Up/Down | Navigate experiments while the lab has focus |
| Arrow keys | Browse the glyph atlas or dialogue choices |
| Enter | Focus the preview or advance a dialogue choice |
| Escape | Leave preview focus or close the application |
| WASD | Move in Playable Village or control the Pixel Sprites demo |
| E | Interact with Mira in Playable Village |
| R | Toggle standard and extended scene resolution |

The mouse can select experiments, focus the game viewport and use the palette, diagnostics, sound and glyph-detail controls. Numeria remains keyboard-first.

## Interactive worlds and runtime

The shared runtime provides a fixed-capacity set of entities, grid movement, solid collision, proximity interaction, choice dialogue and compact per-entity memory. The village demonstrates a player, an NPC, returning dialogue and persistent conversation state. Scene files use the portable `.nge` text format; runtime memory is stored separately.

Lua currently authors scene graphics and presentation-only dialogue overlays. It does not yet author runtime entities, collision rules, interactive dialogue graphs or save data. The GBA sample is a separate C runtime and does not execute desktop Lua scripts.

## Sound

Desktop Lua can request short tones with `numeria.audio.tone(hz, duration_ms)` or select a waveform and volume with `numeria.audio.play(...)`. Supported waveforms are sine, square, triangle and saw. Sound runs asynchronously so requests do not hold up rendering. Linux playback uses optional `aplay` from `alsa-utils`; Windows uses the native WinMM sound interface. The GBA demonstration uses its built-in square-wave audio channel.

## Engine architecture

| System | Responsibility |
|---|---|
| Engine core | Application lifecycle and coordination |
| NGE renderer | Character-to-pixel processing |
| Render graph | Glyph rasterisation, composition and palette processing |
| Scene system | Grid data, colour planes and `.nge` persistence |
| Input system | Keyboard and directional actions |
| Runtime | Entities, collision, dialogue and memory |
| Lua scripting | Bounded gameplay graphics and experiments |
| Graphics Laboratory | Presets, viewport and diagnostics |
| Export tools | Linux packaging, Windows packaging script and GBA ROM generation |

The renderer uses a single-pass glyph raster/composite path and reuses its framebuffer storage. Performance timings are visible in the inspector; **F3** reveals the raster and palette breakdown.

## Platform support

| Platform | Status |
|---|---|
| Linux x86_64 | Downloadable desktop build available; X11 desktop session required |
| Game Boy Advance | Experimental Dot Courier ROM available |
| Windows | Windows build script is included; no prebuilt `.exe` is included in this release |
| macOS / Android | Future research targets |

Do not use the Linux ZIP on Windows. A native Windows executable must be built and packaged on a Windows runner before the itch.io file can be marked for Windows.

### Linux

For the downloadable package, extract the ZIP and run `./run.sh` to start Dot Courier. Run `./numeria` from the same folder to open the Graphics Laboratory. Linux desktop builds require an X11-compatible session and runtime libraries.

To run from source:

```sh
cargo run --offline
```

To start a project scene with a Lua script:

```sh
cargo run -- --play projects/default/scenes/dot_courier.nge \
  --script projects/default/scripts/dot_adventure.lua
```

### Windows

The source contains target-specific window and sound backends and a PowerShell package script. On Windows, with Rust installed, run:

```powershell
cargo build --release --locked
powershell -ExecutionPolicy Bypass -File .\tools\export_windows.ps1
```

The script writes a Windows package ZIP under `dist`. This build path has not produced a prebuilt Windows download for the current itch.io release.

### Game Boy Advance

The experimental Dot Courier ROM uses Mode 4 at 240×160 with a maximum scene grid of 52×33 cells. It renders to an aligned EWRAM buffer, copies complete frames to the hidden VRAM page with 16-bit DMA, then swaps pages at VBlank. This avoids byte writes to VRAM during input-triggered redraws.

Controls: **D-pad** moves, **A** interacts/confirms, **B** closes dialogue, **Start** pauses, and **Select** cycles the colour modes. The GBA build requires devkitPro/devkitARM and libgba. See [docs/GBA_EXPORT.md](docs/GBA_EXPORT.md) for export steps and limitations.

## Dot Courier

Dot Courier is Numeria's compact Game Boy Advance demonstration. Collect glowing dots, speak with Mira, and complete her changing delivery requests. It explores directional controls, simple collision, dialogue, a small indexed-colour display and distribution under strict memory constraints.

The ROM is an experimental sample, not feature parity with the desktop engine. The exporter packages a scene and glyph atlas; it does not translate arbitrary Lua logic or export general runtime entity/dialogue graphs.

## NGE-V2 research

NGE-V2 is a future research direction, not a released renderer. It will investigate how characters and numerical structures can generate reusable 2D graphical objects through compact encodings, palette-indexed data and procedural sprite construction.

The long-term goal is to create interactive graphical environments from compact numerical representations without relying on conventional texture-heavy pipelines.

> **Characters become information. Information becomes graphics. Graphics become worlds.**

## Research roadmap

### NGE-V1

- Refine typography and graphical consistency.
- Improve scene and project authoring.
- Expand gameplay, dialogue and memory systems.
- Improve standalone export workflows.
- Validate Linux and Windows desktop releases.

### NGE-V2

- Character-to-sprite synthesis.
- Numerical graphical representation and compression.
- Palette-based sprite storage.
- Interactive graphical objects and lightweight animation.

### Platform research

- Broader Linux distribution support.
- General-purpose GBA exports and hardware-specific memory optimisation.
- Additional desktop and mobile targets.

## Distribution

The official page is [princeflouz.itch.io/numeria-engine](https://princeflouz.itch.io/numeria-engine). Numeria is distributed on a pay-what-you-want basis; optional contributions support continued research and development.

## Development transparency and status

Numeria is an independent research project designed and directed by Flouzy Software. AI-assisted programming, documentation and graphical design tools are used during development; architecture, implementation and research results remain subject to human review.

Numeria is experimental software. Features and platform support may change, and some systems are incomplete. This release demonstrates the project's direction and invites experimentation. Its progress is measured by what it can do with fewer resources and unconventional ideas—not by how closely it resembles a commercial engine.

## License and font attribution

The IBM Plex Mono font assets are distributed under the SIL Open Font License; the license is included under `assets/fonts/OFL-IBM-Plex-Mono.txt` and in release packages. See individual source files and project materials for their applicable licensing details.

---

**FLOUZY SOFTWARE**  
Independent game development, graphics engineering and experimental computing.  
**Research Engine 02 — Numeria**  
*Old technology. New possibilities.*
