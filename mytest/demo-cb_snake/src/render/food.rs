use macroquad::prelude::*;

use super::colors;
use crate::logic::world::WorldState;

/// 绘制食物
pub fn draw_food(state: &WorldState, cell_size: f32) {
    if let Some(food) = state.food {
        let x = food.col as f32 * cell_size;
        let y = food.row as f32 * cell_size;
        draw_rectangle(x, y, cell_size, cell_size, colors::FOOD);
    }
}
