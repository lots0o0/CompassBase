# CompassBase MVP 部署与使用教程

> 本文档面向审查专家，提供环境搭建、Claude Code statusLine 集成配置和完整使用流程指引。
> 所有命令均需专家实际执行，本文档不做任何预设输出假设。
> 版本：**v0.0.2-dev**

---

## 一、环境搭建

### 1.1 前置依赖

| 依赖 | 用途 | 版本要求 |
|------|------|----------|
| Rust | 编译 CompassBase | ≥ 1.75 |
| jq | statusLine 脚本解析 JSON | 任意稳定版 |

**安装 jq（statusLine 脚本必需）：**

```bash
# macOS
brew install jq

# Ubuntu / Debian
sudo apt-get install jq

# Windows（通过 Git Bash 自带，或手动安装）
# 从 https://jqlang.org/download/ 下载
```

### 1.2 编译项目

```bash
# 在 CompassBase 仓库根目录
cargo build --release
```

编译完成后二进制位于 `target/release/compassbase`。

### 1.3 验证安装

```bash
target/release/compassbase --version
```

确认输出版本号为 `0.0.2-dev`。如需全局使用，将二进制加入 PATH 或复制到系统路径：

```bash
# macOS / Linux
cp target/release/compassbase /usr/local/bin/

# Windows
cp target/release/compassbase.exe C:\Windows\  # 或加入 PATH
```

---

## 二、核心使用流程

以下步骤按顺序执行，每一步都是上一步的延续。

### 2.1 初始化项目

在**空目录**中执行初始化，创建 CompassBase 五分区规则结构：

```bash
mkdir demo-project && cd demo-project
compassbase init --name my-demo
```

初始化完成后将生成：

1. **五分区规则结构** `CompassBase/`
2. **Claude Code 配置** `.claude/settings.json`（MCP Server + statusLine）
3. **Cursor 配置** `.cursor/mcp.json`（MCP Server）
4. **statusLine 脚本** `~/.claude/compassbase-statusline.sh`（跨项目共享）
5. **.gitignore 更新**（含 `statusline-cache-*.json`、`.compact-trigger-*`、`.compact-marker-*`）

查看生成的目录结构：

```bash
find CompassBase -type f
```

**确认 statusLine 脚本已安装：**

```bash
ls -la ~/.claude/compassbase-statusline.sh
# macOS / Linux: 应有 -rwxr-xr-x 权限
```

**确认 Claude Code 配置已生成：**

```bash
cat .claude/settings.json
```

应包含 `mcpServers` 和 `statusLine` 两个配置段：

```json
{
  "mcpServers": {
    "compassbase": {
      "command": "compassbase",
      "args": ["serve"],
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
}
```

### 2.2 查看项目状态

```bash
compassbase status
```

当 Claude Code 已运行且 statusLine 缓存存在时，输出将显示**真实上下文数据**：

```
CB [Opus] 45% compact | i:1 w:1 c:1 ctx:1 d:1

📊 上下文状态：
  估算策略: agent_statusline (real-time)
  模型: [Opus] 200000 窗口
  使用率: 45.2% (91040 / 200000 tokens)
  阈值级别: normal
  Token 明细:
    输入:    40000
    输出:    10000
    缓存创建:  5000
    缓存读取:  5000
  备份阈值: 90% (percentage)
  压缩阈值: 98% (percentage) · auto_compact: off
```

当配置为 absolute 模式时，阈值信息显示为：

```
  备份阈值: 200000 tokens (absolute)
  压缩阈值: 98% (percentage) · auto_compact: on
```

当 Claude Code 未运行（无 statusLine 缓存）时，自动回退为 `char_division` 估算：

```
CB v0.0.2-dev 12% normal | i:1 w:1 c:1 ctx:1 d:1

📊 上下文状态：
  估算策略: char_division
  估算 Token: 23457
  使用率: 11.7%
  阈值级别: normal
```

宽格式输出（含分区分布图表）：

```bash
compassbase status --format wide
```

JSON 格式（便于程序消费）：

```bash
compassbase status --json
```

持续监控模式（每 2 秒刷新）：

```bash
compassbase status --watch
```

