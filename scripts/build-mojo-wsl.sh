#!/usr/bin/env bash
# Mojo??????????????????????????? tests/mojo ???????????#   PowerShell: wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/build-mojo-wsl.sh
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/local/bin:/usr/bin:/bin"
. "$HOME/rfastapi-mojo/.venv/bin/activate"
SRC=/mnt/f/RFastAPI
OUT="$HOME/rfastapi-mojo/build"; mkdir -p "$OUT"
mojo build -I "$SRC/mojo" "$SRC/mojo/rfastapi_native.mojo" --emit shared-lib -o "$OUT/rfastapi_native.so"
uv pip install -q pytest
rm -f "$OUT/test_cabi.py"
cp "$SRC/tests/mojo/parity.py" "$SRC/tests/mojo/test_native.py" "$OUT/"
(cd "$OUT" && python -m pytest -q .)
# test_cabi.py is a standalone script that needs librfastapi.so: run scripts/test-cabi-wsl.sh instead.
