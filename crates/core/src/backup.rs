//! 结构化快照生成与清理
//! 对齐 Phase 0 冻结的 schemas/backup-output-v1.json

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::config::CompassRc;
use crate::error::Result;
use crate::OUTPUT_VERSION;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct BackupOutput {
    pub version: String,
    pub timestamp: String,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct Snapshot {
    pub id: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<TriggerType>,
    pub sections: SnapshotSections,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<SnapshotMetadata>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TriggerType {
    Manual,
    PreCompact,
    Threshold,
    SessionEnd,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct SnapshotSections {
    pub current_task: CurrentTask,
    pub completed_work: Vec<WorkItem>,
    pub key_constraints: Vec<ConstraintRef>,
    pub decisions: Vec<Decision>,
    pub current_state: CurrentState,
    pub next_actions: Vec<NextAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct CurrentTask {
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<Progress>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Progress {
    NotStarted,
    InProgress,
    Blocked,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct WorkItem {
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files_changed: Option<Vec<FileChange>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct FileChange {
    pub path: String,
    pub change_type: ChangeType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChangeType {
    Created,
    Modified,
    Deleted,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct ConstraintRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct Decision {
    pub decision: String,
    pub rationale: String,
    #[serde(default)]
    pub alternatives: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct CurrentState {
    pub phase: String,
    #[serde(default)]
    pub blocked_by: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_rules: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_usage_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct NextAction {
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<ActionPriority>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionPriority {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct SnapshotMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

/// 创建快照
pub fn create_backup(
    config: &CompassRc,
    project_dir: &Path,
    sections: SnapshotSections,
    _force: bool,
    trigger: TriggerType,
) -> Result<BackupOutput> {
    let start = std::time::Instant::now();

    // 创建备份目录
    let backup_dir = project_dir
        .join("CompassBase")
        .join(&config.backup.backup_dir);
    std::fs::create_dir_all(&backup_dir)?;

    // 生成快照 ID
    let timestamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let snapshot_id = format!("snap-{}", timestamp);
    let snapshot_filename = config
        .backup
        .snapshot_format
        .replace("{timestamp}", &timestamp);
    let snapshot_path = backup_dir.join(&snapshot_filename);

    // 写入快照文件（Markdown 格式）
    let md_content = render_snapshot_markdown(&sections, &snapshot_id);
    std::fs::write(&snapshot_path, md_content)?;

    // 清理过期快照
    cleanup_old_snapshots(
        &backup_dir,
        config.backup.max_snapshots,
        config.backup.cleanup_after_days,
    )?;

    let output = BackupOutput {
        version: OUTPUT_VERSION.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        snapshot: Snapshot {
            id: snapshot_id,
            path: format!(
                "CompassBase/{}/{}",
                config.backup.backup_dir, snapshot_filename
            ),
            trigger: Some(trigger),
            sections,
            metadata: Some(SnapshotMetadata {
                agent: None,
                session_id: None,
                estimated_tokens: None,
                duration_ms: Some(start.elapsed().as_millis() as u64),
            }),
        },
    };

    Ok(output)
}

/// 列出所有快照
pub fn list_snapshots(config: &CompassRc, project_dir: &Path) -> Result<Vec<String>> {
    let backup_dir = project_dir
        .join("CompassBase")
        .join(&config.backup.backup_dir);

    if !backup_dir.exists() {
        return Ok(Vec::new());
    }

    let mut snapshots = Vec::new();
    for entry in std::fs::read_dir(&backup_dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("snap-") && name.ends_with(".md") {
            snapshots.push(name);
        }
    }

    snapshots.sort();
    Ok(snapshots)
}

/// 渲染快照为 Markdown
fn render_snapshot_markdown(sections: &SnapshotSections, snapshot_id: &str) -> String {
    let mut md = String::new();

    md.push_str(&format!("# Snapshot: {}\n\n", snapshot_id));
    md.push_str(&format!(
        "> Generated by CompassBase at {}\n\n",
        Utc::now().to_rfc3339()
    ));

    md.push_str("## Current Task\n\n");
    md.push_str(&format!(
        "**Description:** {}\n",
        sections.current_task.description
    ));
    if let Some(progress) = &sections.current_task.progress {
        md.push_str(&format!("**Progress:** {:?}\n", progress));
    }
    md.push('\n');

    md.push_str("## Completed Work\n\n");
    for work in &sections.completed_work {
        md.push_str(&format!("- {}\n", work.description));
        if let Some(files) = &work.files_changed {
            for file in files {
                md.push_str(&format!("  - {:?}: {}\n", file.change_type, file.path));
            }
        }
    }
    md.push('\n');

    md.push_str("## Key Constraints\n\n");
    for c in &sections.key_constraints {
        if let Some(summary) = &c.summary {
            md.push_str(&format!("- {}", summary));
            if let Some(zone) = &c.zone {
                md.push_str(&format!(" [{}]", zone));
            }
            md.push('\n');
        }
    }
    md.push('\n');

    md.push_str("## Decisions\n\n");
    for d in &sections.decisions {
        md.push_str(&format!("- **{}** — {}\n", d.decision, d.rationale));
        if !d.alternatives.is_empty() {
            md.push_str(&format!(
                "  - Alternatives: {}\n",
                d.alternatives.join(", ")
            ));
        }
    }
    md.push('\n');

    md.push_str("## Current State\n\n");
    md.push_str(&format!("**Phase:** {}\n", sections.current_state.phase));
    if !sections.current_state.blocked_by.is_empty() {
        md.push_str(&format!(
            "**Blocked by:** {}\n",
            sections.current_state.blocked_by.join(", ")
        ));
    }
    md.push('\n');

    md.push_str("## Next Actions\n\n");
    for action in &sections.next_actions {
        let priority_str = action
            .priority
            .map(|p| format!("[{:?}]", p))
            .unwrap_or_default();
        md.push_str(&format!("- {} {}\n", priority_str, action.action));
    }

    md
}

/// 清理过期快照
fn cleanup_old_snapshots(
    backup_dir: &Path,
    max_snapshots: u32,
    cleanup_after_days: u32,
) -> Result<()> {
    if !backup_dir.exists() {
        return Ok(());
    }

    let mut snapshots: Vec<std::path::PathBuf> = Vec::new();
    for entry in std::fs::read_dir(backup_dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if name.starts_with("snap-") && name.ends_with(".md") {
            snapshots.push(path);
        }
    }

    // 按文件名排序（文件名包含时间戳，所以按名称排序=按时间排序）
    snapshots.sort();

    // 删除超龄快照
    let now = Utc::now();
    let cutoff = chrono::Duration::days(cleanup_after_days as i64);

    for path in &snapshots {
        if let Ok(metadata) = std::fs::metadata(path) {
            if let Ok(modified) = metadata.modified() {
                let modified_time: chrono::DateTime<Utc> = modified.into();
                if now - modified_time > cutoff {
                    std::fs::remove_file(path)?;
                    tracing::info!("清理过期快照: {}", path.display());
                }
            }
        }
    }

    // 如果快照数量仍超过最大值，删除最旧的
    let remaining: Vec<std::path::PathBuf> = {
        let mut remaining = Vec::new();
        for entry in std::fs::read_dir(backup_dir)? {
            let entry = entry?;
            let path = entry.path();
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if name.starts_with("snap-") && name.ends_with(".md") {
                remaining.push(path);
            }
        }
        remaining.sort();
        remaining
    };

    if remaining.len() > max_snapshots as usize {
        let to_delete = remaining.len() - max_snapshots as usize;
        for path in remaining.iter().take(to_delete) {
            std::fs::remove_file(path)?;
            tracing::info!("删除最旧快照: {}", path.display());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn test_sections() -> SnapshotSections {
        SnapshotSections {
            current_task: CurrentTask {
                description: "Phase 1 实现".to_string(),
                progress: Some(Progress::InProgress),
            },
            completed_work: vec![WorkItem {
                description: "完成 Core Engine 数据类型".to_string(),
                files_changed: Some(vec![FileChange {
                    path: "crates/core/src/lib.rs".to_string(),
                    change_type: ChangeType::Created,
                }]),
            }],
            key_constraints: vec![ConstraintRef {
                rule_id: Some("tech-stack".to_string()),
                zone: Some("constraints".to_string()),
                summary: Some("Rust ≥ 1.75".to_string()),
            }],
            decisions: vec![Decision {
                decision: "选择 rmcp 作为 MCP 框架".to_string(),
                rationale: "社区最活跃的 Rust MCP 实现".to_string(),
                alternatives: vec!["手写 JSON-RPC".to_string()],
            }],
            current_state: CurrentState {
                phase: "Phase 1 最小闭环".to_string(),
                blocked_by: vec![],
                active_rules: Some(5),
                context_usage_percent: Some(35.0),
            },
            next_actions: vec![NextAction {
                action: "实现 CLI 入口".to_string(),
                priority: Some(ActionPriority::High),
            }],
        }
    }

    #[test]
    fn test_backup_creates_snapshot() {
        let tmp = TempDir::new().unwrap();
        let config = CompassRc::default_for_project("test");

        // 创建 CompassBase 目录
        std::fs::create_dir_all(tmp.path().join("CompassBase")).unwrap();

        let result = create_backup(
            &config,
            tmp.path(),
            test_sections(),
            false,
            TriggerType::Manual,
        );
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.version, "1.0");
        assert!(output.snapshot.trigger == Some(TriggerType::Manual));
    }

    #[test]
    fn test_list_snapshots_empty() {
        let tmp = TempDir::new().unwrap();
        let config = CompassRc::default_for_project("test");
        let result = list_snapshots(&config, tmp.path());
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }
}
