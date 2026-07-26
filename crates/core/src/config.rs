//! .compassrc 配置数据类型
//! 对齐 Phase 0 冻结的 docs/config-specification.md

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::error::{CoreError, Result};

/// 项目级配置（.compassrc）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CompassRc {
    pub project: ProjectConfig,
    pub core: CoreConfig,
    pub rules: RulesConfig,
    pub check: CheckConfig,
    pub sync: SyncConfig,
    pub status: StatusConfig,
    pub backup: BackupConfig,

    #[serde(default)]
    pub hooks: HooksConfig,

    #[serde(default)]
    pub plugins: PluginsConfig,
}

/// 项目信息
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectConfig {
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
}

fn default_version() -> String {
    "0.1.0".to_string()
}

/// 核心引擎配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CoreConfig {
    pub language: String,
    pub protocol: String,
    #[serde(default = "default_mcp_framework")]
    pub mcp_framework: String,
}

fn default_mcp_framework() -> String {
    "rmcp".to_string()
}

/// 规则配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RulesConfig {
    pub zones: Vec<String>,
    #[serde(default = "default_private_zone")]
    pub private_zone: String,
    #[serde(default = "default_encoding")]
    pub encoding: String,
}

fn default_private_zone() -> String {
    "identity/personal-preferences.md".to_string()
}

fn default_encoding() -> String {
    "utf-8".to_string()
}

/// 冲突检测配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CheckConfig {
    #[serde(default = "default_check_strategy")]
    pub strategy: String,

    #[serde(default = "default_conflict_rules_file")]
    pub conflict_rules_file: String,

    #[serde(default = "default_true")]
    pub check_review_expiry: bool,
}

fn default_check_strategy() -> String {
    "dsl-static".to_string()
}

fn default_conflict_rules_file() -> String {
    "conflict-rules.yaml".to_string()
}

fn default_true() -> bool {
    true
}

/// Sync 配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyncConfig {
    #[serde(default = "default_mapping_strategy")]
    pub mapping_strategy: String,

    #[serde(default = "default_mappings_dir")]
    pub mappings_dir: String,

    #[serde(default = "default_supported_agents")]
    pub supported_agents: Vec<String>,

    #[serde(default = "default_true")]
    pub filter_private: bool,

    #[serde(default = "default_true")]
    pub append_metadata: bool,
}

fn default_mapping_strategy() -> String {
    "declarative".to_string()
}

fn default_mappings_dir() -> String {
    "../mappings".to_string()
}

fn default_supported_agents() -> Vec<String> {
    vec!["claude-code".into(), "cursor".into()]
}

/// Status 配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StatusConfig {
    #[serde(default = "default_token_strategy")]
    pub token_strategy: String,

    #[serde(default = "default_token_divisor")]
    pub token_divisor: f64,

    #[serde(default = "default_threshold_warn")]
    pub threshold_warn: f64,

    #[serde(default = "default_threshold_compact")]
    pub threshold_compact: f64,

    #[serde(default = "default_threshold_critical")]
    pub threshold_critical: f64,

    #[serde(default = "default_statusline_format")]
    pub statusline_format: String,

    #[serde(default)]
    pub statusline: StatuslineConfig,
}

fn default_token_strategy() -> String {
    "agent_statusline".to_string()
}

fn default_token_divisor() -> f64 {
    3.5
}

fn default_threshold_warn() -> f64 {
    0.8
}

fn default_threshold_compact() -> f64 {
    0.9
}

fn default_threshold_critical() -> f64 {
    0.95
}

fn default_statusline_format() -> String {
    "CB v{version} {bar} {percent}% {status} | {zones} | {last_backup}".to_string()
}

/// 触发模式：百分比或绝对 token 数
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum TriggerMode {
    #[default]
    Percentage,
    Absolute,
}

impl TriggerMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            TriggerMode::Percentage => "percentage",
            TriggerMode::Absolute => "absolute",
        }
    }

    pub fn from_str_unchecked(s: &str) -> Option<TriggerMode> {
        match s {
            "percentage" => Some(TriggerMode::Percentage),
            "absolute" => Some(TriggerMode::Absolute),
            _ => None,
        }
    }
}

impl std::fmt::Display for TriggerMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// statusLine 集成配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StatuslineConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default)]
    pub script_path: Option<String>,

    #[serde(default = "default_backup_threshold")]
    pub backup_threshold: f64,

    /// 备份阈值模式：percentage 或 absolute
    #[serde(default)]
    pub backup_trigger_mode: TriggerMode,

    /// absolute 模式下的备份阈值 token 数（0 = 禁用）
    #[serde(default)]
    pub backup_threshold_tokens: u64,

    /// 是否自动执行 compact（达阈值时触发）
    #[serde(default)]
    pub auto_compact: bool,

    /// compact 阈值模式：percentage 或 absolute
    #[serde(default)]
    pub compact_trigger_mode: TriggerMode,

    /// percentage 模式下的 compact 阈值
    #[serde(default = "default_compact_threshold")]
    pub compact_threshold: f64,

    /// absolute 模式下的 compact 阈值 token 数（0 = 禁用）
    #[serde(default)]
    pub compact_threshold_tokens: u64,
}