### 2.3 规则冲突检查

```bash
compassbase check
```

v0.0.2-dev 新增 statusline 配置互斥校验：

- `backup_trigger_mode = absolute` 但 `backup_threshold_tokens = 0` → **Error**
- `compact_trigger_mode = absolute` 但 `compact_threshold_tokens = 0` → **Error**
- `auto_compact = true` 但 compact 为 absolute 模式且 `compact_threshold_tokens = 0` → **Error**

JSON 格式：

```bash
compassbase check --json
```

CI 模式（退出码 0=通过 / 1=警告 / 2=错误）：

```bash
compassbase check --ci
echo $?
```

### 2.4 同步规则到 AI Agent

预览模式（不写入文件，查看将要生成的内容）：

```bash
compassbase sync --agent claude-code --dry-run
```

实际同步：

```bash
compassbase sync --agent claude-code
```

同步到 Cursor：

```bash
compassbase sync --agent cursor
```

同步后检查生成的文件：

```bash
cat CLAUDE.md          # Claude Code 规则文件
cat .cursor/rules/compassbase.mdc   # Cursor 规则文件
```

### 2.5 创建备份

```bash
compassbase backup
```

列出历史备份：

```bash
compassbase backup --list
```

强制备份（跳过阈值检查）：

```bash
compassbase backup --force
```

### 2.6 查看审计日志

```bash
compassbase audit
```

按条件过滤：

```bash
compassbase audit --limit 5
compassbase audit --type CheckRun
compassbase audit --since 2026-07-01
```

事件类型（statusLine 集成后）：

| 图标 | 事件类型 | 说明 |
|------|----------|------|
| 📊 | `StatuslineIngested` | statusLine 数据已接收并处理 |
| 🛡️ | `PreCompactTriggered` | 上下文使用率触达备份阈值，自动创建 PreCompact 备份 |
| 🔴 | `CompactTriggered` | compact 已触发（auto_compact=true 时自动执行） |

---

## 三、Claude Code statusLine 集成

### 3.1 架构概述

CompassBase 通过 Claude Code 的 statusLine 机制获取**真实的上下文窗口使用数据**，替代不准确的本地字符数估算。

**数据流：**

```
Claude Code 会话
  │  (事件触发时通过 stdin 管道推送 JSON)
  ▼
statusLine 脚本 (~/.claude/compassbase-statusline.sh)
  ├── 解析 context_window JSON 字段
  ├── 缓存原始 JSON 到 CompassBase/context/statusline-cache-{session_id}.json
  ├── 后台调用 compassbase statusline-ingest（处理备份 + compact 触发逻辑）
  ├── 检测 .compact-trigger-{session_id}.json → 输出 compact 提示到 stderr
  └── 格式化输出状态栏文本（Claude Code 显示）
  │
  ▼
CompassBase CLI / MCP
  ├── compassbase status — 读取缓存获取真实 token 数据
  ├── compassbase statusline-ingest — 双模式阈值检查，触发备份 + compact
  └── compassbase check-compact — 查询是否需要 compact
```

### 3.2 双模式阈值机制（v0.0.2-dev 新增）

CompassBase 支持两种阈值触发模式，解决 API 高负载时虚报 `context_window_size` 的问题：

| 模式 | 触发值计算 | 适用场景 |
|------|-----------|----------|
| `percentage` | `context_window_size × threshold` | API 正常、context_window_size 可信时 |
| `absolute` | `backup_threshold_tokens`（直接使用配置的绝对 token 数） | API 虚报窗口大小时，提供确定性保障 |

**示例：**

```bash
# percentage 模式（默认）
# context_window_size=1M, backup_threshold=0.90 → 触发值 900K tokens
compassbase config set status.statusline.backup_trigger_mode percentage
compassbase config set status.statusline.backup_threshold 0.90

# absolute 模式
# 无论 API 报告多大的窗口，都在 200K tokens 时触发备份
compassbase config set status.statusline.backup_trigger_mode absolute
compassbase config set status.statusline.backup_threshold_tokens 200000
```

