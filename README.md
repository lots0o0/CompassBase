# CompassBase

<p align="center">
  <b>AI Agent Runtime Governance Infrastructure</b><br>
  <sub>Local-first · Protocol-first · AI-light · Plugin-first</sub>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
  <a href="#"><img src="https://img.shields.io/badge/version-0.0.1--dev-blue" alt="Version"></a>
  <a href="#"><img src="https://img.shields.io/badge/Rust-1.75%2B-orange.svg" alt="Rust"></a>
  <a href="#"><img src="https://img.shields.io/badge/MCP-v2.2-green.svg" alt="MCP"></a>
  <a href="#"><img src="https://img.shields.io/badge/status-active-success.svg" alt="Status"></a>
</p>

<p align="center">
  <a href="#what-is-compassbase">What</a> ·
  <a href="#key-features">Features</a> ·
  <a href="#agent-compatibility">Compatibility</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#feature-status">Status</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#contributing">Contributing</a>
</p>

---

## What is CompassBase?

AI coding agents are great at writing code, but **who's keeping an eye on them**? As teams scale their AI usage, they hit the same problems:

- Rules scattered across `.cursor/rules/`, `CLAUDE.md`, `.github/copilot-instructions.md` — no single source of truth
- No visibility into context window usage — sessions silently approach limits
- No governance — which rules fired? which were violated? who changed what?

CompassBase solves this with a **local-first governance layer** that sits between your team and any AI coding agent.

```
Your Team's Rules (one source)
        │
   CompassBase
        │
   ┌────┼────┬──────────┬──────────┐
   ▼    ▼    ▼          ▼          ▼
Cursor  Copilot  Windsurf  Cline  OpenCode
```

## Key Features

| Feature | Description |
|---------|-------------|
| **Rule Conflict Detection** | Static analysis across 5 zones (identity, workflow, constraints, context, domains) — zero LLM calls |
| **Context Monitoring** | Real-time token tracking, usage thresholds (Normal → Warn → Compact → Critical), health checks |
| **Session Backup** | Automatic snapshots at configurable thresholds, manual backup, snapshot listing |
| **Multi-Agent Sync** | One `sync` command exports rules to all supported agent formats |
| **MCP Server** | 9 MCP tools accessible from any MCP-compatible agent via stdio or SSE/HTTP |
| **Plugin System** | Discovery, lifecycle management, process IPC, health checks for custom extensions |
| **Policy Distribution** | Bundle → Apply → Diff workflow with SHA-256 checksums for team governance |
| **Audit Trail** | Immutable log of all check/backup/sync/plugin/policy events, queryable and filterable |
| **VS Code Extension** | Sidebar rule tree, status bar integration, context monitoring in-editor |

## Agent Compatibility

| Agent | Format | Sync Target | Status |
|-------|--------|-------------|--------|
| Cursor | `.mdc` | `.cursor/rules/compassbase.mdc` | ✅ Supported |
| Copilot | Markdown | `.github/copilot-instructions.md` | ✅ Supported |
| Windsurf | Markdown | `.windsurfrules` | ✅ Supported |
| Cline | Markdown | `.clinerules` | ✅ Supported |
| OpenCode | Markdown | `OPENCODE.md` | ✅ Supported |
| Claude Code* | Markdown | `CLAUDE.md` | ✅ Supported |

> *Claude Code is a registered trademark of Anthropic. CompassBase is not affiliated with Anthropic.


## Quick Start

### Prerequisites

- Rust ≥ 1.75

### Install

```bash
# From source
git clone https://github.com/compassbase/compassbase.git
cd compassbase
cargo build --release

# Or via cargo
cargo install --git https://github.com/compassbase/compassbase
```

### Initialize a Project

```bash
cd your-project
compassbase init --name my-project
```

### Everyday Commands

```bash
compassbase check              # Check rules for conflicts
compassbase status             # View context health
compassbase sync --all         # Sync rules to all agents
compassbase backup             # Create a session snapshot
```

### MCP Server

```bash
compassbase serve              # Start MCP server (stdio)
```

Then configure in your agent's MCP settings:

