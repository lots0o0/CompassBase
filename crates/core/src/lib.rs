//! CompassBase Core Engine
//!
//! 核心数据类型、规则解析、冲突检测、状态计算、备份生成

pub mod config;
pub mod error;
pub mod frontmatter;
pub mod check;
pub mod status;
pub mod backup;
pub mod init;
pub mod sync;
pub mod query;
pub mod audit;
pub mod policy;

pub use error::CoreError;

/// CompassBase 输出格式版本
pub const OUTPUT_VERSION: &str = "1.0";

/// 五分区名称
pub const ZONES: [&str; 5] = [
    "identity",
    "workflow",
    "constraints",
    "context",
    "domains",
];

/// 支持的 Agent ID 列表
pub const AGENT_IDS: [&str; 6] = [
    "claude-code",
    "cursor",
    "copilot",
    "cline",
    "windsurf",
    "opencode",
];