**互斥规则**（`compassbase check` 会校验）：
- `absolute` 模式要求 `threshold_tokens > 0`
- 百分比和绝对模式互斥，同一触发点只能选一种

### 3.3 自动 Compact 触发（v0.0.2-dev 新增）

当 `auto_compact = true` 时，CompassBase 在上下文使用率达到 compact 阈值时**自动执行 compact**，而非仅输出文本提示。

**触发流程：**

```
total_input_tokens >= compact_threshold_value
  → 写入 .compact-trigger-{session_id}.json（触发信号）
  → 写入 .compact-marker-{session_id}（去重标记）
  → CLI: 输出 COMPACT_TRIGGERED 到 stderr
  → VSCode: 自动执行 /compact（多层降级策略）
```

**配置：**

```bash
# 启用自动 compact
compassbase config set status.statusline.auto_compact true

# compact 阈值（percentage 模式，默认 0.98）
compassbase config set status.statusline.compact_threshold 0.95

# compact 阈值（absolute 模式）
compassbase config set status.statusline.compact_trigger_mode absolute
compassbase config set status.statusline.compact_threshold_tokens 180000
```

**去重机制：** 每个会话仅触发一次 compact（通过 `.compact-marker-{session_id}` 文件标记）。

**CLI 模式的 compact 信号：**

`cmd_statusline_ingest()` 在 compact 触发时输出到 stderr：

```
COMPACT_TRIGGERED: session=abc123 tokens=185000 threshold=180000
```

供外部脚本或 shell pipeline 解析处理。

### 3.4 双路径估算策略

| 策略 | 数据来源 | 精度 | 何时使用 |
|------|----------|------|----------|
| `agent_statusline` | Claude Code 官方推送的 token 计数 | **精确** | 默认策略，当 Claude Code 运行时 |
| `char_division` | 规则文件字符数 ÷ 3.5 | 估算 | 回退策略，当 statusLine 缓存不可用时 |

`agent_statusline` 为默认策略。无缓存时**自动回退** `char_division`，零配置、零回归。

### 3.5 statusLine 缓存文件

每个 Claude Code 会话产生独立的缓存文件：

```
CompassBase/context/
├── statusline-cache-abc123.json    # 会话 abc123 的缓存
├── statusline-cache-def456.json    # 会话 def456 的缓存
├── .backup-marker-abc123           # 会话 abc123 的备份去重标记
├── .compact-marker-abc123          # 会话 abc123 的 compact 去重标记
├── .compact-trigger-abc123.json    # 会话 abc123 的 compact 触发信号
└── ...
```

缓存文件及触发信号已在 `.gitignore` 中排除（`statusline-cache-*.json`、`.compact-trigger-*`、`.compact-marker-*`），不会被提交到版本控制。

超过 24 小时的缓存文件、触发信号和标记文件会被 `compassbase statusline-ingest` 自动清理。

### 3.6 自动 PreCompact 备份

当上下文使用率达到阈值时（默认 `backup_threshold = 0.90`，即 90%），CompassBase 在 Claude Code 的 95% 自动压缩前抢先创建备份快照，保留完整上下文。

**双模式计算：**

```
backup_threshold_value = match cfg.backup_trigger_mode
    Percentage -> context_window_size * cfg.backup_threshold
    Absolute   -> cfg.backup_threshold_tokens

if total_input_tokens >= backup_threshold_value and no .backup-marker:
    create_backup(TriggerType::PreCompact)
    write .backup-marker-{session_id}
```

去重机制：每个会话仅触发一次 PreCompact 备份（通过 `.backup-marker-{session_id}` 文件标记）。

### 3.7 statusLine 脚本内容

`compassbase init` 自动将内嵌脚本写入 `~/.claude/compassbase-statusline.sh`，核心功能：

1. 从 stdin 读取 Claude Code 推送的 JSON
2. 用 `jq` 提取 `session_id`、`used_percentage`、模型名、`context_window_size`、`project_dir`
3. 将原始 JSON 缓存到项目目录
4. 后台调用 `compassbase statusline-ingest`（`&`，不阻塞状态栏输出）
5. 后台检测 `.compact-trigger-{session_id}.json` → 输出 compact 警告到 stderr
6. 输出彩色进度栏文本

