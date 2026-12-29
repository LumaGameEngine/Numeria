use std::time::{Duration, Instant};

use crate::{
    graphics::{Cell, GameResolution, GraphicsExperiment},
    input::Actions,
    runtime::{Choice, ChoiceEffect, DialogueDefinition, Entity, EntityKind, GameWorld},
    scene::Scene,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Experiment {
    EmptyCanvas,
    NumericalTerrain,
    WaveSimulation,
    PlayableVillage,
    GlyphAtlas,
    PixelSprites,
}

impl Experiment {
    pub const ALL: [Self; 6] = [
        Self::EmptyCanvas,
        Self::NumericalTerrain,
        Self::WaveSimulation,
        Self::PlayableVillage,
        Self::GlyphAtlas,
        Self::PixelSprites,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::EmptyCanvas => "EMPTY CANVAS",
            Self::NumericalTerrain => "NUMERICAL TERRAIN",
            Self::WaveSimulation => "WAVE SIMULATION",
            Self::PlayableVillage => "PLAYABLE VILLAGE",
            Self::GlyphAtlas => "GLYPH ATLAS",
            Self::PixelSprites => "PIXEL SPRITES",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::EmptyCanvas => "Lua workspace: runs the editable main.lua example.",
            Self::NumericalTerrain => {
                "A height field with a dedicated numerical-terrain Lua example."
            }
            Self::WaveSimulation => "Two coupled sine fields with a dedicated Lua example.",
            Self::PlayableVillage => "Play Mira's delivery adventure in its own Lua script.",
            Self::GlyphAtlas => "Printable ASCII and decimal codes, drawn by its Lua example.",
            Self::PixelSprites => "Compact ASCII patterns become layered 2D pixel art.",
        }
    }
    pub fn example_script(self) -> &'static str {
        match self {
            Self::EmptyCanvas => "projects/default/scripts/main.lua",
            Self::NumericalTerrain => "projects/default/scripts/examples/numerical_terrain.lua",
            Self::WaveSimulation => "projects/default/scripts/examples/wave_simulation.lua",
            Self::PlayableVillage => "projects/default/scripts/dot_adventure.lua",
            Self::GlyphAtlas => "projects/default/scripts/examples/glyph_atlas.lua",
            Self::PixelSprites => "projects/default/scripts/examples/pixel_sprites.lua",
        }
    }
    pub fn graphics(self) -> GraphicsExperiment {
        match self {
            Self::EmptyCanvas => GraphicsExperiment::TextCells,
            Self::NumericalTerrain => GraphicsExperiment::NumericDensity,
            _ => GraphicsExperiment::TextCells,
        }
    }
}

pub struct LaboratoryState {
    pub experiment: Experiment,
    pub resolution: GameResolution,
    pub scene: Scene,
    pub authored_scene: Option<Scene>,
    pub world: GameWorld,
    pub elapsed: f32,
    pub player: (usize, usize), // UI/debug mirror; GameWorld is authoritative.
    pub atlas_index: usize,
    pub dialogue: String,
    pub lua_status: String,
    last_move: Instant,
    last_nav: Instant,
}

impl Default for LaboratoryState {
    fn default() -> Self {
        let (cols, rows) = GameResolution::Standard.cells();
        let world = village_world(GameResolution::Standard, 24, 18);
        Self {
            experiment: Experiment::NumericalTerrain,
            resolution: GameResolution::Standard,
            scene: Scene::blank(cols, rows),
            authored_scene: None,
            world,
            elapsed: 0.0,
            player: (24, 18),
            atlas_index: 0,
            dialogue: String::new(),
            lua_status: "READY".into(),
            last_move: Instant::now(),
            last_nav: Instant::now(),
        }
    }
}

impl LaboratoryState {
    pub fn select(&mut self, index: usize) {
        self.authored_scene = None;
        self.experiment = Experiment::ALL[index % Experiment::ALL.len()];
        self.restart();
    }

    pub fn select_next(&mut self) {
        let i = (Experiment::ALL
            .iter()
            .position(|e| *e == self.experiment)
            .unwrap_or(0)
            + 1)
            % Experiment::ALL.len();
        self.select(i);
    }

