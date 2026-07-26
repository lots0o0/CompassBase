# Snake Game v0.1.0

经典贪吃蛇游戏，使用 Rust + Macroquad 构建，编译为 WASM 在浏览器中运行。

## 特性

- ✅ 纯 Reducer 架构：`fn tick(World, Command) -> World` 纯函数状态转换
- ✅ 固定时间步长 + 累加器：防止速度漂移，支持确定性回放
- ✅ 逻辑与渲染完全解耦：核心逻辑支持无头（Headless）测试
- ✅ 单指令缓冲：防止快速连按丢失操作
- ✅ 食物生成容灾：空闲 < 10% 时切换为坐标池 O(1) 采样
- ✅ 事件总线：解耦游戏事件与 UI/音效
- ✅ WASM 一级目标：浏览器原生运行

## 安装与运行

### 本地运行（桌面版）

```bash
# 克隆仓库
git clone <repo-url>
cd demo-cb_snake

# 运行桌面版
cargo run --bin snake
```

### Web 版（WASM）

```bash
# 安装 wasm 目标
rustup target add wasm32-unknown-unknown

# 编译 WASM
cargo build --target wasm32-unknown-unknown --release

# 使用 wasm-bindgen 生成 JS 桥接
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/snake_game.wasm

# 启动本地服务器
cd web && python -m http.server 8080
# 访问 http://localhost:8080
```

## 操作

| 按键 | 功能 |
|------|------|
| ↑ ↓ ← → | 控制蛇移动方向 |
| Space | 开始 / 暂停恢复 |
| P | 暂停 / 恢复 |
| R | 重新开始（游戏结束后） |

## 测试

```bash
# 单元测试
cargo test --lib

# 无头集成测试（10000 局模拟）
cargo test --test headless

# QA 边界测试 + 模糊测试（100万步）
cargo test --test qa

# 全部测试
cargo test
```

## 构建指标

| 指标 | 目标 |
|------|------|
| 单帧渲染时间 | < 20ms（WASM） |
| 内存占用 | < 50MB |
| 单元测试覆盖率 | > 80% |
| 代码规范 | rustfmt + clippy 零 warning |

## 技术栈

- **Rust** ≥ 1.75
- **Macroquad** 0.4 — 2D 渲染 + 输入捕获
- **rand** 0.8 — 随机数生成
- **WASM** — 编译目标

## 许可证

MIT
