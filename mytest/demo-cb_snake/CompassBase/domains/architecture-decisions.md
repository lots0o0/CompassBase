---
id: architecture-decisions
zone: domains
priority: 4
scope: always
depends_on: ["tech-stack", "snake-game-design"]
conflicts_with: []
agent_filter:
  include: []
  exclude: []
review_after: "2026-10-25"
tags: ["domains", "architecture", "adr"]
version: 1
last_modified: "2026-07-25"
description: 贪吃蛇项目架构决策记录
---

# Architecture Decision Records

## ADR-001：游戏框架选型 —— Macroquad

**决策**：采用 Macroquad（否决 Bevy）

**理由**：
- 编译后 WASM 极小（~200KB gzip），Bevy 起步 MB 级别，Web 端加载不可接受
- 无 ECS 强制绑定，过程式 API，代码结构完全可控
- 热重载机制直接，适合快速迭代

**权衡**：放弃 Bevy 并行调度器和插件生态。单线程贪吃蛇无影响。

## ADR-002：编译目标 —— WASM 一级平台

**决策**：WASM 为主要编译产物，HTML/CSS 仅作为容器

**理由**：
- 核心逻辑运行在 WASM 线性内存，避免 JS GC 卡顿，确保固定时间步长 Tick 不漂移
- 逻辑与 UI 物理隔离：Rust WASM 承载状态机，外部 JS 仅负责 Canvas 句柄和键盘事件转发

**权衡**：调试需 Rust 源码 + 浏览器 DevTools 切换。换来极致安全性和可移植性。

## ADR-003：架构范式 —— 不使用 ECS

**决策**：放弃 ECS，采用「纯数据结构 + 纯函数转换器（Reducer）」

**理由**：
- 仅两个实体（蛇 + 食物），ECS 100% 过度设计
- `fn tick(World) -> World` 纯函数，单元测试只需对比输入输出坐标
- 蛇身 Vec 内存布局直白，ECS 组件碎片化存储增加心智负担

**权衡**：若扩展为双人对战或 AI 蛇群需重构。本项目锁定单机经典模式。

## ADR-004：游戏循环计时 —— 固定时间步长 + 累加器

**决策**：固定时间步长（Fixed Timestep）+ 累加器机制

**理由**：
- 杜绝速度漂移：标签页切后台再切回时 delta_time 突增，固定步长保证每 Tick 逻辑增量恒定
- 渲染剥离：渲染 60fps，逻辑独立 Tick，蛇身无中间态模糊
- 确定性回放：输入序列即可完整重现对局

**实现逻辑**：
```
每帧渲染：累加器 += 帧间隔时间
当 累加器 >= 固定步长（如 150ms）：
    循环执行：处理缓存输入 -> 移动蛇 -> 碰撞检测
    累加器 -= 固定步长（减法，非重置为0，防累积误差）
渲染当前世界状态
```

**权衡**：手动维护累加器增加调度复杂度。是网格离散移动公平手感的唯一标准答案。

## 决策总结

| 决策点 | 选择 | 核心关键词 |
|--------|------|-----------|
| 游戏框架 | Macroquad | 轻量 WASM、免 ECS、启动快 |
| 部署形态 | WASM 原生 | 逻辑隔离、性能硬实时、跨浏览器 |
| 代码组织 | 无 ECS（Reducer） | 极简测试、数据流单向、状态快照 |
| 时间系统 | 固定时间步长 + 累加器 | 防漂移、防闪现、稳定手感、支持回放 |
