use super::types::Coord;

/// 边界碰撞检测
/// 检查蛇头坐标是否超出网格边界
/// 注意：Coord 使用 u16，天然排除负数，仅检查上界
pub fn hits_boundary(head: Coord, width: u16, height: u16) -> bool {
    head.row >= height || head.col >= width
}

/// 自碰撞检测
/// 关键约束：使用移动前的全量坐标，防止"蛇头追咬即将消失的尾部"误判
///
/// # 参数
/// - `new_head`: 移动后的新蛇头坐标
/// - `body`: 移动前的蛇身坐标（含旧蛇头）
/// - `will_eat`: 本次 Tick 是否会进食
///
/// # 逻辑
/// - 若 `will_eat == true`：尾部不会消失，检查 new_head 是否在 body 中
/// - 若 `will_eat == false`：尾部会消失，检查 new_head 是否在 body[..len-1] 中
///   （排除尾部节点，因为尾部即将被移除）
pub fn hits_self(new_head: Coord, body: &[Coord], will_eat: bool) -> bool {
    if body.is_empty() {
        return false;
    }

    if will_eat {
        // 尾部不会消失 → 检查全量蛇身
        body.contains(&new_head)
    } else {
        // 尾部会消失 → 排除尾部后检查
        let check_range = &body[..body.len() - 1];
        check_range.contains(&new_head)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_collision_top() {
        // 蛇头行索引 = height → 越界
        assert!(hits_boundary(Coord::new(20, 5), 20, 20));
    }

    #[test]
    fn boundary_collision_right() {
        // 蛇头列索引 = width → 越界
        assert!(hits_boundary(Coord::new(5, 20), 20, 20));
    }

    #[test]
    fn boundary_no_collision_inside() {
        assert!(!hits_boundary(Coord::new(0, 0), 20, 20));
        assert!(!hits_boundary(Coord::new(19, 19), 20, 20));
        assert!(!hits_boundary(Coord::new(10, 10), 20, 20));
    }

    #[test]
    fn boundary_no_collision_edge() {
        // 刚好在边界内
        assert!(!hits_boundary(Coord::new(19, 0), 20, 20));
        assert!(!hits_boundary(Coord::new(0, 19), 20, 20));
    }

    #[test]
    fn self_collision_direct_hit() {
        // 蛇身 [(5,5), (5,4), (5,3)]，蛇头移到 (5,4) → 自碰
        let body = vec![Coord::new(5, 5), Coord::new(5, 4), Coord::new(5, 3)];
        assert!(hits_self(Coord::new(5, 4), &body, false));
    }

    #[test]
    fn self_collision_no_hit() {
        // 蛇身 [(5,5), (5,4)]，蛇头移到 (5,6) → 不碰
        let body = vec![Coord::new(5, 5), Coord::new(5, 4)];
        assert!(!hits_self(Coord::new(5, 6), &body, false));
    }

    #[test]
    fn self_collision_chasing_tail_not_false_positive() {
        // 关键测试：蛇头追咬即将消失的尾部 → 不应判为自碰
        // 蛇身排列：头(5,5) → (5,4) → (5,3) → (6,3) → (6,4) 尾(6,5)
        // 蛇向右走，下一 Tick 蛇头移到 (5,6)，不是尾部位置
        // 但更关键的场景：蛇身围成 U 形，蛇头即将移入尾部位置
        // 蛇身: 头(5,5) → (6,5) → (6,4) → (6,3) → (5,3) → (5,4) 尾(5,5)...
        // 简化测试：
        // body = [(5,5), (5,6), (6,6), (6,5)]  蛇向左走
        // 新蛇头 = (5,4)，尾部 (6,5) 将被移除
        // (5,4) 不在 body[..3] = [(5,5), (5,6), (6,6)] 中 → 不碰
        let body = vec![
            Coord::new(5, 5),
            Coord::new(5, 6),
            Coord::new(6, 6),
            Coord::new(6, 5),
        ];
        assert!(!hits_self(Coord::new(5, 4), &body, false));
    }

    #[test]
    fn self_collision_chasing_tail_with_eat() {
        // 进食时尾部不消失，检查范围包含全量蛇身
        // body = [(5,5), (5,6), (6,6), (6,5)]
        // 新蛇头 = (6,5) → 在 body 中 → 自碰（因为尾部不移除）
        let body = vec![
            Coord::new(5, 5),
            Coord::new(5, 6),
            Coord::new(6, 6),
            Coord::new(6, 5),
        ];
        assert!(hits_self(Coord::new(6, 5), &body, true));
    }

    #[test]
    fn self_collision_tail_excluded_when_not_eating() {
        // 不进食时，尾部位置不应触发自碰
        // body = [(5,5), (5,6), (6,6), (6,5)]
        // 新蛇头 = (6,5)（尾部位置），will_eat = false → 尾部将消失 → 不碰
        let body = vec![
            Coord::new(5, 5),
            Coord::new(5, 6),
            Coord::new(6, 6),
            Coord::new(6, 5),
        ];
        assert!(!hits_self(Coord::new(6, 5), &body, false));
    }

    #[test]
    fn self_collision_single_cell_body() {
        // 蛇身长度为 1，不进食时 body[..0] 为空 → 不碰
        let body = vec![Coord::new(5, 5)];
        assert!(!hits_self(Coord::new(5, 6), &body, false));
    }

    #[test]
    fn self_collision_empty_body() {
        let body: Vec<Coord> = vec![];
        assert!(!hits_self(Coord::new(5, 5), &body, false));
    }
}
