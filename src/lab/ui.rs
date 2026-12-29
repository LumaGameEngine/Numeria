use crate::{
    graphics::{glyph_rows_8x12, glyph_rows_8x12_italic, DisplayMode},
    rendergraph::RenderStats,
};

pub const APP_WIDTH: usize = 1280;
pub const APP_HEIGHT: usize = 640;
pub const EXPERIMENT_LIST_TOP: usize = 96;
pub const EXPERIMENT_ROW_STEP: usize = 52;
pub const EXPERIMENT_COUNT: usize = 6;
const UI_GLYPH_ADVANCE: usize = 8;
const UI_GLYPH_WIDTH: usize = 8;

const BG: [u8; 3] = [10, 14, 24];
const PANEL: [u8; 3] = [18, 25, 40];
const PANEL_ALT: [u8; 3] = [27, 37, 57];
const BORDER: [u8; 3] = [54, 77, 108];
const SAGE: [u8; 3] = [128, 222, 202];
const CREAM: [u8; 3] = [235, 244, 255];
const TEAL: [u8; 3] = [67, 214, 231];
const AMBER: [u8; 3] = [255, 183, 98];
const MUTED: [u8; 3] = [148, 170, 198];

#[derive(Clone, Copy, Default)]
pub struct FrameMetrics {
    pub fps: f32,
    pub frame_ms: f32,
    pub simulation_ms: f32,
    pub ui_ms: f32,
    pub render: RenderStats,
}

pub struct UiData<'a> {
    pub experiment: &'a str,
    pub experiment_description: &'a str,
    pub experiment_index: usize,
    pub hover_experiment: Option<usize>,
    pub mode: DisplayMode,
    pub resolution: &'a str,
    pub cols: usize,
    pub rows: usize,
    pub focus_preview: bool,
    pub diagnostics: bool,
    pub audio_enabled: bool,
    pub detailed_glyphs: bool,
    pub dialogue: &'a str,
    pub lua_status: &'a str,
    pub console_lines: &'a [String],
    pub atlas_info: Option<(char, u32)>,
    pub metrics: FrameMetrics,
}

pub struct UiRenderer {
    pub pixels: Vec<u32>,
    chrome: Vec<u32>,
}

impl Default for UiRenderer {
    fn default() -> Self {
        let mut ui = Self {
            pixels: vec![pack(BG); APP_WIDTH * APP_HEIGHT],
            chrome: Vec::new(),
        };
        ui.draw_chrome();
        ui.chrome = ui.pixels.clone();
        ui
    }
}

impl UiRenderer {
    pub fn draw(&mut self, game: &[u32], game_width: usize, game_height: usize, data: &UiData<'_>) {
        self.pixels.copy_from_slice(&self.chrome);
        self.draw_selection(data.experiment_index);
        if let Some(index) = data.hover_experiment {
            if index != data.experiment_index && index < EXPERIMENT_COUNT {
                self.rect(
                    28,
                    EXPERIMENT_LIST_TOP + index * EXPERIMENT_ROW_STEP,
                    208,
                    50,
                    TEAL,
                );
            }
        }
        self.draw_live_view(game, game_width, game_height, data);
        self.draw_inspector(data);
        self.draw_console(data);
    }

