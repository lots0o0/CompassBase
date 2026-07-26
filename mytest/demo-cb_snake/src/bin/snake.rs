use macroquad::prelude::*;

use snake_game::input::{capture_input_for_lifecycle, TickAccumulator};
use snake_game::logic::types::{Command, Direction, Lifecycle};
use snake_game::render::{
    food as render_food, grid as render_grid, snake as render_snake, ui as render_ui,
};
use snake_game::{restart, tick, tick_interval_ms, WorldState, DEFAULT_HEIGHT, DEFAULT_WIDTH};

/// 单格像素尺寸
const CELL_SIZE: f32 = 20.0;

/// HUD 偏移量（为顶部信息栏留空间）
const HUD_OFFSET_Y: f32 = 30.0;

/// 最大每帧 tick 次数（防止切后台后瞬间执行大量 tick）
const MAX_TICKS_PER_FRAME: u32 = 5;

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_string(),
        window_width: DEFAULT_WIDTH as i32 * CELL_SIZE as i32,
        window_height: DEFAULT_HEIGHT as i32 * CELL_SIZE as i32 + HUD_OFFSET_Y as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut rng = ::rand::thread_rng();
    let mut world = WorldState::new(DEFAULT_WIDTH, DEFAULT_HEIGHT, &mut rng);
    let mut accumulator = TickAccumulator::new(tick_interval_ms(0));
    // 缓存的转向指令（在累加器触发 tick 时使用）
    let mut pending_turn: Option<Direction> = None;

    loop {
        // 1. 捕获输入（根据生命阶段修正指令）
        let command = capture_input_for_lifecycle(world.lifecycle);

        match command {
            // 非移动类命令立即执行（不受累加器控制）
            Some(Command::Start) => {
                world = tick(world, Some(Command::Start), &mut rng);
            }
            Some(Command::Pause) => {
                world = tick(world, Some(Command::Pause), &mut rng);
            }
            Some(Command::Resume) => {
                world = tick(world, Some(Command::Resume), &mut rng);
            }
            Some(Command::Restart) => {
                if world.lifecycle == Lifecycle::Over {
                    world = restart(&world, &mut rng);
                    accumulator = TickAccumulator::new(tick_interval_ms(0));
                    pending_turn = None;
                }
            }
            // 转向指令缓存到下一个 tick
            Some(Command::Turn(dir)) => {
                pending_turn = Some(dir);
            }
            None => {}
        }

        // 2. 累加器更新，执行移动 tick（仅 Playing 状态）
        if world.lifecycle == Lifecycle::Playing {
            let delta_time = get_frame_time() as f64;
            let mut tick_count = 0;
            while accumulator.update(delta_time) && tick_count < MAX_TICKS_PER_FRAME {
                // 将缓存的转向指令传入 tick
                let tick_command = pending_turn.take().map(Command::Turn);
                world = tick(world, tick_command, &mut rng);
                accumulator.set_interval(tick_interval_ms(world.level));
                tick_count += 1;
            }
        }

        // 3. 渲染当前状态
        clear_background(snake_game::render::colors::BACKGROUND);

        render_grid::draw_grid(&world, CELL_SIZE);
        render_snake::draw_snake(&world, CELL_SIZE);
        render_food::draw_food(&world, CELL_SIZE);
        render_ui::draw_ui(&world, CELL_SIZE, HUD_OFFSET_Y);

        next_frame().await;
    }
}
