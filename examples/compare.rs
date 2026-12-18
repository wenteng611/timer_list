use std::{
    hint::black_box,
    time::{Duration as D, Instant},
};
use timer_list::{IndexedTimerList, TimerEvent, TimerId, TimerList};

struct Wake(usize);
impl TimerEvent for Wake {
    fn callback(self, _: D) {}
}

fn deadline(i: usize) -> D {
    D::from_nanos((i as u64 * 7919) % 65537)
}

fn run(indexed: bool, order: &[usize], k: usize) -> [u128; 3] {
    let start = Instant::now();
    let registered;
    let canceled;
    let mut sum = 0;
    let mut count = 0;
    if indexed {
        let mut q = IndexedTimerList::new();
        let ids: Vec<_> = (0..order.len())
            .map(|i| q.set(deadline(i), Wake(i)))
            .collect();
        registered = Instant::now();
        for &i in &order[..k] {
            assert!(q.cancel_by_id(&ids[i]));
        }
        canceled = Instant::now();
        while let Some((_, e)) = q.expire_one(D::MAX) {
            sum += black_box(e.0);
            count += 1;
        }
    } else {
        let mut q = TimerList::new();
        for i in 0..order.len() {
            q.set(deadline(i), Wake(i));
        }
        registered = Instant::now();
        for &i in &order[..k] {
            q.cancel(|e| e.0 == i);
        }
        canceled = Instant::now();
        while let Some((_, e)) = q.expire_one(D::MAX) {
            sum += black_box(e.0);
            count += 1;
        }
    }
    let end = Instant::now();
    assert_eq!(count, order.len() - k);
    assert_eq!(sum, order[k..].iter().sum::<usize>());
    [
        (registered - start).as_nanos(),
        (canceled - registered).as_nanos(),
        (end - start).as_nanos(),
    ]
}

fn main() {
    eprintln!("TimerId bytes = {}", std::mem::size_of::<TimerId>());
    println!("n,percent,k,round,queue,register_ns,cancel_ns,total_ns");
    for n in [64, 512, 4096, 16384] {
        let mut order: Vec<_> = (0..n).collect();
        let mut seed = 2026u64;
        for i in (1..n).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            order.swap(i, (seed >> 32) as usize % (i + 1));
        }
        for p in [0, 1, 10, 50] {
            let k = (n * p + 50) / 100;
            for round in 0..=7 {
                for indexed in [round % 2 == 0, round % 2 != 0] {
                    let [a, b, c] = run(indexed, &order, k);
                    if round != 0 {
                        let name = if indexed { "indexed" } else { "heap" };
                        println!("{n},{p},{k},{round},{name},{a},{b},{c}");
                    }
                }
            }
        }
    }
}
