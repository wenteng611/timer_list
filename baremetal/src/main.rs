#![no_std]
#![no_main]

use core::{
    alloc::{GlobalAlloc, Layout},
    arch::{asm, global_asm},
    ptr::{addr_of, null_mut, write_volatile},
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
use timer_list::{IndexedTimerList, TimerEvent};

global_asm!(
    r#"
.section .text.entry
.globl _start
_start:
    la sp, stack_top
    call run
1:  j 1b
"#
);

extern "C" {
    static heap_start: u8;
    static heap_end: u8;
}

// 仅用于本次单核短程序。分配区由链接脚本预留，关机时整体丢弃。
struct Arena;
#[global_allocator]
static ARENA: Arena = Arena;
static USED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Arena {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let start = addr_of!(heap_start) as usize;
        let limit = addr_of!(heap_end) as usize;
        let mut pos = 0;
        let result = USED.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |offset| {
            let mask = layout.align() - 1;
            pos = (start + offset).checked_add(mask)? & !mask;
            let end = pos.checked_add(layout.size())?;
            if end > limit {
                None
            } else {
                Some(end - start)
            }
        });
        if result.is_ok() {
            pos as *mut u8
        } else {
            null_mut()
        }
    }
    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}

// QEMU virt 的串口和测试退出设备。
fn print(s: &str) {
    for b in s.bytes() {
        unsafe { write_volatile(0x1000_0000 as *mut u8, b) }
    }
}
fn finish(code: u32) -> ! {
    unsafe { write_volatile(0x10_0000 as *mut u32, code) }
    loop {
        core::hint::spin_loop();
    }
}
#[panic_handler]
fn fail(_: &core::panic::PanicInfo) -> ! {
    print("FAIL\n");
    finish(0x13333)
}

fn now() -> Duration {
    let ticks: u64;
    // virt 默认时基为 10 MHz，读取模拟硬件计数器，不启用中断。
    unsafe { asm!("rdtime {}", out(reg) ticks, options(nomem, nostack)) }
    Duration::from_nanos(ticks * 100)
}

struct Wake(&'static str);
impl TimerEvent for Wake {
    fn callback(self, _: Duration) {
        print(self.0);
    }
}

#[no_mangle]
extern "C" fn run() -> ! {
    let mut q = IndexedTimerList::new();
    let deadline = now() + Duration::from_millis(20);
    let first = q.set(deadline, Wake("B\n"));
    let canceled = q.set(deadline, Wake("A\n"));
    q.set(deadline, Wake("C\n"));
    assert!(q.cancel_by_id(&canceled));
    assert!(!q.cancel_by_id(&canceled));
    assert!(q.expire_one(deadline - Duration::from_nanos(1)).is_none());
    print("A canceled\n");
    for expected in ["B\n", "C\n"] {
        let (d, event) = loop {
            if let Some(pair) = q.expire_one(now()) {
                break pair;
            }
        };
        assert_eq!(d, deadline);
        assert_eq!(event.0, expected);
        event.callback(now());
    }
    assert!(!q.cancel_by_id(&first) && q.is_empty());
    print("PASS timer_list riscv64\n");
    finish(0x5555)
}
