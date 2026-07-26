# Contributing to Snake Game

感谢你对本项目的贡献兴趣！请阅读以下指南。

## 代码规范

### 格式化

```bash
cargo fmt
```

所有代码必须通过 `cargo fmt -- --check`，无例外。

### Lint

```bash
cargo clippy -- -D warnings
```

Clippy 零 warning 是合并 PR 的硬性要求。

### 测试

```bash
cargo test
```

所有测试必须通过。新增功能必须附带测试。

## 架构约束

### 核心原则

1. **Reducer 模式**：状态转换必须是纯函数 `fn tick(World, Command) -> World`
2. **逻辑与渲染分离**：`src/logic/` 不依赖 Macroquad，支持无头测试
3. **禁止 `unwrap()`**：游戏逻辑中必须使用 `Result` / `Option` 处理错误
4. **单向数据流**：WorldState → 渲染层只读；输入层只生产 Command

### 命名规范

遵循 Rust 标准命名：
- 变量/函数：`snake_case`
- 结构体/枚举：`UpperCamelCase`
- �/静态：`SCREAMING_SNAKE_CASE`
- 模块/包：`snake_case`

### WASM 约束

- 禁止 `std::fs`、`std::thread::spawn`
- 禁止异步运行时
- 数据持久化仅通过 JS 桥接层（Web Storage / IndexedDB）

## PR 流程

1. Fork 仓库
2. 创建特性分支：`git checkout -b feature/my-feature`
3. 提交变更：确保 `cargo fmt`、`cargo clippy`、`cargo test` 全部通过
4. 推送分支：`git push origin feature/my-feature`
5. 创建 Pull Request，描述变更内容和测试结果

## 开发流程

项目遵循六阶段开发流程（见 CompassBase 规则）：

1. 需求边界与规格定义
2. 技术选型与架构设计
3. 垂直切片 MVP
4. 水平扩展
5. 打磨与 QA
6. 文档化与发布

## 问题报告

提交 Issue 时请包含：
- 复现步骤
- 期望行为 vs 实际行为
- 浏览器/平台信息（Web 版）
- Rust 版本（`rustc --version`）
