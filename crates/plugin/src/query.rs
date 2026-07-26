//! Core 查询适配器：为插件提供带权限过滤的只读查询
//! 对齐 plugin-boundary.md §5.1 CompassBaseQuery 接口

use compassbase_core::check::{CheckEngine, RuleParser};
use compassbase_core::config::CompassRc;
use compassbase_core::frontmatter::Zone;
use compassbase_core::query;

use crate::error::{PluginError, Result};

/// 核心查询服务：封装 compassbase_core 的查询能力，添加权限过滤
pub struct CoreQueryService {
    /// 项目根目录
    pub project_dir: std::path::PathBuf,
}

impl CoreQueryService {
    /// 创建新的查询服务
    pub fn new(project_dir: std::path::PathBuf) -> Self {
        Self { project_dir }
    }

    /// 加载配置和规则集（内部辅助方法）
    fn load_config_and_rules(&self) -> Result<(CompassRc, compassbase_core::check::RuleSet)> {
        let compassbase_dir = self.project_dir.join("CompassBase");
        let config = CompassRc::load_from_dir(&compassbase_dir)?;
        let rule_set = RuleParser::parse_dir(&compassbase_dir)?;
        Ok((config, rule_set))
    }

    /// 列出规则（带分区过滤）
    ///
    /// `allowed_zones` 为空时返回所有分区的规则（默认拒绝：空=全部允许）
    /// `allowed_zones` 非空时只返回声明分区内的规则
    pub fn list_rules(
        &self,
        zone: Option<Zone>,
        allowed_zones: &[String],
    ) -> Result<Vec<query::RuleSummary>> {
        let (_config, rule_set) = self.load_config_and_rules()?;

        let mut rules = query::list_rules(&rule_set, zone);

        // 权限过滤：如果 allowed_zones 非空，只保留声明分区内的规则
        if !allowed_zones.is_empty() {
            rules.retain(|rule| allowed_zones.contains(&rule.zone));
        }

        Ok(rules)
    }

    /// 获取单条规则详情（带分区过滤）
    ///
    /// 如果规则不在允许的分区中，返回 PermissionDenied 错误
    pub fn get_rule(&self, rule_id: &str, allowed_zones: &[String]) -> Result<query::RuleDetail> {
        let (_config, rule_set) = self.load_config_and_rules()?;
        let detail = query::get_rule(&rule_set, rule_id)?;

        // 权限过滤：如果 allowed_zones 非空，检查规则是否在允许的分区中
        if !allowed_zones.is_empty()
            && !allowed_zones.contains(&detail.frontmatter.zone.to_string())
        {
            return Err(PluginError::PermissionDenied {
                name: "unknown".to_string(),
                action: format!(
                    "read rule '{}' in zone '{}'",
                    rule_id, detail.frontmatter.zone
                ),
            });
        }

        Ok(detail)
    }

    /// 获取冲突检测结果
    pub fn get_check_results(&self) -> Result<Vec<compassbase_core::check::CheckResult>> {
        let (config, rule_set) = self.load_config_and_rules()?;
        let engine = CheckEngine::with_builtin_rules();
        let output = engine.check(
            &rule_set,
            &config.project.name,
            &self.project_dir.to_string_lossy(),
        );
        Ok(output.results)
    }

    /// 获取上下文状态
    pub fn get_context_status(&self) -> Result<compassbase_core::status::ContextStatus> {
        let (config, rule_set) = self.load_config_and_rules()?;
        let output =
            compassbase_core::status::compute_status(&config, &rule_set, &self.project_dir)?;
        Ok(output.context)
    }

