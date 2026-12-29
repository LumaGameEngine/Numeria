use std::time::Instant;

use crate::graphics::{
    apply_display_mode, glyph_rows_8x12, glyph_rows_8x8, resolve_cell, DisplayMode,
    GraphicsExperiment, CELL_H, CELL_W, DETAIL_CELL_H, EXTENDED_COLS, EXTENDED_ROWS,
};
use crate::scene::Scene;

pub const MAX_GAME_WIDTH: usize = EXTENDED_COLS * CELL_W;
pub const MAX_GAME_HEIGHT: usize = EXTENDED_ROWS * DETAIL_CELL_H;

#[derive(Clone, Copy, Default)]
pub struct RenderStats {
    pub raster_ms: f32,
    pub palette_ms: f32,
}

pub struct RenderGraph {
    pub pixels: Vec<u32>,
    pub width: usize,
    pub height: usize,
    pub stats: RenderStats,
}

impl Default for RenderGraph {
    fn default() -> Self {
        Self {
            pixels: vec![0; MAX_GAME_WIDTH * MAX_GAME_HEIGHT],
            width: 416,
            height: 264,
            stats: RenderStats::default(),
        }
    }
}

impl RenderGraph {
    pub fn render(&mut self, scene: &Scene, mode: DisplayMode, experiment: GraphicsExperiment) {
        self.render_with_detail(scene, mode, experiment, false);
    }

    pub fn render_with_detail(
        &mut self,
        scene: &Scene,
        mode: DisplayMode,
        experiment: GraphicsExperiment,
        detailed_glyphs: bool,
    ) {
        let cols = scene.cols.min(EXTENDED_COLS);
        let rows = scene.rows.min(EXTENDED_ROWS);
        let cell_height = if detailed_glyphs {
            DETAIL_CELL_H
        } else {
            CELL_H
        };
        self.width = cols * CELL_W;
        self.height = rows * cell_height;
        let pixels = self.width * self.height;
        let cell_count = cols * rows;
        let output = &mut self.pixels[..pixels];
        // Public scene storage may be shorter than its declared grid. Clear
        // the uncovered cells so a previous frame cannot leak into this one.
        output.fill(0);
        let raster_start = Instant::now();
        for (index, cell) in scene.cells.iter().enumerate().take(cell_count) {
            let (glyph, fg) = resolve_cell(cell, experiment);
            let cx = index % cols;
            let cy = index / cols;
            let classic_rows = (!detailed_glyphs).then(|| glyph_rows_8x8(glyph));
            let detailed_rows = detailed_glyphs.then(|| glyph_rows_8x12(glyph));
            for gy in 0..cell_height {
                let bits = if let Some(rows) = detailed_rows {
                    rows[gy]
                } else if gy < CELL_H {
                    classic_rows.unwrap()[gy]
                } else {
                    0
                };
                let row_start = (cy * cell_height + gy) * self.width + cx * CELL_W;
                for gx in 0..CELL_W {
                    let color = if bits & (1 << (7 - gx)) != 0 {
                        fg
                    } else {
                        cell.bg
                    };
                    output[row_start + gx] = pack_rgb(color);
                }
            }
        }
        self.stats.raster_ms = raster_start.elapsed().as_secs_f32() * 1000.0;

        let palette_start = Instant::now();
        apply_display_mode(output, mode);
        self.stats.palette_ms = palette_start.elapsed().as_secs_f32() * 1000.0;
    }

    pub fn frame(&self) -> &[u32] {
        &self.pixels[..self.width * self.height]
    }
}

fn pack_rgb(color: [u8; 3]) -> u32 {
    ((color[0] as u32) << 16) | ((color[1] as u32) << 8) | color[2] as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_and_extended_buffers_fit_reused_storage() {
        let mut graph = RenderGraph::default();
        let scene = Scene::blank(65, 41);
        graph.render(&scene, DisplayMode::Colour, GraphicsExperiment::TextCells);
        assert_eq!((graph.width, graph.height), (520, 328));
        assert_eq!(graph.frame().len(), 520 * 328);
        let standard = Scene::blank(52, 33);
        graph.render(
            &standard,
            DisplayMode::Colour,
            GraphicsExperiment::TextCells,
        );
        assert_eq!(graph.frame().len(), 416 * 264);
        assert_eq!(graph.pixels.capacity(), MAX_GAME_WIDTH * MAX_GAME_HEIGHT);
    }

    #[test]
    fn palette_modes_change_game_pixels_without_changing_scene_data() {
        let mut scene = Scene::blank(52, 33);
        scene.put(
            0,
            0,
            crate::graphics::Cell {
                glyph: '#',
                fg: [220, 80, 40],
                bg: [10, 20, 30],
            },
        );
        let original = scene.cells.clone();
        let mut graph = RenderGraph::default();
        graph.render(&scene, DisplayMode::Colour, GraphicsExperiment::TextCells);
        let colour = graph.frame().to_vec();
        graph.render(
            &scene,
            DisplayMode::Monochrome,
            GraphicsExperiment::TextCells,
        );
        let monochrome = graph.frame().to_vec();
        graph.render(&scene, DisplayMode::Phosphor, GraphicsExperiment::TextCells);
        let phosphor = graph.frame().to_vec();
        assert_ne!(colour, monochrome);
        assert_ne!(monochrome, phosphor);
        assert_eq!(scene.cells, original);
    }

    #[test]
    fn detailed_glyph_mode_uses_twelve_pixel_rows() {
        let scene = Scene::blank(2, 3);
        let mut graph = RenderGraph::default();
        graph.render_with_detail(
            &scene,
            DisplayMode::Colour,
            GraphicsExperiment::TextCells,
            true,
        );
        assert_eq!((graph.width, graph.height), (16, 36));
        assert_eq!(graph.frame().len(), 16 * 36);
    }

    #[test]
    fn renderer_clamps_invalid_public_scene_dimensions() {
        let mut scene = Scene::blank(1, 1);
        scene.cols = usize::MAX;
        scene.rows = usize::MAX;
        let mut graph = RenderGraph::default();
        graph.render_with_detail(
            &scene,
            DisplayMode::Colour,
            GraphicsExperiment::TextCells,
            true,
        );
        assert_eq!((graph.width, graph.height), (520, 492));
        assert_eq!(graph.frame().len(), 520 * 492);
    }
}
