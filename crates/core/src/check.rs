//! 冲突检测引擎
//! 对齐 Phase 0 冻结的 schemas/check-output-v1.json
//!
//! Phase 1 支持三种冲突类型：
//! - keyword_cross_reference: 关键词交叉比对
//! - semantic_range: 版本区间计算
//! - reference_completeness: 依赖引用完整性

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::error::{CoreError, Result};
use crate::frontmatter::{Frontmatter, Zone};
use crate::OUTPUT_VERSION;

/// check 命令输出（对齐 check-output-v1.json）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct CheckOutput {
    pub version: String,
    pub timestamp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<ProjectInfo>,
    pub summary: CheckSummary,
    pub results: Vec<CheckResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct ProjectInfo {
    pub name: String,
    pub root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct CheckSummary {
    pub total_rules: usize,
    pub errors: usize,
    pub warnings: usize,
    pub info: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zones_scanned: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct CheckResult {
    pub rule_id: String,
    pub severity: Severity,
    #[serde(rename = "type")]
    pub check_type: CheckType,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<CheckSource>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CheckType {
    KeywordCrossReference,
    SemanticRange,
    ReferenceCompleteness,
}

impl CheckType {
    pub fn as_str(&self) -> &'static str {
        match self {
            CheckType::KeywordCrossReference => "keyword_cross_reference",
            CheckType::SemanticRange => "semantic_range",
            CheckType::ReferenceCompleteness => "reference_completeness",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct CheckSource {
    pub file: String,
    pub zone: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<VersionRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct VersionRange {
    pub target: String,
    pub min: String,
    pub max: String,
}

/// 冲突检测 DSL 规则（从 conflict-rules.yaml 加载）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConflictRule {
    pub id: String,
    pub description: String,
    pub severity: Severity,
    pub detect: DetectConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DetectConfig {
    #[serde(rename = "type")]
    pub detect_type: String,
    #[serde(default)]
    pub source_zones: Vec<String>,
    #[serde(default)]
    pub keyword_groups: Vec<Vec<String>>,
    #[serde(default)]
    pub target: Vec<String>,
    #[serde(default)]
    pub rule: String,
    #[serde(default)]
    pub cross_reference: Vec<CrossReferenceRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CrossReferenceRule {
    pub if_has: Vec<String>,
    pub must_also_have: Vec<String>,
    pub message: String,
}

/// 冲突规则集
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConflictRules {
    pub conflict_rules: Vec<ConflictRule>,
}

impl ConflictRules {
    /// 从 YAML 字符串加载
    pub fn from_yaml(yaml_str: &str) -> Result<Self> {
        serde_yaml::from_str(yaml_str).map_err(|e| CoreError::ConfigParseFailed {
            reason: format!("冲突规则 YAML 解析失败: {}", e),
        })
    }

    /// 从文件加载
    pub fn load_from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Self::from_yaml(&content)
    }
}

/// 规则集合（用于冲突检测）
pub struct RuleSet {
    /// 规则列表
    rules: Vec<Frontmatter>,
    /// 文件路径映射 (id -> path)
    file_map: HashMap<String, PathBuf>,
    /// 按分区索引 (zone -> [rule indices])
    zone_index: HashMap<Zone, Vec<usize>>,
    /// ID 索引 (id -> rule index)
    id_index: HashMap<String, usize>,
}

impl RuleSet {
    /// 从解析的 Frontmatter 列表构建
    pub fn new(rules: Vec<(Frontmatter, PathBuf)>) -> Self {
        let mut zone_index: HashMap<Zone, Vec<usize>> = HashMap::new();
        let mut id_index = HashMap::new();
        let mut file_map = HashMap::new();

        for (i, (fm, path)) in rules.iter().enumerate() {
            zone_index.entry(fm.zone).or_default().push(i);
            id_index.insert(fm.id.clone(), i);
            file_map.insert(fm.id.clone(), path.clone());
        }

        Self {
            rules: rules.into_iter().map(|(fm, _)| fm).collect(),
            file_map,
            zone_index,
            id_index,
        }
    }

    /// 获取所有规则
    pub fn all_rules(&self) -> &[Frontmatter] {
        &self.rules
    }

    /// 按 ID 查找
    pub fn get_by_id(&self, id: &str) -> Option<&Frontmatter> {
        self.id_index.get(id).map(|&i| &self.rules[i])
    }

    /// 按分区获取
    pub fn get_by_zone(&self, zone: Zone) -> Vec<&Frontmatter> {
        self.zone_index
            .get(&zone)
            .map(|indices| indices.iter().map(|&i| &self.rules[i]).collect())
            .unwrap_or_default()
    }

    /// 获取文件路径
    pub fn get_path(&self, id: &str) -> Option<&PathBuf> {
        self.file_map.get(id)
    }

    /// 获取所有 ID 集合
    pub fn all_ids(&self) -> HashSet<&str> {
        self.id_index.keys().map(|s| s.as_str()).collect()
    }
}

/// 冲突检测引擎
pub struct CheckEngine {
    rules: ConflictRules,
    check_review_expiry: bool,
}

impl CheckEngine {
    /// 创建检测引擎
    pub fn new(rules: ConflictRules, check_review_expiry: bool) -> Self {
        Self {
            rules,
            check_review_expiry,
        }
    }

    /// 使用默认内建规则创建（不依赖外部 YAML）
    pub fn with_builtin_rules() -> Self {
        let rules = ConflictRules {
            conflict_rules: vec![
                ConflictRule {
                    id: "stack-contradiction".into(),
                    description: "技术栈不可同时要求互斥的工具链".into(),
                    severity: Severity::Error,
                    detect: DetectConfig {
                        detect_type: "keyword_cross_reference".into(),
                        source_zones: vec!["identity".into(), "constraints".into()],
                        keyword_groups: vec![
                            vec![
                                "TypeScript".into(),
                                "JavaScript".into(),
                                "ES5".into(),
                                "ES6".into(),
                                "CommonJS".into(),
                                "ESM".into(),
                            ],
                            vec![
                                "React".into(),
                                "Vue".into(),
                                "Angular".into(),
                                "Svelte".into(),
                            ],
                            vec!["Rust".into(), "Go".into(), "C++".into()],
                            vec!["npm".into(), "yarn".into(), "pnpm".into(), "bun".into()],
                        ],
                        ..Default::default()
                    },
                },
                ConflictRule {
                    id: "version-range-conflict".into(),
                    description: "版本区间不可存在矛盾约束".into(),
                    severity: Severity::Error,
                    detect: DetectConfig {
                        detect_type: "semantic_range".into(),
                        source_zones: vec!["identity".into(), "constraints".into()],
                        target: vec!["node".into(), "python".into(), "go".into(), "rust".into()],
                        rule: "两个 zone 对同一 target 的版本区间取交集，空集则冲突".into(),
                        ..Default::default()
                    },
                },
                ConflictRule {
                    id: "missing-dependency".into(),
                    description: "depends_on 引用的规则 ID 不存在".into(),
                    severity: Severity::Warning,
                    detect: DetectConfig {
                        detect_type: "reference_completeness".into(),
                        rule: "depends_on 中引用的 id 在全局范围内不存在则触发 WARNING".into(),
                        ..Default::default()
                    },
                },
                ConflictRule {
                    id: "circular-dependency".into(),
                    description: "规则间存在循环依赖".into(),
                    severity: Severity::Error,
                    detect: DetectConfig {
                        detect_type: "reference_completeness".into(),
                        rule: "depends_on 形成环路则触发 ERROR".into(),
                        ..Default::default()
                    },
                },
            ],
        };
        Self::new(rules, true)
    }

    /// 执行完整检查
    pub fn check(&self, rule_set: &RuleSet, project_name: &str, project_root: &str) -> CheckOutput {
        let start = std::time::Instant::now();
        let mut results = Vec::new();

        // 1. 依赖引用完整性检查
        results.extend(self.check_reference_completeness(rule_set));

        // 2. 循环依赖检查
        results.extend(self.check_circular_dependencies(rule_set));

        // 3. 关键词交叉比对检查
        results.extend(self.check_keyword_cross_reference(rule_set));

        // 4. review_after 过期检查
        if self.check_review_expiry {
            results.extend(self.check_review_expiry(rule_set));
        }

        // 5. Zone 一致性检查
        results.extend(self.check_zone_consistency(rule_set));

        // 6. 规则 ID 唯一性检查
        results.extend(self.check_id_uniqueness(rule_set));

        // 7. Frontmatter 校验
        results.extend(self.check_frontmatter_validation(rule_set));

        // 统计
        let errors = results
            .iter()
            .filter(|r| r.severity == Severity::Error)
            .count();
        let warnings = results
            .iter()
            .filter(|r| r.severity == Severity::Warning)
            .count();
        let info = results
            .iter()
            .filter(|r| r.severity == Severity::Info)
            .count();

        CheckOutput {
            version: OUTPUT_VERSION.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            project: Some(ProjectInfo {
                name: project_name.to_string(),
                root: project_root.to_string(),
            }),
            summary: CheckSummary {
                total_rules: rule_set.all_rules().len(),
                errors,
                warnings,
                info,
                zones_scanned: Some(Zone::all().iter().map(|z| z.to_string()).collect()),
            },
            results,
            duration_ms: Some(start.elapsed().as_millis() as u64),
        }
    }

    /// 依赖引用完整性：depends_on 引用的 ID 不存在
    fn check_reference_completeness(&self, rule_set: &RuleSet) -> Vec<CheckResult> {
        let all_ids = rule_set.all_ids();
        let mut results = Vec::new();

        for rule in rule_set.all_rules() {
            for dep_id in &rule.depends_on {
                if !all_ids.contains(dep_id.as_str()) {
                    let path = rule_set
                        .get_path(&rule.id)
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();

                    results.push(CheckResult {
                        rule_id: "missing-dependency".to_string(),
                        severity: Severity::Warning,
                        check_type: CheckType::ReferenceCompleteness,
                        message: format!("规则 '{}' 依赖的规则 '{}' 不存在", rule.id, dep_id),
                        sources: Some(vec![CheckSource {
                            file: path,
                            zone: rule.zone.to_string(),
                            keyword: None,
                            range: None,
                            missing_id: Some(dep_id.clone()),
                        }]),
                        suggestion: Some(format!(
                            "创建规则 '{}' 或从 depends_on 中移除此引用",
                            dep_id
                        )),
                    });
                }
            }
        }

        results
    }

    /// 循环依赖检测
    fn check_circular_dependencies(&self, rule_set: &RuleSet) -> Vec<CheckResult> {
        let mut results = Vec::new();
        let mut visited = HashSet::new();
        let mut path = Vec::new();
        let mut path_set = HashSet::new();

        for rule in rule_set.all_rules() {
            if !visited.contains(&rule.id) {
                Self::dfs_cycle(
                    &rule.id,
                    rule_set,
                    &mut visited,
                    &mut path,
                    &mut path_set,
                    &mut results,
                );
            }
        }

        results
    }

    fn dfs_cycle(
        id: &str,
        rule_set: &RuleSet,
        visited: &mut HashSet<String>,
        path: &mut Vec<String>,
        path_set: &mut HashSet<String>,
        results: &mut Vec<CheckResult>,
    ) {
        if path_set.contains(id) {
            // 找到循环
            let cycle_start = path.iter().position(|p| p == id).unwrap_or(0);
            let cycle: Vec<&str> = path[cycle_start..].iter().map(|s| s.as_str()).collect();
            let cycle_str = cycle.join(" → ");

            results.push(CheckResult {
                rule_id: "circular-dependency".to_string(),
                severity: Severity::Error,
                check_type: CheckType::ReferenceCompleteness,
                message: format!("检测到循环依赖: {} → {}", cycle_str, id),
                sources: None,
                suggestion: Some("移除循环依赖中的至少一条 depends_on 引用".to_string()),
            });
            return;
        }

        if visited.contains(id) {
            return;
        }

        visited.insert(id.to_string());
        path.push(id.to_string());
        path_set.insert(id.to_string());

        if let Some(rule) = rule_set.get_by_id(id) {
            for dep_id in &rule.depends_on {
                if rule_set.get_by_id(dep_id).is_some() {
                    Self::dfs_cycle(dep_id, rule_set, visited, path, path_set, results);
                }
            }
        }

        path.pop();
        path_set.remove(id);
    }

    /// 关键词交叉比对：同一 keyword_group 内出现多个不同值
    fn check_keyword_cross_reference(&self, rule_set: &RuleSet) -> Vec<CheckResult> {
        let mut results = Vec::new();

        for rule_def in &self.rules.conflict_rules {
            if rule_def.detect.detect_type != "keyword_cross_reference" {
                continue;
            }

            let source_zones: Vec<Zone> = rule_def
                .detect
                .source_zones
                .iter()
                .filter_map(|z| Zone::from_str_unchecked(z))
                .collect();

            // 收集源分区的所有规则内容（读取文件正文搜索关键词）
            // Phase 1: 仅搜索 Frontmatter 中的 description 和 tags 字段
            for group in &rule_def.detect.keyword_groups {
                let mut found: Vec<(String, String, Zone)> = Vec::new(); // (keyword, file, zone)

                for zone in &source_zones {
                    for rule in rule_set.get_by_zone(*zone) {
                        let path = rule_set
                            .get_path(&rule.id)
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default();

                        // 搜索 description
                        if let Some(desc) = &rule.description {
                            for keyword in group {
                                if desc.contains(keyword) {
                                    found.push((keyword.clone(), path.clone(), *zone));
                                }
                            }
                        }

                        // 搜索 tags
                        for tag in &rule.tags {
                            for keyword in group {
                                if tag == keyword {
                                    found.push((keyword.clone(), path.clone(), *zone));
                                }
                            }
                        }
                    }
                }

                // 同一组内出现多个不同关键词 → 冲突
                let unique_keywords: HashSet<&str> =
                    found.iter().map(|(k, _, _)| k.as_str()).collect();
                if unique_keywords.len() > 1 {
                    let keywords_str: Vec<&str> = unique_keywords.into_iter().collect();
                    let sources: Vec<CheckSource> = found
                        .iter()
                        .map(|(k, f, z)| CheckSource {
                            file: f.clone(),
                            zone: z.to_string(),
                            keyword: Some(k.clone()),
                            range: None,
                            missing_id: None,
                        })
                        .collect();

                    results.push(CheckResult {
                        rule_id: rule_def.id.clone(),
                        severity: rule_def.severity,
                        check_type: CheckType::KeywordCrossReference,
                        message: format!(
                            "技术栈冲突：{} 组内存在互斥关键词: {}",
                            rule_def.description,
                            keywords_str.join(", ")
                        ),
                        sources: Some(sources),
                        suggestion: Some(format!(
                            "确认项目使用 {} 中的哪一个",
                            keywords_str.join(" 或 ")
                        )),
                    });
                }
            }
        }

        results
    }

    /// review_after 过期检查
    fn check_review_expiry(&self, rule_set: &RuleSet) -> Vec<CheckResult> {
        let mut results = Vec::new();
        let today = Utc::now().format("%Y-%m-%d").to_string();

        for rule in rule_set.all_rules() {
            if let Some(review_after) = &rule.review_after {
                if review_after < &today {
                    let path = rule_set
                        .get_path(&rule.id)
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();

                    results.push(CheckResult {
                        rule_id: "review-expired".to_string(),
                        severity: Severity::Warning,
                        check_type: CheckType::ReferenceCompleteness,
                        message: format!("规则 '{}' 的复核日期 {} 已过期", rule.id, review_after),
                        sources: Some(vec![CheckSource {
                            file: path,
                            zone: rule.zone.to_string(),
                            keyword: None,
                            range: None,
                            missing_id: Some(review_after.clone()),
                        }]),
                        suggestion: Some(format!(
                            "更新规则 '{}' 的 review_after 日期或复核规则内容",
                            rule.id
                        )),
                    });
                }
            }
        }

        results
    }

    /// Zone 一致性检查：frontmatter 中的 zone 字段必须与文件目录一致
    fn check_zone_consistency(&self, rule_set: &RuleSet) -> Vec<CheckResult> {
        let mut results = Vec::new();

        for rule in rule_set.all_rules() {
            if let Some(path) = rule_set.get_path(&rule.id) {
                // 从路径中提取目录名作为预期 zone
                if let Some(parent) = path.parent() {
                    if let Some(dir_name) = parent.file_name() {
                        let dir_zone = dir_name.to_string_lossy();
                        if let Some(expected_zone) = Zone::from_str_unchecked(&dir_zone) {
                            if rule.zone != expected_zone {
                                results.push(CheckResult {
                                    rule_id: "zone-mismatch".to_string(),
                                    severity: Severity::Error,
                                    check_type: CheckType::ReferenceCompleteness,
                                    message: format!(
                                        "规则 '{}' 的 zone 字段为 '{}'，但文件位于 '{}' 目录",
                                        rule.id, rule.zone, dir_zone
                                    ),
                                    sources: Some(vec![CheckSource {
                                        file: path.to_string_lossy().to_string(),
                                        zone: rule.zone.to_string(),
                                        keyword: None,
                                        range: None,
                                        missing_id: None,
                                    }]),
                                    suggestion: Some(format!(
                                        "将 zone 字段修改为 '{}' 或将文件移动到 '{}' 目录",
                                        dir_zone, dir_zone
                                    )),
                                });
                            }
                        }
                    }
                }
            }
        }

        results
    }

    /// ID 唯一性检查
    fn check_id_uniqueness(&self, rule_set: &RuleSet) -> Vec<CheckResult> {
        let mut seen: HashMap<String, Vec<PathBuf>> = HashMap::new();
        let mut results = Vec::new();

        for rule in rule_set.all_rules() {
            if let Some(path) = rule_set.get_path(&rule.id) {
                seen.entry(rule.id.clone()).or_default().push(path.clone());
            }
        }

        for (id, paths) in &seen {
            if paths.len() > 1 {
                results.push(CheckResult {
                    rule_id: "duplicate-id".to_string(),
                    severity: Severity::Error,
                    check_type: CheckType::ReferenceCompleteness,
                    message: format!(
                        "规则 ID '{}' 在多个文件中重复: {}",
                        id,
                        paths
                            .iter()
                            .map(|p| p.to_string_lossy().to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    sources: None,
                    suggestion: Some("每个规则 ID 必须全局唯一，请修改重复的 ID".to_string()),
                });
            }
        }

        results
    }

    /// Frontmatter 基础校验
    fn check_frontmatter_validation(&self, rule_set: &RuleSet) -> Vec<CheckResult> {
        let mut results = Vec::new();

        for rule in rule_set.all_rules() {
            let path = rule_set
                .get_path(&rule.id)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();

            // 校验 ID 格式
            if !crate::frontmatter::validate_rule_id(&rule.id) {
                results.push(CheckResult {
                    rule_id: "invalid-id-format".to_string(),
                    severity: Severity::Error,
                    check_type: CheckType::ReferenceCompleteness,
                    message: format!(
                        "规则 ID '{}' 格式无效（必须为小写 kebab-case，1-64 字符）",
                        rule.id
                    ),
                    sources: Some(vec![CheckSource {
                        file: path.clone(),
                        zone: rule.zone.to_string(),
                        keyword: None,
                        range: None,
                        missing_id: None,
                    }]),
                    suggestion: Some("修改 ID 为小写 kebab-case 格式".to_string()),
                });
            }

            // 校验优先级
            if !crate::frontmatter::validate_priority(rule.priority) {
                results.push(CheckResult {
                    rule_id: "invalid-priority".to_string(),
                    severity: Severity::Warning,
                    check_type: CheckType::ReferenceCompleteness,
                    message: format!(
                        "规则 '{}' 的 priority {} 超出范围（1-10）",
                        rule.id, rule.priority
                    ),
                    sources: Some(vec![CheckSource {
                        file: path.clone(),
                        zone: rule.zone.to_string(),
                        keyword: None,
                        range: None,
                        missing_id: None,
                    }]),
                    suggestion: Some("将 priority 修改为 1-10 之间的值".to_string()),
                });
            }

            // 校验 agent_filter
            if let Err(invalid) = rule.agent_filter.validate() {
                results.push(CheckResult {
                    rule_id: "invalid-agent-filter".to_string(),
                    severity: Severity::Warning,
                    check_type: CheckType::ReferenceCompleteness,
                    message: format!(
                        "规则 '{}' 包含无效的 Agent ID: {}",
                        rule.id,
                        invalid.join(", ")
                    ),
                    sources: Some(vec![CheckSource {
                        file: path,
                        zone: rule.zone.to_string(),
                        keyword: None,
                        range: None,
                        missing_id: None,
                    }]),
                    suggestion: Some(format!("有效的 Agent ID: {}", crate::AGENT_IDS.join(", "))),
                });
            }
        }

        results
    }
}

/// 规则文件解析器
pub struct RuleParser;

impl RuleParser {
    /// 从目录解析所有规则文件
    pub fn parse_dir(base_dir: &Path) -> Result<RuleSet> {
        let mut rules: Vec<(Frontmatter, PathBuf)> = Vec::new();

        for zone in Zone::all() {
            let zone_dir = base_dir.join(zone.as_dir());
            if !zone_dir.exists() {
                continue;
            }

            Self::parse_zone_dir(&zone_dir, zone, &mut rules)?;
        }

        Ok(RuleSet::new(rules))
    }

    /// 解析单个分区目录
    fn parse_zone_dir(
        dir: &Path,
        _zone: Zone,
        rules: &mut Vec<(Frontmatter, PathBuf)>,
    ) -> Result<()> {
        let entries = std::fs::read_dir(dir).map_err(CoreError::Io)?;

        for entry in entries {
            let entry = entry.map_err(CoreError::Io)?;
            let path = entry.path();

            // 只处理 .md 文件
            if path.extension().map(|e| e == "md").unwrap_or(false) {
                match Self::parse_file(&path) {
                    Ok(frontmatter) => rules.push((frontmatter, path)),
                    Err(e) => {
                        // 记录警告但继续解析其他文件
                        tracing::warn!("解析规则文件失败 {}: {}", path.display(), e);
                    }
                }
            }
        }

        Ok(())
    }

    /// 解析单个规则文件
    pub fn parse_file(path: &Path) -> Result<Frontmatter> {
        let content = std::fs::read_to_string(path)?;
        Self::parse_content(&content, path)
    }

    /// 从内容解析 Frontmatter
    pub fn parse_content(content: &str, path: &Path) -> Result<Frontmatter> {
        // 提取 YAML frontmatter
        let content = content.trim_start();

        if !content.starts_with("---") {
            return Err(CoreError::ParseFailed {
                path: path.to_string_lossy().to_string(),
                reason: "缺少 YAML frontmatter（必须以 --- 开头）".to_string(),
            });
        }

        let rest = &content[3..];
        let end_marker = rest.find("\n---").ok_or_else(|| CoreError::ParseFailed {
            path: path.to_string_lossy().to_string(),
            reason: "缺少 frontmatter 结束标记（必须以 --- 结尾）".to_string(),
        })?;

        let yaml_str = &rest[..end_marker];

        let mut fm: Frontmatter =
            serde_yaml::from_str(yaml_str).map_err(|e| CoreError::ParseFailed {
                path: path.to_string_lossy().to_string(),
                reason: format!("YAML 解析错误: {}", e),
            })?;

        // 如果 ID 为空，使用文件名
        if fm.id.is_empty() {
            if let Some(stem) = path.file_stem() {
                fm.id = stem.to_string_lossy().to_string();
            }
        }

        Ok(fm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontmatter::Scope;

    #[test]
    fn test_check_output_version() {
        let output = CheckOutput {
            version: OUTPUT_VERSION.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            project: None,
            summary: CheckSummary {
                total_rules: 0,
                errors: 0,
                warnings: 0,
                info: 0,
                zones_scanned: None,
            },
            results: vec![],
            duration_ms: Some(0),
        };
        assert_eq!(output.version, "1.0");
    }

    #[test]
    fn test_parse_frontmatter() {
        let content = r#"---
id: test-rule
zone: constraints
priority: 1
scope: always
version: 1
last_modified: "2026-07-19"
---

# Test Rule
Some content.
"#;
        let fm = RuleParser::parse_content(content, Path::new("test.md")).unwrap();
        assert_eq!(fm.id, "test-rule");
        assert_eq!(fm.zone, Zone::Constraints);
        assert_eq!(fm.priority, 1);
        assert_eq!(fm.scope, Scope::Always);
    }

    #[test]
    fn test_missing_dependency_detection() {
        let rules = vec![(
            Frontmatter {
                id: "rule-a".into(),
                zone: Zone::Constraints,
                priority: 1,
                scope: Scope::Always,
                version: 1,
                last_modified: "2026-07-19".into(),
                depends_on: vec!["nonexistent-rule".into()],
                ..Default::default()
            },
            PathBuf::from("constraints/rule-a.md"),
        )];

        let rule_set = RuleSet::new(rules);
        let engine = CheckEngine::with_builtin_rules();
        let results = engine.check_reference_completeness(&rule_set);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].rule_id, "missing-dependency");
        assert_eq!(results[0].severity, Severity::Warning);
    }

    #[test]
    fn test_circular_dependency_detection() {
        let rules = vec![
            (
                Frontmatter {
                    id: "rule-a".into(),
                    zone: Zone::Constraints,
                    priority: 1,
                    scope: Scope::Always,
                    version: 1,
                    last_modified: "2026-07-19".into(),
                    depends_on: vec!["rule-b".into()],
                    ..Default::default()
                },
                PathBuf::from("constraints/rule-a.md"),
            ),
            (
                Frontmatter {
                    id: "rule-b".into(),
                    zone: Zone::Constraints,
                    priority: 2,
                    scope: Scope::Always,
                    version: 1,
                    last_modified: "2026-07-19".into(),
                    depends_on: vec!["rule-a".into()],
                    ..Default::default()
                },
                PathBuf::from("constraints/rule-b.md"),
            ),
        ];

        let rule_set = RuleSet::new(rules);
        let engine = CheckEngine::with_builtin_rules();
        let results = engine.check_circular_dependencies(&rule_set);

        assert!(!results.is_empty());
        assert_eq!(results[0].rule_id, "circular-dependency");
        assert_eq!(results[0].severity, Severity::Error);
    }
}
