#!/usr/bin/env bash
# Mojo共有ライブラリをビルドし、Python 2.7(~/py27)と3.x(3.9/3.12/3.14)から呼んで確認する。
#   PowerShell: wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/test-cabi-wsl.sh
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/bin:/bin"
. "$HOME/rfastapi-mojo/.venv/bin/activate"
mkdir -p "$HOME/rfastapi-mojo/build"
mojo build -I /mnt/f/RFastAPI/mojo /mnt/f/RFastAPI/mojo/rfastapi_cabi.mojo --emit shared-lib -o "$HOME/rfastapi-mojo/build/librfastapi.so"
export RFASTAPI_LIB="$HOME/rfastapi-mojo/build/librfastapi.so"
T=/mnt/f/RFastAPI/tests/mojo/test_cabi.py
[ -x "$HOME/py27/bin/python2.7" ] && "$HOME/py27/bin/python2.7" "$T" || echo "python2.7 skipped (scripts/build-py27-wsl.sh)"
for v in 3.9 3.12 3.14; do uv run --no-project --python "$v" python "$T"; done
