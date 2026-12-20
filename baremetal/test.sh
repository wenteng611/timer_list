#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
elf=target/riscv64gc-unknown-none-elf/release/timer-smoke
if [[ ${1:-} != run ]]; then
    cargo fmt --manifest-path baremetal/Cargo.toml -- --check
    cargo rustc --manifest-path baremetal/Cargo.toml --target-dir target --release --offline --target riscv64gc-unknown-none-elf -- -C "link-arg=-T$PWD/baremetal/link.ld"
fi
if [[ ${1:-} != build ]]; then
    qemu-system-riscv64 --version | head -n1
    result=$(timeout 10s qemu-system-riscv64 -machine virt -smp 1 -m 128M -bios none -kernel "$elf" -nographic -monitor none)
    printf '%s\n' "$result"
    [[ "$result" == $'A canceled\nB\nC\nPASS timer_list riscv64' ]]
fi
