#!/usr/bin/env bash
# Prints the path of an oha binary (https://github.com/hatoo/oha), downloading it next to this
# script the first time.
set -euo pipefail

if command -v oha >/dev/null 2>&1; then
    command -v oha
    exit 0
fi

here=$(cd "$(dirname "$0")" && pwd)
bin="$here/.bin/oha"
if [ ! -x "$bin" ]; then
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64) asset=oha-linux-amd64 ;;
        Linux-aarch64) asset=oha-linux-arm64 ;;
        Darwin-arm64) asset=oha-macos-arm64 ;;
        Darwin-x86_64) asset=oha-macos-amd64 ;;
        *) echo "Install oha yourself: https://github.com/hatoo/oha" >&2; exit 1 ;;
    esac
    mkdir -p "$here/.bin"
    curl -fsSL -o "$bin" "https://github.com/hatoo/oha/releases/latest/download/$asset" >&2
    chmod +x "$bin"
fi
echo "$bin"
