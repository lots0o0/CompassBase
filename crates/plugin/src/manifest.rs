//! 插件清单类型与校验
//! 对齐 plugin-boundary.md §2 冻结的 Manifest Schema v1

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::error::{PluginError, Result};

/// 插件清单（对应 plugin.yaml）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct PluginManifest {
    /// API 版本，当前仅支持 "v1"
    pub api_version: String,
    /// 插件名称（kebab-case，全局唯一，1-64 字符）
    pub name: String,
    /// 语义化版本
    pub version: String,
    /// 一句话描述（1-256 字符）
    pub description: String,
    /// 作者
    #[serde(default)]
    pub author: Option<String>,
    /// 能力声明
    pub capabilities: Vec<Capability>,
    /// 依赖声明
    pub depends_on: DependsOn,
    /// 健康检查配置
    pub health_check: Option<HealthCheckConfig>,
    /// 运行模式
    pub runtime: RuntimeConfig,
    /// 权限声明
    pub permissions: Permissions,
}

/// 能力声明
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct Capability {
    /// 能力名称
    pub name: String,
    /// 能力描述
    pub description: String,
    /// 能力类型
    #[serde(rename = "type")]
    pub cap_type: CapabilityType,
    /// 提供的工具
    #[serde(default)]
    pub provides: Vec<ToolDef>,
}

/// 能力类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityType {
    Query,
    Analysis,
    Index,
}

/// 工具定义
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct ToolDef {
    /// 工具名称
    pub tool: String,
    /// 工具描述
    pub description: String,
    /// 工具参数
    #[serde(default)]
    pub parameters: Vec<ToolParam>,
}

/// 工具参数
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct ToolParam {
    /// 参数名称
    pub name: String,
    /// 参数类型（"string", "number", "boolean"）
    #[serde(rename = "type")]
    pub param_type: String,
    /// 是否必填
    #[serde(default)]
    pub required: bool,
}

/// 依赖声明
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct DependsOn {
    /// 最低 Core 版本要求（semver range）
    pub core_version: String,
    /// 依赖的其他插件
    #[serde(default)]
    pub plugins: Vec<String>,
}

/// 健康检查配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct HealthCheckConfig {
    /// 健康检查命令
    pub command: String,
    /// 超时时间（毫秒）
    pub timeout_ms: u64,
    /// 检查间隔（秒）
    #[serde(default = "default_interval_s")]
    pub interval_s: u64,
}

fn default_interval_s() -> u64 {
    60
}

/// 运行模式配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct RuntimeConfig {
    /// 运行模式
    pub mode: RuntimeMode,
    /// 运行命令（process 模式下为可执行文件路径）
    #[serde(default)]
    pub command: Option<String>,
}

/// 运行模式
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeMode {
    Process,
    Embedded,
    McpServer,
}

impl std::fmt::Display for RuntimeMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuntimeMode::Process => write!(f, "process"),
            RuntimeMode::Embedded => write!(f, "embedded"),
            RuntimeMode::McpServer => write!(f, "mcp-server"),
        }
    }
}

/// 权限声明
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct Permissions {
    /// 可读取的分区（必须显式声明）
    #[serde(default)]
    pub read_zones: Vec<String>,
    /// 可写入的分区（Phase 3 必须为空）
    #[serde(default)]
    pub write_zones: Vec<String>,
    /// 可订阅的事件
    #[serde(default)]
    pub subscribe_events: Vec<String>,
    /// 是否允许网络访问
    #[serde(default)]
    pub network: bool,
}

impl Default for Permissions {
    fn default() -> Self {
        Self {
            read_zones: Vec::new(),
            write_zones: Vec::new(),
            subscribe_events: Vec::new(),
            network: false,
        }
    }
}

/// 从 YAML 文件解析插件清单
pub fn parse_manifest(path: &Path) -> Result<PluginManifest> {
    let content = std::fs::read_to_string(path).map_err(|e| PluginError::Io(e))?;
    let manifest: PluginManifest =
        serde_yaml::from_str(&content).map_err(|e| PluginError::Yaml(e))?;
    Ok(manifest)
}

/// 从 YAML 字符串解析插件清单
pub fn parse_manifest_str(content: &str) -> Result<PluginManifest> {
    let manifest: PluginManifest =
        serde_yaml::from_str(content).map_err(|e| PluginError::Yaml(e))?;
    Ok(manifest)
}