    pub fn restart(&mut self) {
        let (cols, rows) = self.resolution.cells();
        if let Some(authored) = &self.authored_scene {
            self.scene = authored.clone();
            self.elapsed = 0.0;
            self.world = village_world(
                self.resolution,
                24.min((self.scene.cols - 1) as u8),
                18.min((self.scene.rows - 1) as u8),
            );
            if let Some(npc) = self.world.entity_mut(2) {
                npc.x = 29.min((self.scene.cols - 1) as u8);
                npc.y = 18.min((self.scene.rows - 1) as u8);
            }
            self.player = (
                self.world.player().unwrap().x as usize,
                self.world.player().unwrap().y as usize,
            );
            self.dialogue.clear();
            self.atlas_index = 0;
            return;
        }
        if (self.scene.cols, self.scene.rows) != (cols, rows)
            || self.experiment == Experiment::EmptyCanvas
        {
            self.scene = Scene::blank(cols, rows);
        }
        self.elapsed = 0.0;
        self.world = village_world(self.resolution, (cols / 2) as u8, (rows / 2) as u8);
        self.player = (cols / 2, rows / 2);
        self.atlas_index = 0;
        self.dialogue.clear();
        self.generate();
    }

    pub fn load_authored_scene(&mut self, scene: Scene) {
        self.resolution = if scene.cols > 52 || scene.rows > 33 {
            GameResolution::Extended
        } else {
            GameResolution::Standard
        };
        self.experiment = Experiment::PlayableVillage;
        self.authored_scene = Some(scene.clone());
        self.scene = scene;
        self.elapsed = 0.0;
        self.world = village_world(
            self.resolution,
            24.min((self.scene.cols - 1) as u8),
            18.min((self.scene.rows - 1) as u8),
        );
        if let Some(npc) = self.world.entity_mut(2) {
            npc.x = 29.min((self.scene.cols - 1) as u8);
            npc.y = 18.min((self.scene.rows - 1) as u8);
        }
        self.player = (
            self.world.player().unwrap().x as usize,
            self.world.player().unwrap().y as usize,
        );
        self.atlas_index = 0;
        self.dialogue.clear();
    }

    pub fn toggle_resolution(&mut self) {
        self.resolution = match self.resolution {
            GameResolution::Standard => GameResolution::Extended,
            GameResolution::Extended => GameResolution::Standard,
        };
        self.restart();
    }

    pub fn update(&mut self, dt: f32, input: &Actions, preview_focused: bool, now: Instant) {
        if let Some(authored) = &self.authored_scene {
            self.scene = authored.clone();
        }
        if preview_focused {
            self.elapsed += dt.clamp(0.0, 0.1);
        }
        if self.experiment == Experiment::PlayableVillage && preview_focused {
            let mut game_input = *input;
            if now.duration_since(self.last_move) < Duration::from_millis(120) {
                game_input.move_up = false;
                game_input.move_down = false;
                game_input.move_left = false;
                game_input.move_right = false;
            } else if input.move_up || input.move_down || input.move_left || input.move_right {
                self.last_move = now;
            }
            let _ = self.world.step(&self.scene, &game_input);
            self.sync_player();
            self.refresh_runtime_view();
        } else if self.experiment == Experiment::GlyphAtlas
            && preview_focused
            && now.duration_since(self.last_nav) >= Duration::from_millis(140)
        {
            if input.left {
                self.atlas_index = self.atlas_index.saturating_sub(1);
                self.last_nav = now;
            }
            if input.right {
                self.atlas_index = (self.atlas_index + 1).min(94);
                self.last_nav = now;
            }
            if input.up {
                self.atlas_index = self.atlas_index.saturating_sub(13);
                self.last_nav = now;
            }
            if input.down {
                self.atlas_index = (self.atlas_index + 13).min(94);
                self.last_nav = now;
            }
        }
        if self.experiment == Experiment::PlayableVillage {
            if self.authored_scene.is_none() {
                self.generate_village();
            }
            self.scene = self.world.compose(&self.scene);
        } else if self.authored_scene.is_none() {
            self.generate();
        }
    }

