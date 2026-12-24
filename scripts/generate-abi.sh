#!/usr/bin/env bash
# generate-abi.sh — Regenerate the machine-readable contract ABI from the
# built WASM's on-chain spec (source of truth: contracts/price-oracle/src).
#
# Usage: ./scripts/generate-abi.sh
#
# Outputs:
#   docs/abi.json — machine-readable Soroban contract spec (function
#                   signatures, parameter types, struct/enum definitions)
#
# Note: `stellar contract inspect` only accepts xdr-base64/xdr-base64-array/
# docs and is deprecated in favour of `stellar contract info interface`, whose
# `--output json-formatted` is what emits the JSON spec.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WASM_PATH="$ROOT_DIR/target/wasm32v1-none/release/price_oracle.wasm"
OUT_PATH="$ROOT_DIR/docs/abi.json"
# Golden SEP-40 interface snapshot (#975). Checked in CI so any ABI change
# shows up as a reviewable diff.
GOLDEN_PATH="$ROOT_DIR/contracts/price-oracle/testdata/sep40_interface.golden"

# `--check` regenerates the interface into a temp file and diffs it against the
# committed golden snapshot instead of writing docs/abi.json.
CHECK=0
if [[ "${1:-}" == "--check" ]]; then
    CHECK=1
fi

if [[ ! -f "$WASM_PATH" ]]; then
    echo "Building contract wasm..."
    cargo build --locked -p price-oracle --target wasm32v1-none --release --manifest-path "$ROOT_DIR/Cargo.toml"
fi

if [[ "$CHECK" == "1" ]]; then
    TMP_PATH="$(mktemp)"
    trap 'rm -f "$TMP_PATH"' EXIT
    echo "Extracting ABI from $WASM_PATH ..."
    stellar contract info interface --wasm "$WASM_PATH" --output json-formatted > "$TMP_PATH"
    if [[ ! -f "$GOLDEN_PATH" ]]; then
        echo "Golden snapshot $GOLDEN_PATH is missing." >&2
        echo "Regenerate it with ./scripts/generate-abi.sh and commit the result." >&2
        exit 1
    fi
    if ! diff -u "$GOLDEN_PATH" "$TMP_PATH"; then
        echo "SEP-40 interface drift detected (#975)." >&2
        echo "If the change is intended, run ./scripts/generate-abi.sh and commit" >&2
        echo "the updated $GOLDEN_PATH so the ABI change is reviewed." >&2
        exit 1
    fi
    echo "SEP-40 interface matches $GOLDEN_PATH"
    exit 0
fi

echo "Extracting ABI from $WASM_PATH ..."
stellar contract info interface --wasm "$WASM_PATH" --output json-formatted > "$OUT_PATH"
cp "$OUT_PATH" "$GOLDEN_PATH"

echo "ABI written to $OUT_PATH"
echo "Golden snapshot written to $GOLDEN_PATH"
