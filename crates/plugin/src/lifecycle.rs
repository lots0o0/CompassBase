//! 插件生命周期管理
//! 对齐 plugin-boundary.md §3 状态机转换规则

use chrono::Utc;
use std::path::PathBuf;

use crate::error::{PluginError, Result};
use crate::manifest::PluginManifest;
use crate::process::PluginProcess;
use crate::state::PluginState;

/// 插件实例：运行时状态 + manifest
#[derive(Debug)]
pub struct PluginInstance {
    /// 插件清单
    pub manifest: PluginManifest,
    /// 当前状态
    pub state: PluginState,
    /// 插件目录（如 CompassBase/plugins/code-graph/）
    pub plugin_dir: PathBuf,
    /// 连续健康检查失败次数
    pub health_failures: u32,
    /// 上次健康检查时间
    pub last_health_check: Option<chrono::DateTime<Utc>>,
    /// 进程句柄（仅在 Enabled/Idle/Active 状态）
    pub process: Option<PluginProcess>,
}

/// 连续健康检查失败的上限，超过则自动禁用
const MAX_HEALTH_FAILURES: u32 = 3;

/// 连续健康检查失败的上限
pub fn max_health_failures() -> u32 {
    MAX_HEALTH_FAILURES
}

impl PluginInstance {
    /// 从已发现的插件目录创建实例（状态为 Discovered）
    pub fn new(manifest: PluginManifest, plugin_dir: PathBuf) -> Self {
        Self {
            manifest,
            state: PluginState::Discovered,
            plugin_dir,
            health_failures: 0,
            last_health_check: None,
            process: None,
        }
    }

    /// 检查是否可以转换到目标状态
    pub fn can_transition_to(&self, target: PluginState) -> bool {
        matches!(
            (&self.state, &target),
            // Discovered → Loaded: manifest 校验通过
            (PluginState::Discovered, PluginState::Loaded)
            // Loaded → Enabled: 依赖满足 + 用户启用
            | (PluginState::Loaded, PluginState::Enabled)
            // Enabled → Idle: 进入空闲
            | (PluginState::Enabled, PluginState::Idle)
            // Idle → Active: 开始执行
            | (PluginState::Idle, PluginState::Active)
            // Active → Idle: 执行完成
            | (PluginState::Active, PluginState::Idle)
            // Enabled → Active: 直接进入执行
            | (PluginState::Enabled, PluginState::Active)
            // Active → Enabled: 执行完成
            | (PluginState::Active, PluginState::Enabled)
            // Enabled/Idle → Disabled: 用户禁用或健康检查失败
            | (PluginState::Enabled, PluginState::Disabled)
            | (PluginState::Idle, PluginState::Disabled)
            | (PluginState::Active, PluginState::Disabled)
            // Disabled → Enabled: 用户重新启用 + 健康检查通过
            | (PluginState::Disabled, PluginState::Enabled)
            // Loaded/Disabled → Unloaded: 关闭或卸载
            | (PluginState::Loaded, PluginState::Unloaded)
            | (PluginState::Disabled, PluginState::Unloaded)
            // Enabled/Idle/Active → Unloaded: 也可以直接卸载
            | (PluginState::Enabled, PluginState::Unloaded)
            | (PluginState::Idle, PluginState::Unloaded)
            | (PluginState::Active, PluginState::Unloaded)
        )
    }

    /// 执行状态转换
    pub fn transition(&mut self, target: PluginState) -> Result<()> {
        if !self.can_transition_to(target) {
            return Err(PluginError::InvalidTransition {
                from: self.state.to_string(),
                to: target.to_string(),
            });
        }
        self.state = target;
        Ok(())
    }

    /// 记录一次健康检查成功
    pub fn record_health_success(&mut self) {
        self.health_failures = 0;
        self.last_health_check = Some(Utc::now());
    }

    /// 记录一次健康检查失败，返回是否应自动禁用
    pub fn record_health_failure(&mut self) -> bool {
        self.health_failures += 1;
        self.last_health_check = Some(Utc::now());
        self.health_failures >= MAX_HEALTH_FAILURES
    }

    /// 获取插件名称
    pub fn name(&self) -> &str {
        &self.manifest.name
    }

    /// 获取插件版本
    pub fn version(&self) -> &str {
        &self.manifest.version
    }

