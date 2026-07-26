//! CompassBase Core Engine
//!
//! 核心数据类型、规则解析、冲突检测、状态计算、备份生成

pub mod audit;
pub mod backup;
pub mod check;
pub mod config;
pub mod error;
pub mod frontmatter;
pub mod init;
pub mod policy;
pub mod query;
pub mod status;
pub mod sync;

pub use error::CoreError;

/// CompassBase 输出格式版本
pub const OUTPUT_VERSION: &str = "1.0";

/// 五分区名称
pub const ZONES: [&str; 5] = ["identity", "workflow", "constraints", "context", "domains"];

/// 支持的 Agent ID 列表
pub const AGENT_IDS: [&str; 6] = [
    "claude-code",
    "cursor",
    "copilot",
    "cline",
    "windsurf",
    "opencode",
];
