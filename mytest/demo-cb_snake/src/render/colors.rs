use macroquad::prelude::*;

// 游戏颜色常量

/// 背景色
pub const BACKGROUND: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

/// 网格线色
pub const GRID_LINE: Color = Color {
    r: 0.12,
    g: 0.12,
    b: 0.12,
    a: 1.0,
};

/// 蛇身色
pub const SNAKE_BODY: Color = Color {
    r: 0.0,
    g: 0.78,
    b: 0.0,
    a: 1.0,
};

/// 蛇头色
pub const SNAKE_HEAD: Color = Color {
    r: 0.0,
    g: 1.0,
    b: 0.0,
    a: 1.0,
};

/// 食物色
pub const FOOD: Color = Color {
    r: 1.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

/// 文字色
pub const TEXT: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};

/// 暂停遮罩色
pub const OVERLAY: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.6,
};