    #[cfg(test)]
    pub fn move_player(&mut self, dx: isize, dy: isize) {
        if let Some(player) = self.world.entity_mut(1) {
            player.x = self.player.0 as u8;
            player.y = self.player.1 as u8;
        }
        let mut actions = Actions::default();
        actions.move_left = dx < 0;
        actions.move_right = dx > 0;
        actions.move_up = dy < 0;
        actions.move_down = dy > 0;
        let _ = self.world.step(&self.scene, &actions);
        self.sync_player();
    }

    fn sync_player(&mut self) {
        if let Some(p) = self.world.player() {
            self.player = (p.x as usize, p.y as usize);
        }
    }

    #[cfg(test)]
    fn interact(&mut self) {
        if self.world.dialogue.is_some() {
            self.world.dialogue = None;
        }
        if let Some(player) = self.world.entity_mut(1) {
            player.x = self.player.0 as u8;
            player.y = self.player.1 as u8;
        }
        let mut actions = Actions::default();
        actions.interact = true;
        let _ = self.world.step(&self.scene, &actions);
        self.refresh_runtime_view();
    }

    fn refresh_runtime_view(&mut self) {
        if let Some(view) = self.world.dialogue {
            let mut text = format!("{}: {}", view.speaker, view.text);
            for (i, choice) in view.choices.iter().enumerate() {
                if let Some(choice) = choice {
                    text.push_str(&format!(
                        "\n{} {}",
                        if i == view.selected as usize {
                            ">"
                        } else {
                            " "
                        },
                        choice.label
                    ));
                }
            }
            self.dialogue = text;
        } else {
            self.dialogue.clear();
        }
    }

    pub fn atlas_info(&self) -> Option<(char, u32)> {
        if self.experiment == Experiment::GlyphAtlas {
            let code = 32 + self.atlas_index as u32;
            Some((char::from_u32(code).unwrap_or('?'), code))
        } else {
            None
        }
    }

    pub fn generate(&mut self) {
        match self.experiment {
            Experiment::EmptyCanvas => self.scene.fill(Cell::default()),
            Experiment::NumericalTerrain => self.generate_terrain(),
            Experiment::WaveSimulation => self.generate_wave(),
            Experiment::PlayableVillage => {
                self.generate_village();
                self.scene = self.world.compose(&self.scene);
            }
            Experiment::GlyphAtlas => self.generate_atlas(),
            Experiment::PixelSprites => self.scene.fill(Cell::default()),
        }
    }

    fn generate_terrain(&mut self) {
        let t = self.elapsed * 0.08;
        for y in 0..self.scene.rows {
            for x in 0..self.scene.cols {
                let nx = x as f32 / self.scene.cols as f32;
                let ny = y as f32 / self.scene.rows as f32;
                let h = (0.5 + 0.25 * (nx * 9.0 + t).sin() + 0.25 * (ny * 7.0 - t * 0.7).cos())
                    .clamp(0.0, 1.0);
                let v = (h * 9.0).round() as u8;
                let (fg, bg) = match v {
                    0..=2 => ([112, 151, 157], [30, 51, 58]),
                    3..=5 => ([142, 169, 126], [45, 60, 48]),
                    6..=7 => ([197, 182, 133], [67, 65, 49]),
                    _ => ([223, 211, 182], [83, 76, 60]),
                };
                self.scene.put(
                    x,
                    y,
                    Cell {
                        glyph: char::from(b'0' + v),
                        fg,
                        bg,
                    },
                );
            }
        }
    }

    fn generate_wave(&mut self) {
        let symbols = ['.', ':', '-', '=', '+', '*', '#', '%', '@', '0'];
        for y in 0..self.scene.rows {
            for x in 0..self.scene.cols {
                let a = (x as f32 * 0.22 + self.elapsed * 1.7).sin();
                let b = (y as f32 * 0.19 - self.elapsed * 1.2).cos();
                let value = ((a * b + 1.0) * 4.5).round().clamp(0.0, 9.0) as usize;
                let glyph = symbols[value];
                let strength = (value as u8) * 18;
                self.scene.put(
                    x,
                    y,
                    Cell {
                        glyph,
                        fg: [70 + strength, 125 + strength / 2, 137 + strength / 2],
                        bg: [26, 40, 46],
                    },
                );
            }
        }
    }

