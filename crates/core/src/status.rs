//! 上下文状态计算
//! 对齐 Phase 0 冻结的 schemas/status-output-v1.json
//! Phase 1+: 支持 Claude Code statusLine 真实上下文数据

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::check::RuleSet;
use crate::config::CompassRc;
use crate::error::Result;
use crate::frontmatter::Zone;
use crate::OUTPUT_VERSION;

/// 来自 Claude Code statusLine 的真实上下文数据
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct RealContextData {
    /// 总输入 Token 数
    pub total_input_tokens: u64,
    /// 总输出 Token 数
    pub total_output_tokens: u64,
    /// 上下文窗口大小（200000 或 1000000）
    pub context_window_size: u64,
    /// Claude Code 官方计算的使用率百分比
    pub used_percentage: f64,
    /// 当前使用量明细（/compact 后为 None）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_usage: Option<CurrentUsageBreakdown>,
    /// 是否超过 200K token 限制
    pub exceeds_200k_tokens: bool,
    /// 模型 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    /// 模型显示名称
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_display_name: Option<String>,
}

/// 当前使用量明细
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct CurrentUsageBreakdown {
    /// 输入 Token
    pub input_tokens: u64,
    /// 输出 Token
    pub output_tokens: u64,
    /// 缓存创建输入 Token
    pub cache_creation_input_tokens: u64,
    /// 缓存读取输入 Token
    pub cache_read_input_tokens: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct StatusOutput {
    pub version: String,
    pub timestamp: String,
    pub context: ContextStatus,
    pub rules: RulesStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<BackupStatus>,
    pub health: HealthStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statusline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugins: Option<PluginStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct ContextStatus {
    pub estimation_strategy: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold_tokens: Option<u64>,
    pub usage_percent: f64,
    pub threshold_level: ThresholdLevel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// 来自 Claude Code statusLine 的真实上下文数据
    #[serde(skip_serializing_if = "Option::is_none")]
    pub real_context: Option<RealContextData>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ThresholdLevel {
    Normal,
    Warn,
    Compact,
    Critical,
}

impl ThresholdLevel {
    pub fn from_usage(usage_percent: f64, config: &CompassRc) -> Self {
        if usage_percent >= config.status.threshold_critical * 100.0 {
            ThresholdLevel::Critical
        } else if usage_percent >= config.status.threshold_compact * 100.0 {
            ThresholdLevel::Compact
        } else if usage_percent >= config.status.threshold_warn * 100.0 {
            ThresholdLevel::Warn
        } else {
            ThresholdLevel::Normal
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ThresholdLevel::Normal => "normal",
            ThresholdLevel::Warn => "warn",
            ThresholdLevel::Compact => "compact",
            ThresholdLevel::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct RulesStatus {
    pub total: usize,
    pub by_zone: ZoneCounts,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_review: Option<Vec<PendingReview>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default, JsonSchema)]
pub struct ZoneCounts {
    pub identity: usize,
    pub workflow: usize,
    pub constraints: usize,
    pub context: usize,
    pub domains: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PendingReview {
    pub id: String,
    pub file: String,
    pub review_after: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct BackupStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_backup: Option<String>,
    pub snapshot_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oldest_snapshot: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct HealthStatus {
    pub status: OverallHealth,
    pub checks: Vec<HealthCheck>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OverallHealth {
    Healthy,
    Degraded,
    Critical,
}

impl std::fmt::Display for OverallHealth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OverallHealth::Healthy => write!(f, "healthy"),
            OverallHealth::Degraded => write!(f, "degraded"),
            OverallHealth::Critical => write!(f, "critical"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct HealthCheck {
    pub name: String,
    pub passed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// 插件状态信息
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PluginStatus {
    /// 插件总数
    pub total: usize,
    /// 已启用数量
    pub enabled: usize,
    /// 已禁用数量
    pub disabled: usize,
    /// 各插件详情
    pub details: Vec<PluginHealthDetail>,
}

/// 单个插件的健康详情
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PluginHealthDetail {
    /// 插件名称
    pub name: String,
    /// 插件状态
    pub state: String,
    /// 健康状态
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<String>,
}

/// 读取 statusLine 缓存文件
///
/// 在 `CompassBase/context/` 下查找最新的 `statusline-cache-*.json` 文件。
/// 返回原始 JSON 值供后续解析。
pub fn read_statusline_cache(project_dir: &Path) -> Option<serde_json::Value> {
    let context_dir = project_dir.join("CompassBase").join("context");
    if !context_dir.exists() {
        return None;
    }

    let mut cache_files: Vec<(String, std::time::SystemTime)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&context_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("statusline-cache-") && name.ends_with(".json") {
                if let Ok(metadata) = entry.metadata() {
                    if let Ok(modified) = metadata.modified() {
                        cache_files.push((name, modified));
                    }
                }
            }
        }
    }

    if cache_files.is_empty() {
        return None;
    }

    // 按修改时间排序，取最新的
    cache_files.sort_by_key(|b| std::cmp::Reverse(b.1));
    let latest_file = context_dir.join(&cache_files[0].0);

    match std::fs::read_to_string(&latest_file) {
        Ok(content) => serde_json::from_str(&content).ok(),
        Err(_) => None,
    }
}

/// 将 Claude Code statusLine JSON 解析为 RealContextData
pub fn parse_statusline_data(json: &serde_json::Value) -> Option<RealContextData> {
    let context_window = json.get("context_window")?;

    let total_input_tokens = context_window
        .get("total_input_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let total_output_tokens = context_window
        .get("total_output_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let context_window_size = context_window
        .get("context_window_size")
        .and_then(|v| v.as_u64())
        .unwrap_or(200_000);
    let used_percentage = context_window
        .get("used_percentage")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);

    let current_usage = context_window.get("current_usage").and_then(|cu| {
        // current_usage 可能为 null（/compact 后）
        if cu.is_null() {
            return None;
        }
        Some(CurrentUsageBreakdown {
            input_tokens: cu.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0),
            output_tokens: cu
                .get("output_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            cache_creation_input_tokens: cu
                .get("cache_creation_input_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            cache_read_input_tokens: cu
                .get("cache_read_input_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
        })
    });

    let exceeds_200k_tokens = json
        .get("exceeds_200k_tokens")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let model_id = json
        .get("model")
        .and_then(|m| m.get("id"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let model_display_name = json
        .get("model")
        .and_then(|m| m.get("display_name"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Some(RealContextData {
        total_input_tokens,
        total_output_tokens,
        context_window_size,
        used_percentage,
        current_usage,
        exceeds_200k_tokens,
        model_id,
        model_display_name,
    })
}

/// 使用 char_division 策略计算上下文状态
fn compute_char_division_context(
    config: &CompassRc,
    rule_set: &RuleSet,
) -> (String, Option<u64>, Option<u64>, f64, ThresholdLevel) {
    let total_chars: usize = rule_set
        .all_rules()
        .iter()
        .map(|r| {
            let path = rule_set.get_path(&r.id);
            path.map(|p| std::fs::read_to_string(p).map(|c| c.len()).unwrap_or(0))
                .unwrap_or(0)
        })
        .sum();

    let estimated_tokens = (total_chars as f64 / config.status.token_divisor) as u64;
    let threshold_tokens: u64 = 200_000;
    let usage_percent = if threshold_tokens > 0 {
        (estimated_tokens as f64 / threshold_tokens as f64) * 100.0
    } else {
        0.0
    };
    let threshold_level = ThresholdLevel::from_usage(usage_percent, config);

    (
        "char_division".to_string(),
        Some(estimated_tokens),
        Some(threshold_tokens),
        usage_percent,
        threshold_level,
    )
}

/// 计算项目状态
pub fn compute_status(
    config: &CompassRc,
    rule_set: &RuleSet,
    project_dir: &Path,
) -> Result<StatusOutput> {
    // 规则统计
    let mut zone_counts = ZoneCounts::default();
    for rule in rule_set.all_rules() {
        match rule.zone {
            Zone::Identity => zone_counts.identity += 1,
            Zone::Workflow => zone_counts.workflow += 1,
            Zone::Constraints => zone_counts.constraints += 1,
            Zone::Context => zone_counts.context += 1,
            Zone::Domains => zone_counts.domains += 1,
        }
    }
    let total = rule_set.all_rules().len();

    // 检查过期复核
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let pending_review: Vec<PendingReview> = rule_set
        .all_rules()
        .iter()
        .filter(|r| r.review_after.as_ref().map(|d| d < &today).unwrap_or(false))
        .map(|r| {
            let file = rule_set
                .get_path(&r.id)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            PendingReview {
                id: r.id.clone(),
                file,
                review_after: r.review_after.clone().unwrap_or_default(),
            }
        })
        .collect();

    // 备份状态
    let backup_dir = project_dir
        .join("CompassBase")
        .join(&config.backup.backup_dir);
    let backup_status = compute_backup_status(&backup_dir, config.backup.max_snapshots);

    // 上下文状态
    let (
        estimation_strategy,
        estimated_tokens,
        threshold_tokens,
        usage_percent,
        threshold_level,
        real_context,
        session_id,
        agent,
    ) = if config.status.token_strategy == "agent_statusline" {
        // 尝试从 statusLine 缓存读取真实数据
        if let Some(cache_json) = read_statusline_cache(project_dir) {
            if let Some(real) = parse_statusline_data(&cache_json) {
                let usage = real.used_percentage;
                let level = ThresholdLevel::from_usage(usage, config);
                let sid = cache_json
                    .get("session_id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                (
                    "agent_statusline".to_string(),
                    Some(real.total_input_tokens + real.total_output_tokens),
                    Some(real.context_window_size),
                    usage,
                    level,
                    Some(real),
                    sid,
                    Some("claude-code".to_string()),
                )
            } else {
                // 缓存存在但解析失败，回退 char_division
                tracing::warn!("statusLine cache parse failed, falling back to char_division");
                let (strategy, tokens, threshold, usage, level) =
                    compute_char_division_context(config, rule_set);
                (strategy, tokens, threshold, usage, level, None, None, None)
            }
        } else {
            // 无缓存（Claude Code 未运行），回退 char_division
            let (strategy, tokens, threshold, usage, level) =
                compute_char_division_context(config, rule_set);
            (strategy, tokens, threshold, usage, level, None, None, None)
        }
    } else {
        // char_division 策略
        let (strategy, tokens, threshold, usage, level) =
            compute_char_division_context(config, rule_set);
        (strategy, tokens, threshold, usage, level, None, None, None)
    };

    // 健康检查
    let mut checks = Vec::new();

    // 检查1：项目已初始化
    let initialized = project_dir.join("CompassBase").join(".compassrc").exists()
        || project_dir.join(".compassrc").exists();
    checks.push(HealthCheck {
        name: "project_initialized".to_string(),
        passed: initialized,
        message: if initialized {
            None
        } else {
            Some("项目未初始化".to_string())
        },
    });

    // 检查2：所有分区都有规则
    let empty_zones: Vec<&str> = Zone::all()
        .iter()
        .filter(|z| {
            let count = match z {
                Zone::Identity => zone_counts.identity,
                Zone::Workflow => zone_counts.workflow,
                Zone::Constraints => zone_counts.constraints,
                Zone::Context => zone_counts.context,
                Zone::Domains => zone_counts.domains,
            };
            count == 0
        })
        .map(|z| z.as_dir())
        .collect();
    checks.push(HealthCheck {
        name: "all_zones_populated".to_string(),
        passed: empty_zones.is_empty(),
        message: if empty_zones.is_empty() {
            None
        } else {
            Some(format!("空分区: {}", empty_zones.join(", ")))
        },
    });

    // 检查3：备份目录存在
    let backup_exists = backup_dir.exists();
    checks.push(HealthCheck {
        name: "backup_dir_exists".to_string(),
        passed: backup_exists,
        message: if backup_exists {
            None
        } else {
            Some("备份目录不存在".to_string())
        },
    });

    // 综合健康状态
    let has_errors = checks.iter().any(|c| !c.passed);
    let overall = if has_errors {
        OverallHealth::Degraded
    } else {
        OverallHealth::Healthy
    };

    // 状态栏文本
    let zones_summary = format!(
        "i:{} w:{} c:{} ctx:{} d:{}",
        zone_counts.identity,
        zone_counts.workflow,
        zone_counts.constraints,
        zone_counts.context,
        zone_counts.domains
    );
    let statusline = if let Some(ref rc) = real_context {
        let model_tag = rc.model_display_name.as_deref().unwrap_or("Unknown");
        format!(
            "CB [{}] {:.0}% {} | {}",
            model_tag,
            usage_percent,
            threshold_level.as_str(),
            zones_summary
        )
    } else {
        format!(
            "CB v{} {:.0}% {} | {}",
            config.project.version,
            usage_percent,
            threshold_level.as_str(),
            zones_summary
        )
    };

    Ok(StatusOutput {
        version: OUTPUT_VERSION.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        context: ContextStatus {
            estimation_strategy,
            estimated_tokens,
            threshold_tokens,
            usage_percent: (usage_percent * 100.0).round() / 100.0,
            threshold_level,
            session_id,
            agent,
            real_context,
        },
        rules: RulesStatus {
            total,
            by_zone: zone_counts,
            pending_review: if pending_review.is_empty() {
                None
            } else {
                Some(pending_review)
            },
        },
        backup: Some(backup_status),
        health: HealthStatus {
            status: overall,
            checks,
        },
        statusline: Some(statusline),
        plugins: None, // 插件状态由 PluginManager 提供，不在 core 层填充
    })
}

/// 计算备份状态
fn compute_backup_status(backup_dir: &Path, _max_snapshots: u32) -> BackupStatus {
    if !backup_dir.exists() {
        return BackupStatus {
            last_backup: None,
            snapshot_count: 0,
            oldest_snapshot: None,
        };
    }

    let mut snapshots: Vec<String> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(backup_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("snap-") && name.ends_with(".md") {
                snapshots.push(name);
            }
        }
    }

    snapshots.sort();

    BackupStatus {
        last_backup: snapshots.last().cloned(),
        snapshot_count: snapshots.len(),
        oldest_snapshot: snapshots.first().cloned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_threshold_levels() {
        let config = CompassRc::default_for_project("test");
        assert_eq!(
            ThresholdLevel::from_usage(50.0, &config),
            ThresholdLevel::Normal
        );
        assert_eq!(
            ThresholdLevel::from_usage(82.0, &config),
            ThresholdLevel::Warn
        );
        assert_eq!(
            ThresholdLevel::from_usage(91.0, &config),
            ThresholdLevel::Compact
        );
        assert_eq!(
            ThresholdLevel::from_usage(96.0, &config),
            ThresholdLevel::Critical
        );
    }

    #[test]
    fn test_parse_statusline_data_full() {
        let json = serde_json::json!({
            "context_window": {
                "total_input_tokens": 50000,
                "total_output_tokens": 10000,
                "context_window_size": 200000,
                "used_percentage": 45.2,
                "current_usage": {
                    "input_tokens": 40000,
                    "output_tokens": 10000,
                    "cache_creation_input_tokens": 5000,
                    "cache_read_input_tokens": 5000
                }
            },
            "exceeds_200k_tokens": false,
            "model": {
                "id": "claude-opus-4-8",
                "display_name": "Opus"
            },
            "session_id": "test-session-1"
        });

        let result = parse_statusline_data(&json).unwrap();
        assert_eq!(result.total_input_tokens, 50000);
        assert_eq!(result.total_output_tokens, 10000);
        assert_eq!(result.context_window_size, 200000);
        assert!((result.used_percentage - 45.2).abs() < 0.01);
        assert!(!result.exceeds_200k_tokens);
        assert_eq!(result.model_id.as_deref(), Some("claude-opus-4-8"));
        assert_eq!(result.model_display_name.as_deref(), Some("Opus"));

        let cu = result.current_usage.unwrap();
        assert_eq!(cu.input_tokens, 40000);
        assert_eq!(cu.cache_creation_input_tokens, 5000);
    }

    #[test]
    fn test_parse_statusline_data_null_current_usage() {
        let json = serde_json::json!({
            "context_window": {
                "total_input_tokens": 10000,
                "total_output_tokens": 2000,
                "context_window_size": 1000000,
                "used_percentage": 12.0,
                "current_usage": null
            },
            "exceeds_200k_tokens": false
        });

        let result = parse_statusline_data(&json).unwrap();
        assert!(result.current_usage.is_none());
        assert!(result.model_id.is_none());
        assert!(result.model_display_name.is_none());
    }

    #[test]
    fn test_parse_statusline_data_missing_fields() {
        let json = serde_json::json!({
            "context_window": {
                "used_percentage": 30.0
            }
        });

        let result = parse_statusline_data(&json).unwrap();
        assert_eq!(result.total_input_tokens, 0);
        assert_eq!(result.context_window_size, 200_000);
        assert!(result.current_usage.is_none());
    }

    #[test]
    fn test_parse_statusline_data_invalid() {
        let json = serde_json::json!({"no_context_window": true});
        assert!(parse_statusline_data(&json).is_none());
    }
}
