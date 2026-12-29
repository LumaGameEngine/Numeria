# Numeria runtime architecture

## Current design

The scene grid is the renderer's input, not the whole game. `core/runtime.rs` adds a bounded simulation layer above it: up to 32 identified entities, grid coordinates, solidity/interactability, glyph presentation, proximity interaction, two-choice dialogue definitions, and per-entity memory (meet count, trust, flags, and last player position). `GameWorld::step` consumes platform-neutral `Actions`; the desktop keyboard adapter and a D-pad adapter can produce the same actions. `GameWorld::compose` now returns a fresh composite from an immutable base scene, so moving entities do not leave stale glyphs behind. Dialogue selection handles sparse choice slots safely.

Dialogue definitions are data passed to the runtime, with first-visit and returning lines, choice labels/responses, and memory effects. The desktop runtime persists the fixed-size `NGM1` memory block atomically in `projects/default/save/runtime.ngm`. The village experiment is the first consumer and demonstrates movement, obstacle handling, an NPC, a choice, a response, and a changed returning conversation.

## Targets and honest limits

| Capability | Linux desktop | GBA ROM |
| --- | --- | --- |
| Scene rendering | Existing CPU render graph, lab viewport | Fixed 240×160 double-buffered Mode 4 C renderer |
| Input | WASD, E, Enter, arrow keys | D-pad, A, B, Start |
| Interactive sample | Runtime entities and registered dialogue | Built-in Mira sample in the C template |
| Memory | Save/load on desktop | In-session sample memory only |
| Arbitrary project-authored entity/dialogue graphs | Not serialized yet | Not exported yet |
| Scripting | Bounded Lua on desktop only | None; sample C runtime |
| GBA scene limit | n/a | 52×33 cells at 4×4 output pixels |

`numeria --play path/to/scene.nge` loads a scene into the desktop game viewport. F9 saves to the active scene path and F10 reloads it. The loaded scene is retained as the gameplay world and entity overlays are composed on top each frame. `tools/export_linux.sh` packages that host with a project scene, scripts, launcher and font license. The current GBA exporter packs only the scene and glyph atlas; the sample NPC and dialogue are template code. This means the two targets are playable prototypes, not yet feature-equivalent exports.

## Portability work still needed

The simulation API is small and fixed-capacity, but it currently lives inside the desktop binary, while the GBA demonstration is a separate C implementation. That is a drift risk. The sound long-term boundary is a dependency-free, fixed-memory runtime crate with no filesystem, Lua, X11 or heap requirement in its core; desktop and GBA should supply input, save storage, timing and pixel presentation as adapters. After that boundary is shared, a project format can serialize entity definitions and dialogue graphs once and both exporters can validate and package the same game data. Until then, projects should treat GBA and Linux feature support as different capability profiles.
