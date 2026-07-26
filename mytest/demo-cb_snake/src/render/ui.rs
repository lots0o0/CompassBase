use macroquad::prelude::*;

use super::colors;
use crate::logic::types::Lifecycle;
use crate::logic::world::WorldState;

/// HUD 顶部信息栏高度
const HUD_HEIGHT: f32 = 30.0;

/// 绘制 UI 层（HUD + 生命阶段浮层）
pub fn draw_ui(state: &WorldState, cell_size: f32, offset_y: f32) {
    let total_width = state.width as f32 * cell_size;

    match state.lifecycle {
        Lifecycle::Ready => {
            draw_overlay(total_width, offset_y, state.height, cell_size);
            draw_centered_text(
                "SNAKE",
                total_width,
                offset_y + state.height as f32 * cell_size / 2.0 - 40.0,
                40,
            );
            draw_centered_text(
                "Press SPACE to start",
                total_width,
                offset_y + state.height as f32 * cell_size / 2.0 + 10.0,
                20,
            );
            draw_centered_text(
                "Arrow keys to move | P to pause",
                total_width,
                offset_y + state.height as f32 * cell_size / 2.0 + 40.0,
                16,
            );
        }
        Lifecycle::Playing => {
            draw_hud(state, total_width, offset_y);
        }
        Lifecycle::Paused => {
            draw_hud(state, total_width, offset_y);
            draw_overlay(total_width, offset_y, state.height, cell_size);
            draw_centered_text(
                "PAUSED",
                total_width,
                offset_y + state.height as f32 * cell_size / 2.0 - 15.0,
                30,
            );
            draw_centered_text(
                "Press SPACE or P to resume",
                total_width,
                offset_y + state.height as f32 * cell_size / 2.0 + 25.0,
                18,
            );
        }
        Lifecycle::Over => {
            draw_overlay(total_width, offset_y, state.height, cell_size);
            draw_centered_text(
                "GAME OVER",
                total_width,
                offset_y + state.height as f32 * cell_size / 2.0 - 40.0,
                36,
            );
            let score_text = format!("Score: {}", state.score);
            draw_centered_text(
                &score_text,
                total_width,
                offset_y + state.height as f32 * cell_size / 2.0 + 5.0,
                24,
            );
            draw_centered_text(
                "Press R to restart",
                total_width,
                offset_y + state.height as f32 * cell_size / 2.0 + 40.0,
                18,
            );
        }
    }
}

/// 绘制 HUD 信息栏
fn draw_hud(state: &WorldState, total_width: f32, offset_y: f32) {
    let hud_text = format!(
        "Score: {}  Level: {}  Length: {}",
        state.score,
        state.level,
        state.snake.len()
    );
    let font_size: u16 = 18;
    let text_dims = measure_text(&hud_text, None, font_size, 1.0);
    draw_text(
        &hud_text,
        (total_width - text_dims.width) / 2.0,
        offset_y + HUD_HEIGHT / 2.0 + text_dims.height / 2.0,
        font_size as f32,
        colors::TEXT,
    );
}

/// 绘制半透明遮罩
fn draw_overlay(total_width: f32, offset_y: f32, height: u16, cell_size: f32) {
    let total_height = height as f32 * cell_size;
    draw_rectangle(0.0, offset_y, total_width, total_height, colors::OVERLAY);
}

/// 绘制居中文字
fn draw_centered_text(text: &str, total_width: f32, y: f32, font_size: u16) {
    let text_dims = measure_text(text, None, font_size, 1.0);
    let x = (total_width - text_dims.width) / 2.0;
    draw_text(text, x, y, font_size as f32, colors::TEXT);
}