    fn draw_chrome(&mut self) {
        self.fill(0, 0, APP_WIDTH, APP_HEIGHT, BG);
        self.fill(0, 0, APP_WIDTH, 52, PANEL);
        self.gradient(0, 0, APP_WIDTH, 52, [21, 31, 53], [12, 18, 31]);
        self.line(0, 51, APP_WIDTH, 1, BORDER);
        self.fill(0, 50, APP_WIDTH, 2, [45, 177, 198]);
        self.text(24, 18, "Numeria", CREAM, 110);
        self.text(132, 18, "NGE-V1  /  2D GRAPHICS LAB", MUTED, 320);
        self.text(
            818,
            18,
            "F1 PALETTE   F2 NEXT   F3 STATS   F4 SOUND   F7 DETAIL",
            TEAL,
            440,
        );

        self.panel(18, 64, 228, 410, "Experiments");
        self.panel(260, 64, 676, 410, "Game viewport");
        self.panel(950, 64, 312, 410, "Inspector");
        self.panel(18, 486, 448, 124, "Runtime console");
        self.panel(480, 486, 782, 124, "Render graph");

        let items = [
            ("Empty Canvas", "Editable main.lua starter"),
            ("Numerical Terrain", "Terrain Lua example"),
            ("Wave Simulation", "Waves Lua example"),
            ("Playable Village", "Mira delivery adventure"),
            ("Glyph Atlas", "Glyphs Lua example"),
            ("Pixel Sprites", "ASCII patterns to 2D art"),
        ];
        for (i, (name, desc)) in items.iter().enumerate() {
            let y = EXPERIMENT_LIST_TOP + i * EXPERIMENT_ROW_STEP + 8;
            self.fill(30, y - 4, 204, 48, [23, 31, 48]);
            self.fill(30, y - 4, 2, 48, BORDER);
            self.text(42, y, name, CREAM, 178);
            self.text(42, y + 18, desc, MUTED, 178);
            self.line(34, y + 44, 190, 1, [59, 72, 75]);
        }
        self.text(36, 424, "UP / DOWN  Select", TEAL, 202);
        self.text(36, 444, "1-6 OPEN   ENTER FOCUS", TEAL, 202);

        self.text(280, 82, "Scene output  /  nearest-neighbour", MUTED, 640);
        self.rect(272, 106, 652, 344, BORDER);
        self.fill(273, 107, 650, 342, [14, 18, 21]);

        self.text(970, 96, "ACTIVE METHOD", TEAL, 260);
        self.text(970, 352, "PERFORMANCE", TEAL, 260);

        self.draw_pipeline();
        self.fill(0, 612, APP_WIDTH, 28, [15, 19, 22]);
        self.line(0, 611, APP_WIDTH, 1, BORDER);
        self.text(
            22,
            620,
            "1-6 OPEN   F2 NEXT   TAB/ENTER FOCUS   WASD MOVE   E TALK   F4 SOUND   F5 RESET   F6 LUA   F7 DETAIL   F9 SAVE   F10 LOAD   ESC BACK",
            MUTED,
            1230,
        );
    }

    fn draw_pipeline(&mut self) {
        let labels = [
            ("SCENE", "CELLS"),
            ("STATIC", "CAMERA"),
            ("TEXT 2D", "MASK"),
            ("RASTER", "COMPOSITE"),
            ("PALETTE", "PROCESS"),
            ("FINAL", "BUFFER"),
        ];
        let x0 = 496;
        let y = 526;
        let w = 112;
        let h = 62;
        let gap = 13;
        for (i, (line1, line2)) in labels.iter().enumerate() {
            let x = x0 + i * (w + gap);
            self.rect(x, y, w, h, [90, 105, 97]);
            let color = if i == 0 || i == 5 { AMBER } else { SAGE };
            let tw = line1.len() * UI_GLYPH_ADVANCE;
            let tw2 = line2.len() * UI_GLYPH_ADVANCE;
            self.text(x + (w.saturating_sub(tw)) / 2, y + 13, line1, color, w - 4);
            self.text(x + (w.saturating_sub(tw2)) / 2, y + 32, line2, color, w - 4);
            if i < labels.len() - 1 {
                self.text(x + w + 1, y + 17, ">", AMBER, 12);
            }
        }
    }

    fn draw_selection(&mut self, selected: usize) {
        let y = EXPERIMENT_LIST_TOP + selected.min(EXPERIMENT_COUNT - 1) * EXPERIMENT_ROW_STEP;
        self.rect(28, y, 208, 50, AMBER);
        self.fill(29, y + 1, 3, 48, TEAL);
        self.text(32, y + 6, ">", AMBER, 12);
    }

    fn draw_live_view(&mut self, game: &[u32], width: usize, height: usize, data: &UiData<'_>) {
        let area: (usize, usize, usize, usize) = (274, 108, 648, 340);
        let scale = (area.2 as f32 / width.max(1) as f32).min(area.3 as f32 / height.max(1) as f32);
        let scale = if scale >= 1.0 { scale.floor() } else { scale };
        let display_w = (width as f32 * scale).round() as usize;
        let display_h = (height as f32 * scale).round() as usize;
        let x0 = area.0 + (area.2.saturating_sub(display_w)) / 2;
        let y0 = area.1 + (area.3.saturating_sub(display_h)) / 2;
        for dy in 0..display_h {
            let sy = dy * height / display_h.max(1);
            for dx in 0..display_w {
                let sx = dx * width / display_w.max(1);
                self.pixels[(y0 + dy) * APP_WIDTH + x0 + dx] = game[sy * width + sx];
            }
        }
        let mode = match data.mode {
            DisplayMode::Colour => "RGB COLOUR",
            DisplayMode::Monochrome => "GRAYSCALE",
            DisplayMode::Phosphor => "GREEN PHOSPHOR",
        };
        let detail = if data.detailed_glyphs {
            "GLYPHS 8x12"
        } else {
            "GLYPHS 8x8"
        };
        let resolution_label = format!("{}  /  {}  /  {}", data.resolution, mode, detail);
        self.text(274, 454, &resolution_label, CREAM, 648);
        if data.focus_preview {
            self.rect(
                x0.saturating_sub(1),
                y0.saturating_sub(1),
                display_w + 2,
                display_h + 2,
                AMBER,
            );
        }
    }

