//! init 命令实现
//! 对齐 Phase 0 冻结的 schemas/init-output-v1.json

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::config::CompassRc;
use crate::error::{CoreError, Result};
use crate::frontmatter::Zone;
use crate::OUTPUT_VERSION;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct InitOutput {
    pub version: String,
    pub timestamp: String,
    pub project: ProjectInitInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct ProjectInitInfo {
    pub name: String,
    pub root: String,
    pub zones: Vec<ZoneInitInfo>,
    pub config_path: String,
    pub gitignore_updated: bool,
    pub mcp_configs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statusline_script_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct ZoneInitInfo {
    pub name: String,
    pub path: String,
    pub files: Vec<String>,
}

/// 示例规则模板
const TEMPLATE_TEAM_CONVENTIONS: &str = r#"---
id: team-conventions
zone: identity
priority: 2
scope: always
depends_on: []
conflicts_with: []
agent_filter:
  include: []
  exclude: []
tags: ["identity", "team"]
version: 1
last_modified: "{date}"
description: 团队共享开发约定与角色定义
---

# Team Conventions

## 概述

本文件定义团队的开发约定和协作规范。

## 编码约定

- 提交信息格式：`type(scope): description`
- 分支命名：`feature/`、`fix/`、`refactor/` 前缀
- 代码审查：至少 1 人 approve 后方可合并

## AI Agent 约定

- AI Agent 输出的代码必须经过人工审查
- AI Agent 不可修改 constraints 分区的规则
"#;

const TEMPLATE_DEV_FLOW: &str = r#"---
id: dev-flow
zone: workflow
priority: 3
scope: always
depends_on: ["team-conventions"]
conflicts_with: []
agent_filter:
  include: []
  exclude: []
tags: ["workflow", "development"]
version: 1
last_modified: "{date}"
description: 标准开发流程
---

# Development Flow

## 分支策略

- `main`：生产分支
- `develop`：开发集成分支
- `feature/*`：功能分支

## 开发流程

1. 从 develop 创建 feature 分支
2. 编码 + 测试
3. 运行 `compassbase check`
4. 提交 PR
5. 代码审查通过后合并
"#;

const TEMPLATE_TECH_STACK: &str = r#"---
id: tech-stack
zone: constraints
priority: 1
scope: always
depends_on: []
conflicts_with: []
agent_filter:
  include: []
  exclude: []
review_after: "{review_date}"
tags: ["constraints", "tech-stack", "p0"]
version: 1
last_modified: "{date}"
description: 项目技术栈约束
---

# Tech Stack

## 核心语言

- Rust ≥ 1.75（Core Engine、CLI、MCP Server）

## 禁止引入

- 不引入 Go
- 不引入 Python（核心链路）

## 版本约束

- 目标平台：macOS / Linux / Windows
"#;

const TEMPLATE_SESSION_MEMORY: &str = r#"---
id: session-memory
zone: context
priority: 5
scope: session
depends_on: []
conflicts_with: []
agent_filter:
  include: []
  exclude: []
tags: ["context", "auto-maintained"]
version: 1
last_modified: "{date}"
description: 会话运行时记忆（系统自动维护）
---

# Session Memory

> ⚠️ 本文件由 CompassBase 自动维护。

## 当前任务

（待填充）

## 已完成工作

（待填充）

## 关键约束

（待填充）

## 决策记录

（待填充）

## 当前状态

（待填充）

## 后续动作

（待填充）
"#;

const TEMPLATE_ARCHITECTURE_DECISIONS: &str = r#"---
id: architecture-decisions
zone: domains
priority: 4
scope: always
depends_on: ["tech-stack"]
conflicts_with: []
agent_filter:
  include: []
  exclude: []
tags: ["domains", "architecture", "adr"]
version: 1
last_modified: "{date}"
description: 架构决策记录
---

# Architecture Decisions

## ADR-001: 选择 Rust 作为核心语言

- **决策**：Rust 作为 Core Engine 主语言
- **原因**：类型安全、零运行时依赖、单二进制分发
- **日期**：{date}
"#;

/// 执行 init 命令
pub fn init_project(project_dir: &Path, project_name: &str) -> Result<InitOutput> {
    let compassbase_dir = project_dir.join("CompassBase");

    // 检查是否已初始化
    let config_path = compassbase_dir.join(".compassrc");
    if config_path.exists() {
        return Err(CoreError::ConfigParseFailed {
            reason: format!(
                "项目已在 {} 初始化（.compassrc 已存在）",
                config_path.display()
            ),
        });
    }

    // 创建目录结构
    std::fs::create_dir_all(&compassbase_dir)?;
    for zone in Zone::all() {
        let zone_dir = compassbase_dir.join(zone.as_dir());
        std::fs::create_dir_all(&zone_dir)?;
    }
    std::fs::create_dir_all(compassbase_dir.join("context").join("backup"))?;
    std::fs::create_dir_all(compassbase_dir.join("plugins"))?;
    std::fs::create_dir_all(compassbase_dir.join("docs"))?;

    // 生成示例规则文件
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let review_date = Utc::now()
        .checked_add_months(chrono::Months::new(3))
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "2027-01-01".to_string());

    let templates: Vec<(Zone, &str, &str)> = vec![
        (
            Zone::Identity,
            "team-conventions.md",
            TEMPLATE_TEAM_CONVENTIONS,
        ),
        (Zone::Workflow, "dev-flow.md", TEMPLATE_DEV_FLOW),
        (Zone::Constraints, "tech-stack.md", TEMPLATE_TECH_STACK),
        (Zone::Context, "session-memory.md", TEMPLATE_SESSION_MEMORY),
        (
            Zone::Domains,
            "architecture-decisions.md",
            TEMPLATE_ARCHITECTURE_DECISIONS,
        ),
    ];

    let mut zone_infos = Vec::new();

    for zone in Zone::all() {
        let zone_dir = compassbase_dir.join(zone.as_dir());
        let mut files = Vec::new();

        // 写入该分区的模板文件
        for (tmpl_zone, filename, content) in &templates {
            if *tmpl_zone == zone {
                let file_content = content
                    .replace("{date}", &today)
                    .replace("{review_date}", &review_date);
                let file_path = zone_dir.join(filename);
                std::fs::write(&file_path, file_content)?;
                files.push(filename.to_string());
            }
        }

        zone_infos.push(ZoneInitInfo {
            name: zone.to_string(),
            path: zone.as_dir().to_string(),
            files,
        });
    }

    // 写入 context-thresholds.yml
    let thresholds_content = r#"# 上下文阈值配置
version: 3

thresholds:
  warn: 0.8
  compact: 0.9
  critical: 0.95

token_estimation:
  strategy: "agent_statusline"
  # char_division 为回退策略（当 statusLine 缓存不可用时）
  fallback_strategy: "char_division"
  divisor: 3.5

statusline:
  enabled: true
  backup_trigger_mode: percentage
  backup_threshold: 0.90
  backup_threshold_tokens: 0
  auto_compact: false
  compact_trigger_mode: percentage
  compact_threshold: 0.98
  compact_threshold_tokens: 0

backup:
  auto_on_compact: true
  max_snapshots: 30
  cleanup_after_days: 30
"#;
    std::fs::write(
        compassbase_dir
            .join("context")
            .join("context-thresholds.yml"),
        thresholds_content,
    )?;

    // 写入 .compassrc
    let config = CompassRc::default_for_project(project_name);
    let config_content = config.to_toml()?;
    std::fs::write(&config_path, config_content)?;

    // 更新 .gitignore
    let gitignore_path = project_dir.join(".gitignore");
    let mut gitignore_content = String::new();
    if gitignore_path.exists() {
        gitignore_content = std::fs::read_to_string(&gitignore_path)?;
    }

    let entries_to_add = [
        "# CompassBase",
        "CompassBase/identity/personal-preferences.md",
        "CompassBase/context/backup/",
        "CompassBase/context/statusline-cache-*.json",
        ".mcp.json",
        "",
    ];

    let mut gitignore_updated = false;
    for entry in &entries_to_add {
        if !gitignore_content.contains(entry) {
            gitignore_content.push_str(entry);
            gitignore_content.push('\n');
            gitignore_updated = true;
        }
    }

    if gitignore_updated {
        std::fs::write(&gitignore_path, gitignore_content)?;
    }

    // 生成 MCP 客户端适配配置
    // .claude/settings.json — Claude Code 配置（含 statusLine）
    let claude_dir = project_dir.join(".claude");
    std::fs::create_dir_all(&claude_dir)?;
    let claude_settings_path = claude_dir.join("settings.json");
    // 如果已有 settings.json，合并 mcpServers；否则写入新配置
    let claude_settings = generate_claude_settings(&claude_settings_path);
    std::fs::write(&claude_settings_path, claude_settings)?;

    // 生成 statusLine 脚本到用户主目录（跨项目共享）
    let statusline_script_path = generate_statusline_script();

    // .cursor/mcp.json — Cursor 配置
    let cursor_dir = project_dir.join(".cursor");
    std::fs::create_dir_all(&cursor_dir)?;
    let cursor_mcp_path = cursor_dir.join("mcp.json");
    let cursor_mcp = generate_cursor_mcp(&cursor_mcp_path);
    std::fs::write(&cursor_mcp_path, cursor_mcp)?;

    // .mcp.json — 项目根目录（供 VSCode Claude Code 插件读取）
    let mcp_json_path = project_dir.join(".mcp.json");
    let mut mcp_configs_list = vec![
        ".claude/settings.json".to_string(),
        ".cursor/mcp.json".to_string(),
    ];
    if let Some(mcp_content) = generate_mcp_json(&mcp_json_path) {
        std::fs::write(&mcp_json_path, mcp_content)?;
        mcp_configs_list.push(".mcp.json".to_string());
    }

    Ok(InitOutput {
        version: OUTPUT_VERSION.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        project: ProjectInitInfo {
            name: project_name.to_string(),
            root: project_dir.to_string_lossy().to_string(),
            zones: zone_infos,
            config_path: "CompassBase/.compassrc".to_string(),
            gitignore_updated,
            mcp_configs: mcp_configs_list,
            statusline_script_path,
        },
    })
}

/// 生成 Claude Code 的 MCP + statusLine 配置
///
/// 如果已有 settings.json，合并 compassbase 到 mcpServers 并添加 statusLine；
/// 否则创建新的配置文件。
fn generate_claude_settings(existing_path: &Path) -> String {
    let compassbase_config = serde_json::json!({
        "command": "compassbase",
        "args": ["--project-dir", "${workspaceFolder}", "serve"],
        "env": {
            "COMPASSBASE_PROJECT_DIR": "${workspaceFolder}"
        }
    });

    let statusline_config = serde_json::json!({
        "type": "command",
        "command": "~/.claude/compassbase-statusline.sh",
        "refreshInterval": 5
    });

    if existing_path.exists() {
        if let Ok(content) = std::fs::read_to_string(existing_path) {
            if let Ok(mut settings) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(obj) = settings.as_object_mut() {
                    if !obj.contains_key("mcpServers") {
                        obj.insert("mcpServers".to_string(), serde_json::json!({}));
                    }
                    if let Some(servers) = obj.get_mut("mcpServers").and_then(|v| v.as_object_mut())
                    {
                        servers.insert("compassbase".to_string(), compassbase_config);
                    }
                    // 添加 statusLine 配置（不覆盖已有配置）
                    if !obj.contains_key("statusLine") {
                        obj.insert("statusLine".to_string(), statusline_config);
                    }
                    return serde_json::to_string_pretty(&settings)
                        .unwrap_or_else(|_| default_claude_settings());
                }
            }
        }
    }

    default_claude_settings()
}