    /// 获取所有工具名
    pub fn tool_names(&self) -> Vec<String> {
        self.manifest
            .capabilities
            .iter()
            .flat_map(|cap| cap.provides.iter().map(|t| t.tool.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::*;

    fn test_manifest() -> PluginManifest {
        let yaml = r#"
api_version: "v1"
name: "test-plugin"
version: "0.1.0"
description: "Test plugin"
capabilities:
  - name: "test-query"
    description: "Test query"
    type: "query"
    provides:
      - tool: "test_tool"
        description: "Test tool"
        parameters:
          - name: "input"
            type: "string"
            required: true
depends_on:
  core_version: ">=0.1.0"
  plugins: []
runtime:
  mode: "process"
  command: "test-plugin"
permissions:
  read_zones: ["identity"]
  write_zones: []
"#;
        parse_manifest_str(yaml).unwrap()
    }

    #[test]
    fn test_new_instance_is_discovered() {
        let manifest = test_manifest();
        let instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));
        assert_eq!(instance.state, PluginState::Discovered);
        assert_eq!(instance.health_failures, 0);
        assert!(instance.last_health_check.is_none());
        assert!(instance.process.is_none());
    }

    #[test]
    fn test_valid_transitions() {
        let manifest = test_manifest();
        let mut instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));

        // Discovered → Loaded
        assert!(instance.can_transition_to(PluginState::Loaded));
        instance.transition(PluginState::Loaded).unwrap();

        // Loaded → Enabled
        assert!(instance.can_transition_to(PluginState::Enabled));
        instance.transition(PluginState::Enabled).unwrap();

        // Enabled → Idle
        assert!(instance.can_transition_to(PluginState::Idle));
        instance.transition(PluginState::Idle).unwrap();

        // Idle → Active
        assert!(instance.can_transition_to(PluginState::Active));
        instance.transition(PluginState::Active).unwrap();

        // Active → Idle
        assert!(instance.can_transition_to(PluginState::Idle));
        instance.transition(PluginState::Idle).unwrap();

        // Idle → Disabled
        assert!(instance.can_transition_to(PluginState::Disabled));
        instance.transition(PluginState::Disabled).unwrap();

        // Disabled → Enabled
        assert!(instance.can_transition_to(PluginState::Enabled));
        instance.transition(PluginState::Enabled).unwrap();

        // Enabled → Unloaded
        assert!(instance.can_transition_to(PluginState::Unloaded));
        instance.transition(PluginState::Unloaded).unwrap();
    }

    #[test]
    fn test_invalid_transitions() {
        let manifest = test_manifest();
        let mut instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));

        // Discovered → Enabled (必须先经过 Loaded)
        assert!(!instance.can_transition_to(PluginState::Enabled));
        assert!(instance.transition(PluginState::Enabled).is_err());

        // Discovered → Active
        assert!(!instance.can_transition_to(PluginState::Active));

        // Discovered → Unloaded
        assert!(!instance.can_transition_to(PluginState::Unloaded));
    }

    #[test]
    fn test_disabled_to_loaded_invalid() {
        let manifest = test_manifest();
        let mut instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));
        instance.state = PluginState::Disabled;

        // Disabled → Loaded 不合法
        assert!(!instance.can_transition_to(PluginState::Loaded));
    }

    #[test]
    fn test_unloaded_is_terminal() {
        let manifest = test_manifest();
        let mut instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));
        instance.state = PluginState::Unloaded;

        // Unloaded → 任何状态都不合法
        assert!(!instance.can_transition_to(PluginState::Discovered));
        assert!(!instance.can_transition_to(PluginState::Loaded));
        assert!(!instance.can_transition_to(PluginState::Enabled));
    }

    #[test]
    fn test_health_failure_auto_disable() {
        let manifest = test_manifest();
        let mut instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));
        instance.state = PluginState::Enabled;

        // 前 2 次失败不应自动禁用
        assert!(!instance.record_health_failure());
        assert!(!instance.record_health_failure());
        assert_eq!(instance.health_failures, 2);

        // 第 3 次失败应触发自动禁用
        assert!(instance.record_health_failure());
        assert_eq!(instance.health_failures, 3);
    }

    #[test]
    fn test_health_success_resets_failures() {
        let manifest = test_manifest();
        let mut instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));

        instance.record_health_failure();
        instance.record_health_failure();
        assert_eq!(instance.health_failures, 2);

        instance.record_health_success();
        assert_eq!(instance.health_failures, 0);
        assert!(instance.last_health_check.is_some());
    }

    #[test]
    fn test_tool_names() {
        let manifest = test_manifest();
        let instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));
        assert_eq!(instance.tool_names(), vec!["test_tool"]);
    }

    #[test]
    fn test_name_and_version() {
        let manifest = test_manifest();
        let instance = PluginInstance::new(manifest, PathBuf::from("/tmp/test-plugin"));
        assert_eq!(instance.name(), "test-plugin");
        assert_eq!(instance.version(), "0.1.0");
    }
}
