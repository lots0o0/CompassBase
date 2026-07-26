pub mod collision;
pub mod food;
pub mod scoring;
pub mod snake;
pub mod types;
pub mod world;

// Re-export 核心类型和函数
pub use scoring::{level_from_score, tick_interval_ms};
pub use types::{Command, Coord, Direction, Lifecycle};
pub use world::{restart, tick, WorldState, DEFAULT_HEIGHT, DEFAULT_WIDTH};
