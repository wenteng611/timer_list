# timer_list · ArceOS 定时事件的精确取消

[实验报告](reports/lab6.md) · [核心实现](src/indexed.rs) · [差分测试](tests/behavior.rs) · [性能汇总](reports/summary.csv) · [RISC-V 运行日志](reports/qemu.log)

本仓库基于 [arceos-org/timer_list](https://github.com/arceos-org/timer_list/tree/4fa2875f7bc0672fb96315ce8c0107e158e44e36)。原有 `TimerList` 仍可使用。新增的 `IndexedTimerList` 适用于需要逐个取消超时事件的场景，在注册时返回凭证，允许调用者直接删除仍在等待的事件。

```rust
use timer_list::{IndexedTimerList, TimerEventFn, TimeValue};

let mut q = IndexedTimerList::new();
let id = q.set(TimeValue::from_secs(1), TimerEventFn::new(|_| panic!("不应触发")));
assert!(q.cancel_by_id(&id));
assert!(!q.cancel_by_id(&id));
assert!(q.is_empty());
```

## 验收入口

在仓库根目录运行。主机测试需要 Rust 和 C 链接器。完整验证另需 rustfmt、Clippy、Python 3、Bash、diff 及 RISC-V 编译目标。裸机验证另需 QEMU 和 timeout。

```bash
cargo test --release --offline
cargo run --release --offline --example wakeup
rustup target add riscv64gc-unknown-none-elf
bash verify.sh
bash baremetal/test.sh
```

完整结果见 [验证日志](reports/final-check.log)。以下为上游接口及使用示例。

## 上游 timer_list

[![Crates.io](https://img.shields.io/crates/v/timer_list)](https://crates.io/crates/timer_list)
[![Docs.rs](https://docs.rs/timer_list/badge.svg)](https://docs.rs/timer_list)
[![CI](https://github.com/arceos-org/timer_list/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/arceos-org/timer_list/actions/workflows/ci.yml)

A list of timed events that will be triggered sequentially when the timer
expires.

### Examples

```rust
use timer_list::{TimerEvent, TimerEventFn, TimerList};
use std::time::{Duration, Instant};

let mut timer_list = TimerList::new();

// set a timer that will be triggered after 1 second
let start_time = Instant::now();
timer_list.set(Duration::from_secs(1), TimerEventFn::new(|now| {
    println!("timer event after {:?}", now);
}));

while !timer_list.is_empty() {
    // check if there is any event that is expired
    let now = Instant::now().duration_since(start_time);
    if let Some((deadline, event)) = timer_list.expire_one(now) {
        // trigger the event, will print "timer event after 1.00s"
        event.callback(now);
        break;
    }
    std::thread::sleep(Duration::from_millis(10)); // relax the CPU
}
```