/// 校验插件清单
pub fn validate_manifest(manifest: &PluginManifest) -> Result<()> {
    // api_version 必须为 "v1"
    if manifest.api_version != "v1" {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: format!("Unsupported api_version: '{}' (only 'v1' is supported)", manifest.api_version),
        });
    }

    // name 必须是 kebab-case，1-64 字符
    if !is_valid_plugin_name(&manifest.name) {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: "Plugin name must be kebab-case, 1-64 characters, start with lowercase letter".to_string(),
        });
    }

    // version 必须是有效 semver
    if semver::Version::parse(&manifest.version).is_err() {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: format!("Invalid semver version: '{}'", manifest.version),
        });
    }

    // description 1-256 字符
    if manifest.description.is_empty() || manifest.description.len() > 256 {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: "Description must be 1-256 characters".to_string(),
        });
    }

    // 至少 1 个 capability
    if manifest.capabilities.is_empty() {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: "At least one capability is required".to_string(),
        });
    }

    // 校验每个 capability
    for cap in &manifest.capabilities {
        if cap.name.is_empty() {
            return Err(PluginError::ManifestInvalid {
                name: manifest.name.clone(),
                reason: "Capability name cannot be empty".to_string(),
            });
        }
        for tool in &cap.provides {
            if tool.tool.is_empty() {
                return Err(PluginError::ManifestInvalid {
                    name: manifest.name.clone(),
                    reason: format!("Tool name cannot be empty in capability '{}'", cap.name),
                });
            }
        }
    }

    // depends_on.core_version 必须是有效 semver range
    if semver::VersionReq::parse(&manifest.depends_on.core_version).is_err() {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: format!(
                "Invalid semver range for core_version: '{}'",
                manifest.depends_on.core_version
            ),
        });
    }

    // health_check：如果提供则 command 和 timeout_ms 必填
    if let Some(hc) = &manifest.health_check {
        if hc.command.is_empty() {
            return Err(PluginError::ManifestInvalid {
                name: manifest.name.clone(),
                reason: "health_check.command cannot be empty".to_string(),
            });
        }
        if hc.timeout_ms == 0 {
            return Err(PluginError::ManifestInvalid {
                name: manifest.name.clone(),
                reason: "health_check.timeout_ms must be greater than 0".to_string(),
            });
        }
    }

    // runtime.mode: Phase 3 只支持 process
    if manifest.runtime.mode != RuntimeMode::Process {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: format!(
                "Unsupported runtime mode: '{}' (Phase 3 only supports 'process')",
                manifest.runtime.mode
            ),
        });
    }

    // process 模式需要 command 字段
    if manifest.runtime.mode == RuntimeMode::Process && manifest.runtime.command.is_none() {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: "runtime.command is required for process mode".to_string(),
        });
    }

    // permissions.read_zones 必须包含合法 zone 名
    let valid_zones = compassbase_core::ZONES;
    for zone in &manifest.permissions.read_zones {
        if !valid_zones.contains(&zone.as_str()) {
            return Err(PluginError::ManifestInvalid {
                name: manifest.name.clone(),
                reason: format!(
                    "Invalid read_zones zone: '{}' (valid zones: {:?})",
                    zone, valid_zones
                ),
            });
        }
    }

    // permissions.write_zones 必须为空（Phase 3 铁律）
    if !manifest.permissions.write_zones.is_empty() {
        return Err(PluginError::ManifestInvalid {
            name: manifest.name.clone(),
            reason: "write_zones must be empty in Phase 3 (plugins cannot modify rules)".to_string(),
        });
    }

    Ok(())
}

/// 校验插件名称格式：kebab-case，1-64 字符，以小写字母开头
fn is_valid_plugin_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 64 {
        return false;
    }
    // 必须以小写字母开头
    let first = name.chars().next().unwrap();
    if !first.is_ascii_lowercase() {
        return false;
    }
    // 只允许小写字母、数字、连字符
    name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.contains("--") // 不允许连续连字符
        && !name.ends_with('-') // 不允许以连字符结尾
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_manifest_yaml() -> &'static str {
        r#"
api_version: "v1"
name: "code-graph"
version: "0.1.0"
description: "Code graph analysis plugin"
author: "CompassBase Team"
capabilities:
  - name: "code-graph-query"
    description: "Query code graph relationships"
    type: "query"
    provides:
      - tool: "graph_query"
        description: "Query symbol call relationships"
        parameters:
          - name: "symbol"
            type: "string"
            required: true
