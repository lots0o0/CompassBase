---
id: snake-constraints
zone: constraints
priority: 2
scope: always
depends_on: ["tech-stack"]
conflicts_with: []
agent_filter:
  include: []
  exclude: []
review_after: "2026-10-25"
tags: ["constraints", "snake", "wasm"]
version: 1
last_modified: "2026-07-25"
description: 贪吃蛇项目 WASM 环境约束
---

# Snake Constraints（WASM 版）

## 技术约束

- 仅使用 Rust 标准库 + Macroquad
- 不引入异步运行时，保持同步单线程模型
- 食物位置随机生成，不可出现在蛇身上

## WASM 环境禁止事项

- 禁止使用本地文件系统（`std::fs`、文件读写）
- 禁止创建系统级线程（`std::thread::spawn`）
- 数据持久化仅通过浏览器 Web Storage / IndexedDB（由 JS 桥接层处理）

## 代码质量约束

- 游戏逻辑中禁止使用 `unwrap()`，必须使用 `Result` / `Option` 处理
- 核心逻辑必须独立于渲染层，支持无头（Headless）测试

## 性能要求

- 单帧渲染时间 < 20ms（WASM 环境）
- 内存占用 < 50MB
