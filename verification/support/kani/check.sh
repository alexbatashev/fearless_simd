#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
root=$(cd ../../.. && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

cargo run -q -p fearless_simd_gen -- -m fallback > "$tmp/fallback.rs"
cmp "$tmp/fallback.rs" "$root/fearless_simd/src/generated/fallback.rs"

(
    cd client
    RUSTFLAGS="--cfg fearless_simd_kani_256 --cfg fearless_simd_kani_512" cargo build --release
    cargo kani --harness check_toggle --output-format terse
    ../run.sh --harness check_toggle --output-format terse
)

mkdir "$tmp/src"
cp client/Cargo.lock "$tmp/"
sed "s|../../../../fearless_simd|$root/fearless_simd|" client/Cargo.toml > "$tmp/Cargo.toml"
sed 's/simd_gt(threshold)/simd_ge(threshold)/' client/src/lib.rs > "$tmp/src/lib.rs"
cd "$tmp"
if RUSTFLAGS='--cfg fearless_simd_kani_512 --cfg fearless_simd_expected_bits="512"' \
    cargo kani --harness check_toggle --output-format terse > mutation.log 2>&1; then
    echo "Expected comparison mutation to fail" >&2
    exit 1
fi
cat mutation.log
grep -Fq 'Failed Checks: "toggle lane mismatch"' mutation.log
grep -Fq 'VERIFICATION:- FAILED' mutation.log
