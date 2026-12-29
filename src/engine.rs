use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use crate::{
    audio::{AudioOutput, Tone},
    experiments::{Experiment, LaboratoryState},
    graphics::{DisplayMode, GraphicsExperiment, CELL_H, CELL_W},
    input::Actions,
    project::{ensure_default_project, DEFAULT_SCENE, DEFAULT_SCRIPT},
    rendergraph::RenderGraph,
    runtime::MEMORY_SAVE_SIZE,
    scripting::ScriptRuntime,
    ui::{FrameMetrics, UiData, UiRenderer, EXPERIMENT_LIST_TOP, EXPERIMENT_ROW_STEP},
    window::NativeWindow,
};

pub fn run() -> Result<(), String> {
    ensure_default_project()?;
    let mut play_scene = None;
    let mut script_path = PathBuf::from(DEFAULT_SCRIPT);
    let mut explicit_script = false;
    let mut check_script = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let option = arg.to_string_lossy();
        match option.as_ref() {
            "--play" => {
                play_scene = Some(PathBuf::from(
                    args.next()
                        .ok_or("usage: numeria [--play scene.nge] [--script script.lua]")?,
                ))
            }
            "--script" => {
                explicit_script = true;
                script_path = PathBuf::from(
                    args.next()
                        .ok_or("usage: numeria [--play scene.nge] [--script script.lua]")?,
                )
            }
            "--check-script" => {
                check_script = Some(PathBuf::from(
                    args.next()
                        .ok_or("usage: numeria --check-script path/to/script.lua")?,
                ));
            }
            "--help" | "-h" => {
                println!("Numeria Engine\nUsage: numeria [--play scene.nge] [--script script.lua]\n       numeria --check-script script.lua\nF6 reloads the selected Lua script; F5 restarts it.");
                return Ok(());
            }
            other => return Err(format!("unknown argument {other:?}; use --help for usage")),
        }
    }
    if let Some(path) = check_script {
        let runtime = ScriptRuntime::from_path(&path)?;
        let commands = runtime.update(1.0 / 60.0, &Actions::default())?;
        println!(
            "validated one frame ({} draw/audio commands)",
            commands.len()
        );
        for message in runtime.drain_logs() {
            println!("{message}");
        }
        runtime.shutdown()?;
        println!("Lua script is valid: {}", path.display());
        return Ok(());
    }
    let mut window = NativeWindow::new()?;
    let audio = AudioOutput::new()?;
    let mut state = LaboratoryState::default();
    let preset_script_experiment = if explicit_script && play_scene.is_none() {
        preset_experiment_for_script(&script_path)
    } else {
        None
    };
    if let Some(experiment) = preset_script_experiment {
        let index = Experiment::ALL
            .iter()
            .position(|preset| *preset == experiment)
            .unwrap_or(0);
        state.select(index);
    }
    let active_scene_path = play_scene
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_SCENE));
    if let Some(path) = &play_scene {
        let mut scene = crate::scene::Scene::blank(52, 33);
        scene
            .load_text(Path::new(path))
            .map_err(|e| format!("cannot load game scene: {e}"))?;
        state.load_authored_scene(scene);
    }
    let automatic_examples =
        play_scene.is_none() && (!explicit_script || preset_script_experiment.is_some());
    if automatic_examples && !explicit_script {
        script_path = PathBuf::from(state.experiment.example_script());
    }
    let mut scripts = ScriptRuntime::from_path(&script_path)?;
    let mut scripts_enabled = explicit_script || play_scene.is_none();
    let mut active_example = state.experiment;
    let memory_path = Path::new("projects/default/save/runtime.ngm");
    let memory_load_error = fs::read(memory_path)
        .ok()
        .and_then(|bytes| state.world.load_memory(&bytes).err().map(str::to_owned));
    if play_scene.is_none() {
        state.generate();
    }
    let mut render_graph = RenderGraph::default();
    let mut ui = UiRenderer::default();
    let mut mode = DisplayMode::Colour;
    let mut focus_preview = play_scene.is_some() || explicit_script;
    let mut script_graphics_active = false;
    let mut diagnostics = false;
    let mut audio_enabled = true;
    let mut detailed_glyphs = false;
    let mut metrics = FrameMetrics::default();
    let mut previous_frame = Instant::now();
    let mut last_menu_nav = Instant::now();
    let mut last_tone_at = Instant::now() - std::time::Duration::from_secs(1);
    let mut console_lines = scripts.drain_logs();
    if let Some(error) = memory_load_error {
        console_lines.push(format!("memory load: {error}"));
    }

    while window.is_open() {
        let frame_start = Instant::now();
        let dt = frame_start.duration_since(previous_frame).as_secs_f32();
        previous_frame = frame_start;
        let input = window.actions();

        if input.mouse_click {
            let (mx, my) = (input.mouse_x, input.mouse_y);
            if (28..236).contains(&mx)
                && (EXPERIMENT_LIST_TOP as i32
                    ..(EXPERIMENT_LIST_TOP + EXPERIMENT_ROW_STEP * Experiment::ALL.len()) as i32)
                    .contains(&my)
            {
                let index = ((my as usize - EXPERIMENT_LIST_TOP) / EXPERIMENT_ROW_STEP) as usize;
                if index < Experiment::ALL.len() {
                    state.select(index);
                    script_graphics_active = false;
                }
            } else if (260..936).contains(&mx) && (64..474).contains(&my) {
                focus_preview = true;
            } else if (818..922).contains(&mx) && (0..52).contains(&my) {
                mode = match mode {
                    DisplayMode::Colour => DisplayMode::Monochrome,
                    DisplayMode::Monochrome => DisplayMode::Phosphor,
                    DisplayMode::Phosphor => DisplayMode::Colour,
                };
            } else if (922..1010).contains(&mx) && (0..52).contains(&my) {
                state.select_next();
                script_graphics_active = false;
            } else if (1010..1098).contains(&mx) && (0..52).contains(&my) {
                diagnostics = !diagnostics;
            } else if (1098..1186).contains(&mx) && (0..52).contains(&my) {
                audio_enabled = !audio_enabled;
            } else if (1186..1262).contains(&mx) && (0..52).contains(&my) {
                detailed_glyphs = !detailed_glyphs;
            }
        }

        if input.escape {
            if focus_preview {
                focus_preview = false;
            } else {
                break;
            }
        }
        if input.tab {
            focus_preview = !focus_preview;
        }
        if input.mode_next {
            mode = match mode {
                DisplayMode::Colour => DisplayMode::Monochrome,
                DisplayMode::Monochrome => DisplayMode::Phosphor,
                DisplayMode::Phosphor => DisplayMode::Colour,
            };
        }
        if input.experiment_next {
            state.select_next();
            script_graphics_active = false;
        }
        if !focus_preview && input.experiment_select > 0 {
            let index = input.experiment_select as usize - 1;
            if index < Experiment::ALL.len() {
                state.select(index);
                script_graphics_active = false;
            }
        }
        if input.diagnostics_toggle {
            diagnostics = !diagnostics;
        }
        if input.audio_toggle {
            audio_enabled = !audio_enabled;
        }
        if input.glyph_density_toggle {
            detailed_glyphs = !detailed_glyphs;
        }
        if input.resolution_toggle {
            state.toggle_resolution();
        }
        if input.restart {
            state.restart();
            script_graphics_active = false;
            if scripts_enabled {
                if let Err(error) = scripts.restart() {
                    state.lua_status = "ERROR".into();
                    console_lines.push(error);
                }
            }
        }
        if input.reload_script {
            match ScriptRuntime::from_path(&script_path) {
                Ok(reloaded) => {
                    let _ = scripts.shutdown();
                    scripts = reloaded;
                    scripts_enabled = true;
                    state.lua_status = "READY".into();
                    script_graphics_active = false;
                    console_lines.push(format!("reloaded {}", script_path.display()));
                    console_lines.extend(scripts.drain_logs());
                }
                Err(error) => {
                    state.lua_status = "ERROR".into();
                    console_lines.push(error);
                }
            }
        }
        if input.save_scene {
            let save_result = state
                .authored_scene
                .as_ref()
                .unwrap_or(&state.scene)
                .save_text(&active_scene_path);
            match save_result {
                Ok(()) => {
                    console_lines.push(format!("saved scene {}", active_scene_path.display()))
                }
                Err(error) => console_lines.push(format!("scene save: {error}")),
            }
        }
        if input.load_scene {
            let mut scene = crate::scene::Scene::blank(52, 33);
            match scene.load_text(&active_scene_path) {
                Ok(()) => {
                    state.load_authored_scene(scene);
                    script_graphics_active = false;
                    console_lines.push(format!("loaded scene {}", active_scene_path.display()));
                }
                Err(error) => console_lines.push(format!("scene load: {error}")),
            }
        }
        if input.confirm && !focus_preview {
            focus_preview = true;
        }

        if !focus_preview
            && frame_start.duration_since(last_menu_nav) >= std::time::Duration::from_millis(140)
        {
            let i = Experiment::ALL
                .iter()
                .position(|e| *e == state.experiment)
                .unwrap_or(0);
            if input.up {
                state.select(i.saturating_sub(1));
                last_menu_nav = frame_start;
            } else if input.down {
                state.select((i + 1).min(Experiment::ALL.len() - 1));
                last_menu_nav = frame_start;
            }
        }

        if automatic_examples && state.experiment != active_example {
            active_example = state.experiment;
            script_path = PathBuf::from(active_example.example_script());
            script_graphics_active = false;
            match ScriptRuntime::from_path(&script_path) {
                Ok(reloaded) => {
                    let _ = scripts.shutdown();
                    scripts = reloaded;
                    scripts_enabled = true;
                    state.lua_status = "READY".into();
                    console_lines.push(format!("loaded {} Lua example", active_example.name()));
                    console_lines.extend(scripts.drain_logs());
                }
                Err(error) => {
                    scripts_enabled = false;
                    state.lua_status = "ERROR".into();
                    console_lines.push(error);
                }
            }
        }

        let simulation_start = Instant::now();
        state.update(dt, &input, focus_preview, frame_start);
        if focus_preview && (input.interact || input.confirm) {
            let mut bytes = [0u8; MEMORY_SAVE_SIZE];
            if let Err(error) = state.world.save_memory(&mut bytes) {
                console_lines.push(error.into());
            } else {
                let temporary = memory_path.with_extension("ngm.tmp");
                if let Err(error) =
                    fs::write(&temporary, bytes).and_then(|_| replace_file(&temporary, memory_path))
                {
                    console_lines.push(format!("memory save: {error}"));
                }
            }
        }
        if focus_preview && scripts_enabled {
            match scripts.update(dt.min(0.1), &input) {
                Ok(commands) => {
                    state.lua_status = "READY".into();
                    script_graphics_active |= !commands.is_empty();
                    for command in commands {
                        match command {
                            crate::scripting::ScriptCommand::Clear(cell) => state.scene.fill(cell),
                            crate::scripting::ScriptCommand::Dialogue(text) => {
                                state.dialogue = text.unwrap_or_default();
                            }
                            crate::scripting::ScriptCommand::Tone {
                                frequency,
                                duration_ms,
                                waveform,
                                volume,
                            } => {
                                if audio_enabled
                                    && frame_start.duration_since(last_tone_at)
                                        >= std::time::Duration::from_millis(35)
                                {
                                    last_tone_at = frame_start;
                                    if let Err(error) = audio.play(Tone {
                                        frequency,
                                        duration_ms,
                                        waveform,
                                        volume,
                                    }) {
                                        console_lines.push(format!("audio: {error}"));
                                    }
                                }
                            }
                            crate::scripting::ScriptCommand::Cell {
                                x,
                                y,
                                mut cell,
                                preserve_bg,
                            } => {
                                if x < state.scene.cols && y < state.scene.rows {
                                    if preserve_bg {
                                        cell.bg = state.scene.get(x, y).bg;
                                    }
                                    state.scene.put(x, y, cell);
                                }
                            }
                        }
                    }
                    console_lines.extend(scripts.drain_logs());
                    if console_lines.len() > 3 {
                        console_lines.drain(..console_lines.len() - 3);
                    }
                }
                Err(error) => {
                    state.lua_status = "ERROR".into();
                    state.dialogue = error;
                }
            }
        }
        for error in audio.drain_errors() {
            console_lines.push(format!("audio: {error}"));
        }
        if console_lines.len() > 3 {
            console_lines.drain(..console_lines.len() - 3);
        }
        metrics.simulation_ms = simulation_start.elapsed().as_secs_f32() * 1000.0;

        let graphics = if script_graphics_active {
            GraphicsExperiment::TextCells
        } else {
            state.experiment.graphics()
        };
        if detailed_glyphs {
            render_graph.render_with_detail(&state.scene, mode, graphics, true);
        } else {
            render_graph.render(&state.scene, mode, graphics);
        }
        let (cols, rows) = (state.scene.cols, state.scene.rows);
        let width = cols * CELL_W;
        let height = rows
            * if detailed_glyphs {
                crate::graphics::DETAIL_CELL_H
            } else {
                CELL_H
            };
        let resolution_label = format!("{}x{}", width, height);
        let selected_index = Experiment::ALL
            .iter()
            .position(|e| *e == state.experiment)
            .unwrap_or(0);
        let atlas_info = state.atlas_info();
        let hover_experiment = if (28..236).contains(&input.mouse_x)
            && (EXPERIMENT_LIST_TOP as i32
                ..(EXPERIMENT_LIST_TOP + EXPERIMENT_ROW_STEP * Experiment::ALL.len()) as i32)
                .contains(&input.mouse_y)
        {
            let index =
                ((input.mouse_y as usize - EXPERIMENT_LIST_TOP) / EXPERIMENT_ROW_STEP) as usize;
            (index < Experiment::ALL.len()).then_some(index)
        } else {
            None
        };
        let ui_start = Instant::now();
        let data = UiData {
            experiment: state.experiment.name(),
            experiment_description: state.experiment.description(),
            experiment_index: selected_index,
            hover_experiment,
            mode,
            resolution: &resolution_label,
            cols,
            rows,
            focus_preview,
            diagnostics,
            audio_enabled,
            detailed_glyphs,
            dialogue: &state.dialogue,
            lua_status: &state.lua_status,
            console_lines: &console_lines,
            atlas_info,
            metrics,
        };
        ui.draw(render_graph.frame(), width, height, &data);
        metrics.ui_ms = ui_start.elapsed().as_secs_f32() * 1000.0;
        window.present(&ui.pixels)?;

        metrics.frame_ms = frame_start.elapsed().as_secs_f32() * 1000.0;
        metrics.fps = if dt > 0.0 { 1.0 / dt } else { 0.0 };
        metrics.render = render_graph.stats;
    }

    scripts.shutdown()?;
    Ok(())
}

fn replace_file(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
        const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
        #[link(name = "kernel32")]
        extern "system" {
            fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
        }
        let existing: Vec<u16> = temporary.as_os_str().encode_wide().chain(Some(0)).collect();
        let new: Vec<u16> = destination
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect();
        // MoveFileExW atomically replaces an existing save file on Windows.
        let moved = unsafe {
            MoveFileExW(
                existing.as_ptr(),
                new.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if moved == 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        fs::rename(temporary, destination)
    }
}

fn preset_experiment_for_script(path: &Path) -> Option<Experiment> {
    let Ok(requested) = path.canonicalize() else {
        return None;
    };
    Experiment::ALL.iter().copied().find(|experiment| {
        Path::new(experiment.example_script())
            .canonicalize()
            .is_ok_and(|preset| preset == requested)
    })
}