impl Default for StatuslineConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            script_path: None,
            backup_threshold: default_backup_threshold(),
            backup_trigger_mode: TriggerMode::Percentage,
            backup_threshold_tokens: 0,
            auto_compact: false,
            compact_trigger_mode: TriggerMode::Percentage,
            compact_threshold: default_compact_threshold(),
            compact_threshold_tokens: 0,
        }
    }
}

fn default_backup_threshold() -> f64 {
    0.90
}

fn default_compact_threshold() -> f64 {
    0.98
}

/// 校验 StatuslineConfig 的互斥规则
pub fn validate_statusline_config(config: &StatuslineConfig) -> Vec<String> {
    let mut errors = Vec::new();

    if config.backup_trigger_mode == TriggerMode::Absolute && config.backup_threshold_tokens == 0 {
        errors.push(
            "backup_trigger_mode = absolute 但 backup_threshold_tokens = 0（未设置绝对阈值）"
                .to_string(),
        );
    }

    if config.compact_trigger_mode == TriggerMode::Absolute && config.compact_threshold_tokens == 0
    {
        errors.push(
            "compact_trigger_mode = absolute 但 compact_threshold_tokens = 0（未设置绝对阈值）"
                .to_string(),
        );
    }

    if config.auto_compact
        && config.compact_trigger_mode == TriggerMode::Absolute
        && config.compact_threshold_tokens == 0
    {
        errors.push(
            "auto_compact = true 且 compact_trigger_mode = absolute 但 compact_threshold_tokens = 0".to_string()
        );
    }

    errors
}

/// Backup 配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BackupConfig {
    #[serde(default = "default_backup_dir")]
    pub backup_dir: String,

    #[serde(default = "default_snapshot_format")]
    pub snapshot_format: String,

    #[serde(default = "default_max_snapshots")]
    pub max_snapshots: u32,

    #[serde(default = "default_cleanup_days")]
    pub cleanup_after_days: u32,

    #[serde(default = "default_true")]
    pub auto_on_compact: bool,
}

fn default_backup_dir() -> String {
    "context/backup".to_string()
}

fn default_snapshot_format() -> String {
    "snap-{timestamp}.md".to_string()
}

fn default_max_snapshots() -> u32 {
    30
}

fn default_cleanup_days() -> u32 {
    30
}

/// Hooks 配置
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct HooksConfig {
    #[serde(default)]
    pub claude_code: Option<ClaudeCodeIntegration>,
}

/// Claude Code 集成配置（替代旧 ClaudeCodeHooks）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ClaudeCodeIntegration {
    #[serde(default = "default_true")]
    pub statusline_enabled: bool,

    #[serde(default = "default_true")]
    pub auto_backup_on_threshold: bool,
}

/// 插件配置
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PluginsConfig {
    #[serde(default = "default_plugins_dir")]
    pub plugins_dir: Option<String>,

    #[serde(default)]
    pub auto_discover: Option<bool>,

    #[serde(default)]
    pub enabled: Vec<String>,
}

fn default_plugins_dir() -> Option<String> {
    None // 由代码逻辑在运行时补充默认值
}

impl CompassRc {
    /// 从 TOML 字符串解析配置
    pub fn from_toml(toml_str: &str) -> Result<Self> {
        toml::from_str(toml_str).map_err(|e| CoreError::ConfigParseFailed {
            reason: e.to_string(),
        })
    }

    /// 序列化为 TOML 字符串
    pub fn to_toml(&self) -> Result<String> {
        toml::to_string_pretty(self).map_err(|e| CoreError::ConfigParseFailed {
            reason: e.to_string(),
        })
    }

    /// 从文件加载配置
    pub fn load_from_dir(project_dir: &std::path::Path) -> Result<Self> {
        let config_path = project_dir.join(".compassrc");
        if !config_path.exists() {
            return Err(CoreError::NotInitialized);
        }
        let content = std::fs::read_to_string(&config_path)?;
        Self::from_toml(&content)
    }

    /// 保存配置到文件
    pub fn save_to_dir(&self, project_dir: &std::path::Path) -> Result<()> {
        let config_path = project_dir.join(".compassrc");
        let content = self.to_toml()?;
        std::fs::write(config_path, content)?;
        Ok(())
    }

