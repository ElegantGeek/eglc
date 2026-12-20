#!/usr/bin/env bash
# EGLC SDK gate: the same checks run locally and by any CI.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

cargo fmt --all -- --check
for m in examples/*/Cargo.toml; do cargo fmt --manifest-path "$m" -- --check; done
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --all-features
for d in minimal audit_trail log_bridge readonly_reader; do
  cargo run --quiet --manifest-path "examples/$d/Cargo.toml" >/dev/null
done
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
echo "EGLC checks passed"
