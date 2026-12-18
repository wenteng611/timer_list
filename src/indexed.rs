use crate::{TimeValue, TimerEvent};
use alloc::{collections::BTreeMap, sync::Arc};

type Key = (TimeValue, u64);

/// 定时事件的取消凭证。可以复制给多个等待者，但只有第一次取消会成功。
/// 凭证不持有事件本身，队列销毁后凭证仍可安全丢弃。
#[derive(Clone, Debug)]
pub struct TimerId {
    owner: Arc<()>,
    key: Key,
}

/// 支持精确取消的定时队列。同一时刻到期的事件按注册顺序取出。
/// 调用者负责传入单调时间、并发互斥和执行回调。
pub struct IndexedTimerList<E: TimerEvent> {
    owner: Arc<()>,
    next: u64,
    events: BTreeMap<Key, E>,
}

impl<E: TimerEvent> Default for IndexedTimerList<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: TimerEvent> IndexedTimerList<E> {
    /// 创建空队列，每个队列用一个独立的引用计数对象标识。
    pub fn new() -> Self {
        Self {
            owner: Arc::new(()),
            next: 0,
            events: BTreeMap::new(),
        }
    }

    /// 当前尚未取出或取消的事件数。
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// 队列中是否没有事件。
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// 注册事件，序号耗尽时原样返回事件，防止旧凭证误删新事件。
    pub fn try_set(&mut self, deadline: TimeValue, event: E) -> Result<TimerId, E> {
        let Some(next) = self.next.checked_add(1) else {
            return Err(event);
        };
        let key = (deadline, self.next);
        self.next = next;
        self.events.insert(key, event);
        Ok(TimerId {
            owner: Arc::clone(&self.owner),
            key,
        })
    }

    /// 注册事件并返回凭证。若已用尽全部可分配序号则触发 panic。
    pub fn set(&mut self, deadline: TimeValue, event: E) -> TimerId {
        self.try_set(deadline, event)
            .unwrap_or_else(|_| panic!("定时事件序号已耗尽"))
    }

    /// 只取消本队列中仍在等待的指定事件，成功时返回 true。
    pub fn cancel_by_id(&mut self, id: &TimerId) -> bool {
        Arc::ptr_eq(&self.owner, &id.owner) && self.events.remove(&id.key).is_some()
    }

    /// 删除所有满足条件的事件，仍需逐个判断。
    pub fn cancel(&mut self, condition: impl Fn(&E) -> bool) {
        self.events.retain(|_, event| !condition(event));
    }

    /// 查询最早截止时间，不取出事件。
    pub fn next_deadline(&self) -> Option<TimeValue> {
        self.events.first_key_value().map(|(key, _)| key.0)
    }

    /// 至多取出一个已经到期的事件，由调用方在释放队列锁后执行回调。
    pub fn expire_one(&mut self, now: TimeValue) -> Option<(TimeValue, E)> {
        if self.next_deadline()? > now {
            return None;
        }
        self.events
            .pop_first()
            .map(|((deadline, _), event)| (deadline, event))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TimerEventFn;

    #[test]
    fn sequence_never_wraps() {
        let mut q = IndexedTimerList::new();
        q.next = u64::MAX - 1;
        let id = q.set(TimeValue::ZERO, TimerEventFn::new(|_| {}));
        assert!(q
            .try_set(TimeValue::ZERO, TimerEventFn::new(|_| {}))
            .is_err());
        assert!(q.cancel_by_id(&id));
    }
}
