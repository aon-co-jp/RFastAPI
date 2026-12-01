#!/usr/bin/env bash
# Rust security core: cargo test + build cdylib + differential fuzz vs Pydantic / parse_qsl.
#   wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/test-rust-wsl.sh
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/usr/bin:/bin"
R=/mnt/f/RFastAPI
cd $R/rust/rfastapi-core
export CARGO_TARGET_DIR="$HOME/rfastapi-rust-target"
cargo test --release -q 2>&1 | tail -3
cargo build --release -q
RFASTAPI_RS_LIB="$CARGO_TARGET_DIR/release/librfastapi_core.so" PYTHONPATH=$R/python uv run --no-project --python 3.12 --with pydantic --with starlette python $R/tests/test_rust_core.py
