//! MCP 层错误类型
//! 将 CoreError 和 PluginError 转换为 MCP ErrorData

use compassbase_core::CoreError;

/// 将 CoreError 转换为 rmcp ErrorData
pub fn core_error_to_mcp(err: CoreError) -> rmcp::ErrorData {
    match err {
        CoreError::NotInitialized => rmcp::ErrorData::invalid_params(
            "Project not initialized. Run `compassbase init` first.".to_string(),
            None,
        ),
        CoreError::ConfigParseFailed { reason } => rmcp::ErrorData::invalid_params(
            format!("Config parse failed: {}", reason),
            None,
        ),
        CoreError::ParseFailed { path, reason } => rmcp::ErrorData::invalid_params(
            format!("Rule file parse failed ({}): {}", path, reason),
            None,
        ),
        CoreError::DuplicateRuleId { id, path1, path2 } => rmcp::ErrorData::invalid_params(
            format!("Duplicate rule ID '{}': found in {} and {}", id, path1, path2),
            None,
        ),
        CoreError::BrokenDependency {
            from_rule,
            missing_rule,
        } => rmcp::ErrorData::invalid_params(
            format!("Broken dependency: rule '{}' references missing '{}'", from_rule, missing_rule),
            None,
        ),
        CoreError::CircularDependency { cycle } => rmcp::ErrorData::invalid_params(
            format!("Circular dependency: {}", cycle),
            None,
        ),
        CoreError::ZoneMismatch {
            path,
            directory,
            zone,
        } => rmcp::ErrorData::invalid_params(
            format!("Zone mismatch: file {} is in directory '{}' but frontmatter zone is '{}'", path, directory, zone),
            None,
        ),
        CoreError::ConfigNotFound { path } => rmcp::ErrorData::invalid_params(
            format!("Config not found: {}", path),
            None,
        ),
        CoreError::Io(e) => rmcp::ErrorData::internal_error(
            format!("I/O error: {}", e),
            None,
        ),
        CoreError::Yaml(e) => rmcp::ErrorData::internal_error(
            format!("YAML error: {}", e),
            None,
        ),
        CoreError::Toml(e) => rmcp::ErrorData::internal_error(
            format!("TOML error: {}", e),
            None,
        ),
        CoreError::Json(e) => rmcp::ErrorData::internal_error(
            format!("JSON error: {}", e),
            None,
        ),
        CoreError::StatuslineCacheParseFailed { reason } => rmcp::ErrorData::internal_error(
            format!("StatusLine cache parse error: {}", reason),
            None,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use compassbase_core::CoreError;

    #[test]
    fn test_not_initialized_maps_to_invalid_params() {
        let err = CoreError::NotInitialized;
        let mcp_err = core_error_to_mcp(err);
        // invalid_params has code -32602
        assert_eq!(mcp_err.code, rmcp::model::ErrorCode(-32602));
    }

    #[test]
    fn test_config_parse_failed_maps_to_invalid_params() {
        let err = CoreError::ConfigParseFailed {
            reason: "bad config".to_string(),
        };
        let mcp_err = core_error_to_mcp(err);
        assert_eq!(mcp_err.code, rmcp::model::ErrorCode(-32602));
    }

    #[test]
    fn test_io_error_maps_to_internal_error() {
        let err = CoreError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "file not found",
        ));
        let mcp_err = core_error_to_mcp(err);
        // internal_error has code -32603
        assert_eq!(mcp_err.code, rmcp::model::ErrorCode(-32603));
    }

    #[test]
    fn test_duplicate_rule_id_maps_to_invalid_params() {
        let err = CoreError::DuplicateRuleId {
            id: "rule-x".to_string(),
            path1: "a.md".to_string(),
            path2: "b.md".to_string(),
        };
        let mcp_err = core_error_to_mcp(err);
        assert_eq!(mcp_err.code, rmcp::model::ErrorCode(-32602));
    }
}

/// 将 PluginError 转换为 rmcp ErrorData
pub fn plugin_error_to_mcp(err: compassbase_plugin::PluginError) -> rmcp::ErrorData {
    use compassbase_plugin::PluginError;

    match err {
        PluginError::NotFound { name } => rmcp::ErrorData::invalid_params(
            format!("Plugin not found: {}", name),
            None,
        ),
        PluginError::AlreadyEnabled { name } => rmcp::ErrorData::invalid_params(
            format!("Plugin already enabled: {}", name),
            None,
        ),
        PluginError::ManifestInvalid { name, reason } => rmcp::ErrorData::invalid_params(
            format!("Plugin manifest invalid ({}): {}", name, reason),
            None,
        ),
        PluginError::HealthCheckFailed { name, reason } => rmcp::ErrorData::internal_error(
            format!("Plugin health check failed ({}): {}", name, reason),
            None,
        ),
        PluginError::PermissionDenied { name, action } => rmcp::ErrorData::invalid_params(
            format!("Plugin permission denied ({}): {}", name, action),
            None,
        ),
        PluginError::NotEnabled { name } => rmcp::ErrorData::invalid_params(
            format!("Plugin not enabled: {}", name),
            None,
        ),
        PluginError::ToolNotFound { plugin_name, tool_name } => rmcp::ErrorData::invalid_params(
            format!("Plugin tool not found: {}.{}", plugin_name, tool_name),
            None,
        ),
        PluginError::InvalidTransition { from, to } => rmcp::ErrorData::internal_error(
            format!("Invalid plugin state transition: {} → {}", from, to),
            None,
        ),
        PluginError::ProcessError { name, reason } => rmcp::ErrorData::internal_error(
            format!("Plugin process error ({}): {}", name, reason),
            None,
        ),
        PluginError::Timeout { name, timeout_ms } => rmcp::ErrorData::internal_error(
            format!("Plugin timeout ({}): {}ms", name, timeout_ms),
            None,
        ),
        PluginError::IpcError(msg) => rmcp::ErrorData::internal_error(
            format!("Plugin IPC error: {}", msg),
            None,
        ),
        PluginError::DependencyNotMet { name, dependency } => rmcp::ErrorData::invalid_params(
            format!("Plugin dependency not met ({}): {}", name, dependency),
            None,
        ),
        // 基础设施错误
        PluginError::Io(e) => rmcp::ErrorData::internal_error(format!("I/O error: {}", e), None),
        PluginError::Yaml(e) => rmcp::ErrorData::internal_error(format!("YAML error: {}", e), None),
        PluginError::Json(e) => rmcp::ErrorData::internal_error(format!("JSON error: {}", e), None),
        PluginError::Core(e) => core_error_to_mcp(e),
    }
}
