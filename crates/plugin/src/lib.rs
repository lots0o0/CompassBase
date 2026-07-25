//! CompassBase Plugin System — Phase 3
//!
//! 插件生态核心：清单解析、生命周期管理、进程 IPC、发现与注册
//! 对齐架构文档 §9.4 和 plugin-boundary.md v1 冻结规范

pub mod discovery;
pub mod error;
pub mod lifecycle;
pub mod manifest;
pub mod manager;
pub mod process;
pub mod protocol;
pub mod query;
pub mod state;

pub use error::PluginError;
pub use manifest::PluginManifest;
pub use manager::{PluginInfo, PluginManager};
pub use protocol::HealthStatus;
pub use state::PluginState;
