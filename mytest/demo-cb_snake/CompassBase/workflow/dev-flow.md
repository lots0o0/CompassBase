---
id: dev-flow
zone: workflow
priority: 3
scope: always
depends_on: []
conflicts_with: []
agent_filter:
  include: []
  exclude: []
review_after: "2026-10-25"
tags: ["workflow", "development"]
version: 1
last_modified: "2026-07-25"
description: 贪吃蛇项目开发流程（六阶段）
---

# Snake Development Workflow

## Phase 1：需求边界与规格定义

**核心目标**：锁定玩法变体（经典碰撞即死）、速度曲线（帧率递增算法）、网格精度。

**产出物**：
- PRD（产品需求文档）：包含用户故事地图
- 技术规格书：明确游戏循环 Tick 速率（固定时间步长）

## Phase 2：技术选型与架构设计

**核心目标**：确定渲染后端（Macroquad）与数据流设计。关键决策：不采用 ECS，采用纯函数 Reducer 模式解耦数据与逻辑。

**产出物**：
- 架构设计图（分层架构：渲染层、逻辑层、输入层）
- Cargo.toml 依赖锁定清单
- CI/CD 流水线脚本（GitHub Actions 自动化 lint 和测试）

## Phase 3：垂直切片 —— 核心闭环（MVP）

**核心目标**：实现"移动-进食-增长-死亡"的最小闭环，保证帧率独立（Delta Time 累加器模式）。

**产出物**：
- 可执行的核心库（lib）：逻辑与渲染完全解耦
- 单元测试覆盖率 > 80%：重点覆盖蛇身碰撞检测和食物随机生成防重叠逻辑
- 无头（Headless）测试版本：命令行自动跑 10000 局模拟，验证游戏逻辑无死锁

## Phase 4：水平扩展 —— 系统集成

**核心目标**：补充非核心系统，包括输入缓冲（防快速转身自杀）、得分/等级系统。

**产出物**：
- 完整 UI 层：开始菜单、暂停界面、结算排行榜（本地存储）
- 事件总线（Event Bus）：解耦得分事件与音效播放的触发逻辑
- WASM 编译产物：确保浏览器环境运行

## Phase 5：打磨与质量保障（QA）

**核心目标**：极限性能压测（240fps 无卡顿）、极端边界测试（蛇身占满全屏时食物生成）、跨浏览器兼容性。

**产出物**：
- 性能火焰图（Flamegraph）：定位内存分配热点
- 模糊测试（Fuzzing）报告：随机输入序列保证游戏永不崩溃
- 无障碍（Accessibility）支持：键盘/触屏全适配

## Phase 6：文档化与发布（Delivery）

**核心目标**：开源社区化，确保高星项目素质。

**产出物**：
- API Docs（Rustdoc）与架构决策记录（ADR）
- RELEASE.md：包含多平台安装包
- Demo 视频 / Playable Web Demo：部署至 Vercel / GitHub Pages
- 贡献者指南（CONTRIBUTING.md）：明确代码规范（rustfmt/clippy）和 PR 流程
