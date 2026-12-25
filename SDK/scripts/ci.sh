#!/usr/bin/env bash
# EGLC SDK gate: the same checks run locally and by any CI.
set -euo pipefail
SDK_DIR="$(cd "$(dirname "$0")/.." && pwd)"
ROOT_DIR="$(cd "$SDK_DIR/.." && pwd)"
cd "$ROOT_DIR"
export PATH="$HOME/.cargo/bin:$PATH"

cargo fmt --all -- --check
for m in SDK/examples/*/Cargo.toml; do cargo fmt --manifest-path "$m" -- --check; done
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test --workspace --all-features
for d in minimal audit_trail log_bridge readonly_reader; do
  cargo run --quiet --manifest-path "SDK/examples/$d/Cargo.toml" >/dev/null
done
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
echo "EGLC checks passed"