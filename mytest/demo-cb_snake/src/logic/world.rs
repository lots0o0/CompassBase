use rand::Rng;

use super::collision;
use super::food;
use super::scoring;
use super::snake::Snake;
use super::types::{Command, Coord, Direction, Lifecycle};

/// 默认网格宽度
pub const DEFAULT_WIDTH: u16 = 20;
/// 默认网格高度
pub const DEFAULT_HEIGHT: u16 = 20;

/// 世界状态实体
#[derive(Clone, Debug)]
pub struct WorldState {
    /// 网格宽（格数）
    pub width: u16,
    /// 网格高（格数）
    pub height: u16,
    /// 蛇实体
    pub snake: Snake,
    /// 食物坐标（None = 无法生成）
    pub food: Option<Coord>,
    /// 当前得分
    pub score: u32,
    /// 当前等级
    pub level: u32,
    /// 生命阶段
    pub lifecycle: Lifecycle,
}

impl WorldState {
    /// 初始化世界状态
    pub fn new(width: u16, height: u16, rng: &mut impl Rng) -> Self {
        let start_row = height / 2;
        let start_col = width / 2;
        let start = Coord::new(start_row, start_col);
        let snake = Snake::new(start, Direction::Right);
        let food = food::generate_food(&snake, width, height, rng);

        Self {
            width,
            height,
            snake,
            food,
            score: 0,
            level: 0,
            lifecycle: Lifecycle::Ready,
        }
    }

    /// 使用默认网格尺寸初始化
    pub fn default_with_rng(rng: &mut impl Rng) -> Self {
        Self::new(DEFAULT_WIDTH, DEFAULT_HEIGHT, rng)
    }
}

/// 纯函数状态转换器（Reducer 核心）
///
/// 接收「当前世界状态 + 外部输入指令 + RNG」→ 输出「全新世界状态」
/// 内部封装移动判定、碰撞检测、进食响应、分数更新全部原子逻辑
///
/// RNG 作为显式参数传入，保证纯函数语义：
/// - 同一输入 + 同一 RNG 状态 → 同一输出（确定性）
/// - 支持无头测试和确定性回放
pub fn tick(world: WorldState, command: Option<Command>, rng: &mut impl Rng) -> WorldState {
    let mut world = world;

    // 1. 处理 Command
    if let Some(cmd) = command {
        match cmd {
            Command::Start => {
                if world.lifecycle == Lifecycle::Ready {
                    world.lifecycle = Lifecycle::Playing;
                }
                return world;
            }
            Command::Pause => {
                if world.lifecycle == Lifecycle::Playing {
                    world.lifecycle = Lifecycle::Paused;
                }
                return world;
            }
            Command::Resume => {
                if world.lifecycle == Lifecycle::Paused {
                    world.lifecycle = Lifecycle::Playing;
                }
                return world;
            }
            Command::Restart => {
                // Restart 由调用方负责重新初始化（调用 new_world）
                return world;
            }
            Command::Turn(dir) => {
                if world.lifecycle == Lifecycle::Playing {
                    world.snake.buffer_turn(dir);
                }
                // 非 Playing 状态忽略转向
                // 不 return：转向指令也触发一次移动 tick
            }
        }
    }

    // 2. 非 Playing 状态 → 直接返回
    if world.lifecycle != Lifecycle::Playing {
        return world;
    }

    // 3. 应用缓冲转向
    world.snake.apply_buffered_turn();

    // 4. 计算新蛇头位置
    let new_head = world.snake.advance_head();

    // 5. 判断是否进食（新蛇头 == 食物坐标）
    let will_eat = world.food == Some(new_head);

    // 6. 自碰检测（使用移动前全量坐标，will_eat 标志）
    //    注意：此时 body[0] = new_head，body[1..] = 旧蛇身
    //    body 从 advance_head 后: [new_head, old_head, old_body1, ..., old_tail]
    //    hits_self 检查 body[1..]（旧蛇身）
    if collision::hits_self(new_head, &world.snake.body()[1..], will_eat) {
        world.lifecycle = Lifecycle::Over;
        return world;
    }

    // 7. 边界碰撞检测
    if collision::hits_boundary(new_head, world.width, world.height) {
        world.lifecycle = Lifecycle::Over;
        return world;
    }

    // 8. 更新蛇身
    if will_eat {
        // 进食：尾部不削减（advance_head 已添加新头）
        world.score += 1;
        let new_level = scoring::level_from_score(world.score);
        world.level = new_level;
        // 生成新食物（RNG 由调用方显式传入）
        world.food = food::generate_food(&world.snake, world.width, world.height, rng);
    } else {
        // 未进食：移除尾部
        world.snake.remove_tail();
    }

    world
}

