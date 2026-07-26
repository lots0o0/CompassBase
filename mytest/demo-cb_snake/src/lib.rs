pub mod event;
pub mod input;
pub mod logic;
pub mod render;

// Re-export 核心类型和函数（供 bin crate 使用）
pub use logic::{
    level_from_score, restart, tick, tick_interval_ms, Command, Coord, Direction, Lifecycle,
    WorldState, DEFAULT_HEIGHT, DEFAULT_WIDTH,
};
