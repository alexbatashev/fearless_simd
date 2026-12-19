#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
python3 "${FEARLESS_SIMD_SUPPORT:-../support}/verus/annotate.py" src/lib.rs verus/filter.rs verus/client.rs > "$tmp/pilot.rs"
"${VERUS:-verus}" --crate-type lib "$tmp/pilot.rs"