fn default_claude_settings() -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "mcpServers": {
            "compassbase": {
                "command": "compassbase",
                "args": ["--project-dir", "${workspaceFolder}", "serve"],
                "env": {
                    "COMPASSBASE_PROJECT_DIR": "${workspaceFolder}"
                }
            }
        },
        "statusLine": {
            "type": "command",
            "command": "~/.claude/compassbase-statusline.sh",
            "refreshInterval": 5
        }
    }))
    .unwrap()
}

/// 生成 Cursor 的 MCP 配置
///
/// 如果已有 mcp.json，合并 compassbase 到 mcpServers；
/// 否则创建新的配置文件。
fn generate_cursor_mcp(existing_path: &Path) -> String {
    let compassbase_config = serde_json::json!({
        "command": "compassbase",
        "args": ["--project-dir", "${workspaceFolder}", "serve"],
        "env": {
            "COMPASSBASE_PROJECT_DIR": "${workspaceFolder}"
        }
    });

    if existing_path.exists() {
        if let Ok(content) = std::fs::read_to_string(existing_path) {
            if let Ok(mut settings) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(obj) = settings.as_object_mut() {
                    if !obj.contains_key("mcpServers") {
                        obj.insert("mcpServers".to_string(), serde_json::json!({}));
                    }
                    if let Some(servers) = obj.get_mut("mcpServers").and_then(|v| v.as_object_mut())
                    {
                        servers.insert("compassbase".to_string(), compassbase_config);
                    }
                    return serde_json::to_string_pretty(&settings)
                        .unwrap_or_else(|_| default_cursor_mcp());
                }
            }
        }
    }

    default_cursor_mcp()
}

