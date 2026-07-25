//! 策略分发模块（Phase 4D）
//! 支持规则打包、导入、对比，用于团队级策略分发
//! 存储格式：单个 JSON 文件，包含 manifest + rules
//! 对齐 schemas/policy-bundle-v1.json

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::path::Path;

use crate::check::RuleSet;
use crate::config::CompassRc;
use crate::error::{CoreError, Result};
use crate::frontmatter::Zone;
use crate::OUTPUT_VERSION;

/// 策略包
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PolicyBundle {
    /// 包清单
    pub manifest: PolicyBundleManifest,
    /// 规则条目列表
    pub rules: Vec<PolicyRuleEntry>,
}

/// 策略包清单
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PolicyBundleManifest {
    /// Schema 版本
    pub version: String,
    /// 来源项目名称
    pub source_project: String,
    /// 创建时间（ISO 8601）
    pub created_at: String,
    /// 包含的分区列表
    pub zones: Vec<String>,
    /// 规则总数
    pub rule_count: usize,
    /// 所有规则内容的 SHA-256 校验和
    pub checksum: String,
}

/// 单条规则的打包条目
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PolicyRuleEntry {
    /// 所属分区
    pub zone: String,
    /// 文件名
    pub filename: String,
    /// 文件内容（含 frontmatter）
    pub content: String,
}

/// 策略应用输出
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PolicyApplyOutput {
    pub version: String,
    pub timestamp: String,
    pub applied_rules: usize,
    pub skipped_rules: usize,
    pub overwritten: usize,
    pub details: Vec<PolicyApplyDetail>,
}

/// 单条规则应用详情
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PolicyApplyDetail {
    pub zone: String,
    pub filename: String,
    pub status: PolicyApplyStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PolicyApplyStatus {
    Created,
    Updated,
    SkippedExisting,
}

impl PolicyApplyStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PolicyApplyStatus::Created => "created",
            PolicyApplyStatus::Updated => "updated",
            PolicyApplyStatus::SkippedExisting => "skipped_existing",
        }
    }
}

/// 策略对比输出
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PolicyDiffOutput {
    pub version: String,
    pub timestamp: String,
    pub only_in_bundle: Vec<PolicyRuleEntry>,
    pub only_in_project: Vec<String>,
    pub modified: Vec<PolicyDiffEntry>,
    pub unchanged: usize,
}

