use super::types::{Coord, Direction};

/// 蛇实体
#[derive(Clone, Debug)]
pub struct Snake {
    /// 身体序列：首项=蛇头，末项=蛇尾
    body: Vec<Coord>,
    /// 当前朝向
    direction: Direction,
    /// 单指令缓冲槽
    buffered_turn: Option<Direction>,
}

impl Snake {
    /// 创建新蛇，仅含蛇头
    pub fn new(start: Coord, direction: Direction) -> Self {
        Self {
            body: vec![start],
            direction,
            buffered_turn: None,
        }
    }

    /// 获取蛇头坐标
    pub fn head(&self) -> Coord {
        // body 始终非空（由构造和 advance_head 保证），直接索引安全
        self.body[0]
    }

    /// 获取蛇身引用
    pub fn body(&self) -> &[Coord] {
        &self.body
    }

    /// 获取蛇身长度
    pub fn len(&self) -> usize {
        self.body.len()
    }

    /// 蛇身是否为空（构造时保证至少 1 节，实际永不返回 true）
    pub fn is_empty(&self) -> bool {
        self.body.is_empty()
    }

    /// 获取当前方向
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// 缓存转向指令（方向否决 + 新指令覆盖旧指令）
    pub fn buffer_turn(&mut self, dir: Direction) {
        // 方向否决：拒绝与当前朝向反向的指令
        if dir == self.direction.opposite() {
            return;
        }
        self.buffered_turn = Some(dir);
    }

    /// Tick 前应用缓冲转向
    pub fn apply_buffered_turn(&mut self) {
        if let Some(dir) = self.buffered_turn.take() {
            // 二次否决：缓冲指令可能在缓存后被当前方向变为非法
            // （极端情况：两次 buffer_turn，第二次覆盖第一次并改变方向）
            if dir != self.direction.opposite() {
                self.direction = dir;
            }
        }
    }

    /// 蛇头向当前方向平移一格，新头部添加到 body 前端
    /// 返回新蛇头坐标
    pub fn advance_head(&mut self) -> Coord {
        let head = self.head();
        let (dr, dc) = self.direction.delta();
        let new_row = (head.row as i16 + dr) as u16;
        let new_col = (head.col as i16 + dc) as u16;
        let new_head = Coord::new(new_row, new_col);
        self.body.insert(0, new_head);
        new_head
    }

    /// 移除蛇尾
    pub fn remove_tail(&mut self) {
        if self.body.len() > 1 {
            self.body.pop();
        }
    }

    /// 坐标是否被蛇身占据
    pub fn occupies(&self, coord: Coord) -> bool {
        self.body.contains(&coord)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_snake() {
        let s = Snake::new(Coord::new(5, 5), Direction::Right);
        assert_eq!(s.head(), Coord::new(5, 5));
        assert_eq!(s.len(), 1);
        assert_eq!(s.direction(), Direction::Right);
    }

    #[test]
    fn advance_head_right() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Right);
        let new_head = s.advance_head();
        assert_eq!(new_head, Coord::new(5, 6));
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn advance_head_up() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Up);
        let new_head = s.advance_head();
        assert_eq!(new_head, Coord::new(4, 5));
    }

    #[test]
    fn advance_head_left() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Left);
        let new_head = s.advance_head();
        assert_eq!(new_head, Coord::new(5, 4));
    }

    #[test]
    fn advance_head_down() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Down);
        let new_head = s.advance_head();
        assert_eq!(new_head, Coord::new(6, 5));
    }

    #[test]
    fn remove_tail() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Right);
        s.advance_head(); // 长度 2
        assert_eq!(s.len(), 2);
        s.remove_tail();
        assert_eq!(s.len(), 1);
        // 长度为 1 时 remove_tail 不移除
        s.remove_tail();
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn buffer_turn_valid() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Right);
        s.buffer_turn(Direction::Up);
        s.apply_buffered_turn();
        assert_eq!(s.direction(), Direction::Up);
    }

    #[test]
    fn buffer_turn_rejects_opposite() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Right);
        s.buffer_turn(Direction::Left); // 反向，应拒绝
        s.apply_buffered_turn();
        assert_eq!(s.direction(), Direction::Right); // 方向不变
    }

    #[test]
    fn buffer_turn_overwrite() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Right);
        s.buffer_turn(Direction::Up);
        s.buffer_turn(Direction::Down); // 新指令覆盖旧指令
                                        // Up 被覆盖为 Down，但 Down 也是 Right 的合法转向
        s.apply_buffered_turn();
        assert_eq!(s.direction(), Direction::Down);
    }

    #[test]
    fn occupies() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Right);
        s.advance_head(); // body: [(5,6), (5,5)]
        assert!(s.occupies(Coord::new(5, 5)));
        assert!(s.occupies(Coord::new(5, 6)));
        assert!(!s.occupies(Coord::new(5, 7)));
    }

    #[test]
    fn single_length_snake_remove_tail_noop() {
        let mut s = Snake::new(Coord::new(5, 5), Direction::Right);
        assert_eq!(s.len(), 1);
        s.remove_tail();
        assert_eq!(s.len(), 1);
    }
}
