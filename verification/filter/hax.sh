#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
log=$(mktemp)
trap 'rm -f "$log"' EXIT
cargo fearless-simd hax --check lean/Filter.lean --check lean/Check.lean | tee "$log"
for theorem in filter_correct first_above_correct pack_above_correct; do
    grep -Fx "'pilot.$theorem' depends on axioms: [propext, Classical.choice, Quot.sound]" "$log"
done