    fn generate_village(&mut self) {
        let cols = self.scene.cols;
        let rows = self.scene.rows;
        self.scene.fill(Cell {
            glyph: '.',
            fg: [130, 151, 112],
            bg: [43, 55, 43],
        });
        for y in 0..rows {
            for x in cols.saturating_sub(10)..cols {
                self.scene.put(
                    x,
                    y,
                    Cell {
                        glyph: '~',
                        fg: [113, 163, 177],
                        bg: [29, 55, 66],
                    },
                );
            }
        }
        let path = Cell {
            glyph: '=',
            fg: [203, 188, 149],
            bg: [87, 78, 61],
        };
        for y in 20..23.min(rows) {
            for x in 2..cols.saturating_sub(1) {
                self.scene.put(x, y, path);
            }
        }
        for y in 13..=20.min(rows.saturating_sub(1)) {
            for x in 22..25.min(cols) {
                self.scene.put(x, y, path);
            }
        }
        // Wooden bridge over the stream.
        let bridge_x = cols.saturating_sub(10);
        for x in bridge_x.saturating_sub(1)..(bridge_x + 3).min(cols) {
            self.scene.put(
                x,
                21.min(rows - 1),
                Cell {
                    glyph: '=',
                    fg: [196, 154, 108],
                    bg: [79, 57, 42],
                },
            );
        }
        draw_house(&mut self.scene, 6, 5);
        draw_house(&mut self.scene, 28.min(cols.saturating_sub(12)), 5);
        for (x, y) in [(4, 16), (19, 11), (38.min(cols - 2), 15), (11, 25)] {
            draw_tree(&mut self.scene, x, y);
        }
    }

    fn generate_atlas(&mut self) {
        self.scene.fill(Cell {
            glyph: ' ',
            fg: [207, 211, 193],
            bg: [31, 38, 39],
        });
        for index in 0..95 {
            let col = index % 13;
            let row = index / 13;
            let x = col * 4;
            let y = row * 4;
            let selected = index == self.atlas_index;
            let fg = if selected {
                [226, 185, 111]
            } else {
                [183, 197, 179]
            };
            let bg = if selected { [63, 58, 45] } else { [31, 38, 39] };
            self.scene.put(
                x + 1,
                y,
                Cell {
                    glyph: char::from_u32(32 + index as u32).unwrap_or('?'),
                    fg,
                    bg,
                },
            );
            let code = format!("{:03}", 32 + index);
            for (offset, ch) in code.chars().enumerate() {
                self.scene
                    .put(x + offset, y + 2, Cell { glyph: ch, fg, bg });
            }
        }
    }
}

fn village_world(size: GameResolution, player_x: u8, player_y: u8) -> GameWorld {
    let mut world = GameWorld::new(size);
    world
        .spawn(Entity::new(
            1,
            EntityKind::Player,
            player_x,
            player_y,
            '@',
            [226, 145, 144],
            true,
            false,
        ))
        .unwrap();
    let mut mira = Entity::new(
        2,
        EntityKind::Npc,
        29.min((size.cells().0 - 1) as u8),
        18.min((size.cells().1 - 1) as u8),
        'N',
        [231, 202, 151],
        true,
        true,
    );
    mira.dialogue_id = 1;
    world.spawn(mira).unwrap();
    world
        .spawn(Entity::new(
            3,
            EntityKind::Prop,
            16,
            19,
            '!',
            [224, 184, 104],
            true,
            false,
        ))
        .unwrap();
    world
        .register_dialogue(DialogueDefinition {
            id: 1,
            speaker: "MIRA",
            first_visit: "Welcome to Numeria Village. Would you like a local tip?",
            returning: "Back again! Have you explored the eastern path yet?",
            returning_if_flag: Some((
                0,
                "You remembered my bridge tip! The eastern path is worth exploring.",
            )),
            choices: [
                Some(Choice {
                    label: "Tell me",
                    response: "The bridge is sturdy. Stay on the wooden planks over the stream.",
                    effect: ChoiceEffect::Trust(1),
                }),
                Some(Choice {
                    label: "Remember this",
                    response: "I will remember that you asked about the bridge.",
                    effect: ChoiceEffect::SetFlag(0),
                }),
            ],
        })
        .unwrap();
    world
}

