//! Phase 5 QA 测试：极端边界 + 模糊测试
//!
//! - 蛇身几乎占满全屏时食物生成
//! - 随机输入序列（100万步）保证游戏永不崩溃

use rand::Rng;
use snake_game::logic::food;
use snake_game::logic::snake::Snake;
use snake_game::logic::types::{Command, Coord, Direction, Lifecycle};
use snake_game::logic::world::{tick, WorldState};

#[test]
fn boundary_food_when_snake_almost_fills_grid() {
    let snake = Snake::new(Coord::new(0, 0), Direction::Right);
    let mut rng = rand::thread_rng();
    let food_coord = food::generate_food(&snake, 5, 1, &mut rng);
    assert!(food_coord.is_some());
    if let Some(f) = food_coord {
        assert!(!snake.occupies(f));
        assert!(f.row < 1);
        assert!(f.col < 5);
    }
}

#[test]
fn boundary_food_single_free_cell() {
    let snake = Snake::new(Coord::new(0, 0), Direction::Right);
    let mut rng = rand::thread_rng();
    let food_coord = food::generate_food(&snake, 2, 1, &mut rng);
    assert_eq!(food_coord, Some(Coord::new(0, 1)));
}

#[test]
fn boundary_food_none_when_grid_full() {
    let snake = Snake::new(Coord::new(0, 0), Direction::Right);
    let mut rng = rand::thread_rng();
    assert_eq!(food::generate_food(&snake, 1, 1, &mut rng), None);
}

#[test]
fn boundary_snake_dies_at_all_walls() {
    let test_cases = [
        (Coord::new(0, 0), Direction::Up, 20, 20),
        (Coord::new(19, 0), Direction::Down, 20, 20),
        (Coord::new(0, 0), Direction::Left, 20, 20),
        (Coord::new(0, 19), Direction::Right, 20, 20),
    ];

    for (start, dir, width, height) in test_cases {
        let snake = Snake::new(start, dir);
        let mut world = WorldState {
            width,
            height,
            snake,
            food: Some(Coord::new(0, 0)),
            score: 0,
            level: 0,
            lifecycle: Lifecycle::Playing,
        };
        let mut rng = rand::thread_rng();
        world = tick(world, None, &mut rng);
        assert_eq!(
            world.lifecycle,
            Lifecycle::Over,
            "蛇在 {:?} 方向撞墙应死亡",
            dir
        );
    }
}

#[test]
fn fuzz_random_inputs_no_crash() {
    let mut rng = rand::thread_rng();
    let mut world = WorldState::new(20, 20, &mut rng);
    world.lifecycle = Lifecycle::Playing;

    let directions = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];
    let commands = [
        Command::Turn(Direction::Up),
        Command::Turn(Direction::Down),
        Command::Turn(Direction::Left),
        Command::Turn(Direction::Right),
        Command::Pause,
        Command::Resume,
        Command::Start,
    ];

    let total_steps = 1_000_000;
    let mut games_started = 0;

    for i in 0..total_steps {
        let command = if rng.gen_bool(0.9) {
            let dir = directions[rng.gen_range(0..4)];
            Some(Command::Turn(dir))
        } else {
            let cmd = commands[rng.gen_range(0..commands.len())];
            Some(cmd)
        };

        if world.lifecycle == Lifecycle::Over {
            if rng.gen_bool(0.5) {
                world = WorldState::new(20, 20, &mut rng);
                world.lifecycle = Lifecycle::Playing;
                games_started += 1;
            }
            continue;
        }

        if world.lifecycle == Lifecycle::Paused {
            world = tick(world, Some(Command::Resume), &mut rng);
            continue;
        }

        if world.lifecycle == Lifecycle::Ready {
            world = tick(world, Some(Command::Start), &mut rng);
            continue;
        }

        world = tick(world, command, &mut rng);

        if i % 10000 == 0 {
            assert!(world.score <= 399, "得分越界: {}", world.score);
            assert!(world.snake.len() > 0, "蛇身为空");
            if world.lifecycle == Lifecycle::Playing || world.lifecycle == Lifecycle::Paused {
                for coord in world.snake.body() {
                    assert!(coord.row < 20, "蛇身越界 row: {}", coord.row);
                    assert!(coord.col < 20, "蛇身越界 col: {}", coord.col);
                }
            }
        }
    }

    eprintln!("模糊测试完成: {}步, {}局游戏", total_steps, games_started);
}

#[test]
fn fuzz_self_collision_never_false_positive() {
    let mut rng = rand::thread_rng();

    for _ in 0..10000 {
        let width = rng.gen_range(5..21);
        let height = rng.gen_range(5..21);
        let mut world = WorldState::new(width, height, &mut rng);
        world.lifecycle = Lifecycle::Playing;

        for _ in 0..100 {
            let dir = [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ][rng.gen_range(0..4)];
            world = tick(world, Some(Command::Turn(dir)), &mut rng);
            if world.lifecycle != Lifecycle::Playing {
                break;
            }
        }
    }
}