**状态栏显示格式：**

```
CB [Opus] ▓▓▓▓░░░░░░ 45% ctx:200K
```

颜色编码：
- 🟢 绿色：< 80%（正常）
- 🟣 紫色：80%–89%（警告）
- 🟡 黄色：90%–94%（即将压缩）
- 🔴 红色：≥ 95%（严重）

### 3.8 手动配置 statusLine（适用于已有项目）

如果项目不是通过 `compassbase init` 创建的，可以手动配置：

**步骤 1：安装 statusLine 脚本**

```bash
# 运行一次 init 会自动写入脚本到 ~/.claude/
compassbase init --name my-project

# 或手动复制
cp scripts/compassbase-statusline.sh ~/.claude/
chmod +x ~/.claude/compassbase-statusline.sh
```

**步骤 2：在 `.claude/settings.json` 中添加 statusLine 配置**

```json
{
  "statusLine": {
    "type": "command",
    "command": "~/.claude/compassbase-statusline.sh",
    "refreshInterval": 5
  }
}
```

`refreshInterval: 5` 确保空闲期间也定期更新（后台 subagent 可能改变上下文状态）。

**步骤 3：重启 Claude Code 会话**

配置生效后，Claude Code 底部将显示 CompassBase 状态栏。

### 3.9 Windows 环境

Claude Code 在 Windows 上通过 **Git Bash** 运行 statusLine 脚本（前提是已安装 Git Bash）。脚本使用标准 Bash 语法，兼容 Git Bash 环境。

**注意事项：**
- `.claude/settings.json` 中路径使用正斜杠：`~/.claude/compassbase-statusline.sh`
- Windows 风格反斜杠路径（如 `C:\Users\...`）会被 Git Bash 当作转义字符，导致路径失效
- `jq` 需要在 Git Bash 的 PATH 中可用

**如果 Git Bash 未安装**，可以通过 PowerShell 替代：

```json
{
  "statusLine": {
    "type": "command",
    "command": "powershell -NoProfile -File C:/Users/username/.claude/compassbase-statusline.ps1"
  }
}
```

（需自行编写 `.ps1` 版本的脚本，或安装 Git Bash 以使用内置的 `.sh` 脚本）

### 3.10 验证 statusLine 集成

**手动测试脚本：**

```bash
# 构造模拟输入
echo '{"session_id":"test-1","context_window":{"used_percentage":45,"context_window_size":200000,"total_input_tokens":90000,"total_output_tokens":10000},"model":{"id":"claude-opus-4-8","display_name":"Opus"},"workspace":{"project_dir":"/tmp/project"}}' | ~/.claude/compassbase-statusline.sh
```

应输出类似：

```
CB [Opus] ▓▓▓▓░░░░░░ 45% ctx:200K
```

**端到端验证：**

1. 启动 Claude Code（`claude`）
2. 输入几条消息
3. 确认底部状态栏显示 `CB [Opus] ...`
4. 执行 `compassbase status`，确认显示 `agent_statusline (real-time)` 和真实 Token 数据
5. 检查 `CompassBase/context/` 下是否生成了 `statusline-cache-*.json`

---

## 四、VSCode 插件集成（v0.0.2-dev 新增）

### 4.1 概述

CompassBase VSCode 扩展通过 `fs.watch` 监听 `CompassBase/context/` 目录下的 statusline 缓存文件，实现：

1. **实时状态栏**：显示模型名、进度条、token 使用率（颜色编码）
2. **自动 compact**：达阈值时多层降级策略执行 `/compact`
3. **自动备份**：达备份阈值时调用 `compassbase statusline-ingest`

### 4.2 ContextWatcher

`contextWatcher.ts` 核心监听器：

- `fs.watch` 监听 `CompassBase/context/` 目录
- 当 `statusline-cache-*.json` 更新时 → 读取最新缓存 → 刷新状态栏
- 当 `.compact-trigger-*.json` 出现时 → 调用 `triggerCompact()`
- 5 秒轮询兜底（`fs.watch` 在某些系统上不可靠时）

### 4.3 自动 Compact 多层降级策略

`compactTrigger.ts` 实现 4 层降级：

