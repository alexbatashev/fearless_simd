#!/usr/bin/env bash
set -euo pipefail

for bits in 128 256 512; do
    echo "Kani scalar fallback proof backend ($bits bits)"
    flags=""
    if [[ $bits != 128 ]]; then
        flags="--cfg fearless_simd_kani_$bits"
    fi
    RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }${flags:+$flags }--cfg fearless_simd_expected_bits=\"$bits\"" cargo kani "$@"
done
