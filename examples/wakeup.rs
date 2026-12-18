use std::time::Duration as D;
use timer_list::{IndexedTimerList, TimerEvent, TimerEventFn};

fn main() {
    let mut queue = IndexedTimerList::new();
    let ms = D::from_millis;
    let a = queue.set(ms(100), TimerEventFn::new(|_| panic!("甲不应再次被唤醒")));
    let b = queue.set(
        ms(100),
        TimerEventFn::new(|t| println!("{t:?} 乙等待超时，被唤醒")),
    );
    println!("0ms 甲、乙开始等待，超时时间均为 100ms");
    assert!(queue.cancel_by_id(&a));
    println!("30ms 甲收到数据，取消甲的超时事件");
    assert!(queue.expire_one(ms(99)).is_none());
    let (_, event) = queue.expire_one(ms(100)).unwrap();
    event.callback(ms(100));
    assert!(!queue.cancel_by_id(&b));
    assert!(queue.is_empty());
    println!("队列已空，乙的旧凭证已失效");
}
