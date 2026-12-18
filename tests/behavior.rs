use std::{cell::Cell, rc::Rc, time::Duration as D};
use timer_list::{IndexedTimerList, TimerEvent, TimerEventFn};

#[derive(Debug, PartialEq)]
struct Wake(usize);
impl TimerEvent for Wake {
    fn callback(self, _: D) {}
}

#[test]
fn equal_deadlines_and_boundaries() {
    let mut q = IndexedTimerList::new();
    assert_eq!(q.expire_one(D::MAX), None);
    let a = q.set(D::MAX, Wake(1));
    let b = q.set(D::MAX, Wake(2));
    q.set(D::MAX, Wake(3));
    let first = q.set(D::ZERO, Wake(0));
    assert_eq!(q.next_deadline(), Some(D::ZERO));
    assert!(q.cancel_by_id(&first));
    assert_eq!(q.next_deadline(), Some(D::MAX));
    assert_eq!(q.expire_one(D::MAX - D::from_nanos(1)), None);
    assert!(q.cancel_by_id(&b));
    assert!(!q.cancel_by_id(&b.clone()));
    assert_eq!(q.expire_one(D::MAX), Some((D::MAX, Wake(1))));
    assert!(!q.cancel_by_id(&a));
    assert_eq!(q.expire_one(D::MAX), Some((D::MAX, Wake(3))));
    assert!(q.is_empty());
}

#[test]
fn foreign_and_stale_handles() {
    let mut q = IndexedTimerList::new();
    let old = q.set(D::ZERO, Wake(1));
    let mut other = IndexedTimerList::new();
    other.set(D::ZERO, Wake(1));
    assert!(!other.cancel_by_id(&old));
    drop(q);
    let mut fresh = IndexedTimerList::new();
    fresh.set(D::ZERO, Wake(1));
    assert!(!fresh.cancel_by_id(&old));
    assert_eq!(other.len() + fresh.len(), 2);
}

#[test]
fn early_wake_releases_payload_and_timeout_runs_once() {
    let mut q = IndexedTimerList::new();
    let count = Rc::new(Cell::new(0));
    let event = || {
        let counter = count.clone();
        TimerEventFn::new(move |_| counter.set(counter.get() + 1))
    };
    let early = q.set(D::ZERO, event());
    assert!(q.cancel_by_id(&early));
    assert_eq!(Rc::strong_count(&count), 1);
    let late = q.set(D::ZERO, event());
    let (_, wake) = q.expire_one(D::ZERO).unwrap();
    assert!(!q.cancel_by_id(&late));
    wake.callback(D::ZERO);
    assert_eq!(count.get(), 1);
    assert!(q.expire_one(D::MAX).is_none());
}

// 用无序数组逐项查找作为独立参照，每一步都检查队列状态。
#[test]
fn mixed_operations_match_linear_model() {
    for mut seed in [7u64, 42, 2026, 1234567] {
        let mut rand = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize
        };
        let mut q = IndexedTimerList::new();
        let mut ids = Vec::new();
        let mut model: Vec<(D, usize)> = Vec::new();
        let mut now = D::ZERO;
        for _ in 0..25000 {
            match rand() % 10 {
                0..=4 => {
                    let d = now + D::from_millis((rand() % 50) as u64);
                    model.push((d, ids.len()));
                    ids.push(q.set(d, Wake(ids.len())));
                }
                5..=6 if !ids.is_empty() => {
                    let i = if !model.is_empty() && rand() % 2 == 0 {
                        model[rand() % model.len()].1
                    } else {
                        rand() % ids.len()
                    };
                    let before = model.len();
                    model.retain(|&(_, n)| n != i);
                    assert_eq!(q.cancel_by_id(&ids[i]), model.len() != before);
                }
                7 => {
                    let r = rand() % 13;
                    q.cancel(|e| e.0 % 13 == r);
                    model.retain(|&(_, n)| n % 13 != r);
                }
                _ => {
                    now += D::from_millis((rand() % 5) as u64);
                    let expected = model.iter().min().copied().filter(|&(d, _)| d <= now);
                    if let Some(x) = expected {
                        model.retain(|&v| v != x);
                    }
                    assert_eq!(q.expire_one(now), expected.map(|(d, n)| (d, Wake(n))));
                }
            }
            assert_eq!(q.len(), model.len());
            assert_eq!(q.next_deadline(), model.iter().map(|x| x.0).min());
        }
        model.sort_unstable();
        for (d, n) in model {
            assert_eq!(q.expire_one(D::MAX), Some((d, Wake(n))));
        }
        assert!(q.is_empty());
    }
}