/// 重新开始游戏（生成全新世界状态）
pub fn restart(world: &WorldState, rng: &mut impl Rng) -> WorldState {
    WorldState::new(world.width, world.height, rng)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::mock::StepRng;

    fn make_rng() -> StepRng {
        StepRng::new(0, 1)
    }

    #[test]
    fn new_world_initial_state() {
        let mut rng = make_rng();
        let world = WorldState::new(20, 20, &mut rng);
        assert_eq!(world.width, 20);
        assert_eq!(world.height, 20);
        assert_eq!(world.lifecycle, Lifecycle::Ready);
        assert_eq!(world.score, 0);
        assert_eq!(world.level, 0);
        assert_eq!(world.snake.head(), Coord::new(10, 10));
    }

    #[test]
    fn lifecycle_ready_to_playing() {
        let mut rng = make_rng();
        let world = WorldState::new(20, 20, &mut rng);
        let world = tick(world, Some(Command::Start), &mut rng);
        assert_eq!(world.lifecycle, Lifecycle::Playing);
    }

    #[test]
    fn lifecycle_playing_to_paused() {
        let mut rng = make_rng();
        let world = WorldState::new(20, 20, &mut rng);
        let world = tick(world, Some(Command::Start), &mut rng);
        let world = tick(world, Some(Command::Pause), &mut rng);
        assert_eq!(world.lifecycle, Lifecycle::Paused);
    }

    #[test]
    fn lifecycle_paused_to_playing() {
        let mut rng = make_rng();
        let world = WorldState::new(20, 20, &mut rng);
        let world = tick(world, Some(Command::Start), &mut rng);
        let world = tick(world, Some(Command::Pause), &mut rng);
        let world = tick(world, Some(Command::Resume), &mut rng);
        assert_eq!(world.lifecycle, Lifecycle::Playing);
    }

    #[test]
    fn snake_moves_right_on_tick() {
        let mut rng = make_rng();
        let mut world = WorldState::new(20, 20, &mut rng);
        world.lifecycle = Lifecycle::Playing;
        let world = tick(world, None, &mut rng);
        // 蛇从 (10,10) 向右移动到 (10,11)
        assert_eq!(world.snake.head(), Coord::new(10, 11));
        assert_eq!(world.snake.len(), 1);
    }

    #[test]
    fn snake_turns_and_moves() {
        let mut rng = make_rng();
        let mut world = WorldState::new(20, 20, &mut rng);
        world.lifecycle = Lifecycle::Playing;
        // 先移动一步，让蛇身有长度
        let world = tick(world, None, &mut rng);
        assert_eq!(world.snake.head(), Coord::new(10, 11));
        // 转向下
        let world = tick(world, Some(Command::Turn(Direction::Down)), &mut rng);
        assert_eq!(world.snake.head(), Coord::new(11, 11));
    }

    #[test]
    fn snake_dies_on_boundary() {
        let mut rng = make_rng();
        let mut world = WorldState::new(20, 20, &mut rng);
        world.lifecycle = Lifecycle::Playing;
        // 将蛇移到右边界：从 (10,10) 向右走 9 步到 (10,19)
        let mut world = world;
        for _ in 0..9 {
            world = tick(world, None, &mut rng);
        }
        assert_eq!(world.snake.head(), Coord::new(10, 19));
        // 下一步越界
        let world = tick(world, None, &mut rng);
        assert_eq!(world.lifecycle, Lifecycle::Over);
    }

    #[test]
    fn restart_creates_fresh_world() {
        let mut rng = make_rng();
        let mut world = WorldState::new(20, 20, &mut rng);
        world.lifecycle = Lifecycle::Over;
        world.score = 100;
        let new_world = restart(&world, &mut rng);
        assert_eq!(new_world.lifecycle, Lifecycle::Ready);
        assert_eq!(new_world.score, 0);
    }

    #[test]
    fn score_increases_on_eating() {
        let mut rng = make_rng();
        let mut world = WorldState::new(20, 20, &mut rng);
        world.lifecycle = Lifecycle::Playing;
        // 手动设置食物在蛇头前方一格
        world.food = Some(Coord::new(10, 11));
        let world = tick(world, None, &mut rng);
        assert_eq!(world.score, 1);
        assert_eq!(world.level, 0);
    }

    #[test]
    fn level_increases_at_threshold() {
        let mut rng = make_rng();
        let mut world = WorldState::new(20, 20, &mut rng);
        world.lifecycle = Lifecycle::Playing;
        world.score = 4;
        // 设置食物在蛇头前方
        world.food = Some(Coord::new(10, 11));
        let world = tick(world, None, &mut rng);
        assert_eq!(world.score, 5);
        assert_eq!(world.level, 1);
    }

    #[test]
    fn turn_rejected_when_opposite() {
        let mut rng = make_rng();
        let mut world = WorldState::new(20, 20, &mut rng);
        world.lifecycle = Lifecycle::Playing;
        // 蛇向右走，尝试向左转 → 被拒绝
        let world = tick(world, Some(Command::Turn(Direction::Left)), &mut rng);
        // 方向不变，仍然向右
        assert_eq!(world.snake.direction(), Direction::Right);
    }

    #[test]
    fn no_tick_when_not_playing() {
        let mut rng = make_rng();
        let world = WorldState::new(20, 20, &mut rng);
        let world = tick(world, None, &mut rng);
        // Ready 状态，蛇不应移动
        assert_eq!(world.snake.head(), Coord::new(10, 10));
    }
}
