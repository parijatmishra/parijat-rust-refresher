#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"

# Compile every standalone snippet in compile-fail/ with rustc (metadata only) and write its
# compiler diagnostics to <name>.stderr. Fails if any snippet compiles without error.
rustc=$(rustup which rustc)
shopt -s nullglob
failed=()

for src in compile-fail/*.rs; do
    out=$TMP_DIR/${src##*/}.stderr
    status=0
    "$rustc" --edition 2024 --emit=metadata --out-dir "$TMP_DIR" \
        --color=never --remap-path-prefix "$PWD/=" "$src" \
        > /dev/null 2> "$out" || status=$?
    if (( status == 0 )); then
        failed+=("$src (compiled without error)")
    else
        mv -f -- "$out" "${src%.rs}.stderr"
    fi
done

(( ${#failed[@]} == 0 )) || fail "Failed: ${failed[*]}"
