# Snake Game — 架构设计

## 1. 分层架构

```
┌─────────────────────────────────────────────────┐
│                   Render Layer                    │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌────────┐ │
│  │ grid.rs │ │ snake.rs│ │ food.rs │ │ ui.rs  │ │
│  └────┬────┘ └────┬────┘ └────┬────┘ └───┬────┘ │
│       └──────────┴──────────┴───────────┘       │
│                    │ 只读消费 WorldState          │
├────────────────────┼────────────────────────────┤
│                   Logic Layer                    │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐         │
│  │ snake.rs │ │ world.rs │ │ food.rs  │         │
│  ├──────────┤ ├──────────┤ ├──────────┤         │
│  │ types.rs │ │collision │ │ scoring  │         │
│  └──────────┘ └──────────┘ └──────────┘         │
│                    │ 纯函数 tick()                │
├────────────────────┼────────────────────────────┤
│                   Input Layer                    │
│  ┌────────────┐ ┌────────────────┐              │
│  │ input.rs   │ │TickAccumulator │              │
│  └────────────┘ └────────────────┘              │
│         │ 只生产 Command                          │
└─────────────────────────────────────────────────┘
```

## 2. 单向数据流

```
  键盘/触屏输入
       │
       ▼
  Input Layer ──→ Command ──→ Logic Layer ──→ WorldState ──→ Render Layer
  (capture)        (enum)      (tick 纯函数)    (唯一数据源)    (draw 只读)
```

**核心原则**：
1. **WorldState 是唯一数据源** — 所有渲染从它派生
2. **Logic Layer 是唯一可修改状态的地方** — 通过 `tick()` 纯函数
3. **Input Layer 只生产 Command** — 永不直接修改 WorldState
4. **Render Layer 只消费 WorldState** — 永不产生 Command 或修改状态

## 3. 模块依赖关系

```
lib.rs
 ├── logic/
 │   ├── types.rs          (零依赖 — 基础类型)
 │   ├── snake.rs          → types
 │   ├── collision.rs      → types
 │   ├── food.rs           → types, snake
 │   ├── scoring.rs        (零依赖 — 纯计算)
 │   └── world.rs          → types, snake, collision, food, scoring
 │
 ├── render/
 │   ├── colors.rs         (零依赖 — 常量)
 │   ├── grid.rs           → logic::world (只读引用)
 │   ├── snake.rs          → logic::world (只读引用)
 │   ├── food.rs           → logic::world (只读引用)
 │   └── ui.rs             → logic::world (只读引用)
 │
 └── input.rs              → logic::types

bin/snake.rs
 └── 依赖 lib.rs 全部公开 API
```

## 4. 关键设计决策

### 4.1 Reducer 模式（ADR-003）
- 状态转换：`fn tick(WorldState, Option<Command>) -> WorldState`
- 纯函数、无副作用、确定性输出
- 测试只需对比输入输出，无需 mock

### 4.2 逻辑与渲染分离
- `src/lib.rs` + `src/logic/`：纯逻辑，不依赖 Macroquad
- `src/bin/snake.rs` + `src/render/`：渲染主循环
- 无头测试仅链接 lib crate，无需窗口系统

### 4.3 固定时间步长（ADR-004）
- 渲染帧率与逻辑 Tick 解耦
- 累加器机制保证时间不漂移
- 支持确定性回放（输入序列 → 完整重现）

## 5. WASM 构建架构

```
浏览器                    WASM 模块
┌──────────────┐         ┌──────────────────┐
│  index.html  │         │  snake-game.wasm │
│  ┌────────┐  │         │  ┌────────────┐  │
│  │ Canvas │◄─┼─────────┼──┤ Render     │  │
│  └────────┘  │  绘制    │  └────────────┘  │
│  ┌────────┐  │         │  ┌────────────┐  │
│  │ JS 桥接│──┼─────────┼─►│ Input      │  │
│  └────────┘  │  事件    │  └────────────┘  │
│  ┌────────┐  │         │  ┌────────────┐  │
│  │Storage │◄─┼─────────┼──┤ Persist    │  │
│  └────────┘  │  排行榜  │  └────────────┘  │
└──────────────┘         └──────────────────┘
```

- JS 负责：Canvas 句柄、键盘事件转发、Web Storage 读写
- WASM 负责：全部游戏逻辑 + 渲染指令
- 通信：通过 wasm-bindgen 或手工导出函数
