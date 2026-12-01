#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/bin:/bin"
bash /mnt/f/RFastAPI/scripts/cc-check-wsl.sh
export RFASTAPI_LIB="$HOME/rfastapi-c/librfastapi_c.so" PYTHONPATH="/mnt/f/RFastAPI/python"
uv run --no-project --python 3.12 --with starlette --with fastapi python /mnt/f/RFastAPI/bench/bench_ctable.py
