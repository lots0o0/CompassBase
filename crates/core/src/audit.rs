//! 审计日志模块（Phase 4A）
//! 记录 CompassBase 操作历史，支持审计查询
//! 存储格式：JSONL（一行一条 JSON），写入 CompassBase/context/audit.jsonl
//! 对齐 schemas/audit-entry-v1.json

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Write};
use std::path::Path;

use crate::error::Result;

/// 审计条目
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct AuditEntry {
    /// ISO 8601 时间戳
    pub timestamp: String,
    /// 事件类型
    pub event_type: AuditEventType,
    /// 执行者（"system" | "user" | plugin_name）
    pub actor: String,
    /// 项目名称
    pub project_name: String,
    /// 事件详情（结构化 JSON）
    pub details: serde_json::Value,
}

/// 审计事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventType {
    /// 规则冲突检测
    CheckRun,
    /// 创建备份快照
    BackupCreated,
    /// 同步规则到 Agent
    SyncExecuted,
    /// 启用插件
    PluginEnabled,
    /// 禁用插件
    PluginDisabled,
    /// 规则文件修改
    RuleModified,
    /// 策略包应用
    PolicyApplied,
    /// 项目初始化
    ProjectInitialized,
    /// statusLine 数据已接收
    StatuslineIngested,
    /// statusLine 触发的 pre-compact 备份
    PreCompactTriggered,
    /// compact 已触发
    CompactTriggered,
}

impl AuditEventType {
    /// 所有事件类型
    pub fn all() -> &'static [AuditEventType] {
        &[
            AuditEventType::CheckRun,
            AuditEventType::BackupCreated,
            AuditEventType::SyncExecuted,
            AuditEventType::PluginEnabled,
            AuditEventType::PluginDisabled,
            AuditEventType::RuleModified,
            AuditEventType::PolicyApplied,
            AuditEventType::ProjectInitialized,
            AuditEventType::StatuslineIngested,
            AuditEventType::PreCompactTriggered,
            AuditEventType::CompactTriggered,
        ]
    }

    /// 从字符串解析事件类型
    pub fn from_str_unchecked(s: &str) -> Option<AuditEventType> {
        match s {
            "check_run" => Some(AuditEventType::CheckRun),
            "backup_created" => Some(AuditEventType::BackupCreated),
            "sync_executed" => Some(AuditEventType::SyncExecuted),
            "plugin_enabled" => Some(AuditEventType::PluginEnabled),
            "plugin_disabled" => Some(AuditEventType::PluginDisabled),
            "rule_modified" => Some(AuditEventType::RuleModified),
            "policy_applied" => Some(AuditEventType::PolicyApplied),
            "project_initialized" => Some(AuditEventType::ProjectInitialized),
            "statusline_ingested" => Some(AuditEventType::StatuslineIngested),
            "pre_compact_triggered" => Some(AuditEventType::PreCompactTriggered),
            "compact_triggered" => Some(AuditEventType::CompactTriggered),
            _ => None,
        }
    }

    /// 转为字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            AuditEventType::CheckRun => "check_run",
            AuditEventType::BackupCreated => "backup_created",
            AuditEventType::SyncExecuted => "sync_executed",
            AuditEventType::PluginEnabled => "plugin_enabled",
            AuditEventType::PluginDisabled => "plugin_disabled",
            AuditEventType::RuleModified => "rule_modified",
            AuditEventType::PolicyApplied => "policy_applied",
            AuditEventType::ProjectInitialized => "project_initialized",
            AuditEventType::StatuslineIngested => "statusline_ingested",
            AuditEventType::PreCompactTriggered => "pre_compact_triggered",
            AuditEventType::CompactTriggered => "compact_triggered",
        }
    }
}

