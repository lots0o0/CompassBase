use macroquad::prelude::*;

use super::colors;
use crate::logic::world::WorldState;

/// 绘制网格
pub fn draw_grid(state: &WorldState, cell_size: f32) {
    let total_width = state.width as f32 * cell_size;
    let total_height = state.height as f32 * cell_size;

    // 绘制垂直线
    for col in 0..=state.width {
        let x = col as f32 * cell_size;
        draw_line(x, 0.0, x, total_height, 1.0, colors::GRID_LINE);
    }

    // 绘制水平线
    for row in 0..=state.height {
        let y = row as f32 * cell_size;
        draw_line(0.0, y, total_width, y, 1.0, colors::GRID_LINE);
    }
}
