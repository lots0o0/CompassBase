# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.1-dev] - 2026-07-21

### Added

#### Core Engine (`compassbase-core`)
- 项目初始化 — `compassbase init` 生成五分区目录结构（identity/workflow/constraints/context/domains）
- 规则冲突检测 — 基于内置规则引擎的静态检查，支持 Error/Warning/Info 三级严重度
- 上下文状态监控 — Token 估算、使用率阈值（Normal/Warn/Compact/Critical）、健康检查
- 会话备份 — 快照创建与列表，支持触发式与手动备份
- Agent 规则同步 — 将规则文件转换为 Agent 适配器配置（Claude Code / Cursor / Copilot / Cline / Windsurf / OpenCode）
- 配置管理 — `.compassrc` (TOML) 读写，支持 get/set/show
- 审计日志 — 记录 check/backup/sync/plugin/policy 等事件，支持查询与过滤
- 策略打包与分发 — bundle/apply/diff 三步工作流，含 SHA-256 校验和
- Frontmatter 规则解析 — YAML/Markdown 前置元数据，Zone 分区索引
- JSON Schema — audit-entry-v1、policy-bundle-v1

#### CLI (`compassbase-cli`)
- 完整命令行界面 — init / check / status / backup / sync / serve / config / plugin / audit / policy
- 双输出格式 — 文本（默认）和 JSON（`--json` 全局标志）
- Status watch 模式 — 持续监控上下文状态，支持 ASCII 条形图
- CI 模式 — `check --ci` 按退出码返回检测结果
- Sync dry-run — `sync --dry-run` 预览同步结果

#### MCP Server (`compassbase-mcp`)
- 9 个 MCP 工具 — check / status / backup / sync / list_rules / get_rule / audit / plugin_list / plugin_call
- 双传输模式 — stdio（默认）和 SSE/HTTP（`--transport sse --port 3000`）
- 兼容 Claude Code、Cursor、Copilot 等 AI Agent

#### Plugin System (`compassbase-plugin`)
- 插件发现 — 扫描 `plugins/` 目录下的 manifest
- 生命周期管理 — enable/disable/load/unload
- 进程 IPC — 子进程通信协议
- 健康检查 — 单插件/全量健康检查
- 查询接口 — 按名称/能力/工具查询

#### VS Code Extension
- 骨架实现 — extension.ts + 基础命令注册

#### Schema & Mapping
- JSON Schema 定义 — audit-entry-v1.json、policy-bundle-v1.json
- Agent 映射模板 — Claude Code / Cursor / Copilot / Cline / Windsurf / OpenCode

### Technical
- Rust workspace 架构 — 4 个 crate（core/cli/mcp/plugin）
- rmcp v2.2 MCP 协议实现
- axum SSE/HTTP 传输
- 静态优先设计 — 默认不调用 LLM，所有规则检查为本地静态分析

[0.0.1-dev]: https://github.com/compassbase/compassbase/releases/tag/v0.0.1-dev