fn default_cursor_mcp() -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "mcpServers": {
            "compassbase": {
                "command": "compassbase",
                "args": ["--project-dir", "${workspaceFolder}", "serve"],
                "env": {
                    "COMPASSBASE_PROJECT_DIR": "${workspaceFolder}"
                }
            }
        }
    }))
    .unwrap()
}

/// 生成项目根目录的 .mcp.json（供 VSCode Claude Code 插件读取）
///
/// 如果已有 .mcp.json，不覆盖；否则从当前二进制路径推导 command。
/// 返回 None 表示已存在或无法获取二进制路径。
fn generate_mcp_json(existing_path: &Path) -> Option<String> {
    // 已存在时不覆盖
    if existing_path.exists() {
        return None;
    }

    // 从当前二进制路径推导 command
    let binary_path = std::env::current_exe().ok()?;
    let binary_str = binary_path.to_string_lossy().to_string();

    let mcp_config = serde_json::json!({
        "mcpServers": {
            "compassbase": {
                "type": "stdio",
                "command": binary_str,
                "args": ["--project-dir", "${workspaceFolder}", "serve"],
                "env": {
                    "COMPASSBASE_PROJECT_DIR": "${workspaceFolder}"
                }
            }
        }
    });

    Some(serde_json::to_string_pretty(&mcp_config).unwrap())
}

