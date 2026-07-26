---
id: snake-naming
zone: identity
priority: 2
scope: always
depends_on: []
conflicts_with: []
agent_filter:
  include: []
  exclude: []
review_after: "2026-10-25"
tags: ["identity", "naming", "rust"]
version: 1
last_modified: "2026-07-25"
description: 贪吃蛇项目 Rust 命名规范
---

# Rust Naming Conventions

## 变量 / 函数 / 方法

蛇形命名：`snake_case`

```rust
let user_name = "Alice";
fn get_user() -> User { ... }
```

## 结构体 / 枚举 / 特质

大驼峰：`UpperCamelCase`

```rust
struct UserInfo { ... }
enum GameStatus { ... }
trait Renderable { ... }
```

## 常量 / 静态变量

全大写下划线：`SCREAMING_SNAKE_CASE`

```rust
const MAX_SIZE: u32 = 100;
static API_URL: &str = "https://example.com";
```

## 生命周期参数

小写单引号 + 缩写：`'a`

## 模块 / 包名

蛇形命名：`snake_case`

## 宏

蛇形命名 + `!`：`println!`, `vec!`

## 未使用变量

下划线或前缀下划线：`_`, `_unused`

## 枚举变体

大驼峰：`UpperCamelCase`

```rust
enum Direction { Up, Down, Left, Right }
```
