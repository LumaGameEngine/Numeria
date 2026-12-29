# Numeria Lua Graphics and World Guide

Numeria scripts issue scene-cell drawing commands. The engine then sends the resulting scene through its real CPU RenderGraph: scene data → static camera/viewport → glyph generation → foreground/background composition → selected palette → final framebuffer. The RenderGraph panel reports measured timings for these stages; scripts do not fake or replace those stages.

## Run and reload a script

```sh
cargo run -- --script projects/default/scripts/main.lua
cargo run -- --play projects/default/scenes/main.nge --script projects/default/scripts/main.lua
```

Each preset loads its paired example script: `main.lua` for Empty Canvas, `examples/numerical_terrain.lua`, `examples/wave_simulation.lua`, `dot_adventure.lua` for Playable Village, `examples/glyph_atlas.lua`, or `examples/pixel_sprites.lua`. Selecting a different experiment swaps scripts and restarts the new example. Press **1–6** to select an experiment directly. Launch with `--script path/to/script.lua` to pin a custom script across experiment changes. Edit the selected `.lua` file and press **F6** to reload it. **F5** calls `on_shutdown()` and `on_init()` again. A custom script path is automatically opened with the preview focused. Script execution is bounded: 256 KiB source, 8 MiB Lua memory, 100,000 instructions per callback and 4096 draw commands per frame. Lua does not receive filesystem, package, OS or shell functions. The lab responds to mouse clicks: click an experiment to select it, click the game viewport to focus it, or click the top palette/next/diagnostic/sound controls.

Callbacks are optional:

```lua
function on_init() end
function on_update(dt) end -- dt is seconds since the previous frame
function on_shutdown() end
```

## Graphics commands

Choose **Empty Canvas** from the experiment list to avoid a generated preset. Coordinates and dimensions are measured in character cells, starting at `(0, 0)`. Standard scenes are 52×33 cells; press **R** for 65×41. Press **F7** to render each scene glyph with the denser 8×12 atlas instead of the classic 8×8 atlas; this adds bitmap detail without changing logical coordinates. RGB values are integers from 0 to 255. Glyphs must be one printable ASCII character.

```lua
local g = numeria.graphics

g.clear(" ", 220, 220, 205, 24, 31, 32) -- glyph, foreground RGB, background RGB
g.glyph(4, 3, "@", 241, 237, 220)       -- preserve that cell's background
g.cell(5, 3, "#", 163, 194, 165, 31, 38, 43)
g.text(2, 1, "A REAL SCRIPTED SCENE", 123, 196, 193)
g.fill_rect(2, 5, 20, 1, "-", 73, 91, 98, 24, 31, 32)
g.rect(1, 1, 24, 12, "+", 112, 145, 132, 24, 31, 32)
g.sprite(25, 8, "..##..\n.####.\n######\n##..##", "#", 245, 185, 107)
```

`text` clips at the scene edge and supports printable ASCII plus line breaks. Rectangles and sprites are clipped to the current logical scene. Sprite masks have equal-width ASCII rows (up to 16×16); `#`, `1` and `X` place the chosen glyph, while `.`, `0` and spaces stay transparent. Calls are queued and applied before the next RenderGraph render. A script that submits draw commands uses the text-cell render path so letters and symbols remain visible even when the selected built-in experiment normally maps numeric density. The **Pixel Sprites** preset demonstrates moving a compact text mask as layered 2D art.

### Animated scene example

```lua
local time = 0

function on_update(dt)
    time = time + dt
    local g = numeria.graphics
    g.clear(" ", 220, 220, 205, 20, 24, 28)
    g.text(2, 1, "TIDE STUDY", 190, 204, 177)
    g.rect(1, 1, 48, 28, "+", 73, 91, 98, 20, 24, 28)

    for x = 0, 43 do
        local y = 14 + math.floor(math.sin(x * 0.23 + time * 2) * 4)
        g.glyph(x + 3, y, "~", 123, 196, 193)
    end
end
```

## Character-compressed 2D scenes

