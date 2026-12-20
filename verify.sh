#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
set -x
rustc -Vv
cargo fmt --all -- --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
cargo test --offline --release
cargo build --offline --release --target riscv64gc-unknown-none-elf
RUSTDOCFLAGS="-D warnings" cargo doc --offline --no-deps
cargo run --offline --release --example wakeup
cargo run --offline --release --example residency
python3 benchmarks/summary.py | diff -u benchmarks/summary.csv -
