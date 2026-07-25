//! 规则文件 Frontmatter 数据类型
//! 对齐 Phase 0 冻结的 schemas/rule-frontmatter-v1.json

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::AGENT_IDS;

/// 规则文件 Frontmatter
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default, JsonSchema)]
pub struct Frontmatter {
    /// 规则唯一标识符（kebab-case）
    pub id: String,

    /// 所属分区
    pub zone: Zone,

    /// 优先级（1=最高，10=最低）
    pub priority: u8,

    /// 作用范围
    pub scope: Scope,

    /// 规则版本号（从 1 开始）
    pub version: u32,

    /// 最后修改日期
    pub last_modified: String,

    /// 依赖的其他规则 ID
    #[serde(default)]
    pub depends_on: Vec<String>,

    /// 冲突的其他规则 ID
    #[serde(default)]
    pub conflicts_with: Vec<String>,

    /// Agent 过滤器
    #[serde(default)]
    pub agent_filter: AgentFilter,

    /// 建议复核日期
    #[serde(default)]
    pub review_after: Option<String>,

    /// 自由标签
    #[serde(default)]
    pub tags: Vec<String>,

    /// 规则简述
    #[serde(default)]
    pub description: Option<String>,
}

/// 分区枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    #[default]
    Identity,
    Workflow,
    Constraints,
    Context,
    Domains,
}

impl Zone {
    /// 所有分区列表
    pub fn all() -> Vec<Zone> {
        vec![
            Zone::Identity,
            Zone::Workflow,
            Zone::Constraints,
            Zone::Context,
            Zone::Domains,
        ]
    }

    /// 从字符串解析分区
    pub fn from_str_unchecked(s: &str) -> Option<Zone> {
        match s {
            "identity" => Some(Zone::Identity),
            "workflow" => Some(Zone::Workflow),
            "constraints" => Some(Zone::Constraints),
            "context" => Some(Zone::Context),
            "domains" => Some(Zone::Domains),
            _ => None,
        }
    }

    /// 转为目录名
    pub fn as_dir(&self) -> &'static str {
        match self {
            Zone::Identity => "identity",
            Zone::Workflow => "workflow",
            Zone::Constraints => "constraints",
            Zone::Context => "context",
            Zone::Domains => "domains",
        }
    }
}

impl fmt::Display for Zone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_dir())
    }
}

/// 作用范围
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    #[default]
    Always,
    Development,
    Review,
    Release,
    Session,
}

impl Scope {
    pub fn from_str_unchecked(s: &str) -> Option<Scope> {
        match s {
            "always" => Some(Scope::Always),
            "development" => Some(Scope::Development),
            "review" => Some(Scope::Review),
            "release" => Some(Scope::Release),
            "session" => Some(Scope::Session),
            _ => None,
        }
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Scope::Always => write!(f, "always"),
            Scope::Development => write!(f, "development"),
            Scope::Review => write!(f, "review"),
            Scope::Release => write!(f, "release"),
            Scope::Session => write!(f, "session"),
        }
    }
}

/// Agent 过滤器
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AgentFilter {
    /// 适用的 Agent 白名单（空=全部）
    #[serde(default)]
    pub include: Vec<String>,

    /// 排除的 Agent 黑名单
    #[serde(default)]
    pub exclude: Vec<String>,
}

impl AgentFilter {
    /// 校验 Agent ID 是否有效
    pub fn validate(&self) -> std::result::Result<(), Vec<String>> {
        let valid_ids: Vec<&str> = AGENT_IDS.to_vec();
        let mut invalid = Vec::new();

        for id in &self.include {
            if !valid_ids.contains(&id.as_str()) {
                invalid.push(id.clone());
            }
        }
        for id in &self.exclude {
            if !valid_ids.contains(&id.as_str()) {
                invalid.push(id.clone());
            }
        }

        if invalid.is_empty() {
            Ok(())
        } else {
            Err(invalid)
        }
    }

    /// 判断给定 Agent 是否被此过滤器允许
    pub fn allows(&self, agent_id: &str) -> bool {
        // exclude 优先
        if self.exclude.contains(&agent_id.to_string()) {
            return false;
        }
        // include 为空 = 全部允许
        if self.include.is_empty() {
            return true;
        }
        self.include.contains(&agent_id.to_string())
    }
}

/// 校验规则 ID 格式
pub fn validate_rule_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 64 {
        return false;
    }
    let mut chars = id.chars();
    let first = match chars.next() {
        Some(c) => c,
        None => return false,
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// 校验优先级范围
pub fn validate_priority(p: u8) -> bool {
    (1..=10).contains(&p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_rule_id() {
        assert!(validate_rule_id("tech-stack"));
        assert!(validate_rule_id("a"));
        assert!(validate_rule_id("abc123"));
        assert!(!validate_rule_id("Tech-Stack")); // 大写
        assert!(!validate_rule_id("1abc"));        // 数字开头
        assert!(!validate_rule_id(""));             // 空
        assert!(!validate_rule_id("a b"));          // 含空格
    }

    #[test]
    fn test_agent_filter_allows() {
        let filter = AgentFilter {
            include: vec!["claude-code".into()],
            exclude: vec![],
        };
        assert!(filter.allows("claude-code"));
        assert!(!filter.allows("cursor"));

        let filter_all = AgentFilter::default();
        assert!(filter_all.allows("claude-code"));
        assert!(filter_all.allows("cursor"));

        let filter_exclude = AgentFilter {
            include: vec![],
            exclude: vec!["copilot".into()],
        };
        assert!(filter_exclude.allows("claude-code"));
        assert!(!filter_exclude.allows("copilot"));
    }

    #[test]
    fn test_zone_roundtrip() {
        for zone in Zone::all() {
            let s = zone.to_string();
            let parsed = Zone::from_str_unchecked(&s);
            assert_eq!(Some(zone), parsed);
        }
    }
}
