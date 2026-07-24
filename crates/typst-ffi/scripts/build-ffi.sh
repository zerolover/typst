#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
DIST_DIR="$REPO_ROOT/dist/typst-ffi"
LIB_SOURCE_DIR="$REPO_ROOT/target/release-ffi"
INCLUDE_DIR="$DIST_DIR/inc/typst_ffi"
LIB_DIR="$DIST_DIR/libs"

if ! command -v cargo >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    . "$HOME/.cargo/env"
fi

mkdir -p "$INCLUDE_DIR" "$LIB_DIR"

cargo build --manifest-path "$REPO_ROOT/Cargo.toml" -p typst-ffi --profile release-ffi

cp "$REPO_ROOT/crates/typst-ffi/include/typst_ffi.h" "$INCLUDE_DIR/typst_ffi.h"
if [ "$(uname -s)" = "Darwin" ]; then
    cp "$LIB_SOURCE_DIR/libtypst_ffi.dylib" "$LIB_DIR/"
    install_name_tool -id "@rpath/libtypst_ffi.dylib" "$LIB_DIR/libtypst_ffi.dylib"
else
    cp "$LIB_SOURCE_DIR/libtypst_ffi.so" "$LIB_DIR/"
fi

find "$DIST_DIR" -type f | sort