| 优先级 | 策略 | 说明 |
|--------|------|------|
| 1 | VSCode 命令 | `claude-code.compact`、`claude.compactContext` 等 |
| 2 | Terminal 发送 | 找到 Claude Code terminal → `terminal.sendText('/compact')` |
| 3 | 通知弹窗 | `showWarningMessage` + "Compact Now" 按钮 |
| 4 | 手动操作 | 用户自行执行 `/compact` |

**去重：** 内存 `triggeredSessions` Set + 磁盘 `.compact-marker-{session_id}` 双重去重。

### 4.4 VSCode 状态栏

状态栏显示格式（等效 CLI 版）：

```
[ CB: Opus 4 ]  ▓░░░░░░░░░░  18.9%  ctx: 189K/1M
```

颜色编码与 CLI 版一致（绿 <80%, 洋红 80-89%, 黄 90-94%, 红 ≥95%）。

数据来源：从 statusline 缓存文件读取（5 秒刷新），无缓存时回退到 CLI 轮询。

### 4.5 VSCode 配置项

| 配置键 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| `compassbase.autoCompact` | `boolean` | `false` | 是否自动触发 compact |
| `compassbase.compactThreshold` | `number` | `0.98` | compact 触发阈值（0-1） |
| `compassbase.backupThresholdTokens` | `number` | `0` | 备份绝对 token 阈值（0 = 使用百分比模式） |

---

## 五、自定义规则

### 5.1 规则文件格式

每条规则是一个 Markdown 文件，顶部包含 YAML frontmatter：

```markdown
---
id: my-rule                  # 必填，kebab-case，最长 64 字符
zone: constraints            # 必填，identity|workflow|constraints|context|domains
priority: 3                  # 必填，1(最高) - 10(最低)
scope: always                # 必填，always|development|review|release|session
version: 1                   # 必填，从 1 开始
last_modified: "2026-07-21"  # 必填
depends_on: []               # 可选
conflicts_with: []           # 可选
agent_filter:                # 可选
  include: []
  exclude: []
review_after: "2026-10-21"   # 可选，建议复核日期
tags: ["custom"]             # 可选
description: 规则简述         # 可选
---

# 规则正文

在这里编写 Markdown 格式的规则内容。
```

### 5.2 五分区说明

| 分区 | 目录 | 用途 | 示例 |
|------|------|------|------|
| identity | `CompassBase/identity/` | 团队身份、角色定义 | 团队约定、编码规范 |
| workflow | `CompassBase/workflow/` | 开发流程、审查清单 | 分支策略、发布流程 |
| constraints | `CompassBase/constraints/` | 技术约束、禁止事项 | 技术栈限制、安全策略 |
| context | `CompassBase/context/` | 运行时状态（自动维护） | 会话记忆、statusLine 缓存、compact 触发信号 |
| domains | `CompassBase/domains/` | 领域知识 | 架构决策、业务规则 |

### 5.3 添加自定义规则

1. 在对应分区目录下创建 `.md` 文件
2. 编写 frontmatter（zone 必须与所在目录一致）
3. 编写规则正文
4. 执行 `compassbase check` 验证
5. 执行 `compassbase sync --agent claude-code` 同步到 Agent

### 5.4 验证自定义规则

```bash
# 检查冲突（应新增 depends_on 引用检查等）
compassbase check

# 查看状态（规则数应增加）
compassbase status

# 同步查看效果
compassbase sync --agent claude-code --dry-run
```

---

## 六、MCP Server 模式

CompassBase 内置 MCP Server，AI Agent 可直接调用工具。

### 6.1 启动 Server

stdio 模式（默认，供 Claude Code 使用）：

```bash
compassbase serve
```

SSE/HTTP 模式（供 Web 端使用）：

```bash
compassbase serve --transport sse --port 3000
```

### 6.2 可用 MCP 工具

