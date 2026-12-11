#!/usr/bin/env bash
set -eu

# Catch common inline Rust color literals, not unrelated hex flags or IDs.
# This is a line-based guard, not a Rust parser.
pattern='"#[[:xdigit:]]{3,4}"|"#[[:xdigit:]]{6}([[:xdigit:]]{2})?"|(^|[^[:alnum:]_])(rgb|rgba)[[:space:]]*\([[:space:]]*0[xX][[:xdigit:]_]+|(^|[^[:alnum:]_])(hsl|hsla)[[:space:]]*\([[:space:]]*[+-]?([0-9]|\.[0-9])'

if matches=$(git grep --untracked -nE -- "$pattern" 'crates/orbit-components/src/*.rs'); then
    printf '%s\n' "$matches" >&2
    printf '%s\n' 'Use a semantic orbit-theme token instead of an inline component color.' >&2
    exit 1
else
    status=$?
    if [ "$status" -ne 1 ]; then
        exit "$status"
    fi
fi
