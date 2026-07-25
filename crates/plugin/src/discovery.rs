//! 插件发现：扫描 plugins/ 目录，解析和校验 manifest
//! 对齐 plugin-boundary.md §3.1 状态机 "discovered" 阶段

use std::path::Path;

use compassbase_core::config::CompassRc;

use crate::error::{PluginError, Result};
use crate::lifecycle::PluginInstance;
use crate::manifest::{parse_manifest, validate_manifest};

/// 扫描插件目录，发现所有合法插件
///
/// 扫描 `plugins_dir` 下的每个子目录，如果包含 `plugin.yaml` 则尝试解析。
/// 解析失败的插件会被跳过（不崩溃，铁律：插件失败不影响 Core）。
pub fn discover_plugins(plugins_dir: &Path) -> Result<Vec<PluginInstance>> {
    let mut instances = Vec::new();

    if !plugins_dir.exists() {
        tracing::info!("Plugins directory does not exist: {:?}", plugins_dir);
        return Ok(instances);
    }

    let entries = match std::fs::read_dir(plugins_dir) {
        Ok(entries) => entries,
        Err(e) => {
            tracing::warn!("Failed to read plugins directory {:?}: {}", plugins_dir, e);
            return Ok(instances);
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let manifest_path = path.join("plugin.yaml");
        if !manifest_path.exists() {
            tracing::debug!("Skipping directory {:?}: no plugin.yaml", path);
            continue;
        }

        match parse_manifest(&manifest_path) {
            Ok(manifest) => {
                let _plugin_name = manifest.name.clone();
                match validate_manifest(&manifest) {
                    Ok(()) => {
                        tracing::info!(
                            "Discovered plugin: {} v{} at {:?}",
                            manifest.name,
                            manifest.version,
                            path
                        );
                        let instance = PluginInstance::new(manifest, path);
                        instances.push(instance);
                    }
                    Err(e) => {
                        tracing::warn!(
                            "Plugin manifest validation failed for {:?}: {}",
                            manifest_path,
                            e
                        );
                    }
                }
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to parse plugin manifest {:?}: {}",
                    manifest_path,
                    e
                );
            }
        }
    }

    Ok(instances)
}

/// 加载已启用的插件
///
/// 1. 发现所有插件（Discovered 状态）
/// 2. 对每个插件执行 manifest 校验（→ Loaded 状态）
/// 3. 根据 config.plugins.enabled 列表或 auto_discover 设置启用插件（→ Enabled 状态）
pub fn load_enabled_plugins(
    project_dir: &Path,
    config: &CompassRc,
) -> Result<Vec<PluginInstance>> {
    let compassbase_dir = CompassRc::compassbase_dir(project_dir);
    let plugins_dir = resolve_plugins_dir(&compassbase_dir, config);

    let mut instances = discover_plugins(&plugins_dir)?;

    // Discovered → Loaded：所有已发现的插件都自动加载（manifest 已通过校验）
    for instance in &mut instances {
        instance
            .transition(crate::state::PluginState::Loaded)
            .map_err(|e| {
                PluginError::ProcessError {
                    name: instance.name().to_string(),
                    reason: format!("Failed to transition to Loaded: {}", e),
                }
            })?;
    }

    // 决定哪些插件应该启用
    let should_auto_enable = config.plugins.auto_discover.unwrap_or(false);
    let enabled_list = &config.plugins.enabled;

    for instance in &mut instances {
        let should_enable = should_auto_enable || enabled_list.contains(&instance.manifest.name);
        if should_enable {
            // 铁律：插件加载失败不阻塞 Core，仅记录警告
            match instance.transition(crate::state::PluginState::Enabled) {
                Ok(()) => {
                    tracing::info!("Enabled plugin: {}", instance.name());
                }
                Err(e) => {
                    tracing::warn!("Failed to enable plugin {}: {}", instance.name(), e);
                }
            }
        }
    }

    Ok(instances)
}