| 工具名 | 功能 |
|--------|------|
| `compassbase_check` | 规则冲突检测 |
| `compassbase_status` | 上下文状态与健康检查 |
| `compassbase_backup` | 创建或列出备份 |
| `compassbase_sync` | 同步规则到 Agent |
| `compassbase_list_rules` | 列出规则（可按分区过滤） |
| `compassbase_get_rule` | 按 ID 获取单条规则 |
| `compassbase_audit` | 查询审计日志 |
| `compassbase_plugin_list` | 列出插件 |
| `compassbase_plugin_call` | 调用插件工具 |
| `compassbase_statusline_ingest` | 处理 statusLine 数据，检查备份/compact 阈值（v0.0.2-dev 新增） |
| `compassbase_check_compact` | 查询是否需要 compact（v0.0.2-dev 新增） |

### 6.3 新增 MCP 工具详情

**`compassbase_statusline_ingest`**

```
Input: { session_id: string, project_dir?: string }
Output: {
  status: string,
  backup_triggered: bool,
  compact_triggered: bool
}
```

读取 statusline 缓存，根据双模式阈值逻辑判断是否触发备份或 compact。

**`compassbase_check_compact`**

```
Input: { project_dir?: string }
Output: {
  compact_recommended: bool,
  compact_threshold: number,
  current_usage: number,
  trigger_mode: string,
  auto_compact: bool
}
```

供 Claude Code 在对话中主动查询是否需要 compact。

---

## 七、配置管理

### 7.1 常用配置操作

```bash
compassbase config show                    # 查看全部配置
compassbase config get project.name        # 读取单项
compassbase config set status.threshold_warn 0.85   # 修改配置
```

### 7.2 statusLine 相关配置

| 配置键 | 默认值 | 说明 |
|--------|--------|------|
| `status.token_strategy` | `agent_statusline` | Token 估算策略（`agent_statusline` 或 `char_division`） |
| `status.statusline.enabled` | `true` | 是否启用 statusLine 集成 |
| `status.statusline.backup_trigger_mode` | `percentage` | 备份阈值模式（`percentage` 或 `absolute`） |
| `status.statusline.backup_threshold` | `0.90` | percentage 模式的备份触发阈值 |
| `status.statusline.backup_threshold_tokens` | `0` | absolute 模式的备份触发 token 数 |
| `status.statusline.auto_compact` | `false` | 是否自动执行 compact |
| `status.statusline.compact_trigger_mode` | `percentage` | compact 阈值模式（`percentage` 或 `absolute`） |
| `status.statusline.compact_threshold` | `0.98` | percentage 模式的 compact 触发阈值 |
| `status.statusline.compact_threshold_tokens` | `0` | absolute 模式的 compact 触发 token 数 |

**常用配置操作：**

```bash
# 查看当前策略
compassbase config get status.token_strategy

# 切换回纯估算模式（不使用 statusLine 数据）
compassbase config set status.token_strategy char_division

# 调整备份触发阈值（percentage 模式）
compassbase config set status.statusline.backup_threshold 0.85

# 切换为 absolute 模式
compassbase config set status.statusline.backup_trigger_mode absolute
compassbase config set status.statusline.backup_threshold_tokens 200000

# 启用自动 compact
compassbase config set status.statusline.auto_compact true

# 调整 compact 阈值
compassbase config set status.statusline.compact_threshold 0.95

# compact 使用 absolute 模式
compassbase config set status.statusline.compact_trigger_mode absolute
compassbase config set status.statusline.compact_threshold_tokens 180000
```

### 7.3 context-thresholds.yml

初始化时在 `CompassBase/context/context-thresholds.yml` 生成阈值配置（v3）：

```yaml
version: 3

thresholds:
  warn: 0.8
  compact: 0.9
  critical: 0.95

token_estimation:
  strategy: "agent_statusline"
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
```

---

## 八、其他功能

### 8.1 策略打包与分发

```bash
compassbase policy bundle --output policy-bundle.json   # 打包规则
compassbase policy apply policy-bundle.json             # 导入策略
compassbase policy diff policy-bundle.json              # 对比差异
```

### 8.2 插件管理

```bash
compassbase plugin list                  # 列出插件
compassbase plugin enable <name>         # 启用插件
compassbase plugin disable <name>        # 禁用插件
compassbase plugin health --name <name>  # 健康检查
```

---

## 九、工作流总结

