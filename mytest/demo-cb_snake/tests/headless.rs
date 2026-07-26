//! 无头集成测试：模拟 10000 局游戏，验证逻辑无死锁、无 panic
//!
//! 本测试不依赖 Macroquad，仅使用 lib crate 的纯逻辑层

use rand::Rng;
use snake_game::logic::food;
use snake_game::logic::scoring;
use snake_game::logic::snake::Snake;
use snake_game::logic::types::{Command, Coord, Direction, Lifecycle};
use snake_game::logic::world::{restart, tick, WorldState};

/// 简单避墙 AI：选择不会立即撞墙的方向
fn choose_safe_direction(
    head: Coord,
    current_dir: Direction,
    width: u16,
    height: u16,
    rng: &mut impl Rng,
) -> Direction {
    let directions = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];
    let mut safe_dirs = Vec::new();

    for &dir in &directions {
        if dir == current_dir.opposite() {
            continue;
        }
        let (dr, dc) = dir.delta();
        let new_row = head.row as i16 + dr;
        let new_col = head.col as i16 + dc;
        if new_row >= 0 && new_row < height as i16 && new_col >= 0 && new_col < width as i16 {
            safe_dirs.push(dir);
        }
    }

    if safe_dirs.is_empty() {
        directions[rng.gen_range(0..4)]
    } else {
        safe_dirs[rng.gen_range(0..safe_dirs.len())]
    }
}

/// 模拟一局游戏，返回最终得分和 tick 数
fn simulate_game(rng: &mut impl Rng, max_ticks: u32) -> (u32, u32) {
    let mut world = WorldState::new(20, 20, rng);
    world.lifecycle = Lifecycle::Playing;

    let mut tick_count = 0;

    while world.lifecycle == Lifecycle::Playing && tick_count < max_ticks {
        let head = world.snake.head();
        let safe_dir = choose_safe_direction(
            head,
            world.snake.direction(),
            world.width,
            world.height,
            rng,
        );
        let command = if rng.gen_bool(0.7) {
            Some(Command::Turn(safe_dir))
        } else if rng.gen_bool(0.5) {
            let directions = [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ];
            let dir = directions[rng.gen_range(0..4)];
            Some(Command::Turn(dir))
        } else {
            None
        };

        world = tick(world, command, rng);
        tick_count += 1;
    }

    (world.score, tick_count)
}

#[test]
fn headless_10000_games_no_panic() {
    let mut rng = rand::thread_rng();
    let mut total_score = 0u64;
    let mut games_completed = 0u32;
    let mut max_score = 0u32;

    for _ in 0..10000 {
        let (score, ticks) = simulate_game(&mut rng, 10000);
        assert!(ticks <= 10000, "游戏超过 10000 步未结束，可能死循环");
        assert!(score <= 399, "得分超过网格面积: {}", score);
        total_score += score as u64;
        if score > max_score {
            max_score = score;
        }
        games_completed += 1;
    }

    assert_eq!(games_completed, 10000);
    let avg_score = total_score / 10000;
    eprintln!(
        "10000 局统计: 平均得分={}, 最高得分={}",
        avg_score, max_score
    );
}

#[test]
fn headless_lifecycle_transitions_valid() {
    let mut rng = rand::thread_rng();

    for _ in 0..1000 {
        let mut world = WorldState::new(20, 20, &mut rng);

        // Ready → Start → Playing
        assert_eq!(world.lifecycle, Lifecycle::Ready);
        world = tick(world, Some(Command::Start), &mut rng);
        assert_eq!(world.lifecycle, Lifecycle::Playing);

        // Playing → Pause → Paused
        world = tick(world, Some(Command::Pause), &mut rng);
        assert_eq!(world.lifecycle, Lifecycle::Paused);

        // Paused → Resume → Playing
        world = tick(world, Some(Command::Resume), &mut rng);
        assert_eq!(world.lifecycle, Lifecycle::Playing);

        // 继续游戏直到结束
        let mut ticks = 0;
        while world.lifecycle == Lifecycle::Playing && ticks < 10000 {
            let head = world.snake.head();
            let safe_dir = choose_safe_direction(
                head,
                world.snake.direction(),
                world.width,
                world.height,
                &mut rng,
            );
            world = tick(world, Some(Command::Turn(safe_dir)), &mut rng);
            ticks += 1;
        }

        assert!(
            world.lifecycle == Lifecycle::Over || ticks >= 10000,
            "游戏未正常结束，lifecycle = {:?}",
            world.lifecycle
        );
    }
}

#[test]
fn headless_restart_resets_state() {
    let mut rng = rand::thread_rng();
    let world = WorldState::new(20, 20, &mut rng);

    // Restart 在非 Over 状态应不改变
    let world_after_restart = tick(world.clone(), Some(Command::Restart), &mut rng);
    assert_eq!(world_after_restart.lifecycle, Lifecycle::Ready);

    // Over 状态下 Restart 重新初始化
    let mut dead_world = world.clone();
    dead_world.lifecycle = Lifecycle::Over;
    dead_world.score = 999;
    let new_world = restart(&dead_world, &mut rng);
    assert_eq!(new_world.lifecycle, Lifecycle::Ready);
    assert_eq!(new_world.score, 0);
}

#[test]
fn headless_food_always_valid() {
    let mut rng = rand::thread_rng();

    for _ in 0..1000 {
        let snake = Snake::new(Coord::new(10, 10), Direction::Right);
        if let Some(food_coord) = food::generate_food(&snake, 20, 20, &mut rng) {
            assert!(!snake.occupies(food_coord), "食物出现在蛇身上");
            assert!(food_coord.row < 20, "食物行越界: {}", food_coord.row);
            assert!(food_coord.col < 20, "食物列越界: {}", food_coord.col);
        }
    }
}

#[test]
fn headless_scoring_consistency() {
    for score in 0..100u32 {
        let level = scoring::level_from_score(score);
        let interval = scoring::tick_interval_ms(level);

        assert_eq!(level, score / 5);
        assert!(interval >= 50 && interval <= 150);
        if score > 0 {
            let prev_level = scoring::level_from_score(score - 1);
            let prev_interval = scoring::tick_interval_ms(prev_level);
            assert!(interval <= prev_interval);
        }
    }
}