depends_on:
  core_version: ">=0.1.0"
  plugins: []
health_check:
  command: "code-graph-health"
  timeout_ms: 5000
  interval_s: 60
runtime:
  mode: "process"
  command: "code-graph"
permissions:
  read_zones: ["identity", "constraints", "domains"]
  write_zones: []
  subscribe_events: ["on_check_complete"]
  network: false
"#
    }

    #[test]
    fn test_parse_valid_manifest() {
        let manifest = parse_manifest_str(valid_manifest_yaml()).unwrap();
        assert_eq!(manifest.api_version, "v1");
        assert_eq!(manifest.name, "code-graph");
        assert_eq!(manifest.version, "0.1.0");
        assert_eq!(manifest.capabilities.len(), 1);
        assert_eq!(manifest.capabilities[0].cap_type, CapabilityType::Query);
        assert_eq!(manifest.capabilities[0].provides.len(), 1);
        assert_eq!(manifest.runtime.mode, RuntimeMode::Process);
        assert_eq!(manifest.runtime.command, Some("code-graph".to_string()));
        assert_eq!(manifest.permissions.read_zones, vec!["identity", "constraints", "domains"]);
        assert!(manifest.permissions.write_zones.is_empty());
        assert!(!manifest.permissions.network);
    }

    #[test]
    fn test_validate_valid_manifest() {
        let manifest = parse_manifest_str(valid_manifest_yaml()).unwrap();
        assert!(validate_manifest(&manifest).is_ok());
    }

    #[test]
    fn test_reject_invalid_api_version() {
        let yaml = valid_manifest_yaml().replace("api_version: \"v1\"", "api_version: \"v2\"");
        let manifest = parse_manifest_str(&yaml).unwrap();
        let err = validate_manifest(&manifest).unwrap_err();
        match err {
            PluginError::ManifestInvalid { name, reason } => {
                assert_eq!(name, "code-graph");
                assert!(reason.contains("Unsupported api_version"));
            }
            _ => panic!("Expected ManifestInvalid error"),
        }
    }

    #[test]
    fn test_reject_empty_name() {
        let yaml = valid_manifest_yaml().replace("name: \"code-graph\"", "name: \"\"");
        let manifest = parse_manifest_str(&yaml).unwrap();
        assert!(validate_manifest(&manifest).is_err());
    }

    #[test]
    fn test_reject_uppercase_name() {
        let yaml = valid_manifest_yaml().replace("name: \"code-graph\"", "name: \"CodeGraph\"");
        let manifest = parse_manifest_str(&yaml).unwrap();
        assert!(validate_manifest(&manifest).is_err());
    }

    #[test]
    fn test_reject_name_with_underscores() {
        let yaml = valid_manifest_yaml().replace("name: \"code-graph\"", "name: \"code_graph\"");
        let manifest = parse_manifest_str(&yaml).unwrap();
        assert!(validate_manifest(&manifest).is_err());
    }

    #[test]
    fn test_reject_name_starting_with_digit() {
        let yaml = valid_manifest_yaml().replace("name: \"code-graph\"", "name: \"1code-graph\"");
        let manifest = parse_manifest_str(&yaml).unwrap();
        assert!(validate_manifest(&manifest).is_err());
    }

    #[test]
    fn test_reject_invalid_semver() {
        let yaml = valid_manifest_yaml().replace("version: \"0.1.0\"", "version: \"not-semver\"");
        let manifest = parse_manifest_str(&yaml).unwrap();
        let err = validate_manifest(&manifest).unwrap_err();
        match err {
            PluginError::ManifestInvalid { reason, .. } => {
                assert!(reason.contains("Invalid semver version"));
            }
            _ => panic!("Expected ManifestInvalid error"),
        }
    }

    #[test]
    fn test_reject_empty_capabilities() {
        let yaml = r#"
api_version: "v1"
name: "code-graph"
version: "0.1.0"
description: "No caps"
author: "Test"
capabilities: []
depends_on:
  core_version: ">=0.1.0"
  plugins: []
runtime:
  mode: "process"
  command: "test"
permissions:
  read_zones: ["identity"]
  write_zones: []
"#;
        let manifest = parse_manifest_str(yaml).unwrap();
        let err = validate_manifest(&manifest).unwrap_err();
        match err {
            PluginError::ManifestInvalid { reason, .. } => {
                assert!(reason.contains("At least one capability"));
            }
            _ => panic!("Expected ManifestInvalid error"),
        }
    }

    #[test]
    fn test_reject_unsupported_runtime_mode() {
        let yaml = valid_manifest_yaml()
            .replace("mode: \"process\"", "mode: \"embedded\"")
            .replace("command: \"code-graph\"", "");
        let manifest = parse_manifest_str(&yaml).unwrap();
        let err = validate_manifest(&manifest).unwrap_err();
        match err {
            PluginError::ManifestInvalid { reason, .. } => {
                assert!(reason.contains("Unsupported runtime mode"));
            }
            _ => panic!("Expected ManifestInvalid error"),
        }
    }

    #[test]
    fn test_reject_process_mode_without_command() {
        let yaml = valid_manifest_yaml().replace("  command: \"code-graph\"", "");
        let manifest = parse_manifest_str(&yaml).unwrap();
        let err = validate_manifest(&manifest).unwrap_err();
        match err {
            PluginError::ManifestInvalid { reason, .. } => {
                assert!(reason.contains("runtime.command is required"));
            }
            _ => panic!("Expected ManifestInvalid error"),
        }
    }

    #[test]
    fn test_reject_invalid_read_zones() {
        let yaml = valid_manifest_yaml()
            .replace("read_zones: [\"identity\", \"constraints\", \"domains\"]", "read_zones: [\"invalid-zone\"]");
        let manifest = parse_manifest_str(&yaml).unwrap();
        let err = validate_manifest(&manifest).unwrap_err();
        match err {
            PluginError::ManifestInvalid { reason, .. } => {
                assert!(reason.contains("Invalid read_zones zone"));
            }
            _ => panic!("Expected ManifestInvalid error"),
        }
    }

    #[test]
    fn test_reject_non_empty_write_zones() {
        let yaml = valid_manifest_yaml()
            .replace("write_zones: []", "write_zones: [\"constraints\"]");
        let manifest = parse_manifest_str(&yaml).unwrap();
        let err = validate_manifest(&manifest).unwrap_err();
        match err {
            PluginError::ManifestInvalid { reason, .. } => {
                assert!(reason.contains("write_zones must be empty"));
            }
            _ => panic!("Expected ManifestInvalid error"),
        }
    }

    #[test]
    fn test_reject_invalid_core_version_range() {
        let yaml = valid_manifest_yaml()
            .replace("core_version: \">=0.1.0\"", "core_version: \"not-a-range\"");
        let manifest = parse_manifest_str(&yaml).unwrap();
        let err = validate_manifest(&manifest).unwrap_err();
        match err {
            PluginError::ManifestInvalid { reason, .. } => {
                assert!(reason.contains("Invalid semver range"));
            }
            _ => panic!("Expected ManifestInvalid error"),
        }
    }

    #[test]
    fn test_valid_plugin_names() {
        assert!(is_valid_plugin_name("code-graph"));
        assert!(is_valid_plugin_name("a"));
        assert!(is_valid_plugin_name("my-plugin-123"));
        assert!(is_valid_plugin_name("security-scanner"));
    }

    #[test]
    fn test_invalid_plugin_names() {
        assert!(!is_valid_plugin_name(""));
        assert!(!is_valid_plugin_name("Code-Graph"));
        assert!(!is_valid_plugin_name("code_graph"));
        assert!(!is_valid_plugin_name("code--graph"));
        assert!(!is_valid_plugin_name("code-graph-"));
        assert!(!is_valid_plugin_name("1code-graph"));
        assert!(!is_valid_plugin_name(&"a".repeat(65)));
    }

    #[test]
    fn test_manifest_roundtrip_serialize_deserialize() {
        let manifest = parse_manifest_str(valid_manifest_yaml()).unwrap();
        let yaml = serde_yaml::to_string(&manifest).unwrap();
        let deserialized: PluginManifest = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(manifest, deserialized);
    }

    #[test]
    fn test_default_permissions() {
        let perms = Permissions::default();
        assert!(perms.read_zones.is_empty());
        assert!(perms.write_zones.is_empty());
        assert!(perms.subscribe_events.is_empty());
        assert!(!perms.network);
    }

    #[test]
    fn test_runtime_mode_display() {
        assert_eq!(RuntimeMode::Process.to_string(), "process");
        assert_eq!(RuntimeMode::Embedded.to_string(), "embedded");
        assert_eq!(RuntimeMode::McpServer.to_string(), "mcp-server");
    }
}
