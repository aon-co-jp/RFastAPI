#!/usr/bin/env bash
# CPython C拡張(rfastapi_cext)をビルドし、Starlette差分・等価性・速度を確認する(Python 3.12 / 3.14)。
#   PowerShell: wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/test-cext-wsl.sh
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/bin:/bin"
for v in 3.12 3.14; do
  out="$HOME/rfastapi-cext/py$v"; mkdir -p "$out"
  (cd /mnt/f/RFastAPI && uv run --no-project --python "$v" --with setuptools python setup_cext.py -q build_ext --build-lib "$out" --build-temp "$HOME/rfastapi-cext/tmp$v")
  export PYTHONPATH="$out:/mnt/f/RFastAPI/python"
  unset RFASTAPI_LIB || true
  echo "[cext differential, Python $v]"
  uv run --no-project --python "$v" --with starlette --with fastapi python /mnt/f/RFastAPI/bench/diff_cext.py 20000
  echo "[router equivalence via cext, Python $v]"
  uv run --no-project --python "$v" --with starlette --with fastapi --with httpx python /mnt/f/RFastAPI/tests/accel/test_router_equiv.py
done
echo "[bench cext]"
export PYTHONPATH="$HOME/rfastapi-cext/py3.12:/mnt/f/RFastAPI/python"
uv run --no-project --python 3.12 --with starlette --with fastapi python /mnt/f/RFastAPI/bench/bench_ctable.py