impl std::fmt::Display for AuditEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// 审计查询过滤器
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct AuditFilters {
    /// 过滤事件类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<AuditEventType>,
    /// 起始日期（ISO 8601 date，如 "2026-07-01"）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// 限制返回条数（默认 20）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

/// 审计日志默认最大条目数
pub const DEFAULT_AUDIT_LIMIT: usize = 20;

/// 审计日志文件最大条目数（超过时自动截断旧记录）
pub const MAX_AUDIT_ENTRIES: usize = 1000;

/// 获取审计日志文件路径
fn audit_file_path(project_dir: &Path) -> std::path::PathBuf {
    project_dir
        .join("CompassBase")
        .join("context")
        .join("audit.jsonl")
}

/// 记录审计条目
///
/// 将一条审计记录追加到 `CompassBase/context/audit.jsonl` 文件。
/// 如果文件不存在则创建。超过 MAX_AUDIT_ENTRIES 时自动截断旧记录。
pub fn record_audit(project_dir: &Path, entry: AuditEntry) -> Result<()> {
    let audit_path = audit_file_path(project_dir);

    // 确保目录存在
    if let Some(parent) = audit_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // 追加写入
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&audit_path)?;

    let json_line = serde_json::to_string(&entry)?;
    writeln!(file, "{}", json_line)?;

    // 检查是否需要截断
    drop(file);
    truncate_audit_if_needed(&audit_path)?;

    Ok(())
}

/// 查询审计记录
///
/// 从 `CompassBase/context/audit.jsonl` 读取并过滤审计条目。
/// 结果按时间倒序排列（最新的在前）。
pub fn query_audit(project_dir: &Path, filters: &AuditFilters) -> Result<Vec<AuditEntry>> {
    let audit_path = audit_file_path(project_dir);

    if !audit_path.exists() {
        return Ok(Vec::new());
    }

    let file = std::fs::File::open(&audit_path)?;
    let reader = std::io::BufReader::new(file);

    let limit = filters.limit.unwrap_or(DEFAULT_AUDIT_LIMIT);

    let mut entries: Vec<AuditEntry> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        match serde_json::from_str::<AuditEntry>(line) {
            Ok(entry) => {
                // 应用过滤器
                if let Some(ref event_type) = filters.event_type {
                    if entry.event_type != *event_type {
                        continue;
                    }
                }

                if let Some(ref since) = filters.since {
                    // 简单的前缀匹配：timestamp 格式为 "2026-07-21T10:00:00+00:00"
                    // since 格式为 "2026-07-01"，比较前 10 个字符
                    if entry.timestamp.len() >= 10
                        && since.len() == 10
                        && &entry.timestamp[..10] < since.as_str()
                    {
                        continue;
                    }
                }

                entries.push(entry);
            }
            Err(e) => {
                // 跳过无法解析的行（不中断查询）
                tracing::warn!("Skipping malformed audit entry: {}", e);
            }
        }
    }

    // 按时间倒序（最新的在前）
    entries.reverse();

    // 限制返回条数
    entries.truncate(limit);

    Ok(entries)
}

/// 创建审计条目的便捷函数
pub fn create_entry(
    event_type: AuditEventType,
    actor: &str,
    project_name: &str,
    details: serde_json::Value,
) -> AuditEntry {
    AuditEntry {
        timestamp: Utc::now().to_rfc3339(),
        event_type,
        actor: actor.to_string(),
        project_name: project_name.to_string(),
        details,
    }
}