```
init → 编写规则 → check → sync → backup
  ↑                              |
  └──── 修改规则后重新检查 ←──────┘
```

1. `compassbase init` — 创建五分区规则结构 + Claude Code statusLine 配置
2. 编写/修改规则文件（Markdown + YAML frontmatter）
3. `compassbase check` — 检查规则冲突 + statusline 配置互斥校验
4. `compassbase sync --agent <agent>` — 同步到 AI Agent
5. `compassbase backup` — 创建上下文快照
6. `compassbase audit` — 查看操作审计日志

**自动流程（statusLine 驱动）：**

```
Claude Code 会话 → statusLine 推送数据
  → 缓存到 statusline-cache-*.json
  → compassbase status 实时读取
  → 使用率 ≥ backup_threshold 时自动触发 PreCompact 备份
  → 使用率 ≥ compact_threshold 且 auto_compact=true 时
      → CLI: 输出 COMPACT_TRIGGERED 到 stderr
      → VSCode: 自动执行 /compact
  → Claude Code 95% 自动压缩
```

---

## 十、向后兼容说明

- `token_strategy = "char_division"` 的旧 `.compassrc` 配置继续正常工作
- 所有新增 JSON 字段均有默认值，旧 `.compassrc` 无新字段时行为完全不变
- `backup_trigger_mode` 默认 `percentage`，`backup_threshold` 默认 `0.90` — 与 v0.0.1-dev 行为一致
- `auto_compact` 默认 `false` — 旧配置不会突然触发 compact
- VSCode 扩展的 `fs.watch` 是纯新增逻辑，不影响现有命令功能
- 旧 `.compassrc` 中的 `[hooks.claude_code]` 段在解析时被静默忽略
- `.gitignore` 新增的条目不影响已有配置

---

## 十一、故障排查

### statusLine 不显示

1. 确认脚本可执行：`ls -la ~/.claude/compassbase-statusline.sh`
2. 确认 `.claude/settings.json` 包含 `statusLine` 配置
3. 确认 `jq` 已安装：`jq --version`
4. 手动测试脚本（见 §3.10）
5. Windows 环境确认路径使用正斜杠

### compassbase status 仍显示 char_division

- Claude Code 未运行或刚启动（尚未生成 statusLine 缓存）——正常，等待首次 API 调用后缓存会自动生成
- `token_strategy` 被手动设为 `char_division`——运行 `compassbase config get status.token_strategy` 检查

### PreCompact 备份未触发

- 确认 `status.statusline.enabled` 为 `true`
- 确认上下文使用率确实达到阈值（默认 90%）
- 检查审计日志：`compassbase audit --type PreCompactTriggered`
- 同一会话仅触发一次（去重机制），检查 `.backup-marker-{session_id}` 是否已存在
- absolute 模式下确认 `backup_threshold_tokens` 已设为合理值

### Compact 未自动触发

- 确认 `auto_compact` 为 `true`：`compassbase config get status.statusline.auto_compact`
- 确认上下文使用率已达 compact 阈值（默认 98%）
- 检查审计日志：`compassbase audit --type CompactTriggered`
- 同一会话仅触发一次（去重机制），检查 `.compact-marker-{session_id}` 是否已存在
- CLI 模式检查 stderr 是否有 `COMPACT_TRIGGERED` 输出
- VSCode 模式检查 `.compact-trigger-{session_id}.json` 是否已写入
- absolute 模式下确认 `compact_threshold_tokens` 已设为合理值

### compassbase check 报配置互斥错误

- `backup_trigger_mode = absolute` 时必须设置 `backup_threshold_tokens > 0`
- `compact_trigger_mode = absolute` 时必须设置 `compact_threshold_tokens > 0`
- `auto_compact = true` 且 compact 为 absolute 模式时必须设置 `compact_threshold_tokens > 0`

### Claude Code 取消了 statusLine 脚本

Claude Code 有 300ms 去抖，如果脚本运行超时会被取消。`compassbase-statusline.sh` 已将 `statusline-ingest` 放入后台（`&`），主脚本应快速返回。如果仍然超时，检查 `jq` 和 `compassbase` 是否在 PATH 中可用。
