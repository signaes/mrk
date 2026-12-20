#!/bin/sh
# Repository gate: run this before claiming a change works.
set -eu

cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy --workspace --all-targets --no-default-features -- -D warnings
cargo clippy --workspace --all-targets --no-default-features --features html -- -D warnings
cargo clippy --workspace --all-targets --no-default-features --features svg -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
cargo test --workspace --no-default-features --features html
cargo test --workspace --no-default-features --features svg
cargo llvm-cov --workspace --all-targets --all-features --fail-under-lines 100 --fail-under-functions 100
