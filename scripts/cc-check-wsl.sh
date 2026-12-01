#!/usr/bin/env bash
# C版(rfastapi_cabi.c)を警告付きでコンパイルして共有ライブラリを作る。
set -euo pipefail
export PATH="/usr/bin:/bin"
mkdir -p "$HOME/rfastapi-c"
gcc -std=c99 -O2 -Wall -Wextra -shared -fPIC -fvisibility=hidden /mnt/f/RFastAPI/c/rfastapi_cabi.c -o "$HOME/rfastapi-c/librfastapi_c.so"
echo "compiled OK: $HOME/rfastapi-c/librfastapi_c.so"
