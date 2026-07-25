//! MCP 工具参数与返回类型定义
//! 对齐专家回答 Q2：6 个工具（去掉 init）

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// ── 工具参数类型 ──

/// compassbase_check 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct CheckParams {
    /// Project root directory path
    pub project_dir: Option<String>,
    /// Optional zone filter
    pub zone: Option<String>,
}

/// compassbase_status 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct StatusParams {
    /// Project root directory path
    pub project_dir: Option<String>,
}

/// compassbase_backup 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct BackupParams {
    /// Project root directory path
    pub project_dir: Option<String>,
    /// Action: "create" to create a snapshot, "list" to list snapshots
    #[serde(default = "default_backup_action")]
    pub action: Option<String>,
    /// Skip threshold check when creating
    pub force: Option<bool>,
}

fn default_backup_action() -> Option<String> {
    Some("create".to_string())
}

/// compassbase_sync 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct SyncParams {
    /// Project root directory path
    pub project_dir: Option<String>,
    /// Target agent (e.g. "claude-code", "cursor")
    pub agent: String,
    /// Preview mode without writing files
    pub dry_run: Option<bool>,
}

/// compassbase_list_rules 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct ListRulesParams {
    /// Project root directory path
    pub project_dir: Option<String>,
    /// Optional zone filter
    pub zone: Option<String>,
}

/// compassbase_get_rule 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct GetRuleParams {
    /// Project root directory path
    pub project_dir: Option<String>,
    /// Rule ID to look up
    pub rule_id: String,
}

/// compassbase_plugin_list 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct PluginListParams {
    /// Project root directory path
    pub project_dir: Option<String>,
}

/// compassbase_plugin_call 参数
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct PluginCallParams {
    /// Project root directory path
    pub project_dir: Option<String>,
    /// Plugin name
    pub plugin_name: String,
    /// Tool name to call
    pub tool_name: String,
    /// Tool parameters
    pub params: Option<serde_json::Value>,
}

/// compassbase_audit 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct AuditParams {
    /// Project root directory path
    pub project_dir: Option<String>,
    /// Maximum number of entries to return (default 20)
    pub limit: Option<usize>,
    /// Filter by event type
    pub event_type: Option<String>,
    /// Filter by start date (ISO 8601 date, e.g. "2026-07-01")
    pub since: Option<String>,
}

/// compassbase_statusline_ingest 参数
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct StatuslineIngestParams {
    /// Project root directory path
    pub project_dir: Option<String>,
    /// Session ID from statusLine
    pub session_id: String,
}

/// compassbase_check_compact 参数
#[derive(Debug, Clone, Deserialize, JsonSchema, Default)]
pub struct CheckCompactParams {
    /// Project root directory path
    pub project_dir: Option<String>,
}

// ── 工具返回类型（MCP 层包装） ──

/// compassbase_backup list 模式的返回类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct BackupListOutput {
    pub version: String,
    pub snapshots: Vec<String>,
}

/// compassbase_backup 工具统一返回类型
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BackupOutput {
    /// Operation action: "create" or "list"
    pub action: String,
    /// Result payload (create output or list output)
    pub result: serde_json::Value,
}

/// compassbase_plugin_call 工具返回类型
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginCallOutput {
    /// Whether the tool call succeeded
    pub success: bool,
    /// Tool call result value
    pub result: serde_json::Value,
}

/// compassbase_statusline_ingest 工具返回类型
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StatuslineIngestOutput {
    /// Processing status: "ingested" or "no_cache"
    pub status: String,
    /// Session identifier
    pub session_id: String,
    /// Context window usage percentage
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_percentage: Option<f64>,
    /// Total input tokens consumed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_input_tokens: Option<u64>,
    /// Whether a backup was triggered
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_triggered: Option<bool>,
    /// Whether a compact was triggered
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact_triggered: Option<bool>,
}

/// compassbase_check_compact 工具返回类型
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CheckCompactOutput {
    /// Whether context compaction is recommended
    pub compact_recommended: bool,
    /// Token threshold for compact trigger
    pub compact_threshold: u64,
    /// Current token usage
    pub current_usage: Option<u64>,
    /// Trigger mode: "percentage" or "absolute"
    pub trigger_mode: String,
    /// Whether auto_compact is enabled
    pub auto_compact: bool,
}

/// compassbase_list_rules 工具返回类型
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ListRulesOutput {
    /// List of rule summaries
    pub rules: Vec<compassbase_core::query::RuleSummary>,
}

/// compassbase_plugin_list 工具返回类型
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginListOutput {
    /// List of plugins and their states
    pub plugins: Vec<compassbase_plugin::PluginInfo>,
}

/// compassbase_audit 工具返回类型
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AuditOutput {
    /// List of audit log entries
    pub entries: Vec<compassbase_core::audit::AuditEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_params_default() {
        let params = CheckParams::default();
        assert!(params.project_dir.is_none());
        assert!(params.zone.is_none());
    }

    #[test]
    fn test_check_params_deserialize() {
        let json = r#"{"project_dir": "/tmp/project", "zone": "constraints"}"#;
        let params: CheckParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.project_dir.as_deref(), Some("/tmp/project"));
        assert_eq!(params.zone.as_deref(), Some("constraints"));
    }

    #[test]
    fn test_sync_params_required_agent() {
        // agent 是必填字段，缺少时应反序列化失败
        let json = r#"{"project_dir": "/tmp"}"#;
        let result = serde_json::from_str::<SyncParams>(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_sync_params_deserialize() {
        let json = r#"{"agent": "claude-code", "dry_run": true}"#;
        let params: SyncParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.agent, "claude-code");
        assert_eq!(params.dry_run, Some(true));
    }

    #[test]
    fn test_get_rule_params_deserialize() {
        let json = r#"{"rule_id": "tech-stack"}"#;
        let params: GetRuleParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.rule_id, "tech-stack");
    }

    #[test]
    fn test_get_rule_params_missing_id() {
        let json = r#"{}"#;
        let result = serde_json::from_str::<GetRuleParams>(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_backup_params_default_action() {
        // Default trait 不走 serde default，所以 action 为 None
        let params = BackupParams::default();
        assert!(params.action.is_none());
        assert!(params.force.is_none());

        // 反序列化空 JSON 时，serde default 生效
        let json = r#"{}"#;
        let params: BackupParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.action.as_deref(), Some("create"));
    }

    #[test]
    fn test_backup_list_output_serialize() {
        let output = BackupListOutput {
            version: "1.0".to_string(),
            snapshots: vec!["snap-001".to_string(), "snap-002".to_string()],
        };
        let json = serde_json::to_string(&output).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["version"], "1.0");
        assert_eq!(parsed["snapshots"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_list_rules_params_deserialize() {
        let json = r#"{"zone": "identity"}"#;
        let params: ListRulesParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.zone.as_deref(), Some("identity"));
        assert!(params.project_dir.is_none());
    }

    #[test]
    fn test_plugin_list_params_default() {
        let params = PluginListParams::default();
        assert!(params.project_dir.is_none());
    }

    #[test]
    fn test_plugin_call_params_required_fields() {
        let json = r#"{}"#;
        let result = serde_json::from_str::<PluginCallParams>(json);
        assert!(result.is_err()); // plugin_name and tool_name are required
    }

    #[test]
    fn test_plugin_call_params_deserialize() {
        let json = r#"{"plugin_name": "code-graph", "tool_name": "graph_query", "params": {"symbol": "main"}}"#;
        let params: PluginCallParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.plugin_name, "code-graph");
        assert_eq!(params.tool_name, "graph_query");
        assert!(params.params.is_some());
    }
}