```json
{
  "mcpServers": {
    "compassbase": {
      "command": "compassbase",
      "args": ["serve"]
    }
  }
}
```

## Feature Status

| Feature | Status | Since |
|---------|--------|-------|
| `init` — project scaffolding | ✅ Stable | 0.0.1-dev |
| `check` — rule conflict detection | ✅ Stable | 0.0.1-dev |
| `status` — context monitoring | ✅ Stable | 0.0.1-dev |
| `backup` — session snapshots | ✅ Stable | 0.0.1-dev |
| `sync` — multi-agent rule export | ✅ Stable | 0.0.1-dev |
| `audit` — event logging & query | ✅ Stable | 0.0.1-dev |
| `policy` — bundle/apply/diff | ✅ Stable | 0.0.1-dev |
| `config` — `.compassrc` management | ✅ Stable | 0.0.1-dev |
| `plugin` — plugin lifecycle | ✅ Stable | 0.0.1-dev |
| `serve` — MCP server (9 tools) | ✅ Stable | 0.0.1-dev |
| Rule tree sidebar | 🚧 In Progress | — |
| Status bar integration | 🚧 In Progress | — |
| Context auto-compact trigger | 🚧 In Progress | — |
| Web dashboard | 📋 Planned | — |
| Team analytics | 📋 Planned | — |

## MCP Tools

| Tool | Category | Description |
|------|----------|-------------|
| `compassbase_check` | Core | Run rule conflict detection |
| `compassbase_status` | Core | Query context window health |
| `compassbase_backup` | Core | Create or list session snapshots |
| `compassbase_sync` | Core | Sync rules to agent format |
| `compassbase_list_rules` | Query | List rules with zone/priority filter |
| `compassbase_get_rule` | Query | Get single rule detail |
| `compassbase_audit` | Audit | Query audit log with filters |
| `compassbase_plugin_list` | Plugin | List installed plugins & status |
| `compassbase_plugin_call` | Plugin | Invoke a plugin tool |

## Architecture

```
┌─────────────────────────────────────────────────┐
│                   compassbase                   │
├───────────┬───────────┬───────────┬─────────────┤
│    CLI    │ MCP Server│  Plugin   │ VS Code Ext │
│  (clap)   │  (rmcp)   │  System   │  (WIP)      │
├───────────┴───────────┴───────────┴─────────────┤
│                  Core Engine                    │
│  ┌─────────┐ ┌────────┐ ┌──────┐ ┌───────────┐  │
│  │  Rules  │ │ Status │ │Backup│ │  Policy   │  │
│  │ Engine  │ │Monitor │ │System│ │  Engine   │  │
│  └─────────┘ └────────┘ └──────┘ └───────────┘  │
│  ┌─────────┐ ┌────────┐ ┌──────────────────────┐│
│  │  Audit  │ │  Sync  │ │   Config Manager     ││
│  │  Trail  │ │ Engine │ │   (.compassrc TOML)  ││
│  └─────────┘ └────────┘ └──────────────────────┘│
├─────────────────────────────────────────────────┤
│              File System Layer                  │
│  CompassBase/{identity,workflow,constraints,    │
│              context,domains,plugins,docs}      │
└─────────────────────────────────────────────────┘
```

### Workspace Crates

| Crate | Purpose |
|-------|---------|
| `compassbase-core` | Rule parsing, conflict detection, status calculation, backup, sync, audit, policy |
| `compassbase-cli` | CLI interface — 10 subcommands with text/JSON dual output |
| `compassbase-mcp` | MCP server — 9 tools, stdio + SSE/HTTP transport |
| `compassbase-plugin` | Plugin discovery, life cycle, process IPC, health checks |

## Star History

<p align="center">
  <a href="https://star-history.com/#compassbase/compassbase&Date">
    <img src="https://api.star-history.com/svg?repos=compassbase/compassbase&type=Date" alt="Star History Chart" width="600">
  </a>
</p>

## Contributing

We welcome contributions. See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## License

[MIT](LICENSE) © 2025-2026 CompassBase Contributors
*（README的产出由本地部署的AI总结，可能存在错误，可以在issue向维护者勘误，拥抱AI）*