/// 生成 statusLine 脚本到用户主目录
///
/// 将内嵌的 compassbase-statusline.sh 写入 `~/.claude/compassbase-statusline.sh`。
/// 返回脚本路径。如果写入失败，返回 None。
fn generate_statusline_script() -> Option<String> {
    let home_dir = dirs::home_dir()?;
    let claude_dir = home_dir.join(".claude");
    let script_path = claude_dir.join("compassbase-statusline.sh");

    // 内嵌的 statusLine 脚本内容
    let script_content = include_str!("../../../scripts/compassbase-statusline.sh");

    // 确保目录存在
    if let Err(e) = std::fs::create_dir_all(&claude_dir) {
        tracing::warn!("Failed to create ~/.claude/ directory: {}", e);
        return None;
    }

    // 写入脚本
    if let Err(e) = std::fs::write(&script_path, script_content) {
        tracing::warn!("Failed to write statusline script: {}", e);
        return None;
    }

    // 设置可执行权限（Unix only）
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(e) =
            std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o755))
        {
            tracing::warn!("Failed to set script permissions: {}", e);
        }
    }

    Some(script_path.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_init_creates_structure() {
        let tmp = TempDir::new().unwrap();
        let result = init_project(tmp.path(), "test-project");

        assert!(result.is_ok());
        let output = result.unwrap();
        assert_eq!(output.version, "1.0");
        assert_eq!(output.project.name, "test-project");
        assert_eq!(output.project.zones.len(), 5);

        // 验证目录已创建
        for zone in Zone::all() {
            let zone_dir = tmp.path().join("CompassBase").join(zone.as_dir());
            assert!(zone_dir.exists(), "分区目录 {} 应存在", zone.as_dir());
        }

        // 验证配置文件已创建
        assert!(tmp.path().join("CompassBase").join(".compassrc").exists());

        // 验证模板文件已创建
        assert!(tmp
            .path()
            .join("CompassBase")
            .join("identity")
            .join("team-conventions.md")
            .exists());
    }

    #[test]
    fn test_init_fails_if_already_initialized() {
        let tmp = TempDir::new().unwrap();
        init_project(tmp.path(), "test").unwrap();
        let result = init_project(tmp.path(), "test");
        assert!(result.is_err());
    }

    #[test]
    fn test_init_generates_mcp_configs() {
        let tmp = TempDir::new().unwrap();
        let result = init_project(tmp.path(), "test-project");
        assert!(result.is_ok());

        let output = result.unwrap();

        // 验证 mcp_configs 字段至少包含两个配置（.mcp.json 可能因测试环境无法获取二进制路径而未生成）
        assert!(output.project.mcp_configs.len() >= 2);
        assert!(output
            .project
            .mcp_configs
            .contains(&".claude/settings.json".to_string()));
        assert!(output
            .project
            .mcp_configs
            .contains(&".cursor/mcp.json".to_string()));

        // 验证 .claude/settings.json 已创建且内容正确
        let claude_settings_path = tmp.path().join(".claude").join("settings.json");
        assert!(
            claude_settings_path.exists(),
            ".claude/settings.json 应存在"
        );
        let claude_content: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&claude_settings_path).unwrap()).unwrap();
        assert!(claude_content.get("mcpServers").is_some());
        assert!(claude_content["mcpServers"].get("compassbase").is_some());
        assert_eq!(
            claude_content["mcpServers"]["compassbase"]["command"],
            "compassbase"
        );

        // 验证 .cursor/mcp.json 已创建且内容正确
        let cursor_mcp_path = tmp.path().join(".cursor").join("mcp.json");
        assert!(cursor_mcp_path.exists(), ".cursor/mcp.json 应存在");
        let cursor_content: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&cursor_mcp_path).unwrap()).unwrap();
        assert!(cursor_content.get("mcpServers").is_some());
        assert!(cursor_content["mcpServers"].get("compassbase").is_some());
        assert_eq!(
            cursor_content["mcpServers"]["compassbase"]["command"],
            "compassbase"
        );
    }

    #[test]
    fn test_generate_claude_settings_merges_existing() {
        let tmp = TempDir::new().unwrap();
        let settings_path = tmp.path().join(".claude").join("settings.json");
        std::fs::create_dir_all(settings_path.parent().unwrap()).unwrap();

        // 写入已有配置
        let existing = serde_json::json!({
            "mcpServers": {
                "other-server": {
                    "command": "other"
                }
            }
        });
        std::fs::write(
            &settings_path,
            serde_json::to_string_pretty(&existing).unwrap(),
        )
        .unwrap();

        let result = generate_claude_settings(&settings_path);
        let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();

        // 应保留已有 server 并添加 compassbase
        assert!(parsed["mcpServers"].get("other-server").is_some());
        assert!(parsed["mcpServers"].get("compassbase").is_some());
        assert_eq!(
            parsed["mcpServers"]["compassbase"]["command"],
            "compassbase"
        );
    }

    #[test]
    fn test_generate_cursor_mcp_creates_default() {
        let tmp = TempDir::new().unwrap();
        let mcp_path = tmp.path().join(".cursor").join("mcp.json");

        // 路径不存在时应返回默认配置
        let result = generate_cursor_mcp(&mcp_path);
        let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        assert!(parsed["mcpServers"].get("compassbase").is_some());
        assert_eq!(
            parsed["mcpServers"]["compassbase"]["command"],
            "compassbase"
        );
        assert_eq!(
            parsed["mcpServers"]["compassbase"]["args"],
            serde_json::json!(["--project-dir", "${workspaceFolder}", "serve"])
        );
    }

    #[test]
    fn test_generate_mcp_json_creates_new() {
        let tmp = TempDir::new().unwrap();
        let mcp_path = tmp.path().join(".mcp.json");

        // 路径不存在时应生成新配置
        let result = generate_mcp_json(&mcp_path);
        // 在测试环境中 current_exe() 通常可用
        if let Some(content) = result {
            let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
            assert!(parsed["mcpServers"].get("compassbase").is_some());
            assert_eq!(parsed["mcpServers"]["compassbase"]["type"], "stdio");
            assert_eq!(
                parsed["mcpServers"]["compassbase"]["args"],
                serde_json::json!(["--project-dir", "${workspaceFolder}", "serve"])
            );
            // command 应为绝对路径（非空字符串）
            let cmd = parsed["mcpServers"]["compassbase"]["command"]
                .as_str()
                .unwrap();
            assert!(!cmd.is_empty(), "command 应为非空绝对路径");
        }
    }

    #[test]
    fn test_generate_mcp_json_skips_existing() {
        let tmp = TempDir::new().unwrap();
        let mcp_path = tmp.path().join(".mcp.json");

        // 创建已有文件
        std::fs::write(&mcp_path, "{}").unwrap();

        // 已存在时应返回 None（不覆盖）
        let result = generate_mcp_json(&mcp_path);
        assert!(result.is_none(), "已有 .mcp.json 时不应覆盖");
    }
}
