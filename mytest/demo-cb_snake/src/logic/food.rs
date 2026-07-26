use rand::Rng;

use super::snake::Snake;
use super::types::Coord;

/// 生成食物坐标（排除蛇身占用）
///
/// 容灾机制：
/// - 空闲格子 ≥ 10%：拒绝采样法（随机生成，命中蛇身则重试）
/// - 空闲格子 < 10%：构建空闲坐标池并随机采样（O(1) 保证）
/// - 蛇身占满全屏 → 返回 None
pub fn generate_food(snake: &Snake, width: u16, height: u16, rng: &mut impl Rng) -> Option<Coord> {
    let total_cells = (width as u32) * (height as u32);
    let snake_len = snake.len() as u32;
    let free_cells = total_cells.saturating_sub(snake_len);

    // 蛇身占满 → 无法生成食物
    if free_cells == 0 {
        return None;
    }

    // 判断是否使用坐标池模式（空闲 < 10%）
    let use_pool = (free_cells * 10) < total_cells;

    if use_pool {
        generate_food_from_pool(snake, width, height, rng)
    } else {
        generate_food_rejection(snake, width, height, rng, free_cells)
    }
}

/// 拒绝采样法：随机生成坐标，若与蛇身重叠则重试
fn generate_food_rejection(
    snake: &Snake,
    width: u16,
    height: u16,
    rng: &mut impl Rng,
    free_cells: u32,
) -> Option<Coord> {
    // 最大重试次数：空闲格子数 × 3（保证高概率成功）
    let max_attempts = free_cells.saturating_mul(3) as usize;

    for _ in 0..max_attempts {
        let row = rng.gen_range(0..height);
        let col = rng.gen_range(0..width);
        let coord = Coord::new(row, col);
        if !snake.occupies(coord) {
            return Some(coord);
        }
    }

    // 拒绝采样失败（极低概率），回退到坐标池
    generate_food_from_pool(snake, width, height, rng)
}

/// 坐标池法：收集所有空闲格子，随机采样
fn generate_food_from_pool(
    snake: &Snake,
    width: u16,
    height: u16,
    rng: &mut impl Rng,
) -> Option<Coord> {
    let mut free: Vec<Coord> = Vec::new();
    for row in 0..height {
        for col in 0..width {
            let coord = Coord::new(row, col);
            if !snake.occupies(coord) {
                free.push(coord);
            }
        }
    }

    if free.is_empty() {
        None
    } else {
        let idx = rng.gen_range(0..free.len());
        Some(free[idx])
    }
}

#[cfg(test)]
mod tests {
    use super::super::types::Direction;
    use super::*;
    use rand::rngs::mock::StepRng;

    /// 辅助：创建确定性 RNG（始终返回中间值）
    fn make_rng() -> StepRng {
        // StepRng: 每次调用 gen 递增 step
        StepRng::new(0, 1)
    }

    #[test]
    fn food_not_on_snake() {
        let snake = Snake::new(Coord::new(10, 10), Direction::Right);
        let mut rng = make_rng();
        // 多次生成，验证食物不在蛇身上
        for _ in 0..100 {
            if let Some(food) = generate_food(&snake, 20, 20, &mut rng) {
                assert!(!snake.occupies(food), "食物不应出现在蛇身上");
            }
        }
    }

    #[test]
    fn food_returns_none_when_full() {
        // 1×1 网格，蛇头在 (0,0) → 占满 → 无食物
        let snake = Snake::new(Coord::new(0, 0), Direction::Right);
        let mut rng = make_rng();
        assert_eq!(generate_food(&snake, 1, 1, &mut rng), None);
    }

    #[test]
    fn food_single_free_cell() {
        // 1×2 网格，蛇头在 (0,0)，唯一空闲格 (0,1)
        let snake = Snake::new(Coord::new(0, 0), Direction::Right);
        let mut rng = make_rng();
        let food = generate_food(&snake, 2, 1, &mut rng);
        assert_eq!(food, Some(Coord::new(0, 1)));
    }

    #[test]
    fn food_uses_pool_when_low_free() {
        // 直接测试 pool 函数路径
        let snake = Snake::new(Coord::new(0, 0), Direction::Right);
        let mut rng = make_rng();
        let food = generate_food_from_pool(&snake, 2, 1, &mut rng);
        assert_eq!(food, Some(Coord::new(0, 1)));
    }

    #[test]
    fn food_generation_always_valid() {
        // 大量随机测试：食物始终不在蛇身上
        let snake = Snake::new(Coord::new(10, 10), Direction::Right);
        let mut rng = rand::thread_rng();
        for _ in 0..1000 {
            if let Some(food) = generate_food(&snake, 20, 20, &mut rng) {
                assert!(!snake.occupies(food));
                assert!(food.row < 20);
                assert!(food.col < 20);
            }
        }
    }
}
