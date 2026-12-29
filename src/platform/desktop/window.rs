use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};

use crate::{
    input::Actions,
    project::ENGINE_TITLE,
    ui::{APP_HEIGHT, APP_WIDTH},
};

pub struct NativeWindow {
    window: Window,
    left_was_down: bool,
}

impl NativeWindow {
    pub fn new() -> Result<Self, String> {
        let mut window = Window::new(
            ENGINE_TITLE,
            APP_WIDTH,
            APP_HEIGHT,
            WindowOptions {
                // UI geometry is laid out for a 16:8 viewport. Prevent the
                // compositor from stretching the bitmap font when dragged.
                resize: false,
                scale: minifb::Scale::X1,
                ..WindowOptions::default()
            },
        )
        .map_err(|e| e.to_string())?;
        window.set_target_fps(60);
        Ok(Self {
            window,
            left_was_down: false,
        })
    }

    pub fn is_open(&self) -> bool {
        self.window.is_open()
    }

    pub fn actions(&mut self) -> Actions {
        let left_is_down = self.window.get_mouse_down(MouseButton::Left);
        let mouse_click = left_is_down && !self.left_was_down;
        self.left_was_down = left_is_down;
        let (mouse_x, mouse_y) = self
            .window
            .get_mouse_pos(MouseMode::Clamp)
            .map(|(x, y)| (x as i32, y as i32))
            .unwrap_or((-1, -1));
        Actions {
            up: self.window.is_key_down(Key::Up),
            down: self.window.is_key_down(Key::Down),
            left: self.window.is_key_down(Key::Left),
            right: self.window.is_key_down(Key::Right),
            move_up: self.window.is_key_down(Key::W),
            move_down: self.window.is_key_down(Key::S),
            move_left: self.window.is_key_down(Key::A),
            move_right: self.window.is_key_down(Key::D),
            interact: self.window.is_key_pressed(Key::E, minifb::KeyRepeat::No),
            confirm: self
                .window
                .is_key_pressed(Key::Enter, minifb::KeyRepeat::No),
            tab: self.window.is_key_pressed(Key::Tab, minifb::KeyRepeat::No),
            escape: self
                .window
                .is_key_pressed(Key::Escape, minifb::KeyRepeat::No),
            mode_next: self.window.is_key_pressed(Key::F1, minifb::KeyRepeat::No),
            experiment_next: self.window.is_key_pressed(Key::F2, minifb::KeyRepeat::No),
            experiment_select: [
                Key::Key1,
                Key::Key2,
                Key::Key3,
                Key::Key4,
                Key::Key5,
                Key::Key6,
            ]
            .iter()
            .position(|key| self.window.is_key_pressed(*key, minifb::KeyRepeat::No))
            .map(|index| index as u8 + 1)
            .unwrap_or(0),
            diagnostics_toggle: self.window.is_key_pressed(Key::F3, minifb::KeyRepeat::No),
            audio_toggle: self.window.is_key_pressed(Key::F4, minifb::KeyRepeat::No),
            glyph_density_toggle: self.window.is_key_pressed(Key::F7, minifb::KeyRepeat::No),
            restart: self.window.is_key_pressed(Key::F5, minifb::KeyRepeat::No),
            reload_script: self.window.is_key_pressed(Key::F6, minifb::KeyRepeat::No),
            save_scene: self.window.is_key_pressed(Key::F9, minifb::KeyRepeat::No),
            load_scene: self.window.is_key_pressed(Key::F10, minifb::KeyRepeat::No),
            resolution_toggle: self.window.is_key_pressed(Key::R, minifb::KeyRepeat::No),
            mouse_click,
            mouse_x,
            mouse_y,
        }
    }

    pub fn present(&mut self, pixels: &[u32]) -> Result<(), String> {
        self.window
            .update_with_buffer(pixels, APP_WIDTH, APP_HEIGHT)
            .map_err(|e| e.to_string())
    }
}
