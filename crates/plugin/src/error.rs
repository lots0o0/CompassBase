//! 插件错误类型

use thiserror::Error;

/// 插件系统错误
#[derive(Error, Debug)]
pub enum PluginError {
    #[error("Plugin not found: {name}")]
    NotFound { name: String },

    #[error("Plugin already enabled: {name}")]
    AlreadyEnabled { name: String },

    #[error("Plugin manifest invalid: {name} — {reason}")]
    ManifestInvalid { name: String, reason: String },

    #[error("Plugin health check failed: {name} — {reason}")]
    HealthCheckFailed { name: String, reason: String },

    #[error("Plugin permission denied: {name} attempted {action}")]
    PermissionDenied { name: String, action: String },

    #[error("Plugin process error: {name} — {reason}")]
    ProcessError { name: String, reason: String },

    #[error("Plugin timeout: {name} after {timeout_ms}ms")]
    Timeout { name: String, timeout_ms: u64 },

    #[error("Plugin IPC error: {0}")]
    IpcError(String),

    #[error("Plugin lifecycle error: {from} → {to} is not a valid transition")]
    InvalidTransition { from: String, to: String },

    #[error("Plugin not enabled: {name}")]
    NotEnabled { name: String },

    #[error("Plugin tool not found: {plugin_name}.{tool_name}")]
    ToolNotFound {
        plugin_name: String,
        tool_name: String,
    },

    #[error("Plugin dependency not met: {name} requires {dependency}")]
    DependencyNotMet { name: String, dependency: String },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML parse error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Core error: {0}")]
    Core(#[from] compassbase_core::CoreError),
}

/// 插件系统 Result 类型
pub type Result<T> = std::result::Result<T, PluginError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_not_found() {
        let err = PluginError::NotFound {
            name: "my-plugin".to_string(),
        };
        assert_eq!(err.to_string(), "Plugin not found: my-plugin");
    }

    #[test]
    fn test_error_display_manifest_invalid() {
        let err = PluginError::ManifestInvalid {
            name: "my-plugin".to_string(),
            reason: "bad version".to_string(),
        };
        assert!(err.to_string().contains("bad version"));
    }

    #[test]
    fn test_error_display_invalid_transition() {
        let err = PluginError::InvalidTransition {
            from: "discovered".to_string(),
            to: "active".to_string(),
        };
        assert!(err.to_string().contains("discovered"));
        assert!(err.to_string().contains("active"));
    }

    #[test]
    fn test_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let plugin_err: PluginError = io_err.into();
        match plugin_err {
            PluginError::Io(_) => {}
            _ => panic!("Expected Io variant"),
        }
    }

    #[test]
    fn test_error_from_core() {
        let core_err = compassbase_core::CoreError::NotInitialized;
        let plugin_err: PluginError = core_err.into();
        match plugin_err {
            PluginError::Core(_) => {}
            _ => panic!("Expected Core variant"),
        }
    }
}
