use std::{rc::Rc, time::Duration as D};
use timer_list::{IndexedTimerList, TimerEvent, TimerList};

struct Timeout {
    ticket: usize,
    task: Rc<()>,
}
impl TimerEvent for Timeout {
    fn callback(self, _: D) {}
}

fn main() {
    // 同一个任务反复等待，每毫秒提前醒来，再次等待。所有旧超时尚未到期。
    let task = Rc::new(());
    let mut lazy = TimerList::new();
    let mut eager = IndexedTimerList::new();
    let latest = 1000;
    for ticket in 1..=latest {
        let deadline = D::from_millis(5000 + ticket);
        let make = || Timeout {
            ticket: ticket as usize,
            task: task.clone(),
        };
        lazy.set(deadline, make());
        let id = eager.set(deadline, make());
        if ticket != latest {
            assert!(eager.cancel_by_id(&id));
        }
    }
    let refs = Rc::strong_count(&task) - 1;
    println!(
        "到期前，延迟失效队列持有 {} 个任务引用，立即取消队列持有 {} 个",
        refs - eager.len(),
        eager.len()
    );
    assert_eq!((refs - eager.len(), eager.len()), (1000, 1));
    let mut ignored = 0;
    let mut valid = 0;
    while let Some((_, event)) = lazy.expire_one(D::MAX) {
        assert!(Rc::ptr_eq(&event.task, &task));
        if event.ticket == latest as usize {
            valid += 1;
        } else {
            ignored += 1;
        }
    }
    assert_eq!((ignored, valid), (999, 1));
    assert_eq!(eager.expire_one(D::MAX).unwrap().1.ticket, latest as usize);
    assert!(eager.is_empty());
    assert_eq!(Rc::strong_count(&task), 1);
    println!(
        "延迟失效跳过 {ignored} 个过期票据。两边各有 1 个有效超时，清空后均释放全部事件引用。"
    );
}
