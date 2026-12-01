#!/usr/bin/env bash
# Mojoハンドラ拡張(rfastapi_handlers.so)をビルドする。出力: ~/rfastapi-mojo/build/rfastapi_handlers.so
#   PowerShell: wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/build-handlers-wsl.sh
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/bin:/bin"
. "$HOME/rfastapi-mojo/.venv/bin/activate"
mkdir -p "$HOME/rfastapi-mojo/build"
mojo build -I /mnt/f/RFastAPI/mojo /mnt/f/RFastAPI/mojo/rfastapi_handlers.mojo --emit shared-lib \
  -o "$HOME/rfastapi-mojo/build/rfastapi_handlers.so"
echo built rfastapi_handlers.so
