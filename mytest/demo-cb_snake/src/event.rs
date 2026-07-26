/// 游戏事件枚举
#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
    /// 进食事件
    FoodEaten { score: u32, level: u32 },
    /// 游戏结束事件
    GameOver { final_score: u32 },
    /// 升级事件
    LevelUp { new_level: u32 },
}

/// 事件监听器类型别名
type EventListener = Box<dyn Fn(&GameEvent)>;

/// 事件总线
/// 解耦得分事件与后续逻辑（音效触发、UI 更新等）
pub struct EventBus {
    listeners: Vec<EventListener>,
}

impl EventBus {
    /// 创建空事件总线
    pub fn new() -> Self {
        Self {
            listeners: Vec::new(),
        }
    }

    /// 注册事件监听器
    pub fn register(&mut self, listener: EventListener) {
        self.listeners.push(listener);
    }

    /// 发射事件，通知所有监听器
    pub fn emit(&self, event: &GameEvent) {
        for listener in &self.listeners {
            listener(event);
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn event_bus_emit_food_eaten() {
        let received = Rc::new(RefCell::new(Vec::new()));
        let received_clone = received.clone();

        let mut bus = EventBus::new();
        bus.register(Box::new(move |event| {
            received_clone.borrow_mut().push(format!("{:?}", event));
        }));

        bus.emit(&GameEvent::FoodEaten { score: 5, level: 1 });
        bus.emit(&GameEvent::LevelUp { new_level: 2 });

        let events = received.borrow();
        assert_eq!(events.len(), 2);
        assert!(events[0].contains("FoodEaten"));
        assert!(events[1].contains("LevelUp"));
    }

    #[test]
    fn event_bus_empty() {
        let bus = EventBus::new();
        bus.emit(&GameEvent::GameOver { final_score: 0 });
        // 无监听器，不崩溃
    }
}
