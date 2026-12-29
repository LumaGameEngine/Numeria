use crate::graphics::{Cell, COLS, ROWS};
use std::{fs, path::Path};

#[derive(Clone)]
pub struct Scene {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Cell>,
}

impl Scene {
    pub fn blank(cols: usize, rows: usize) -> Self {
        Self {
            cols,
            rows,
            cells: vec![
                Cell {
                    glyph: ' ',
                    fg: [220, 224, 201],
                    bg: [19, 22, 29]
                };
                cols * rows
            ],
        }
    }

    pub fn fill(&mut self, cell: Cell) {
        self.cells.fill(cell);
    }

    pub fn put(&mut self, x: usize, y: usize, cell: Cell) {
        if x < self.cols && y < self.rows {
            if let Some(slot) = self.cells.get_mut(y * self.cols + x) {
                *slot = cell;
            }
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Cell {
        if x >= self.cols || y >= self.rows {
            return Cell::default();
        }
        self.cells
            .get(y * self.cols + x)
            .copied()
            .unwrap_or_default()
    }

    #[allow(dead_code)] // Retained scene persistence API; the lab currently runs built-in experiments.
    pub fn save_text(&self, path: &Path) -> Result<(), String> {
        if self.cols == 0
            || self.rows == 0
            || self.cols > 65
            || self.rows > 41
            || self.cells.len() != self.cols.saturating_mul(self.rows)
        {
            return Err("scene dimensions or cell storage are invalid".into());
        }
        let mut text = format!("NUMERIA_SCENE_2 {} {}\n", self.cols, self.rows);
        for y in 0..self.rows {
            for x in 0..self.cols {
                text.push(self.cells[y * self.cols + x].glyph);
            }
            text.push('\n');
        }
        for channel in 0..2 {
            for y in 0..self.rows {
                for x in 0..self.cols {
                    let color = if channel == 0 {
                        self.cells[y * self.cols + x].fg
                    } else {
                        self.cells[y * self.cols + x].bg
                    };
                    text.push_str(&format!(
                        "{:02X}{:02X}{:02X} ",
                        color[0], color[1], color[2]
                    ));
                }
                text.push('\n');
            }
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(path, text).map_err(|e| e.to_string())
    }

    #[allow(dead_code)] // Retained scene persistence API; the lab currently runs built-in experiments.
    pub fn load_text(&mut self, path: &Path) -> Result<(), String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let lines: Vec<_> = text.lines().collect();
        let header: Vec<_> = lines
            .first()
            .ok_or("empty Numeria scene")?
            .split_whitespace()
            .collect();
        let (cols, rows, first_plane) = match header.as_slice() {
            ["NUMERIA_SCENE_1"] => (COLS, ROWS, 1),
            ["NUMERIA_SCENE_2", cols, rows] => (
                cols.parse::<usize>().map_err(|_| "invalid scene width")?,
                rows.parse::<usize>().map_err(|_| "invalid scene height")?,
                1,
            ),
            _ => return Err("unsupported Numeria scene format".into()),
        };
        if cols == 0 || rows == 0 || cols > 65 || rows > 41 || lines.len() != first_plane + rows * 3
        {
            return Err("scene dimensions or plane count are invalid".into());
        }
        let mut glyphs = Vec::with_capacity(cols * rows);
        for (y, line) in lines[first_plane..first_plane + rows].iter().enumerate() {
            let row: Vec<char> = line.chars().collect();
            if row.len() != cols || row.iter().any(|ch| !ch.is_ascii()) {
                return Err(format!("invalid glyph row {}", y + 1));
            }
            glyphs.extend(row);
        }
        let mut fg = Vec::with_capacity(cols * rows);
        let mut bg = Vec::with_capacity(cols * rows);
        for (base, output, label) in [
            (first_plane + rows, &mut fg, "foreground"),
            (first_plane + rows * 2, &mut bg, "background"),
        ] {
            for (y, line) in lines[base..base + rows].iter().enumerate() {
                let values: Vec<_> = line.split_whitespace().collect();
                if values.len() != cols {
                    return Err(format!("invalid {label} colour row {}", y + 1));
                }
                for value in values {
                    output
                        .push(parse_rgb(value).ok_or_else(|| format!("invalid colour '{value}'"))?);
                }
            }
        }
        let cells = (0..glyphs.len())
            .map(|i| Cell {
                glyph: glyphs[i],
                fg: fg[i],
                bg: bg[i],
            })
            .collect();
        self.cols = cols;
        self.rows = rows;
        self.cells = cells;
        Ok(())
    }
}

#[allow(dead_code)] // Used by the retained scene loading API.
fn parse_rgb(value: &str) -> Option<[u8; 3]> {
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some([
        u8::from_str_radix(&value[0..2], 16).ok()?,
        u8::from_str_radix(&value[2..4], 16).ok()?,
        u8::from_str_radix(&value[4..6], 16).ok()?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scene_round_trip_preserves_dimensions_glyphs_and_colours() {
        let path = std::env::temp_dir().join(format!("numeria-scene-{}.nge", std::process::id()));
        let mut original = Scene::blank(65, 41);
        original.put(
            7,
            8,
            Cell {
                glyph: '@',
                fg: [12, 34, 56],
                bg: [65, 43, 21],
            },
        );
        original.save_text(&path).unwrap();
        let mut loaded = Scene::blank(52, 33);
        loaded.load_text(&path).unwrap();
        assert_eq!((loaded.cols, loaded.rows), (65, 41));
        assert_eq!(loaded.cells, original.cells);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn malformed_scene_does_not_replace_current_scene() {
        let path = std::env::temp_dir().join(format!("numeria-invalid-{}.nge", std::process::id()));
        fs::write(&path, "not a scene").unwrap();
        let mut scene = Scene::blank(52, 33);
        let before = scene.cells.clone();
        assert!(scene.load_text(&path).is_err());
        assert_eq!(scene.cells, before);
        fs::remove_file(path).unwrap();
    }
}
