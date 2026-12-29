//! Small, platform-neutral game simulation primitives. Rendering reads the
//! world snapshot; input backends only provide Actions and never own game rules.

use crate::{
    graphics::{Cell, GameResolution},
    input::Actions,
    scene::Scene,
};

pub const MAX_ENTITIES: usize = 32;
pub const MEMORY_SAVE_SIZE: usize = 4 + MAX_ENTITIES * 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityKind {
    Player,
    Npc,
    Prop,
}

/// Compact memory carried by an entity. This is deliberately value data so a
/// project can serialize it on Linux or write it to cartridge save storage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntityMemory {
    pub met: bool,
    pub conversations: u16,
    pub trust: i8,
    pub last_player_x: u8,
    pub last_player_y: u8,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub id: u16,
    pub kind: EntityKind,
    pub x: u8,
    pub y: u8,
    pub glyph: char,
    pub foreground: [u8; 3],
    pub solid: bool,
    pub interactable: bool,
    pub dialogue_id: u16,
    pub memory: EntityMemory,
}

impl Entity {
    pub const fn new(
        id: u16,
        kind: EntityKind,
        x: u8,
        y: u8,
        glyph: char,
        foreground: [u8; 3],
        solid: bool,
        interactable: bool,
    ) -> Self {
        Self {
            id,
            kind,
            x,
            y,
            glyph,
            foreground,
            solid,
            interactable,
            dialogue_id: 0,
            memory: EntityMemory {
                met: false,
                conversations: 0,
                trust: 0,
                last_player_x: 0,
                last_player_y: 0,
                flags: 0,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub label: &'static str,
    pub response: &'static str,
    pub effect: ChoiceEffect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogueDefinition {
    pub id: u16,
    pub speaker: &'static str,
    pub first_visit: &'static str,
    pub returning: &'static str,
    pub returning_if_flag: Option<(u16, &'static str)>,
    pub choices: [Option<Choice>; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceEffect {
    Close,
    Trust(i8),
    SetFlag(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogueView {
    pub entity_id: u16,
    pub speaker: &'static str,
    pub text: &'static str,
    pub choices: [Option<Choice>; 2],
    pub selected: u8,
    pub is_response: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeEvent {
    Moved { x: u8, y: u8 },
    Bumped,
    DialogueStarted(u16),
    ChoiceMade(u16),
}

pub struct GameWorld {
    pub size: GameResolution,
    pub entities: [Option<Entity>; MAX_ENTITIES],
    pub player_id: u16,
    pub dialogue: Option<DialogueView>,
    pub dialogue_definitions: [Option<DialogueDefinition>; MAX_ENTITIES],
}

impl GameWorld {
    pub fn new(size: GameResolution) -> Self {
        Self {
            size,
            entities: [None; MAX_ENTITIES],
            player_id: 1,
            dialogue: None,
            dialogue_definitions: [None; MAX_ENTITIES],
        }
    }

    pub fn spawn(&mut self, entity: Entity) -> Result<(), &'static str> {
        let (width, height) = self.size.cells();
        if entity.x as usize >= width || entity.y as usize >= height {
            return Err("entity lies outside world bounds");
        }
        if self.entities.iter().flatten().any(|e| e.id == entity.id) {
            return Err("duplicate entity id");
        }
        let slot = self
            .entities
            .iter_mut()
            .find(|slot| slot.is_none())
            .ok_or("entity capacity reached")?;
        *slot = Some(entity);
        Ok(())
    }

    pub fn entity(&self, id: u16) -> Option<&Entity> {
        self.entities.iter().flatten().find(|e| e.id == id)
    }
    pub fn entity_mut(&mut self, id: u16) -> Option<&mut Entity> {
        self.entities.iter_mut().flatten().find(|e| e.id == id)
    }
    pub fn player(&self) -> Option<&Entity> {
        self.entity(self.player_id)
    }

    pub fn register_dialogue(
        &mut self,
        definition: DialogueDefinition,
    ) -> Result<(), &'static str> {
        if let Some(slot) = self
            .dialogue_definitions
            .iter_mut()
            .find(|slot| slot.is_none() || slot.unwrap().id == definition.id)
        {
            *slot = Some(definition);
            Ok(())
        } else {
            Err("dialogue definition capacity reached")
        }
    }

    /// Stable little-endian save block for lightweight NPC/player memory.
    /// A host may write it to a Linux save file or cartridge save storage.
    pub fn save_memory(&self, output: &mut [u8]) -> Result<(), &'static str> {
        if output.len() < MEMORY_SAVE_SIZE {
            return Err("memory save buffer too small");
        }
        output[..MEMORY_SAVE_SIZE].fill(0);
        output[..4].copy_from_slice(b"NGM1");
        for (index, entity) in self.entities.iter().enumerate() {
            let Some(entity) = entity else {
                continue;
            };
            let at = 4 + index * 10;
            output[at..at + 2].copy_from_slice(&entity.id.to_le_bytes());
            output[at + 2] = entity.memory.met as u8;
            output[at + 3..at + 5].copy_from_slice(&entity.memory.conversations.to_le_bytes());
            output[at + 5] = entity.memory.trust as u8;
            output[at + 6] = entity.memory.last_player_x;
            output[at + 7] = entity.memory.last_player_y;
            output[at + 8..at + 10].copy_from_slice(&entity.memory.flags.to_le_bytes());
        }
        Ok(())
    }

    pub fn load_memory(&mut self, input: &[u8]) -> Result<(), &'static str> {
        if input.len() != MEMORY_SAVE_SIZE || &input[..4] != b"NGM1" {
            return Err("invalid Numeria memory save");
        }
        for index in 0..MAX_ENTITIES {
            let at = 4 + index * 10;
            let id = u16::from_le_bytes([input[at], input[at + 1]]);
            if id == 0 {
                continue;
            }
            let Some(entity) = self.entity_mut(id) else {
                continue;
            };
            entity.memory = EntityMemory {
                met: input[at + 2] != 0,
                conversations: u16::from_le_bytes([input[at + 3], input[at + 4]]),
                trust: input[at + 5] as i8,
                last_player_x: input[at + 6],
                last_player_y: input[at + 7],
                flags: u16::from_le_bytes([input[at + 8], input[at + 9]]),
            };
        }
        Ok(())
    }

    /// Advances one discrete grid input. Platform adapters decide key repeat;
    /// this rule remains identical for keyboard, D-pad and automated agents.
    pub fn step(&mut self, scene: &Scene, input: &Actions) -> Option<RuntimeEvent> {
        if self.dialogue.is_some() {
            let mut view = self.dialogue?;
            let selected = (view.selected as usize).min(view.choices.len() - 1);
            if view.choices[selected].is_none() {
                view.selected = view.choices.iter().position(Option::is_some).unwrap_or(0) as u8;
            }
            if input.up || input.down {
                if view.choices[0].is_some() && view.choices[1].is_some() {
                    view.selected = 1 - view.selected;
                } else {
                    view.selected =
                        view.choices.iter().position(Option::is_some).unwrap_or(0) as u8;
                }
                self.dialogue = Some(view);
            }
            if input.confirm || input.interact {
                let selected = (view.selected as usize).min(view.choices.len() - 1);
                if let Some(choice) = view.choices[selected] {
                    self.apply_choice(choice.effect);
                    if view.is_response {
                        self.dialogue = None;
                    } else {
                        view.text = choice.response;
                        view.choices = [
                            Some(Choice {
                                label: "Continue",
                                response: "",
                                effect: ChoiceEffect::Close,
                            }),
                            None,
                        ];
                        view.selected = 0;
                        view.is_response = true;
                        self.dialogue = Some(view);
                    }
                    return Some(RuntimeEvent::ChoiceMade(view.entity_id));
                }
                self.dialogue = None;
            }
            return None;
        }
        if input.interact {
            return self.interact();
        }
        let (dx, dy) = if input.move_up {
            (0_i16, -1_i16)
        } else if input.move_down {
            (0, 1)
        } else if input.move_left {
            (-1, 0)
        } else if input.move_right {
            (1, 0)
        } else {
            return None;
        };
        let player = *self.player()?;
        let nx = player.x as i16 + dx;
        let ny = player.y as i16 + dy;
        if nx < 0 || ny < 0 || nx >= scene.cols as i16 || ny >= scene.rows as i16 {
            return Some(RuntimeEvent::Bumped);
        }
        let cell = scene.get(nx as usize, ny as usize);
        if blocks_glyph(cell.glyph)
            || self
                .entities
                .iter()
                .flatten()
                .any(|e| e.id != player.id && e.solid && e.x as i16 == nx && e.y as i16 == ny)
        {
            return Some(RuntimeEvent::Bumped);
        }
        let p = self.entity_mut(self.player_id)?;
        p.x = nx as u8;
        p.y = ny as u8;
        Some(RuntimeEvent::Moved {
            x: nx as u8,
            y: ny as u8,
        })
    }

    fn interact(&mut self) -> Option<RuntimeEvent> {
        let p = *self.player()?;
        let target = self
            .entities
            .iter()
            .flatten()
            .find(|e| {
                e.interactable
                    && e.kind == EntityKind::Npc
                    && p.x.abs_diff(e.x) as u16 + p.y.abs_diff(e.y) as u16 <= 1
            })
            .copied()?;
        let definition = self
            .dialogue_definitions
            .iter()
            .flatten()
            .find(|d| d.id == target.dialogue_id)
            .copied()?;
        let npc = self.entity_mut(target.id)?;
        npc.memory.last_player_x = p.x;
        npc.memory.last_player_y = p.y;
        npc.memory.met = true;
        npc.memory.conversations = npc.memory.conversations.saturating_add(1);
        let returning = npc.memory.conversations > 1;
        let returning_text = definition
            .returning_if_flag
            .filter(|(flag, _)| *flag < 16 && npc.memory.flags & (1 << flag) != 0)
            .map(|(_, text)| text)
            .unwrap_or(definition.returning);
        self.dialogue = Some(DialogueView {
            entity_id: target.id,
            speaker: definition.speaker,
            text: if returning {
                returning_text
            } else {
                definition.first_visit
            },
            choices: definition.choices,
            selected: definition
                .choices
                .iter()
                .position(Option::is_some)
                .unwrap_or(0) as u8,
            is_response: false,
        });
        Some(RuntimeEvent::DialogueStarted(target.id))
    }

    fn apply_choice(&mut self, effect: ChoiceEffect) {
        let entity_id = self.dialogue.map(|d| d.entity_id).unwrap_or(0);
        let Some(npc) = self
            .entities
            .iter_mut()
            .flatten()
            .find(|e| e.id == entity_id)
        else {
            return;
        };
        match effect {
            ChoiceEffect::Close => {}
            ChoiceEffect::Trust(n) => npc.memory.trust = npc.memory.trust.saturating_add(n),
            ChoiceEffect::SetFlag(bit) if bit < 16 => npc.memory.flags |= 1 << bit,
            ChoiceEffect::SetFlag(_) => {}
        }
    }

    /// Composite entity layers over the authored scene. The existing scene
    /// format stays simple and portable; simulation state is not baked into it.
    /// Return a fresh scene with entities layered over the supplied authored
    /// background. Keeping the input immutable prevents old entity glyphs from
    /// being baked into the next frame after an entity moves.
    pub fn compose(&self, base: &Scene) -> Scene {
        let mut scene = base.clone();
        for entity in self.entities.iter().flatten() {
            if entity.kind == EntityKind::Player {
                continue;
            }
            scene.put(
                entity.x as usize,
                entity.y as usize,
                Cell {
                    glyph: entity.glyph,
                    fg: entity.foreground,
                    bg: scene.get(entity.x as usize, entity.y as usize).bg,
                },
            );
        }
        if let Some(player) = self.player() {
            scene.put(
                player.x as usize,
                player.y as usize,
                Cell {
                    glyph: player.glyph,
                    fg: player.foreground,
                    bg: scene.get(player.x as usize, player.y as usize).bg,
                },
            );
        }
        scene
    }
}

fn blocks_glyph(glyph: char) -> bool {
    matches!(glyph, '#' | 'T' | '|' | '~' | '/' | '\\' | '_')
}