fn draw_house(scene: &mut Scene, x: usize, y: usize) {
    let wall = Cell {
        glyph: '#',
        fg: [193, 180, 147],
        bg: [74, 66, 54],
    };
    for dx in 0..12 {
        scene.put(
            x + dx,
            y,
            Cell {
                glyph: if dx < 6 { '/' } else { '\\' },
                fg: [172, 133, 112],
                bg: [63, 48, 43],
            },
        );
        scene.put(x + dx, y + 1, wall);
        scene.put(x + dx, y + 9, wall);
    }
    for dy in 1..10 {
        scene.put(x, y + dy, wall);
        scene.put(x + 11, y + dy, wall);
    }
    for dy in 2..9 {
        for dx in 1..11 {
            scene.put(
                x + dx,
                y + dy,
                Cell {
                    glyph: '.',
                    fg: [205, 194, 160],
                    bg: [80, 75, 59],
                },
            );
        }
    }
    scene.put(
        x + 6,
        y + 8,
        Cell {
            glyph: '+',
            fg: [220, 173, 110],
            bg: [54, 47, 39],
        },
    );
    scene.put(
        x + 2,
        y + 4,
        Cell {
            glyph: 'o',
            fg: [133, 177, 181],
            bg: [41, 61, 65],
        },
    );
    scene.put(
        x + 9,
        y + 4,
        Cell {
            glyph: 'o',
            fg: [133, 177, 181],
            bg: [41, 61, 65],
        },
    );
}

fn draw_tree(scene: &mut Scene, x: usize, y: usize) {
    for dy in 0..3 {
        for dx in 0..3 {
            scene.put(
                x + dx,
                y + dy,
                Cell {
                    glyph: if dy == 2 { '|' } else { 'T' },
                    fg: if dy == 2 {
                        [154, 120, 91]
                    } else {
                        [137, 164, 112]
                    },
                    bg: [43, 55, 43],
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_has_its_own_existing_lua_example() {
        let mut scripts = std::collections::HashSet::new();
        for experiment in Experiment::ALL {
            let path = experiment.example_script();
            assert!(std::path::Path::new(path).is_file(), "missing {path}");
            assert!(scripts.insert(path), "shared example script: {path}");
        }
    }

    #[test]
    fn village_player_cannot_cross_water_or_walls() {
        let mut lab = LaboratoryState::default();
        lab.experiment = Experiment::PlayableVillage;
        lab.generate_village();
        lab.player = (41, 10);
        lab.move_player(1, 0);
        assert_eq!(lab.player, (41, 10));
        lab.player = (5, 6);
        lab.move_player(1, 0);
        assert_eq!(lab.player, (5, 6));
    }

    #[test]
    fn startup_and_experiment_switches_produce_populated_scenes() {
        let mut lab = LaboratoryState::default();
        lab.generate();
        assert!(lab.scene.cells.iter().any(|cell| cell.glyph != ' '));
        lab.select_next();
        assert_eq!(lab.experiment, Experiment::WaveSimulation);
        assert!(lab.scene.cells.iter().any(|cell| cell.glyph != ' '));
    }

    #[test]
    fn village_interaction_requires_proximity() {
        let mut lab = LaboratoryState::default();
        lab.experiment = Experiment::PlayableVillage;
        lab.generate_village();
        lab.player = (28, 18);
        lab.interact();
        assert!(lab.dialogue.contains("Welcome"));
        lab.interact();
        assert!(lab.dialogue.contains("again"));
    }
}
