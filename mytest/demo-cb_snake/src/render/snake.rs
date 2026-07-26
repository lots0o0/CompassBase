use macroquad::prelude::*;

use super::colors;
use crate::logic::world::WorldState;

/// 绘制蛇
pub fn draw_snake(state: &WorldState, cell_size: f32) {
    let body = state.snake.body();
    for (i, coord) in body.iter().enumerate() {
        let x = coord.col as f32 * cell_size;
        let y = coord.row as f32 * cell_size;
        let color = if i == 0 {
            colors::SNAKE_HEAD
        } else {
            colors::SNAKE_BODY
        };
        draw_rectangle(x, y, cell_size, cell_size, color);
    }
}
