use macroquad::prelude::*;

use crate::logic::types::{Command, Direction};

/// 从键盘输入映射为 Command
pub fn capture_input() -> Option<Command> {
    if is_key_pressed(KeyCode::Up) {
        return Some(Command::Turn(Direction::Up));
    }
    if is_key_pressed(KeyCode::Down) {
        return Some(Command::Turn(Direction::Down));
    }
    if is_key_pressed(KeyCode::Left) {
        return Some(Command::Turn(Direction::Left));
    }
    if is_key_pressed(KeyCode::Right) {
        return Some(Command::Turn(Direction::Right));
    }
    if is_key_pressed(KeyCode::Space) {
        return Some(Command::Start);
    }
    if is_key_pressed(KeyCode::P) {
        return Some(Command::Pause);
    }
    if is_key_pressed(KeyCode::R) {
        return Some(Command::Restart);
    }
    None
}

/// 捕获输入，考虑当前生命阶段进行指令修正
pub fn capture_input_for_lifecycle(lifecycle: crate::logic::types::Lifecycle) -> Option<Command> {
    use crate::logic::types::Lifecycle;

    // 优先检查通用按键
    if is_key_pressed(KeyCode::Up) {
        return Some(Command::Turn(Direction::Up));
    }
    if is_key_pressed(KeyCode::Down) {
        return Some(Command::Turn(Direction::Down));
    }
    if is_key_pressed(KeyCode::Left) {
        return Some(Command::Turn(Direction::Left));
    }
    if is_key_pressed(KeyCode::Right) {
        return Some(Command::Turn(Direction::Right));
    }

    match lifecycle {
        Lifecycle::Ready => {
            if is_key_pressed(KeyCode::Space) {
                return Some(Command::Start);
            }
        }
        Lifecycle::Playing => {
            if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Space) {
                return Some(Command::Pause);
            }
        }
        Lifecycle::Paused => {
            if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Space) {
                return Some(Command::Resume);
            }
        }
        Lifecycle::Over => {
            if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Space) {
                return Some(Command::Restart);
            }
        }
    }

    None
}

/// 固定时间步长累加器
pub struct TickAccumulator {
    /// 累计时间（秒）
    accumulator: f64,
    /// Tick 间隔（秒）
    tick_interval: f64,
}

impl TickAccumulator {
    /// 创建新累加器
    pub fn new(tick_interval_ms: u32) -> Self {
        Self {
            accumulator: 0.0,
            tick_interval: tick_interval_ms as f64 / 1000.0,
        }
    }

    /// 更新累加器，返回是否该执行 Tick
    /// 同时从累加器中减去一个 tick_interval
    pub fn update(&mut self, delta_time: f64) -> bool {
        self.accumulator += delta_time;
        if self.accumulator >= self.tick_interval {
            self.accumulator -= self.tick_interval;
            // 防止累加器过大（切后台后 delta_time 突增）
            // 最多保留 2 个 tick 的时间，丢弃多余
            let max_accumulator = self.tick_interval * 2.0;
            if self.accumulator > max_accumulator {
                self.accumulator = max_accumulator;
            }
            true
        } else {
            false
        }
    }

    /// 更新 Tick 间隔（等级变化时调用）
    pub fn set_interval(&mut self, tick_interval_ms: u32) {
        self.tick_interval = tick_interval_ms as f64 / 1000.0;
    }

    /// 获取当前累加器值
    pub fn accumulator(&self) -> f64 {
        self.accumulator
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulator_initial_state() {
        let acc = TickAccumulator::new(150);
        assert_eq!(acc.tick_interval, 0.15);
        assert_eq!(acc.accumulator, 0.0);
    }

    #[test]
    fn accumulator_no_tick_before_interval() {
        let mut acc = TickAccumulator::new(150);
        assert!(!acc.update(0.05)); // 50ms < 150ms
        assert!(!acc.update(0.05)); // 100ms < 150ms
    }

    #[test]
    fn accumulator_ticks_at_interval() {
        let mut acc = TickAccumulator::new(150);
        assert!(!acc.update(0.10)); // 100ms
        assert!(acc.update(0.10)); // 200ms >= 150ms → tick, remaining 50ms
    }

    #[test]
    fn accumulator_multiple_ticks() {
        let mut acc = TickAccumulator::new(100);
        // 300ms → tick, remaining 200ms → clamped to 200ms
        assert!(acc.update(0.30));
        // 累加器 = 200ms - 100ms = 100ms → tick
        assert!(acc.update(0.0));
        // 累加器 = 100ms - 100ms = 0ms → no tick
        assert!(!acc.update(0.0));
        // 新增 delta，再次触发
        assert!(acc.update(0.10)); // 100ms >= 100ms → tick
    }

    #[test]
    fn accumulator_set_interval() {
        let mut acc = TickAccumulator::new(150);
        acc.set_interval(50);
        assert_eq!(acc.tick_interval, 0.05);
    }

    #[test]
    fn accumulator_clamps_after_background_switch() {
        let mut acc = TickAccumulator::new(150);
        // 模拟切后台 5 秒后回来
        assert!(acc.update(5.0));
        // 累加器应被钳制到 2 * tick_interval
        assert!(acc.accumulator <= 0.30);
    }
}
