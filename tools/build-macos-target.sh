#!/bin/sh
# Stage both executables for tools/bundle.sh before any signing credentials are loaded.
set -eu
cd "$(dirname "$0")/.."
target=${1:?expected a macOS target triple}
case "$target" in
    aarch64-apple-darwin) arch=arm64 ;;
    x86_64-apple-darwin) arch=x86_64 ;;
    *) echo "Unsupported macOS target: $target" >&2; exit 2 ;;
esac
set -- --release --locked --target "$target" --bin TesseBigChart --bin degenview-alert-agent
if [ -n "${DEGENVIEW_ICLOUD:-}" ]; then
    set -- "$@" --features icloud
fi
cargo build "$@"
mkdir -p target/release
for binary in TesseBigChart degenview-alert-agent; do
    source_path="target/$target/release/$binary"
    actual=$(lipo -archs "$source_path")
    if [ "$actual" != "$arch" ]; then
        echo "Wrong architecture for $binary: expected $arch, found $actual" >&2
        exit 1
    fi
    cp "$source_path" "target/release/$binary"
done
