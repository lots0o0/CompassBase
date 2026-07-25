# 贡献指南

感谢你对 CompassBase 的关注！本文档将帮助你了解如何参与项目贡献。

## 开发环境

### 前置要求

- **Rust** ≥ 1.75（推荐使用 `rustup` 安装最新稳定版）
- **Node.js** ≥ 18（仅 VS Code 扩展开发需要）
- **Git** ≥ 2.30

### 快速开始

```bash
# 克隆仓库
git clone https://github.com/compassbase/compassbase.git
cd compassbase

# 构建项目
cargo build

# 运行测试
cargo test

# 运行 CLI
cargo run -- --help
```

### 项目结构

```
compassbase/
├── crates/
│   ├── core/       # 核心引擎 — 规则解析、冲突检测、状态计算、备份
│   ├── cli/        # 命令行界面 — clap 驱动的 CLI 入口
│   ├── mcp/        # MCP Server — 9 个工具（6 核心 + 2 插件 + 1 审计）
│   └── plugin/     # 插件系统 — 发现、生命周期、进程 IPC
├── extensions/
│   └── vscode/     # VS Code 扩展
├── schemas/        # JSON Schema 定义
└── mappings/       # Agent 规则映射模板
```

## 提交规范

使用 [Conventional Commits](https://www.conventionalcommits.org/) 格式：

```
<type>(<scope>): <subject>

<body>
```

### Type

| Type | 说明 |
|------|------|
| `feat` | 新功能 |
| `fix` | 修复 Bug |
| `docs` | 文档变更 |
| `refactor` | 重构（不改变行为） |
| `test` | 测试相关 |
| `chore` | 构建/工具链变更 |
| `ci` | CI 配置 |

### Scope

| Scope | 对应模块 |
|-------|---------|
| `core` | crates/core |
| `cli` | crates/cli |
| `mcp` | crates/mcp |
| `plugin` | crates/plugin |
| `vscode` | extensions/vscode |
| `schema` | schemas/ |

### 示例

```
feat(cli): add audit command for querying audit log
fix(core): handle missing zone directory in rule parser
docs(readme): update installation instructions
```

## PR 流程

1. **Fork** 仓库到你的账号
2. 从 `main` 创建特性分支：`git checkout -b feat/your-feature`
3. 编写代码并确保：
   - `cargo build` 编译通过
   - `cargo test` 测试通过
   - `cargo clippy` 无警告
   - `cargo fmt --check` 格式正确
4. 提交 PR，标题遵循 Conventional Commits 格式
5. 等待 CI 通过和 Code Review

## 代码风格

- 遵循 `rustfmt` 默认配置
- 遵循 `clippy` 建议
- 公开 API 必须有文档注释（`///`）
- 模块级文档使用 `//!`

## 报告问题

- 使用 [GitHub Issues](https://github.com/compassbase/compassbase/issues)
- 提供复现步骤、预期行为和实际行为
- 附上 `compassbase status --json` 的输出（如适用）

## 许可证

提交代码即表示你同意以 MIT 许可证发布你的贡献。