/// 策略差异条目
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PolicyDiffEntry {
    pub zone: String,
    pub filename: String,
    pub change_type: PolicyChangeType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PolicyChangeType {
    ContentModified,
}

/// 打包策略
///
/// 将当前项目的规则打包为 JSON 文件格式。
/// 可选指定分区，不指定则打包所有分区。
pub fn bundle_policy(
    config: &CompassRc,
    rule_set: &RuleSet,
    zones: Option<Vec<String>>,
) -> Result<PolicyBundle> {
    let mut entries: Vec<PolicyRuleEntry> = Vec::new();
    let mut zone_names: Vec<String> = Vec::new();
    let mut all_content = String::new();

    let target_zones: Vec<Zone> = if let Some(ref zone_list) = zones {
        zone_list
            .iter()
            .filter_map(|z| Zone::from_str_unchecked(z))
            .collect()
    } else {
        Zone::all().to_vec()
    };

    for zone in &target_zones {
        zone_names.push(zone.to_string());
        for rule in rule_set.get_by_zone(*zone) {
            if let Some(path) = rule_set.get_path(&rule.id) {
                if let Ok(content) = std::fs::read_to_string(path) {
                    let filename = path
                        .file_name()
                        .map(|f| f.to_string_lossy().to_string())
                        .unwrap_or_default();

                    all_content.push_str(&content);

                    entries.push(PolicyRuleEntry {
                        zone: zone.to_string(),
                        filename,
                        content,
                    });
                }
            }
        }
    }

    // 计算校验和
    let checksum = compute_checksum(&all_content);

    Ok(PolicyBundle {
        manifest: PolicyBundleManifest {
            version: OUTPUT_VERSION.to_string(),
            source_project: config.project.name.clone(),
            created_at: Utc::now().to_rfc3339(),
            zones: zone_names,
            rule_count: entries.len(),
            checksum,
        },
        rules: entries,
    })
}

/// 应用策略包
///
/// 将策略包中的规则写入项目目录。
/// force=true 时覆盖已有文件，否则跳过。
pub fn apply_policy(
    project_dir: &Path,
    bundle: &PolicyBundle,
    force: bool,
    config: &CompassRc,
) -> Result<PolicyApplyOutput> {
    let compassbase_dir = project_dir.join("CompassBase");
    let mut applied = 0;
    let mut skipped = 0;
    let mut overwritten = 0;
    let mut details = Vec::new();

    for entry in &bundle.rules {
        let target_dir = compassbase_dir.join(&entry.zone);
        std::fs::create_dir_all(&target_dir)?;

        let target_path = target_dir.join(&entry.filename);

        if target_path.exists() {
            if force {
                // 验证校验和
                let existing_content = std::fs::read_to_string(&target_path)?;
                if existing_content == entry.content {
                    // 内容相同，无需覆盖
                    details.push(PolicyApplyDetail {
                        zone: entry.zone.clone(),
                        filename: entry.filename.clone(),
                        status: PolicyApplyStatus::SkippedExisting,
                    });
                    skipped += 1;
                } else {
                    std::fs::write(&target_path, &entry.content)?;
                    details.push(PolicyApplyDetail {
                        zone: entry.zone.clone(),
                        filename: entry.filename.clone(),
                        status: PolicyApplyStatus::Updated,
                    });
                    overwritten += 1;
                    applied += 1;
                }
            } else {
                details.push(PolicyApplyDetail {
                    zone: entry.zone.clone(),
                    filename: entry.filename.clone(),
                    status: PolicyApplyStatus::SkippedExisting,
                });
                skipped += 1;
            }
        } else {
            std::fs::write(&target_path, &entry.content)?;
            details.push(PolicyApplyDetail {
                zone: entry.zone.clone(),
                filename: entry.filename.clone(),
                status: PolicyApplyStatus::Created,
            });
            applied += 1;
        }
    }

    // 记录审计
    let audit_entry = crate::audit::create_entry(
        crate::audit::AuditEventType::PolicyApplied,
        "user",
        &config.project.name,
        serde_json::json!({
            "source_project": bundle.manifest.source_project,
            "applied": applied,
            "skipped": skipped,
            "overwritten": overwritten,
            "force": force,
        }),
    );
    if let Err(e) = crate::audit::record_audit(project_dir, audit_entry) {
        tracing::warn!("Failed to record audit entry: {}", e);
    }

    Ok(PolicyApplyOutput {
        version: OUTPUT_VERSION.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        applied_rules: applied,
        skipped_rules: skipped,
        overwritten,
        details,
    })
}

/// 对比策略包与当前项目
///
/// 返回只在包中、只在项目中、内容修改、未变化的规则列表。
pub fn diff_policy(
    project_dir: &Path,
    rule_set: &RuleSet,
    bundle: &PolicyBundle,
) -> Result<PolicyDiffOutput> {
    let _compassbase_dir = project_dir.join("CompassBase");

    // 收集当前项目的规则内容
    let mut current_rules: std::collections::HashMap<String, (String, String, String)> =
        std::collections::HashMap::new(); // key: "zone/filename" -> (zone, filename, content)

    for rule in rule_set.all_rules() {
        if let Some(path) = rule_set.get_path(&rule.id) {
            let filename = path
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_default();
            let key = format!("{}/{}", rule.zone, filename);
            if let Ok(content) = std::fs::read_to_string(path) {
                current_rules.insert(key, (rule.zone.to_string(), filename, content));
            }
        }
    }

    let mut only_in_bundle: Vec<PolicyRuleEntry> = Vec::new();
    let mut modified: Vec<PolicyDiffEntry> = Vec::new();
    let mut unchanged = 0;

    for entry in &bundle.rules {
        let key = format!("{}/{}", entry.zone, entry.filename);
        match current_rules.get(&key) {
            Some((_zone, _filename, content)) => {
                if *content != entry.content {
                    modified.push(PolicyDiffEntry {
                        zone: entry.zone.clone(),
                        filename: entry.filename.clone(),
                        change_type: PolicyChangeType::ContentModified,
                    });
                } else {
                    unchanged += 1;
                }
            }
            None => {
                only_in_bundle.push(entry.clone());
            }
        }
    }

    // 找出只在项目中、不在包中的规则
    let bundle_keys: std::collections::HashSet<String> = bundle
        .rules
        .iter()
        .map(|e| format!("{}/{}", e.zone, e.filename))
        .collect();

    let only_in_project: Vec<String> = current_rules
        .keys()
        .filter(|k| !bundle_keys.contains(*k))
        .cloned()
        .collect();

    Ok(PolicyDiffOutput {
        version: OUTPUT_VERSION.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        only_in_bundle,
        only_in_project,
        modified,
        unchanged,
    })
}

/// 保存策略包到文件
pub fn save_bundle(bundle: &PolicyBundle, path: &Path) -> Result<()> {
    let json = serde_json::to_string_pretty(bundle)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, json)?;
    Ok(())
}