    /// 生成默认配置
    pub fn default_for_project(name: &str) -> Self {
        Self {
            project: ProjectConfig {
                name: name.to_string(),
                version: "0.1.0".to_string(),
                description: None,
            },
            core: CoreConfig {
                language: "rust".to_string(),
                protocol: "mcp".to_string(),
                mcp_framework: "rmcp".to_string(),
            },
            rules: RulesConfig {
                zones: crate::ZONES.iter().map(|s| s.to_string()).collect(),
                private_zone: default_private_zone(),
                encoding: default_encoding(),
            },
            check: CheckConfig {
                strategy: default_check_strategy(),
                conflict_rules_file: default_conflict_rules_file(),
                check_review_expiry: true,
            },
            sync: SyncConfig {
                mapping_strategy: default_mapping_strategy(),
                mappings_dir: default_mappings_dir(),
                supported_agents: default_supported_agents(),
                filter_private: true,
                append_metadata: true,
            },
            status: StatusConfig {
                token_strategy: default_token_strategy(),
                token_divisor: default_token_divisor(),
                threshold_warn: default_threshold_warn(),
                threshold_compact: default_threshold_compact(),
                threshold_critical: default_threshold_critical(),
                statusline_format: default_statusline_format(),
                statusline: StatuslineConfig::default(),
            },
            backup: BackupConfig {
                backup_dir: default_backup_dir(),
                snapshot_format: default_snapshot_format(),
                max_snapshots: default_max_snapshots(),
                cleanup_after_days: default_cleanup_days(),
                auto_on_compact: true,
            },
            hooks: HooksConfig::default(),
            plugins: PluginsConfig::default(),
        }
    }

    /// 获取项目根目录下的 CompassBase 目录
    pub fn compassbase_dir(project_dir: &std::path::Path) -> PathBuf {
        project_dir.join("CompassBase")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_roundtrip() {
        let config = CompassRc::default_for_project("test-project");
        let toml_str = config.to_toml().unwrap();
        let parsed = CompassRc::from_toml(&toml_str).unwrap();
        assert_eq!(config, parsed);
    }

    #[test]
    fn test_config_loads_zones() {
        let config = CompassRc::default_for_project("test");
        assert_eq!(
            config.rules.zones,
            vec!["identity", "workflow", "constraints", "context", "domains"]
        );
    }

    #[test]
    fn test_threshold_ordering() {
        let config = CompassRc::default_for_project("test");
        assert!(config.status.threshold_warn < config.status.threshold_compact);
        assert!(config.status.threshold_compact < config.status.threshold_critical);
    }

    #[test]
    fn test_statusline_config_defaults() {
        let config = StatuslineConfig::default();
        assert!(config.enabled);
        assert_eq!(config.backup_threshold, 0.90);
        assert_eq!(config.backup_trigger_mode, TriggerMode::Percentage);
        assert_eq!(config.backup_threshold_tokens, 0);
        assert!(!config.auto_compact);
        assert_eq!(config.compact_trigger_mode, TriggerMode::Percentage);
        assert_eq!(config.compact_threshold, 0.98);
        assert_eq!(config.compact_threshold_tokens, 0);
    }

    #[test]
    fn test_trigger_mode_serde() {
        let mode = TriggerMode::Absolute;
        let json = serde_json::to_string(&mode).unwrap();
        assert_eq!(json, "\"absolute\"");
        let parsed: TriggerMode = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, TriggerMode::Absolute);
    }

    #[test]
    fn test_trigger_mode_toml_roundtrip() {
        let config = CompassRc::default_for_project("test");
        let toml_str = config.to_toml().unwrap();
        // 确认新字段在 TOML 输出中出现
        assert!(toml_str.contains("backup_trigger_mode"));
        assert!(toml_str.contains("auto_compact"));
        assert!(toml_str.contains("compact_threshold"));
    }

    #[test]
    fn test_validate_statusline_config_ok() {
        let config = StatuslineConfig::default();
        let errors = validate_statusline_config(&config);
        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_statusline_config_absolute_without_tokens() {
        let config = StatuslineConfig {
            backup_trigger_mode: TriggerMode::Absolute,
            backup_threshold_tokens: 0,
            ..StatuslineConfig::default()
        };
        let errors = validate_statusline_config(&config);
        assert!(!errors.is_empty());
        assert!(errors[0].contains("backup_threshold_tokens"));
    }

    #[test]
    fn test_validate_statusline_config_compact_absolute_without_tokens() {
        let config = StatuslineConfig {
            compact_trigger_mode: TriggerMode::Absolute,
            compact_threshold_tokens: 0,
            ..StatuslineConfig::default()
        };
        let errors = validate_statusline_config(&config);
        assert!(!errors.is_empty());
        assert!(errors
            .iter()
            .any(|e| e.contains("compact_threshold_tokens")));
    }

    #[test]
    fn test_validate_statusline_config_auto_compact_without_tokens() {
        let config = StatuslineConfig {
            auto_compact: true,
            compact_trigger_mode: TriggerMode::Absolute,
            compact_threshold_tokens: 0,
            ..StatuslineConfig::default()
        };
        let errors = validate_statusline_config(&config);
        assert!(errors.len() >= 2); // compact_trigger_mode error + auto_compact error
    }

    #[test]
    fn test_validate_statusline_config_absolute_with_tokens() {
        let config = StatuslineConfig {
            backup_trigger_mode: TriggerMode::Absolute,
            backup_threshold_tokens: 200000,
            compact_trigger_mode: TriggerMode::Absolute,
            compact_threshold_tokens: 240000,
            ..StatuslineConfig::default()
        };
        let errors = validate_statusline_config(&config);
        assert!(errors.is_empty());
    }
}
