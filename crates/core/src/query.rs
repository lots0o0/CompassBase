//! 规则查询模块
//! 为 MCP 工具提供 list_rules / get_rule 能力

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::check::RuleSet;
use crate::error::Result;
use crate::frontmatter::{Frontmatter, Zone};

/// 规则摘要（列表视图）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct RuleSummary {
    pub id: String,
    pub zone: String,
    pub priority: u8,
    pub scope: String,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub version: u32,
}

/// 规则详情（单条规则完整视图）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct RuleDetail {
    pub frontmatter: Frontmatter,
    pub body: String,
    pub file: String,
}

/// 列出规则列表
pub fn list_rules(rule_set: &RuleSet, zone: Option<Zone>) -> Vec<RuleSummary> {
    let rules: Vec<&Frontmatter> = match zone {
        Some(z) => rule_set.get_by_zone(z),
        None => rule_set.all_rules().iter().collect(),
    };

    rules
        .into_iter()
        .map(|fm| RuleSummary {
            id: fm.id.clone(),
            zone: fm.zone.to_string(),
            priority: fm.priority,
            scope: fm.scope.to_string(),
            description: fm.description.clone(),
            tags: fm.tags.clone(),
            version: fm.version,
        })
        .collect()
}

/// 获取单条规则详情
pub fn get_rule(rule_set: &RuleSet, rule_id: &str) -> Result<RuleDetail> {
    let fm =
        rule_set
            .get_by_id(rule_id)
            .ok_or_else(|| crate::error::CoreError::ConfigParseFailed {
                reason: format!("规则 '{}' 不存在", rule_id),
            })?;

    let path =
        rule_set
            .get_path(rule_id)
            .ok_or_else(|| crate::error::CoreError::ConfigParseFailed {
                reason: format!("规则 '{}' 的文件路径未找到", rule_id),
            })?;

    // 读取文件并提取正文
    let content = std::fs::read_to_string(path)?;
    let body = extract_body(&content);

    Ok(RuleDetail {
        frontmatter: fm.clone(),
        body,
        file: path.to_string_lossy().to_string(),
    })
}

/// 从 Markdown 文件中提取正文（去掉 frontmatter）
fn extract_body(content: &str) -> String {
    let content = content.trim_start();
    if !content.starts_with("---") {
        return content.to_string();
    }

    let rest = &content[3..];
    if let Some(end_marker) = rest.find("\n---") {
        rest[end_marker + 4..].trim().to_string()
    } else {
        content.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn make_rule_set() -> RuleSet {
        RuleSet::new(vec![
            (
                Frontmatter {
                    id: "rule-a".into(),
                    zone: Zone::Constraints,
                    priority: 1,
                    scope: crate::frontmatter::Scope::Always,
                    version: 1,
                    last_modified: "2026-07-19".into(),
                    depends_on: vec![],
                    conflicts_with: vec![],
                    agent_filter: Default::default(),
                    review_after: None,
                    tags: vec!["p0".into()],
                    description: Some("规则A".into()),
                },
                PathBuf::from("constraints/rule-a.md"),
            ),
            (
                Frontmatter {
                    id: "rule-b".into(),
                    zone: Zone::Identity,
                    priority: 2,
                    scope: crate::frontmatter::Scope::Always,
                    version: 1,
                    last_modified: "2026-07-19".into(),
                    depends_on: vec![],
                    conflicts_with: vec![],
                    agent_filter: Default::default(),
                    review_after: None,
                    tags: vec![],
                    description: None,
                },
                PathBuf::from("identity/rule-b.md"),
            ),
        ])
    }

    #[test]
    fn test_list_rules_all() {
        let rule_set = make_rule_set();
        let rules = list_rules(&rule_set, None);
        assert_eq!(rules.len(), 2);
    }

    #[test]
    fn test_list_rules_by_zone() {
        let rule_set = make_rule_set();
        let rules = list_rules(&rule_set, Some(Zone::Constraints));
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].id, "rule-a");
    }

    #[test]
    fn test_extract_body() {
        let content = "---\nid: test\n---\n\n# Hello\nWorld";
        assert_eq!(extract_body(content), "# Hello\nWorld");
    }

    #[test]
    fn test_extract_body_no_frontmatter() {
        let content = "# Hello\nWorld";
        assert_eq!(extract_body(content), "# Hello\nWorld");
    }
}
