pub const CELL_W: usize = 8;
pub const CELL_H: usize = 8;
pub const DETAIL_CELL_H: usize = 12;
pub const COLS: usize = 52;
pub const ROWS: usize = 33;
#[allow(dead_code)] // Kept for callers that allocate the standard framebuffer directly.
pub const WIDTH: usize = CELL_W * COLS;
#[allow(dead_code)] // Kept for callers that allocate the standard framebuffer directly.
pub const HEIGHT: usize = CELL_H * ROWS;
pub const EXTENDED_COLS: usize = 65;
pub const EXTENDED_ROWS: usize = 41;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameResolution {
    Standard,
    Extended,
}

impl GameResolution {
    pub const fn cells(self) -> (usize, usize) {
        match self {
            Self::Standard => (COLS, ROWS),
            Self::Extended => (EXTENDED_COLS, EXTENDED_ROWS),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub glyph: char,
    pub fg: [u8; 3],
    pub bg: [u8; 3],
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            glyph: ' ',
            fg: [220, 220, 205],
            bg: [24, 31, 32],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayMode {
    Colour,
    Monochrome,
    Phosphor,
}

/// Independent rendering experiments. DisplayMode controls colour treatment;
/// this enum controls how scene data becomes glyphs and pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsExperiment {
    TextCells,
    NumericDensity,
}

#[allow(dead_code)] // Compatibility rasterizer; the lab uses the staged RenderGraph path.
pub fn rasterize(cells: &[Cell], pixels: &mut [u32], experiment: GraphicsExperiment) {
    for (index, cell) in cells.iter().take(COLS * ROWS).enumerate() {
        let cx = index % COLS;
        let cy = index / COLS;
        let (source_glyph, source_colour) = resolve_cell(cell, experiment);
        let glyph = glyph_rows_8x8(source_glyph);
        let fg = source_colour;
        let bg = cell.bg;
        for gy in 0..CELL_H {
            for gx in 0..CELL_W {
                let on = glyph[gy] & (1 << (7 - gx)) != 0;
                let color = if on { fg } else { bg };
                let x = cx * CELL_W + gx;
                let y = cy * CELL_H + gy;
                if let Some(pixel) = pixels.get_mut(y * WIDTH + x) {
                    *pixel = ((color[0] as u32) << 16) | ((color[1] as u32) << 8) | color[2] as u32;
                }
            }
        }
    }
}

pub fn resolve_cell(cell: &Cell, experiment: GraphicsExperiment) -> (char, [u8; 3]) {
    match experiment {
        GraphicsExperiment::TextCells => (cell.glyph, cell.fg),
        GraphicsExperiment::NumericDensity => {
            if let Some(value) = cell.glyph.to_digit(10) {
                let ramp = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];
                let v = value as usize;
                (
                    ramp[v],
                    [24 + v as u8 * 23, 30 + v as u8 * 22, 42 + v as u8 * 19],
                )
            } else {
                (' ', cell.fg)
            }
        }
    }
}

fn convert(rgb: [u8; 3], mode: DisplayMode) -> [u8; 3] {
    let y = ((rgb[0] as u16 * 30 + rgb[1] as u16 * 59 + rgb[2] as u16 * 11) / 100) as u8;
    match mode {
        DisplayMode::Colour => rgb,
        DisplayMode::Monochrome => [y; 3],
        DisplayMode::Phosphor => [y / 5, y, y / 3],
    }
}

pub fn apply_display_mode(pixels: &mut [u32], mode: DisplayMode) {
    if mode == DisplayMode::Colour {
        return;
    }
    for pixel in pixels {
        let rgb = [(*pixel >> 16) as u8, (*pixel >> 8) as u8, *pixel as u8];
        let color = convert(rgb, mode);
        *pixel = ((color[0] as u32) << 16) | ((color[1] as u32) << 8) | color[2] as u32;
    }
}

const ASCII_FIRST: u32 = 32;
const ASCII_COUNT: usize = 95;
const GAME_GLYPH_BYTES: usize = ASCII_COUNT * 8;
const UI_GLYPH_BYTES: usize = ASCII_COUNT * 12;

const GAME_FONT_REGULAR: &[u8; GAME_GLYPH_BYTES] =
    include_bytes!("../../assets/fonts/ibm_plex_mono_regular_game_8x8.bin");
const UI_FONT_REGULAR: &[u8; UI_GLYPH_BYTES] =
    include_bytes!("../../assets/fonts/ibm_plex_mono_regular_ui_8x12.bin");
const UI_FONT_ITALIC: &[u8; UI_GLYPH_BYTES] =
    include_bytes!("../../assets/fonts/ibm_plex_mono_semibold_ui_8x12.bin");

fn ascii_index(c: char) -> usize {
    let code = c as u32;
    if (ASCII_FIRST..ASCII_FIRST + ASCII_COUNT as u32).contains(&code) {
        (code - ASCII_FIRST) as usize
    } else {
        (b'?' as u32 - ASCII_FIRST) as usize
    }
}

/// Return one baked row atlas entry from IBM Plex Mono.
pub fn glyph_rows_8x8(c: char) -> [u8; 8] {
    let start = ascii_index(c) * 8;
    std::array::from_fn(|row| GAME_FONT_REGULAR[start + row])
}

/// Return one baked 8×12 IBM Plex Mono interface glyph for printable ASCII.
pub fn glyph_rows_8x12(c: char) -> [u8; 12] {
    let start = ascii_index(c) * 12;
    std::array::from_fn(|row| UI_FONT_REGULAR[start + row])
}

/// Semibold IBM Plex Mono interface glyph used for dialogue and emphasis.
pub fn glyph_rows_8x12_italic(c: char) -> [u8; 12] {
    let start = ascii_index(c) * 12;
    std::array::from_fn(|row| UI_FONT_ITALIC[start + row])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rasterizer_fills_logical_framebuffer() {
        let cells = vec![Cell::default(); COLS * ROWS];
        let mut pixels = vec![0; WIDTH * HEIGHT];
        rasterize(&cells, &mut pixels, GraphicsExperiment::TextCells);
        apply_display_mode(&mut pixels, DisplayMode::Colour);
        assert_eq!(pixels.len(), 416 * 264);
        assert!(pixels.iter().all(|p| *p == 0x181f20));
    }
    #[test]
    fn monochrome_uses_equal_channels() {
        assert_eq!(
            convert([200, 100, 50], DisplayMode::Monochrome)[0],
            convert([200, 100, 50], DisplayMode::Monochrome)[1]
        );
    }

    #[test]
    fn numeric_density_is_a_distinct_graphics_path() {
        let mut cells = vec![Cell::default(); COLS * ROWS];
        cells[5 * COLS + 5].glyph = '9';
        let mut text_pixels = vec![0; WIDTH * HEIGHT];
        let mut numeric_pixels = vec![0; WIDTH * HEIGHT];
        rasterize(&cells, &mut text_pixels, GraphicsExperiment::TextCells);
        rasterize(
            &cells,
            &mut numeric_pixels,
            GraphicsExperiment::NumericDensity,
        );
        assert_ne!(text_pixels, numeric_pixels);
    }

    #[test]
    fn interface_font_distinguishes_lowercase_and_uppercase() {
        assert_ne!(glyph_rows_8x12('a'), glyph_rows_8x12('A'));
        assert_eq!(glyph_rows_8x12('7').len(), 12);
    }

    #[test]
    fn imported_regular_and_italic_atlases_cover_printable_ascii() {
        assert_eq!(GAME_FONT_REGULAR.len(), 95 * 8);
        assert_eq!(UI_FONT_REGULAR.len(), 95 * 12);
        assert_eq!(UI_FONT_ITALIC.len(), 95 * 12);
        assert_ne!(glyph_rows_8x12('A'), glyph_rows_8x12_italic('A'));
        assert!(glyph_rows_8x8('A').iter().any(|row| *row != 0));
        assert_eq!(glyph_rows_8x12('é'), glyph_rows_8x12('?'));
    }
}
