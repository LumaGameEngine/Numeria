use std::{
    cell::Cell as CounterCell,
    fs,
    path::Path,
    rc::Rc,
    sync::{Arc, Mutex},
};

use mlua::{Function, HookTriggers, Lua, LuaOptions, StdLib, VmState};

use crate::graphics::{Cell, EXTENDED_COLS, EXTENDED_ROWS};
use crate::input::Actions;

const MAX_SOURCE_BYTES: u64 = 256 * 1024;
const LUA_MEMORY_LIMIT: usize = 8 * 1024 * 1024;
const MAX_INSTRUCTIONS: u32 = 100_000;
const MAX_DRAW_COMMANDS: usize = 4096;

type DrawQueue = Arc<Mutex<Vec<ScriptCommand>>>;

#[derive(Clone, Debug)]
pub enum ScriptCommand {
    Cell {
        x: usize,
        y: usize,
        cell: Cell,
        preserve_bg: bool,
    },
    Clear(Cell),
    Dialogue(Option<String>),
    Tone {
        frequency: u16,
        duration_ms: u16,
        waveform: u8,
        volume: u8,
    },
}

pub struct ScriptRuntime {
    lua: Lua,
    draw_queue: DrawQueue,
    logs: Arc<Mutex<Vec<String>>>,
    instruction_count: Rc<CounterCell<u32>>,
    first_update: CounterCell<bool>,
}