    fn draw_inspector(&mut self, data: &UiData<'_>) {
        let mode = match data.mode {
            DisplayMode::Colour => "RGB COLOUR",
            DisplayMode::Monochrome => "GRAYSCALE",
            DisplayMode::Phosphor => "PHOSPHOR GREEN",
        };
        let scene_value = if let Some((glyph, code)) = data.atlas_info {
            format!("Glyph {glyph} / ASCII {code}")
        } else {
            match data.experiment_index {
                0 => "Empty canvas".into(),
                1 => "Numerical field".into(),
                2 => "Animated wave".into(),
                3 => "Village".into(),
                _ => "Glyph reference".into(),
            }
        };
        let rows = [
            ("EXPERIMENT", data.experiment.to_string()),
            ("SCENE", scene_value),
            ("GRAPHICS MODE", mode.into()),
            ("LOGICAL VIEW", data.resolution.to_string()),
            ("CELL GRID", format!("{} x {}", data.cols, data.rows)),
            ("ACTIVE CELLS", format!("{}", data.cols * data.rows)),
            (
                "GLYPH DETAIL",
                if data.detailed_glyphs {
                    "8 x 12 / HIGH DENSITY".into()
                } else {
                    "8 x 8 / CLASSIC".into()
                },
            ),
            (
                "FOCUS",
                if data.focus_preview {
                    "VIEWPORT".into()
                } else {
                    "EXPERIMENTS".into()
                },
            ),
            ("LUA", data.lua_status.to_string()),
        ];
        for (i, (label, value)) in rows.iter().enumerate() {
            let y = 118 + i * 24;
            self.text(970, y, label, MUTED, 266);
            self.text(970, y + 12, value, CREAM, 266);
        }
        self.text(
            970,
            340,
            if data.audio_enabled {
                "SOUND ENABLED"
            } else {
                "SOUND MUTED"
            },
            if data.audio_enabled { SAGE } else { MUTED },
            266,
        );
        let m = data.metrics;
        self.text(970, 368, &format!("FPS       {:>6.1}", m.fps), CREAM, 266);
        self.text(
            970,
            384,
            &format!("FRAME     {:>6.2} ms", m.frame_ms),
            CREAM,
            266,
        );
        self.text(
            970,
            400,
            &format!("SIM       {:>6.2} ms", m.simulation_ms),
            CREAM,
            266,
        );
        self.text(
            970,
            416,
            &format!(
                "RENDER    {:>6.2} ms",
                m.render.raster_ms + m.render.palette_ms
            ),
            CREAM,
            266,
        );
        if data.diagnostics {
            self.text(
                970,
                432,
                &format!("RASTER   {:>6.2} ms", m.render.raster_ms),
                MUTED,
                266,
            );
            self.text(
                970,
                444,
                &format!("PALETTE  {:>6.2} ms", m.render.palette_ms),
                MUTED,
                266,
            );
        }
    }

    fn draw_console(&mut self, data: &UiData<'_>) {
        if !data.dialogue.is_empty() {
            self.wrapped_text_style(32, 526, data.dialogue, CREAM, 420, 5, true);
        } else if !data.console_lines.is_empty() {
            for (i, line) in data.console_lines.iter().rev().take(3).enumerate() {
                self.text(32, 526 + i * 16, line, CREAM, 420);
            }
        } else {
            self.wrapped_text_style(32, 526, data.experiment_description, CREAM, 420, 5, true);
        }
        if data.diagnostics {
            self.text(
                32,
                590,
                &format!("UI {:0.2} MS", data.metrics.ui_ms),
                MUTED,
                420,
            );
        }
    }

