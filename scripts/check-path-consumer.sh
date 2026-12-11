#!/usr/bin/env bash
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
consumer=$(mktemp -d /tmp/orbit-ui-consumer.XXXXXX)
trap 'rm -rf "$consumer"' EXIT
cp "$repo/rust-toolchain.toml" "$consumer/"
cd "$consumer"

cargo init --quiet --bin --name orbit-path-consumer --edition 2024 --vcs none
cargo add orbit-ui --path "$repo/crates/orbit-ui"
cp "$repo/examples/hello-world/src/main.rs" src/main.rs
mkdir src/bin
cp "$repo/examples/hello-world/examples/vertical_slice.rs" src/bin/vertical_slice.rs
cargo build --locked --bins

# An unqualified inverse query fails if more than one GPUI package resolved.
tree=$(cargo tree --locked -i gpui)
printf '%s\n' "$tree"
if [ "${tree%%$'\n'*}" != "gpui v0.3.0" ]; then
    printf '%s\n' 'Expected one GPUI package, pinned to 0.3.0.' >&2
    exit 1
fi

# GPUI 0.3.0 lays out text but draws no glyphs without the macOS font backend.
if [ "$(uname -s)" = Darwin ]; then
    features=$(cargo tree --locked -e features -i gpui_platform_macos)
    if ! grep -Fq 'gpui_platform_macos feature "font-kit"' <<< "$features"; then
        printf '%s\n' 'Expected the macOS GPUI font-kit feature for native text rendering.' >&2
        exit 1
    fi
fi
