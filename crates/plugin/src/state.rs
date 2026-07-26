//! 插件生命周期状态定义
//! 对齐 plugin-boundary.md §3 生命周期状态机

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 插件生命周期状态
///
/// ```text
///   discovered → loaded → enabled → (idle/active) → disabled → unloaded
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginState {
    /// 插件目录中发现 plugin.yaml
    Discovered,
    /// manifest 解析和校验完成
    Loaded,
    /// 插件可被调用
    Enabled,
    /// enabled + 无活跃调用
    Idle,
    /// 正在执行任务
    Active,
    /// 用户禁用或健康检查失败
    Disabled,
    /// 插件卸载，资源释放
    Unloaded,
}

impl PluginState {
    /// 是否允许调用工具
    pub fn is_callable(&self) -> bool {
        matches!(
            self,
            PluginState::Enabled | PluginState::Idle | PluginState::Active
        )
    }

    /// 是否为活跃状态（可恢复）
    pub fn is_active_state(&self) -> bool {
        matches!(
            self,
            PluginState::Enabled | PluginState::Idle | PluginState::Active
        )
    }

    /// 是否为终止状态
    pub fn is_terminal(&self) -> bool {
        matches!(self, PluginState::Unloaded)
    }
}

impl std::fmt::Display for PluginState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PluginState::Discovered => write!(f, "discovered"),
            PluginState::Loaded => write!(f, "loaded"),
            PluginState::Enabled => write!(f, "enabled"),
            PluginState::Idle => write!(f, "idle"),
            PluginState::Active => write!(f, "active"),
            PluginState::Disabled => write!(f, "disabled"),
            PluginState::Unloaded => write!(f, "unloaded"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_serialization() {
        assert_eq!(
            serde_json::to_string(&PluginState::Discovered).unwrap(),
            "\"discovered\""
        );
        assert_eq!(
            serde_json::to_string(&PluginState::Enabled).unwrap(),
            "\"enabled\""
        );
        assert_eq!(
            serde_json::to_string(&PluginState::Active).unwrap(),
            "\"active\""
        );
    }

    #[test]
    fn test_state_deserialization() {
        assert_eq!(
            serde_json::from_str::<PluginState>("\"discovered\"").unwrap(),
            PluginState::Discovered
        );
        assert_eq!(
            serde_json::from_str::<PluginState>("\"loaded\"").unwrap(),
            PluginState::Loaded
        );
        assert_eq!(
            serde_json::from_str::<PluginState>("\"unloaded\"").unwrap(),
            PluginState::Unloaded
        );
    }

    #[test]
    fn test_is_callable() {
        assert!(PluginState::Enabled.is_callable());
        assert!(PluginState::Idle.is_callable());
        assert!(PluginState::Active.is_callable());
        assert!(!PluginState::Discovered.is_callable());
        assert!(!PluginState::Loaded.is_callable());
        assert!(!PluginState::Disabled.is_callable());
        assert!(!PluginState::Unloaded.is_callable());
    }

    #[test]
    fn test_is_active_state() {
        assert!(PluginState::Enabled.is_active_state());
        assert!(PluginState::Idle.is_active_state());
        assert!(PluginState::Active.is_active_state());
        assert!(!PluginState::Discovered.is_active_state());
        assert!(!PluginState::Loaded.is_active_state());
        assert!(!PluginState::Disabled.is_active_state());
        assert!(!PluginState::Unloaded.is_active_state());
    }

    #[test]
    fn test_is_terminal() {
        assert!(PluginState::Unloaded.is_terminal());
        assert!(!PluginState::Disabled.is_terminal());
        assert!(!PluginState::Enabled.is_terminal());
    }

    #[test]
    fn test_display() {
        assert_eq!(PluginState::Discovered.to_string(), "discovered");
        assert_eq!(PluginState::Loaded.to_string(), "loaded");
        assert_eq!(PluginState::Enabled.to_string(), "enabled");
        assert_eq!(PluginState::Idle.to_string(), "idle");
        assert_eq!(PluginState::Active.to_string(), "active");
        assert_eq!(PluginState::Disabled.to_string(), "disabled");
        assert_eq!(PluginState::Unloaded.to_string(), "unloaded");
    }
}
