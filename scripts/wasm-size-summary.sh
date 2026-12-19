#!/usr/bin/env bash
# #989: write the release WASM size, its delta versus main, and the number of
# exported functions to $GITHUB_STEP_SUMMARY.
#
# Usage: scripts/wasm-size-summary.sh [wasm-path]
#   WASM_PATH   release artifact (default target/wasm32v1-none/release/price_oracle.wasm)
#   BASE_REF    ref to compare against (default origin/main)
#   SUMMARY     markdown output (default $GITHUB_STEP_SUMMARY, else /dev/null)
set -euo pipefail

WASM_PATH="${1:-${WASM_PATH:-target/wasm32v1-none/release/price_oracle.wasm}}"
BASE_REF="${BASE_REF:-origin/main}"
SUMMARY="${SUMMARY:-${GITHUB_STEP_SUMMARY:-/dev/null}}"

# Count exported functions in a WASM module. The export section (id 7) lists
# every export as name + kind + index; kind 0 is a function.
count_exports() {
  python3 - "$1" <<'PY'
import sys

data = open(sys.argv[1], "rb").read()
if data[:4] != b"\0asm":
    sys.exit("not a wasm module: %s" % sys.argv[1])

def uleb(buf, i):
    result = shift = 0
    while True:
        byte = buf[i]
        i += 1
        result |= (byte & 0x7F) << shift
        if not byte & 0x80:
            return result, i
        shift += 7

i = 8
count = 0
while i < len(data):
    section_id = data[i]
    i += 1
    size, i = uleb(data, i)
    end = i + size
    if section_id == 7:  # export section
        n, j = uleb(data, i)
        for _ in range(n):
            name_len, j = uleb(data, j)
            j += name_len
            kind = data[j]
            j += 1
            _, j = uleb(data, j)
            if kind == 0:
                count += 1
        break
    i = end

print(count)
PY
}

if [[ ! -f "$WASM_PATH" ]]; then
  echo "WASM size summary: $WASM_PATH not found, skipping." >> "$SUMMARY"
  exit 0
fi

size=$(wc -c < "$WASM_PATH" | tr -d ' ')
exports=$(count_exports "$WASM_PATH")

delta="n/a"
base_size="n/a"
if git rev-parse --verify --quiet "$BASE_REF" >/dev/null 2>&1; then
  base_wasm=$(mktemp -d)/price_oracle.wasm
  if git show "$BASE_REF:target/wasm32v1-none/release/price_oracle.wasm" > "$base_wasm" 2>/dev/null; then
    base_size=$(wc -c < "$base_wasm" | tr -d ' ')
    delta=$((size - base_size))
    [[ "$delta" -gt 0 ]] && delta="+$delta"
  fi
fi

{
  echo "## WASM size summary"
  echo
  echo "| Artifact | Size (bytes) | Delta vs \`main\` | Exported functions |"
  echo "|----------|--------------|------------------|--------------------|"
  echo "| \`$(basename "$WASM_PATH")\` | $size | $delta | $exports |"
  echo
  if [[ "$base_size" != "n/a" ]]; then
    echo "Base (\`$BASE_REF\`): $base_size bytes."
  else
    echo "Base size unavailable: no committed artifact at \`$BASE_REF\`."
  fi
} >> "$SUMMARY"
