#!/usr/bin/env bash
# Exercise named Verus results without changing downstream Rust signatures.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/lib.rs" <<'RUST'
use fearless_simd::{prelude::*, u32x4, mask32x4};
pub fn load<S: Simd>(s: S, x: [u32; 4]) -> u32x4<S> {
    u32x4::simd_from(s, x)
}
pub fn active<S: Simd>(x: u32x4<S>, t: u32) -> mask32x4<S> {
    x.simd_gt(t)
}
pub fn lanes<S: Simd>(x: u32x4<S>) -> [u32; 4] {
    x.to_array()
}
RUST
cat > "$tmp/Cargo.toml" <<TOML
[package]
name = "signatures"
edition = "2024"
[lib]
path = "lib.rs"
[dependencies]
fearless_simd = { path = "$PWD/../../../fearless_simd" }
[workspace]
TOML
cargo check --manifest-path "$tmp/Cargo.toml" --offline
cat > "$tmp/contracts.rs" <<'VERUS'
// @contract pub fn load<S: Simd>(s: S, x: [u32; 4]) -> (v: u32x4<S>) {
    ensures v.lanes == x,
// @contract pub fn active<S: Simd>(x: u32x4<S>, t: u32) -> (m: mask32x4<S>) {
    ensures m.lanes[0] == (x.lanes[0] > t),
// @contract pub fn lanes<S: Simd>(x: u32x4<S>) -> (a: [u32; 4]) {
    ensures a == x.lanes,
VERUS
python3 annotate.py "$tmp/lib.rs" "$tmp/contracts.rs" /dev/null > "$tmp/check.rs"
"${VERUS:-verus}" --crate-type lib "$tmp/check.rs"
sed -i 's/(a: \[u32; 4\])/(a: [u32; 8])/' "$tmp/contracts.rs"
if python3 annotate.py "$tmp/lib.rs" "$tmp/contracts.rs" /dev/null > /dev/null 2>&1; then
    echo 'Accepted a mismatched array length' >&2
    exit 1
fi