/// 如果审计日志超过 MAX_AUDIT_ENTRIES 条，截断旧记录
fn truncate_audit_if_needed(audit_path: &Path) -> Result<()> {
    let metadata = std::fs::metadata(audit_path)?;
    let file_size = metadata.len();

    // 如果文件很小，跳过检查
    if file_size < 100_000 {
        // < 100KB，不太可能超过 1000 条
        return Ok(());
    }

    // 读取所有行
    let content = std::fs::read_to_string(audit_path)?;
    let lines: Vec<&str> = content.lines().filter(|l| !l.trim().is_empty()).collect();

    if lines.len() <= MAX_AUDIT_ENTRIES {
        return Ok(());
    }

    // 保留最新的 MAX_AUDIT_ENTRIES 条
    let keep_from = lines.len() - MAX_AUDIT_ENTRIES;
    let new_content: String = lines[keep_from..].join("\n");

    std::fs::write(audit_path, new_content)?;
    tracing::info!(
        "Audit log truncated: {} → {} entries",
        lines.len(),
        MAX_AUDIT_ENTRIES
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_audit_entry_serialization() {
        let entry = AuditEntry {
            timestamp: "2026-07-21T10:00:00+00:00".to_string(),
            event_type: AuditEventType::CheckRun,
            actor: "system".to_string(),
            project_name: "test-project".to_string(),
            details: serde_json::json!({"errors": 0, "warnings": 2}),
        };

        let json = serde_json::to_string(&entry).unwrap();
        let parsed: AuditEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, entry);
    }

    #[test]
    fn test_audit_event_type_roundtrip() {
        for event_type in AuditEventType::all() {
            let s = event_type.as_str();
            let parsed = AuditEventType::from_str_unchecked(s);
            assert_eq!(parsed, Some(*event_type));
        }
    }

    #[test]
    fn test_record_and_query_audit() {
        let tmp = TempDir::new().unwrap();
        let project_dir = tmp.path();

        let entry1 = create_entry(
            AuditEventType::CheckRun,
            "system",
            "test-project",
            serde_json::json!({"errors": 0}),
        );
        let entry2 = create_entry(
            AuditEventType::BackupCreated,
            "user",
            "test-project",
            serde_json::json!({"snapshot_id": "snap-001"}),
        );

        record_audit(project_dir, entry1.clone()).unwrap();
        record_audit(project_dir, entry2.clone()).unwrap();

        // 查询所有
        let results = query_audit(project_dir, &AuditFilters::default()).unwrap();
        assert_eq!(results.len(), 2);
        // 倒序：最新的在前
        assert_eq!(results[0].event_type, AuditEventType::BackupCreated);
        assert_eq!(results[1].event_type, AuditEventType::CheckRun);

        // 过滤事件类型
        let results = query_audit(
            project_dir,
            &AuditFilters {
                event_type: Some(AuditEventType::CheckRun),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].event_type, AuditEventType::CheckRun);
    }

    #[test]
    fn test_query_audit_empty_file() {
        let tmp = TempDir::new().unwrap();
        let project_dir = tmp.path();

        // 没有审计文件时返回空
        let results = query_audit(project_dir, &AuditFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn test_query_audit_with_limit() {
        let tmp = TempDir::new().unwrap();
        let project_dir = tmp.path();

        // 写入 5 条记录
        for i in 0..5 {
            let entry = create_entry(
                AuditEventType::CheckRun,
                "system",
                "test-project",
                serde_json::json!({"run": i}),
            );
            record_audit(project_dir, entry).unwrap();
        }

        // 限制返回 3 条
        let results = query_audit(
            project_dir,
            &AuditFilters {
                limit: Some(3),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn test_query_audit_with_since() {
        let tmp = TempDir::new().unwrap();
        let project_dir = tmp.path();

        // 写入记录
        let entry = create_entry(
            AuditEventType::CheckRun,
            "system",
            "test-project",
            serde_json::json!({}),
        );
        record_audit(project_dir, entry).unwrap();

        // 使用未来日期过滤（应无结果）
        let results = query_audit(
            project_dir,
            &AuditFilters {
                since: Some("2099-01-01".to_string()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(results.is_empty());

        // 使用过去日期过滤（应有结果）
        let results = query_audit(
            project_dir,
            &AuditFilters {
                since: Some("2020-01-01".to_string()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(!results.is_empty());
    }

    #[test]
    fn test_audit_file_path() {
        let path = audit_file_path(Path::new("/tmp/project"));
        assert_eq!(
            path,
            std::path::PathBuf::from("/tmp/project/CompassBase/context/audit.jsonl")
        );
    }

    #[test]
    fn test_create_entry() {
        let entry = create_entry(
            AuditEventType::SyncExecuted,
            "user",
            "my-project",
            serde_json::json!({"agent": "claude-code"}),
        );
        assert_eq!(entry.event_type, AuditEventType::SyncExecuted);
        assert_eq!(entry.actor, "user");
        assert_eq!(entry.project_name, "my-project");
        assert!(!entry.timestamp.is_empty());
    }

    #[test]
    fn test_audit_entry_json_schema() {
        let schema = schemars::schema_for!(AuditEntry);
        let json = serde_json::to_string_pretty(&schema).unwrap();
        assert!(json.contains("AuditEntry"));
        assert!(json.contains("event_type"));
        assert!(json.contains("timestamp"));
    }
}
