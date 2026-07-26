/// 等级系统常量
const FOOD_PER_LEVEL: u32 = 5;
const INITIAL_TICK_MS: u32 = 150;
const MIN_TICK_MS: u32 = 50;
const TICK_DECREMENT_MS: u32 = 10;

/// 根据得分计算等级
/// 公式：score / FOOD_PER_LEVEL（整数除法）
pub fn level_from_score(score: u32) -> u32 {
    score / FOOD_PER_LEVEL
}

/// 根据等级计算 Tick 间隔（毫秒）
/// 公式：max(MIN_TICK_MS, INITIAL_TICK_MS - level * TICK_DECREMENT_MS)
pub fn tick_interval_ms(level: u32) -> u32 {
    INITIAL_TICK_MS
        .saturating_sub(level.saturating_mul(TICK_DECREMENT_MS))
        .max(MIN_TICK_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_from_score_zero() {
        assert_eq!(level_from_score(0), 0);
    }

    #[test]
    fn level_from_score_below_threshold() {
        assert_eq!(level_from_score(4), 0);
    }

    #[test]
    fn level_from_score_at_threshold() {
        assert_eq!(level_from_score(5), 1);
    }

    #[test]
    fn level_from_score_high() {
        assert_eq!(level_from_score(50), 10);
    }

    #[test]
    fn tick_interval_initial() {
        assert_eq!(tick_interval_ms(0), 150);
    }

    #[test]
    fn tick_interval_decreases() {
        assert_eq!(tick_interval_ms(1), 140);
        assert_eq!(tick_interval_ms(5), 100);
        assert_eq!(tick_interval_ms(10), 50);
    }

    #[test]
    fn tick_interval_minimum() {
        // 等级超过 10 后，Tick 间隔不低于 MIN_TICK_MS
        assert_eq!(tick_interval_ms(11), 50);
        assert_eq!(tick_interval_ms(100), 50);
    }
}