    /// 获取配置值
    pub fn get_config(&self, key: &str) -> Result<serde_json::Value> {
        let (config, _rule_set) = self.load_config_and_rules()?;

        let value = match key {
            "project.name" => serde_json::Value::String(config.project.name.clone()),
            "project.version" => serde_json::Value::String(config.project.version.clone()),
            "core.language" => serde_json::Value::String(config.core.language.clone()),
            "core.protocol" => serde_json::Value::String(config.core.protocol.clone()),
            "check.strategy" => serde_json::Value::String(config.check.strategy.clone()),
            "status.token_strategy" => {
                serde_json::Value::String(config.status.token_strategy.clone())
            }
            _ => {
                return Err(PluginError::IpcError(format!(
                    "Unknown config key: {}",
                    key
                )))
            }
        };

        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use compassbase_core::init;

    #[test]
    fn test_list_rules_with_zone_filter() {
        let tmp = tempfile::tempdir().unwrap();
        init::init_project(tmp.path(), "test-project").unwrap();

        let service = CoreQueryService::new(tmp.path().to_path_buf());

        // 不带过滤
        let all_rules = service.list_rules(None, &[]).unwrap();
        assert!(!all_rules.is_empty(), "Should have rules from init");

        // 只允许 identity 分区
        let identity_rules = service.list_rules(None, &["identity".to_string()]).unwrap();
        assert!(
            identity_rules.iter().all(|r| r.zone == "identity"),
            "All rules should be in identity zone"
        );

        // 只允许 constraints 分区
        let constraint_rules = service
            .list_rules(None, &["constraints".to_string()])
            .unwrap();
        assert!(
            constraint_rules.iter().all(|r| r.zone == "constraints"),
            "All rules should be in constraints zone"
        );
    }

    #[test]
    fn test_get_rule_permission_denied() {
        let tmp = tempfile::tempdir().unwrap();
        init::init_project(tmp.path(), "test-project").unwrap();

        let service = CoreQueryService::new(tmp.path().to_path_buf());

        // 获取 identity 分区的一条规则 ID
        let rules = service.list_rules(None, &["identity".to_string()]).unwrap();
        let identity_rule_id = rules.first().unwrap().id.clone();

        // 尝试读取该规则，但只允许 constraints 分区 → 应被拒绝
        let result = service.get_rule(&identity_rule_id, &["constraints".to_string()]);
        assert!(result.is_err());
        match result.unwrap_err() {
            PluginError::PermissionDenied { action, .. } => {
                assert!(action.contains(&identity_rule_id));
            }
            e => panic!("Expected PermissionDenied, got: {:?}", e),
        }
    }

    #[test]
    fn test_get_rule_allowed_zone() {
        let tmp = tempfile::tempdir().unwrap();
        init::init_project(tmp.path(), "test-project").unwrap();

        let service = CoreQueryService::new(tmp.path().to_path_buf());

        // 获取 identity 分区的一条规则 ID
        let rules = service.list_rules(None, &["identity".to_string()]).unwrap();
        let identity_rule_id = rules.first().unwrap().id.clone();

        // 用 identity 分区权限读取 → 应成功
        let result = service.get_rule(&identity_rule_id, &["identity".to_string()]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_check_results() {
        let tmp = tempfile::tempdir().unwrap();
        init::init_project(tmp.path(), "test-project").unwrap();

        let service = CoreQueryService::new(tmp.path().to_path_buf());
        let results = service.get_check_results().unwrap();
        // 初始项目可能有循环依赖或引用完整性问题
        // 但至少不应该报错
        assert!(results.len() <= 20); // 合理上限
    }

    #[test]
    fn test_get_context_status() {
        let tmp = tempfile::tempdir().unwrap();
        init::init_project(tmp.path(), "test-project").unwrap();

        let service = CoreQueryService::new(tmp.path().to_path_buf());
        let status = service.get_context_status().unwrap();
        assert!(!status.estimation_strategy.is_empty());
    }

    #[test]
    fn test_get_config() {
        let tmp = tempfile::tempdir().unwrap();
        init::init_project(tmp.path(), "test-project").unwrap();

        let service = CoreQueryService::new(tmp.path().to_path_buf());

        let name = service.get_config("project.name").unwrap();
        assert_eq!(name, serde_json::Value::String("test-project".to_string()));

        let unknown = service.get_config("nonexistent.key");
        assert!(unknown.is_err());
    }
}
