//! 核心错误类型

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("规则文件解析失败: {path} — {reason}")]
    ParseFailed { path: String, reason: String },

    #[error("规则 ID 冲突: {id} 在 {path1} 和 {path2} 中重复")]
    DuplicateRuleId {
        id: String,
        path1: String,
        path2: String,
    },

    #[error("依赖断裂: 规则 {from_rule} 引用了不存在的规则 {missing_rule}")]
    BrokenDependency {
        from_rule: String,
        missing_rule: String,
    },

    #[error("循环依赖: {cycle}")]
    CircularDependency { cycle: String },

    #[error("Zone 不匹配: 文件 {path} 位于 {directory} 目录但 frontmatter zone 为 {zone}")]
    ZoneMismatch {
        path: String,
        directory: String,
        zone: String,
    },

    #[error("配置文件未找到: {path}")]
    ConfigNotFound { path: String },

    #[error("配置解析失败: {reason}")]
    ConfigParseFailed { reason: String },

    #[error("项目未初始化: 未找到 .compassrc 文件")]
    NotInitialized,

    #[error("文件 I/O 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML 解析错误: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("TOML 解析错误: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("JSON 序列化错误: {0}")]
    Json(#[from] serde_json::Error),

    #[error("StatusLine cache parse error: {reason}")]
    StatuslineCacheParseFailed { reason: String },
}

pub type Result<T> = std::result::Result<T, CoreError>;