impl ScriptRuntime {
    pub fn from_path(path: &Path) -> Result<Self, String> {
        let file_size = fs::metadata(path)
            .map_err(|e| format!("cannot inspect Lua script {}: {e}", path.display()))?
            .len();
        if file_size > MAX_SOURCE_BYTES {
            return Err(format!(
                "Lua script {} exceeds the 256 KiB source limit",
                path.display()
            ));
        }
        let source = fs::read_to_string(path)
            .map_err(|e| format!("cannot read Lua script {}: {e}", path.display()))?;
        let lua = Lua::new_with(
            StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8,
            LuaOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        lua.set_memory_limit(LUA_MEMORY_LIMIT)
            .map_err(|e| format!("cannot limit Lua memory: {e}"))?;

        let instruction_count = Rc::new(CounterCell::new(0u32));
        let counter = Rc::clone(&instruction_count);
        lua.set_hook(
            HookTriggers::new().every_nth_instruction(1_000),
            move |_, _| {
                let total = counter.get().saturating_add(1_000);
                counter.set(total);
                if total > MAX_INSTRUCTIONS {
                    Err(mlua::Error::RuntimeError(format!(
                        "script exceeded the {MAX_INSTRUCTIONS}-instruction callback budget"
                    )))
                } else {
                    Ok(VmState::Continue)
                }
            },
        );

        let draw_queue = Arc::new(Mutex::new(Vec::with_capacity(128)));
        let logs = Arc::new(Mutex::new(Vec::with_capacity(8)));
        let numeria = lua.create_table().map_err(|e| e.to_string())?;
        let graphics = lua.create_table().map_err(|e| e.to_string())?;

        let queue = Arc::clone(&draw_queue);
        graphics
            .set(
                "glyph",
                lua.create_function(
                    move |_, (x, y, glyph, r, g, b): (u32, u32, String, u8, u8, u8)| {
                        let cell = make_cell(&glyph, [r, g, b], None)?;
                        enqueue(
                            &queue,
                            vec![ScriptCommand::Cell {
                                x: x as usize,
                                y: y as usize,
                                cell,
                                preserve_bg: true,
                            }],
                        )
                    },
                )
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;

        let queue = Arc::clone(&draw_queue);
        graphics
            .set(
                "cell",
                lua.create_function(
                    move |_,
                          (x, y, glyph, fr, fg, fb, br, bg, bb): (
                        u32,
                        u32,
                        String,
                        u8,
                        u8,
                        u8,
                        u8,
                        u8,
                        u8,
                    )| {
                        let cell = make_cell(&glyph, [fr, fg, fb], Some([br, bg, bb]))?;
                        enqueue(
                            &queue,
                            vec![ScriptCommand::Cell {
                                x: x as usize,
                                y: y as usize,
                                cell,
                                preserve_bg: false,
                            }],
                        )
                    },
                )
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;

        let queue = Arc::clone(&draw_queue);
        graphics
            .set(
                "clear",
                lua.create_function(
                    move |_, (glyph, fr, fg, fb, br, bg, bb): (String, u8, u8, u8, u8, u8, u8)| {
                        let cell = make_cell(&glyph, [fr, fg, fb], Some([br, bg, bb]))?;
                        enqueue(&queue, vec![ScriptCommand::Clear(cell)])
                    },
                )
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;

        let queue = Arc::clone(&draw_queue);
        graphics
            .set(
                "text",
                lua.create_function(
                    move |_, (x, y, text, r, g, b): (u32, u32, String, u8, u8, u8)| {
                        let commands = text_commands(x, y, &text, [r, g, b])?;
                        enqueue(&queue, commands)
                    },
                )
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;

        let queue = Arc::clone(&draw_queue);
        graphics
            .set(
                "fill_rect",
                lua.create_function(
                    move |_,
                          (x, y, w, h, glyph, fr, fg, fb, br, bg, bb): (
                        u32,
                        u32,
                        u32,
                        u32,
                        String,
                        u8,
                        u8,
                        u8,
                        u8,
                        u8,
                        u8,
                    )| {
                        let cell = make_cell(&glyph, [fr, fg, fb], Some([br, bg, bb]))?;
                        let commands = rectangle_commands(x, y, w, h, cell, false)?;
                        enqueue(&queue, commands)
                    },
                )
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;

        let queue = Arc::clone(&draw_queue);
        graphics
            .set(
                "rect",
                lua.create_function(
                    move |_,
                          (x, y, w, h, glyph, fr, fg, fb, br, bg, bb): (
                        u32,
                        u32,
                        u32,
                        u32,
                        String,
                        u8,
                        u8,
                        u8,
                        u8,
                        u8,
                        u8,
                    )| {
                        let cell = make_cell(&glyph, [fr, fg, fb], Some([br, bg, bb]))?;
                        let commands = rectangle_commands(x, y, w, h, cell, true)?;
                        enqueue(&queue, commands)
                    },
                )
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;

        let queue = Arc::clone(&draw_queue);
        graphics
            .set(
                "sprite",
                lua.create_function(
                    move |_,
                          (x, y, pattern, glyph, r, g, b): (
                        u32,
                        u32,
                        String,
                        String,
                        u8,
                        u8,
                        u8,
                    )| {
                        let cell = make_cell(&glyph, [r, g, b], None)?;
                        let commands = sprite_commands(x, y, &pattern, cell)?;
                        enqueue(&queue, commands)
                    },
                )
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;

        numeria
            .set("graphics", graphics)
            .map_err(|e| e.to_string())?;
        let dialogue = lua.create_table().map_err(|e| e.to_string())?;
        let queue = Arc::clone(&draw_queue);
        dialogue
            .set(
                "show",
                lua.create_function(move |_, (speaker, text): (String, String)| {
                    if speaker.len() > 64 || text.len() > 512 {
                        return Err(mlua::Error::RuntimeError(
                            "dialogue speaker/text exceeds its size limit".into(),
                        ));
                    }
                    enqueue(
                        &queue,
                        vec![ScriptCommand::Dialogue(Some(format!("{speaker}: {text}")))],
                    )
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        let queue = Arc::clone(&draw_queue);
        dialogue
            .set(
                "hide",
                lua.create_function(move |_, ()| {
                    enqueue(&queue, vec![ScriptCommand::Dialogue(None)])
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        numeria
            .set("dialogue", dialogue)
            .map_err(|e| e.to_string())?;
        let audio = lua.create_table().map_err(|e| e.to_string())?;
        let queue = Arc::clone(&draw_queue);
        audio
            .set(
                "tone",
                lua.create_function(move |_, (frequency, duration_ms): (u16, u16)| {
                    if !(40..=4000).contains(&frequency) || !(10..=2000).contains(&duration_ms) {
                        return Err(mlua::Error::RuntimeError(
                            "audio.tone expects 40–4000 Hz and 10–2000 ms".into(),
                        ));
                    }
                    enqueue(
                        &queue,
                        vec![ScriptCommand::Tone {
                            frequency,
                            duration_ms,
                            waveform: 0,
                            volume: 35,
                        }],
                    )
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        let queue = Arc::clone(&draw_queue);
        audio
            .set(
                "play",
                lua.create_function(
                    move |_,
                          (frequency, duration_ms, waveform, volume): (
                        u16,
                        u16,
                        Option<String>,
                        Option<u8>,
                    )| {
                        if !(40..=4000).contains(&frequency) || !(10..=2000).contains(&duration_ms)
                        {
                            return Err(mlua::Error::RuntimeError(
                                "audio.play expects 40–4000 Hz and 10–2000 ms".into(),
                            ));
                        }
                        let waveform =
                            match waveform.as_deref().unwrap_or("sine") {
                                "sine" => 0,
                                "square" => 1,
                                "triangle" => 2,
                                "saw" => 3,
                                _ => return Err(mlua::Error::RuntimeError(
                                    "audio.play waveform must be sine, square, triangle, or saw"
                                        .into(),
                                )),
                            };
                        let volume = volume.unwrap_or(35);
                        if volume > 100 {
                            return Err(mlua::Error::RuntimeError(
                                "audio volume must be 0–100".into(),
                            ));
                        }
                        enqueue(
                            &queue,
                            vec![ScriptCommand::Tone {
                                frequency,
                                duration_ms,
                                waveform,
                                volume,
                            }],
                        )
                    },
                )
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        numeria.set("audio", audio).map_err(|e| e.to_string())?;

        let log_queue = Arc::clone(&logs);
        numeria
            .set(
                "log",
                lua.create_function(move |_, message: String| {
                    if message.len() > 512 {
                        return Err(mlua::Error::RuntimeError(
                            "log message exceeds the 512-byte limit".into(),
                        ));
                    }
                    if let Ok(mut logs) = log_queue.lock() {
                        if logs.len() == 32 {
                            logs.remove(0);
                        }
                        logs.push(message);
                    }
                    Ok(())
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        lua.globals()
            .set("numeria", numeria)
            .map_err(|e| e.to_string())?;
        lua.load(source)
            .set_name(path.display().to_string())
            .exec()
            .map_err(|e| format!("Lua load {}: {e}", path.display()))?;

        instruction_count.set(0);
        let runtime = Self {
            lua,
            draw_queue,
            logs,
            instruction_count,
            first_update: CounterCell::new(true),
        };
        runtime.call("on_init", ())?;
        Ok(runtime)
    }

    pub fn update(&self, dt: f32, actions: &Actions) -> Result<Vec<ScriptCommand>, String> {
        if !self.first_update.replace(false) {
            self.draw_queue.lock().map_err(|e| e.to_string())?.clear();
        }
        let input = self.lua.create_table().map_err(|e| e.to_string())?;
        for (name, pressed) in [
            ("up", actions.move_up),
            ("down", actions.move_down),
            ("left", actions.move_left),
            ("right", actions.move_right),
            ("interact", actions.interact),
            ("confirm", actions.confirm),
            ("restart", actions.restart),
        ] {
            input.set(name, pressed).map_err(|e| e.to_string())?;
        }
        self.call("on_update", (dt, input))?;
        let mut queue = self.draw_queue.lock().map_err(|e| e.to_string())?;
        let commands = std::mem::take(&mut *queue);
        queue.reserve(128);
        Ok(commands)
    }

    pub fn shutdown(&self) -> Result<(), String> {
        self.call("on_shutdown", ())
    }

    pub fn drain_logs(&self) -> Vec<String> {
        if let Ok(mut logs) = self.logs.lock() {
            let output = std::mem::take(&mut *logs);
            logs.reserve(8);
            output
        } else {
            vec!["Lua log queue unavailable".into()]
        }
    }

    pub fn restart(&self) -> Result<(), String> {
        self.call("on_shutdown", ())?;
        self.draw_queue.lock().map_err(|e| e.to_string())?.clear();
        self.call("on_init", ())?;
        self.first_update.set(true);
        Ok(())
    }

    fn call<A: mlua::IntoLuaMulti>(&self, name: &str, args: A) -> Result<(), String> {
        self.instruction_count.set(0);
        let function = self
            .lua
            .globals()
            .get::<Option<Function>>(name)
            .map_err(|e| e.to_string())?;
        if let Some(function) = function {
            function
                .call::<()>(args)
                .map_err(|e| format!("Lua {name}: {e}"))?;
        }
        Ok(())
    }
}

fn make_cell(glyph: &str, foreground: [u8; 3], background: Option<[u8; 3]>) -> mlua::Result<Cell> {
    let mut chars = glyph.chars();
    let Some(glyph) = chars.next() else {
        return Err(mlua::Error::RuntimeError("glyph cannot be empty".into()));
    };
    if chars.next().is_some() || !(glyph.is_ascii_graphic() || glyph == ' ') {
        return Err(mlua::Error::RuntimeError(
            "graphics functions need one printable ASCII glyph".into(),
        ));
    }
    Ok(Cell {
        glyph,
        fg: foreground,
        bg: background.unwrap_or([0, 0, 0]),
    })
}

fn enqueue(queue: &DrawQueue, commands: Vec<ScriptCommand>) -> mlua::Result<()> {
    let mut queue = queue
        .lock()
        .map_err(|_| mlua::Error::RuntimeError("draw queue unavailable".into()))?;
    if queue.len().saturating_add(commands.len()) > MAX_DRAW_COMMANDS {
        return Err(mlua::Error::RuntimeError(
            "per-frame draw-command limit exceeded".into(),
        ));
    }
    queue.extend(commands);
    Ok(())
}

fn text_commands(
    x: u32,
    y: u32,
    text: &str,
    foreground: [u8; 3],
) -> mlua::Result<Vec<ScriptCommand>> {
    if text.len() > MAX_DRAW_COMMANDS {
        return Err(mlua::Error::RuntimeError(
            "graphics.text exceeds the 4096-byte limit".into(),
        ));
    }
    if !text.is_ascii() {
        return Err(mlua::Error::RuntimeError(
            "graphics.text supports ASCII only".into(),
        ));
    }
    let mut commands = Vec::with_capacity(text.len().min(MAX_DRAW_COMMANDS));
    let mut cursor_x = x;
    let mut cursor_y = y;
    for byte in text.bytes() {
        if byte == b'\n' {
            cursor_x = x;
            cursor_y = cursor_y.saturating_add(1);
            continue;
        }
        if !(32..=126).contains(&byte) {
            return Err(mlua::Error::RuntimeError(
                "graphics.text supports printable ASCII and newlines".into(),
            ));
        }
        if cursor_x < EXTENDED_COLS as u32 && cursor_y < EXTENDED_ROWS as u32 {
            commands.push(ScriptCommand::Cell {
                x: cursor_x as usize,
                y: cursor_y as usize,
                cell: Cell {
                    glyph: byte as char,
                    fg: foreground,
                    bg: [0, 0, 0],
                },
                preserve_bg: true,
            });
        }
        cursor_x = cursor_x.saturating_add(1);
    }
    Ok(commands)
}

fn rectangle_commands(
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    cell: Cell,
    outline: bool,
) -> mlua::Result<Vec<ScriptCommand>> {
    if width == 0 || height == 0 {
        return Ok(Vec::new());
    }
    if width > EXTENDED_COLS as u32 || height > EXTENDED_ROWS as u32 {
        return Err(mlua::Error::RuntimeError(format!(
            "graphics rectangle exceeds the {}x{} cell limit",
            EXTENDED_COLS, EXTENDED_ROWS
        )));
    }
    if x >= EXTENDED_COLS as u32 || y >= EXTENDED_ROWS as u32 {
        return Ok(Vec::new());
    }
    let end_x = x.saturating_add(width).min(EXTENDED_COLS as u32);
    let end_y = y.saturating_add(height).min(EXTENDED_ROWS as u32);
    let start_x = x.min(end_x);
    let start_y = y.min(end_y);
    let mut commands = Vec::with_capacity((end_x - start_x) as usize * (end_y - start_y) as usize);
    if !outline {
        for row in start_y..end_y {
            for column in start_x..end_x {
                commands.push(ScriptCommand::Cell {
                    x: column as usize,
                    y: row as usize,
                    cell,
                    preserve_bg: false,
                });
            }
        }
        return Ok(commands);
    }
    for column in start_x..end_x {
        commands.push(ScriptCommand::Cell {
            x: column as usize,
            y: start_y as usize,
            cell,
            preserve_bg: false,
        });
        if height > 1 && y.saturating_add(height - 1) < end_y {
            commands.push(ScriptCommand::Cell {
                x: column as usize,
                y: y.saturating_add(height - 1) as usize,
                cell,
                preserve_bg: false,
            });
        }
    }
    if height > 2 {
        for row in y.saturating_add(1)..end_y.saturating_sub(1) {
            commands.push(ScriptCommand::Cell {
                x: start_x as usize,
                y: row as usize,
                cell,
                preserve_bg: false,
            });
            if width > 1 && x.saturating_add(width - 1) < end_x {
                commands.push(ScriptCommand::Cell {
                    x: x.saturating_add(width - 1) as usize,
                    y: row as usize,
                    cell,
                    preserve_bg: false,
                });
            }
        }
    }
    Ok(commands)
}

/// Expand a compact ASCII mask into reusable foreground glyph cells. `#`, `1`
/// and `X` are opaque; dots, zeroes and spaces remain transparent.
fn sprite_commands(
    x: u32,
    y: u32,
    pattern: &str,
    mut cell: Cell,
) -> mlua::Result<Vec<ScriptCommand>> {
    const MAX_SPRITE_DIMENSION: usize = 16;
    if pattern.len() > MAX_SPRITE_DIMENSION * (MAX_SPRITE_DIMENSION + 1) {
        return Err(mlua::Error::RuntimeError(
            "graphics.sprite pattern exceeds the 16x16 cell limit".into(),
        ));
    }
    if !pattern.is_ascii() {
        return Err(mlua::Error::RuntimeError(
            "graphics.sprite patterns must use ASCII characters".into(),
        ));
    }
    let rows: Vec<&str> = pattern.lines().collect();
    if rows.is_empty() || rows.len() > MAX_SPRITE_DIMENSION {
        return Err(mlua::Error::RuntimeError(
            "graphics.sprite needs 1–16 pattern rows".into(),
        ));
    }
    let width = rows[0].len();
    if width == 0 || width > MAX_SPRITE_DIMENSION || rows.iter().any(|row| row.len() != width) {
        return Err(mlua::Error::RuntimeError(
            "graphics.sprite rows must have equal widths from 1 to 16".into(),
        ));
    }
    cell.bg = [0, 0, 0];
    let mut commands = Vec::with_capacity(width * rows.len());
    for (dy, row) in rows.iter().enumerate() {
        for (dx, mask) in row.bytes().enumerate() {
            if !matches!(mask, b'#' | b'1' | b'X' | b'.' | b'0' | b' ') {
                return Err(mlua::Error::RuntimeError(
                    "graphics.sprite mask uses only #, 1, X, ., 0, and space".into(),
                ));
            }
            if matches!(mask, b'#' | b'1' | b'X') {
                let cell_x = x.saturating_add(dx as u32);
                let cell_y = y.saturating_add(dy as u32);
                if cell_x < EXTENDED_COLS as u32 && cell_y < EXTENDED_ROWS as u32 {
                    commands.push(ScriptCommand::Cell {
                        x: cell_x as usize,
                        y: cell_y as usize,
                        cell,
                        preserve_bg: true,
                    });
                }
            }
        }
    }
    Ok(commands)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lua_audio_play_accepts_waveform_and_volume_options() {
        let path =
            std::env::temp_dir().join(format!("numeria-audio-api-{}.lua", std::process::id()));
        fs::write(
            &path,
            "function on_update(dt, input) numeria.audio.play(440, 120, 'triangle', 28) end",
        )
        .unwrap();
        let runtime = ScriptRuntime::from_path(&path).unwrap();
        let commands = runtime.update(1.0 / 60.0, &Actions::default()).unwrap();
        assert!(matches!(
            commands.as_slice(),
            [ScriptCommand::Tone {
                frequency: 440,
                duration_ms: 120,
                waveform: 2,
                volume: 28,
            }]
        ));
        runtime.shutdown().unwrap();
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn lua_audio_play_rejects_unknown_waveforms() {
        let path =
            std::env::temp_dir().join(format!("numeria-audio-invalid-{}.lua", std::process::id()));
        fs::write(
            &path,
            "function on_update(dt, input) numeria.audio.play(440, 120, 'noise', 28) end",
        )
        .unwrap();
        let runtime = ScriptRuntime::from_path(&path).unwrap();
        assert!(runtime.update(1.0 / 60.0, &Actions::default()).is_err());
        runtime.shutdown().unwrap();
        fs::remove_file(path).unwrap();
    }
}