/// 从文件加载策略包
pub fn load_bundle(path: &Path) -> Result<PolicyBundle> {
    let content = std::fs::read_to_string(path).map_err(|e| CoreError::Io(e))?;
    let bundle: PolicyBundle =
        serde_json::from_str(&content).map_err(|e| CoreError::Json(e))?;

    // 验证校验和
    let mut all_content = String::new();
    for entry in &bundle.rules {
        all_content.push_str(&entry.content);
    }
    let actual_checksum = compute_checksum(&all_content);
    if actual_checksum != bundle.manifest.checksum {
        return Err(CoreError::ConfigParseFailed {
            reason: format!(
                "策略包校验和不匹配：期望 {}，实际 {}",
                bundle.manifest.checksum, actual_checksum
            ),
        });
    }

    Ok(bundle)
}

/// 计算内容的 SHA-256 校验和
fn compute_checksum(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let result = hasher.finalize();
    format!("sha256:{}", hex_encode(&result))
}

/// 将字节编码为十六进制字符串
fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_policy_bundle_serialization() {
        let bundle = PolicyBundle {
            manifest: PolicyBundleManifest {
                version: "1.0".to_string(),
                source_project: "test-project".to_string(),
                created_at: "2026-07-21T10:00:00+00:00".to_string(),
                zones: vec!["identity".to_string(), "constraints".to_string()],
                rule_count: 2,
                checksum: "sha256:abc123".to_string(),
            },
            rules: vec![
                PolicyRuleEntry {
                    zone: "identity".to_string(),
                    filename: "team-conventions.md".to_string(),
                    content: "---\nid: team-conventions\n---\n\n# Hello".to_string(),
                },
            ],
        };

        let json = serde_json::to_string_pretty(&bundle).unwrap();
        let parsed: PolicyBundle = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, bundle);
    }

    #[test]
    fn test_compute_checksum() {
        let checksum1 = compute_checksum("hello world");
        let checksum2 = compute_checksum("hello world");
        let checksum3 = compute_checksum("hello universe");

        assert_eq!(checksum1, checksum2);
        assert_ne!(checksum1, checksum3);
        assert!(checksum1.starts_with("sha256:"));
    }

    #[test]
    fn test_bundle_and_load_roundtrip() {
        let tmp = TempDir::new().unwrap();
        let bundle_path = tmp.path().join("policy.json");

        let bundle = PolicyBundle {
            manifest: PolicyBundleManifest {
                version: "1.0".to_string(),
                source_project: "test-project".to_string(),
                created_at: "2026-07-21T10:00:00+00:00".to_string(),
                zones: vec!["identity".to_string()],
                rule_count: 1,
                checksum: compute_checksum("test content"),
            },
            rules: vec![PolicyRuleEntry {
                zone: "identity".to_string(),
                filename: "test.md".to_string(),
                content: "test content".to_string(),
            }],
        };

        save_bundle(&bundle, &bundle_path).unwrap();
        let loaded = load_bundle(&bundle_path).unwrap();
        assert_eq!(loaded.manifest.version, "1.0");
        assert_eq!(loaded.rules.len(), 1);
    }

    #[test]
    fn test_load_bundle_checksum_mismatch() {
        let tmp = TempDir::new().unwrap();
        let bundle_path = tmp.path().join("policy.json");

        let bundle = PolicyBundle {
            manifest: PolicyBundleManifest {
                version: "1.0".to_string(),
                source_project: "test-project".to_string(),
                created_at: "2026-07-21T10:00:00+00:00".to_string(),
                zones: vec!["identity".to_string()],
                rule_count: 1,
                checksum: "sha256:wrongchecksum".to_string(),
            },
            rules: vec![PolicyRuleEntry {
                zone: "identity".to_string(),
                filename: "test.md".to_string(),
                content: "actual content".to_string(),
            }],
        };

        save_bundle(&bundle, &bundle_path).unwrap();
        let result = load_bundle(&bundle_path);
        assert!(result.is_err());
    }

    #[test]
    fn test_policy_apply_status_as_str() {
        assert_eq!(PolicyApplyStatus::Created.as_str(), "created");
        assert_eq!(PolicyApplyStatus::Updated.as_str(), "updated");
        assert_eq!(PolicyApplyStatus::SkippedExisting.as_str(), "skipped_existing");
    }
}
