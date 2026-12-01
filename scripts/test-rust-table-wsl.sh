#!/usr/bin/env bash
# Rust route table (drop-in librfastapi): diff against Starlette (diff_ctable) and bench vs the C table.
#   wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/test-rust-table-wsl.sh
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/usr/bin:/bin"
R=/mnt/f/RFastAPI
export CARGO_TARGET_DIR="$HOME/rfastapi-rust-target"
(cd $R/rust/rfastapi-core && cargo build --release -q)
mkdir -p "$HOME/rfastapi-cpp"; gcc -O3 -shared -fPIC $R/c/rfastapi_cabi.c -o "$HOME/rfastapi-cpp/librfastapi_c.so"
RS="$CARGO_TARGET_DIR/release/librfastapi_core.so"
echo "[Rust table vs Starlette]"
RFASTAPI_LIB="$RS" PYTHONPATH=$R/python uv run --no-project --python 3.12 --with starlette python $R/bench/diff_ctable.py 6000
echo "[bench: C then Rust]"
for l in "$HOME/rfastapi-cpp/librfastapi_c.so" "$RS"; do
  RFASTAPI_LIB="$l" PYTHONPATH=$R/python uv run --no-project --python 3.12 --with starlette python $R/bench/bench_ctable.py 2>&1 | tail -4
done