    fn panel(&mut self, x: usize, y: usize, w: usize, h: usize, title: &str) {
        self.fill(x, y, w, h, PANEL);
        self.rect(x, y, w, h, BORDER);
        self.fill(x + 1, y + 1, w - 2, 30, PANEL_ALT);
        self.line(x + 1, y + 31, w - 2, 1, BORDER);
        self.text(x + 12, y + 10, title, CREAM, w - 20);
    }

    pub fn text(&mut self, x: usize, y: usize, value: &str, color: [u8; 3], clip_width: usize) {
        self.text_style(x, y, value, color, clip_width, false);
    }

    fn text_style(
        &mut self,
        x: usize,
        y: usize,
        value: &str,
        color: [u8; 3],
        clip_width: usize,
        italic: bool,
    ) {
        let mut cursor = x;
        let max_x = x.saturating_add(clip_width).min(APP_WIDTH);
        for ch in value.chars() {
            if ch == '\n' || cursor + UI_GLYPH_ADVANCE > max_x || y + 12 > APP_HEIGHT {
                break;
            }
            let glyph = if ch.is_ascii() { ch } else { '?' };
            let rows = if italic {
                glyph_rows_8x12_italic(glyph)
            } else {
                glyph_rows_8x12(glyph)
            };
            for (dy, bits) in rows.iter().enumerate() {
                for dx in 0..UI_GLYPH_WIDTH {
                    if bits & (1 << (7 - dx)) != 0 {
                        self.pixel(cursor + dx, y + dy, color);
                    }
                }
            }
            cursor += UI_GLYPH_ADVANCE;
        }
    }

    fn wrapped_text_style(
        &mut self,
        x: usize,
        y: usize,
        value: &str,
        color: [u8; 3],
        width: usize,
        max_lines: usize,
        italic: bool,
    ) {
        let max_chars = (width / UI_GLYPH_ADVANCE).max(1);
        let mut line = String::new();
        let mut line_index = 0;
        for word in value.split_whitespace() {
            if line.len() + word.len() + usize::from(!line.is_empty()) > max_chars {
                self.text_style(x, y + line_index * 14, &line, color, width, italic);
                line.clear();
                line_index += 1;
                if line_index >= max_lines {
                    return;
                }
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        if !line.is_empty() && line_index < max_lines {
            self.text_style(x, y + line_index * 14, &line, color, width, italic);
        }
    }

    fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, color: [u8; 3]) {
        let x1 = x.min(APP_WIDTH);
        let y1 = y.min(APP_HEIGHT);
        let x2 = x.saturating_add(w).min(APP_WIDTH);
        let y2 = y.saturating_add(h).min(APP_HEIGHT);
        let packed = pack(color);
        for row in y1..y2 {
            self.pixels[row * APP_WIDTH + x1..row * APP_WIDTH + x2].fill(packed);
        }
    }

    fn gradient(&mut self, x: usize, y: usize, w: usize, h: usize, top: [u8; 3], bottom: [u8; 3]) {
        if h == 0 {
            return;
        }
        for row in 0..h {
            let t = row as u16 * 255 / h.saturating_sub(1).max(1) as u16;
            let color = std::array::from_fn(|channel| {
                ((u16::from(top[channel]) * (255 - t) + u16::from(bottom[channel]) * t) / 255) as u8
            });
            self.fill(x, y + row, w, 1, color);
        }
    }

    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: [u8; 3]) {
        if w == 0 || h == 0 {
            return;
        }
        self.line(x, y, w, 1, color);
        self.line(x, y + h - 1, w, 1, color);
        self.line(x, y, 1, h, color);
        self.line(x + w - 1, y, 1, h, color);
    }

    fn line(&mut self, x: usize, y: usize, w: usize, h: usize, color: [u8; 3]) {
        self.fill(x, y, w, h, color);
    }

    fn pixel(&mut self, x: usize, y: usize, color: [u8; 3]) {
        if x < APP_WIDTH && y < APP_HEIGHT {
            self.pixels[y * APP_WIDTH + x] = pack(color);
        }
    }
}

pub fn pack(color: [u8; 3]) -> u32 {
    ((color[0] as u32) << 16) | ((color[1] as u32) << 8) | color[2] as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ui_text_clips_to_frame_and_preserves_panel_size() {
        let mut ui = UiRenderer::default();
        let before = ui.pixels.len();
        ui.text(APP_WIDTH - 4, APP_HEIGHT - 4, "CLIP", CREAM, 800);
        assert_eq!(ui.pixels.len(), before);
    }
}