The current 2D representation is already a compact character grid: one ASCII glyph plus foreground/background colors per scene cell. There is no hidden sprite bitmap. Build art from rows of characters and map each character to a cell style; use a small set of glyphs for player, NPC, walls, foliage, water and paths. Draw only changed cells when practical, and stay within the 4096-command frame limit. This keeps scenes compatible with the lightweight GBA cell renderer and Linux CPU renderer.

Example character map:

```lua
local map = {
    "################",
    "#....T.....W...#",
    "#..@.....N.....#",
    "#....====......#",
    "################",
}

function on_update(dt)
    local g = numeria.graphics
    g.clear(" ", 220, 220, 205, 20, 24, 28)
    for y, row in ipairs(map) do
        for x = 1, #row do
            local ch = row:sub(x, x)
            local r, green, b = 190, 190, 177
            if ch == "#" then r, green, b = 112, 145, 132 end
            if ch == "T" then r, green, b = 163, 194, 165 end
            if ch == "W" then r, green, b = 91, 142, 166 end
            if ch == "@" then r, green, b = 244, 190, 104 end
            g.glyph(x - 1, y - 1, ch, r, green, b)
        end
    end
end
```

This draws a visual map. For collision, moving entities, NPC interaction and persistent character memory, use the built-in **Playable Village** experiment: focus its preview, move with WASD, interact with E, and advance/choose dialogue with Enter and the arrow keys. The shared world runtime has a fixed capacity of 32 entities and compact per-entity memory saved under `projects/default/save/`. Lua currently draws and displays dialogue over the scene; it does not yet author or mutate world entities, collision rules, dialogue choices or save data.

## Dialogue overlay

Scripts can display short dialogue in the laboratory console panel:

```lua
numeria.dialogue.show("Mira", "The tide is low. We can cross now.")
-- Later, when the scene no longer needs it:
numeria.dialogue.hide()
```

Speaker and text limits are 64 and 512 bytes. For interactive conversations with choices and memory, use the existing village dialogue runtime; the Lua overlay is currently presentation-only.

## Procedural audio

```lua
numeria.audio.tone(660, 120) -- frequency in Hz, duration in milliseconds
numeria.audio.play(440, 180, "triangle", 28)
numeria.audio.play(880, 90, "square", 18)
```

`tone` remains the compact sine-wave call. `play` accepts `sine`, `square`, `triangle` or `saw`, with an optional volume from 0 to 100 (default 35). Frequency is limited to 40–4000 Hz and duration to 10–2000 ms. Linux synthesis and `aplay` playback run on a background worker with a small bounded queue; Windows uses the native WinMM WAV player on that worker. Sound requests do not stall rendering, and F4 mutes or enables effects. Linux audio requires optional `aplay` from `alsa-utils`; without it, visuals and gameplay continue. The GBA sample runtime uses its hardware square-wave channel for its interaction cue. This provides lightweight procedural effects rather than streamed music or a general mixer.

## Controls and palette

### Playable Lua example

Run `cargo run -- --script projects/default/scripts/dot_adventure.lua`. Use **WASD** to walk, collect the glowing `*` cells, approach Mira (`N`) and press **E**. Collect the requested amount, return to Mira and interact to deliver. The requested quantity changes after each delivery. **F5** restarts the game state. `on_update(dt, input)` receives booleans named `up`, `down`, `left`, `right`, `interact`, `confirm` and `restart` in its `input` table. The example demonstrates tile collision, collection, NPC interaction range, task progression, dialogue feedback, sound cues and a script-rendered landscape scene. Validate the script and execute one bounded update without opening the graphical window using `cargo run -- --check-script projects/default/scripts/dot_adventure.lua`.

F1 cycles colour, grayscale and phosphor palette processing on the game viewport. F2 changes experiment, 1–6 select one directly while the lab has focus, F3 toggles diagnostics, F4 mutes/enables sound, F7 toggles high-density glyphs, Tab switches preview focus, Escape leaves preview, and F6 reloads Lua. Palette processing happens after glyph raster/composition; it never recolors the workstation interface.

Project Lua scripts live in `projects/default/scripts/`; reusable target templates live in `templates/`. Numeria automatically loads `main.lua`. Save a new script in the scripts folder, then start it with `cargo run -- --script projects/default/scripts/your_game.lua`. F6 reloads the currently selected script after edits.
