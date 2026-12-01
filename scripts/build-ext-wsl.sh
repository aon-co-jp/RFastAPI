#!/usr/bin/env bash
# Mojo Python拡張(rfastapi_native.so、Python 3専用)をビルドする。出力: ~/rfastapi-mojo/build/rfastapi_native.so
#   PowerShell: wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/build-ext-wsl.sh
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/bin:/bin"
. "$HOME/rfastapi-mojo/.venv/bin/activate"
mkdir -p "$HOME/rfastapi-mojo/build"
mojo build -I /mnt/f/RFastAPI/mojo /mnt/f/RFastAPI/mojo/rfastapi_native.mojo --emit shared-lib \
  -o "$HOME/rfastapi-mojo/build/rfastapi_native.so"
echo built rfastapi_native.so