/// 解析插件目录路径
///
/// 如果 config.plugins.plugins_dir 有值则使用它（相对于 CompassBase 目录），
/// 否则默认使用 CompassBase/plugins/
fn resolve_plugins_dir(compassbase_dir: &Path, config: &CompassRc) -> std::path::PathBuf {
    match &config.plugins.plugins_dir {
        Some(dir) => compassbase_dir.join(dir),
        None => compassbase_dir.join("plugins"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::parse_manifest_str;
    use crate::state::PluginState;

    fn valid_manifest_yaml() -> &'static str {
        r#"
api_version: "v1"
name: "test-plugin"
version: "0.1.0"
description: "A test plugin"
capabilities:
  - name: "test-query"
    description: "Test query capability"
    type: "query"
    provides:
      - tool: "test_tool"
        description: "A test tool"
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
"#
    }

    #[test]
    fn test_discover_plugins_empty_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let plugins_dir = tmp.path().join("plugins");
        std::fs::create_dir_all(&plugins_dir).unwrap();

        let instances = discover_plugins(&plugins_dir).unwrap();
        assert!(instances.is_empty());
    }

    #[test]
    fn test_discover_plugins_nonexistent_dir() {
        let instances = discover_plugins(Path::new("/nonexistent/plugins")).unwrap();
        assert!(instances.is_empty());
    }

    #[test]
    fn test_discover_plugins_with_valid_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let plugin_dir = tmp.path().join("plugins").join("test-plugin");
        std::fs::create_dir_all(&plugin_dir).unwrap();

        std::fs::write(plugin_dir.join("plugin.yaml"), valid_manifest_yaml()).unwrap();

        let instances = discover_plugins(&tmp.path().join("plugins")).unwrap();
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].name(), "test-plugin");
        assert_eq!(instances[0].state, PluginState::Discovered);
    }

    #[test]
    fn test_discover_plugins_skips_invalid_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let plugin_dir = tmp.path().join("plugins").join("bad-plugin");
        std::fs::create_dir_all(&plugin_dir).unwrap();

        // 无效的 manifest（缺少必填字段）
        std::fs::write(plugin_dir.join("plugin.yaml"), "name: bad\n").unwrap();

        let instances = discover_plugins(&tmp.path().join("plugins")).unwrap();
        assert!(instances.is_empty());
    }

    #[test]
    fn test_discover_plugins_skips_unsupported_mode() {
        let tmp = tempfile::tempdir().unwrap();
        let plugin_dir = tmp.path().join("plugins").join("embedded-plugin");
        std::fs::create_dir_all(&plugin_dir).unwrap();

        let yaml = r#"
api_version: "v1"
name: "embedded-plugin"
version: "0.1.0"
description: "An embedded plugin"
capabilities:
  - name: "test"
    description: "Test"
    type: "query"
    provides: []
depends_on:
  core_version: ">=0.1.0"
runtime:
  mode: "embedded"
permissions:
  read_zones: ["identity"]
  write_zones: []
"#;
        std::fs::write(plugin_dir.join("plugin.yaml"), yaml).unwrap();

        let instances = discover_plugins(&tmp.path().join("plugins")).unwrap();
        // 应该被跳过，因为 embedded 模式不被支持
        assert!(instances.is_empty());
    }

    #[test]
    fn test_discover_plugins_skips_dir_without_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let plugin_dir = tmp.path().join("plugins").join("no-manifest");
        std::fs::create_dir_all(&plugin_dir).unwrap();
        // 不写入 plugin.yaml

        let instances = discover_plugins(&tmp.path().join("plugins")).unwrap();
        assert!(instances.is_empty());
    }

    #[test]
    fn test_discover_multiple_plugins() {
        let tmp = tempfile::tempdir().unwrap();
        let plugins_dir = tmp.path().join("plugins");

        // 创建两个插件
        for name in ["plugin-a", "plugin-b"] {
            let dir = plugins_dir.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            let yaml = valid_manifest_yaml().replace("test-plugin", name);
            std::fs::write(dir.join("plugin.yaml"), yaml).unwrap();
        }

        let instances = discover_plugins(&plugins_dir).unwrap();
        assert_eq!(instances.len(), 2);
    }

    #[test]
    fn test_load_enabled_plugins_with_explicit_list() {
        let tmp = tempfile::tempdir().unwrap();
        let compassbase_dir = tmp.path().join("CompassBase");
        let plugins_dir = compassbase_dir.join("plugins");
        let plugin_dir = plugins_dir.join("test-plugin");
        std::fs::create_dir_all(&plugin_dir).unwrap();
        std::fs::write(plugin_dir.join("plugin.yaml"), valid_manifest_yaml()).unwrap();

        // 创建 .compassrc
        let config = CompassRc::default_for_project("test");
        let config_content = config.to_toml().unwrap();
        std::fs::write(compassbase_dir.join(".compassrc"), config_content).unwrap();

        // 使用显式启用列表
        let mut config_with_plugin = config.clone();
        config_with_plugin.plugins.enabled = vec!["test-plugin".to_string()];

        let instances = load_enabled_plugins(tmp.path(), &config_with_plugin).unwrap();
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].state, PluginState::Enabled);
    }

    #[test]
    fn test_load_enabled_plugins_with_auto_discover() {
        let tmp = tempfile::tempdir().unwrap();
        let compassbase_dir = tmp.path().join("CompassBase");
        let plugins_dir = compassbase_dir.join("plugins");
        let plugin_dir = plugins_dir.join("test-plugin");
        std::fs::create_dir_all(&plugin_dir).unwrap();
        std::fs::write(plugin_dir.join("plugin.yaml"), valid_manifest_yaml()).unwrap();

        let config = CompassRc::default_for_project("test");
        let mut config_auto = config.clone();
        config_auto.plugins.auto_discover = Some(true);

        let instances = load_enabled_plugins(tmp.path(), &config_auto).unwrap();
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].state, PluginState::Enabled);
    }

    #[test]
    fn test_load_enabled_plugins_without_enable() {
        let tmp = tempfile::tempdir().unwrap();
        let compassbase_dir = tmp.path().join("CompassBase");
        let plugins_dir = compassbase_dir.join("plugins");
        let plugin_dir = plugins_dir.join("test-plugin");
        std::fs::create_dir_all(&plugin_dir).unwrap();
        std::fs::write(plugin_dir.join("plugin.yaml"), valid_manifest_yaml()).unwrap();

        let config = CompassRc::default_for_project("test");
        // auto_discover = false (默认), enabled = []

        let instances = load_enabled_plugins(tmp.path(), &config).unwrap();
        assert_eq!(instances.len(), 1);
        // 应该停留在 Loaded 状态
        assert_eq!(instances[0].state, PluginState::Loaded);
    }
}
