#!/usr/bin/env bash
# The ordinary Rust source must typecheck with real operators before verification.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/Cargo.toml" <<TOML
[package]
name = "lane_proofs"
edition = "2024"
[lib]
path = "lib.rs"
[dependencies]
fearless_simd = { path = "$PWD/../../../fearless_simd" }
[workspace]
TOML
cat > "$tmp/lib.rs" <<'RUST'
use fearless_simd::{prelude::*, u32x4, i16x8};
pub fn fixed<S: Simd>(x: u32x4<S>, y: u32x4<S>) -> u32 {
    let z = x + y;
    z[1]
}
pub fn native<S: Simd>(x: S::u32s, y: S::u32s) -> S::u32s {
    x + y
}
pub fn logical<S: Simd>(x: S::mask32s, y: S::mask32s) -> S::mask32s {
    x & y
}
pub fn perm<S: Simd>(mut x: S::u32s) -> S::u32s {
    x[0] = x[1];
    x
}
pub fn signed<S: Simd>(mut x: i16x8<S>) -> i16 {
    x >>= 1u32;
    x[3]
}
pub fn read<S: Simd>(x: S::u32s, i: usize) -> u32 {
    x[i]
}
pub fn swap_array<S: Simd>(mut x: S::u32s, y: S::u32s) -> S::u32s {
    *x = *y;
    x
}
RUST
cargo check --offline --manifest-path "$tmp/Cargo.toml"
cat > "$tmp/proofs.rs" <<'VERUS'
// @contract pub fn fixed<S: Simd>(x: u32x4<S>, y: u32x4<S>) -> (r: u32) {
    ensures r == x.lanes[1].wrapping_add(y.lanes[1]),
// @contract pub fn native<S: Simd>(x: S::u32s, y: S::u32s) -> (r: S::u32s) {
    ensures forall|i:int| 0 <= i < x.lanes_seq().len() ==> #[trigger] r.lanes_seq()[i] == x.lanes_seq()[i].wrapping_add(y.lanes_seq()[i]),
// @before x + y
    proof { S::u32s::lanes_add(x,y); }
// @contract pub fn logical<S: Simd>(x: S::mask32s, y: S::mask32s) -> (r: S::mask32s) {
    ensures forall|i:int| 0 <= i < x.lanes_seq().len() ==> #[trigger] r.lanes_seq()[i] == (x.lanes_seq()[i] && y.lanes_seq()[i]),
// @before x & y
    proof { S::mask32s::lanes_bitand(x,y); }
// @contract pub fn perm<S: Simd>(mut x: S::u32s) -> (r: S::u32s) {
    requires S::u32s::LEN >= 2
    ensures r.lanes_seq() == x.lanes_seq().update(0, x.lanes_seq()[1]),
// @index x[0] = x[1];
// @contract pub fn signed<S: Simd>(mut x: i16x8<S>) -> (r: i16) {
    ensures r == (x.lanes[3] >> 1u32),
// @contract pub fn read<S: Simd>(x: S::u32s, i: usize) -> (r: u32) {
    requires i < S::u32s::LEN
    ensures r == x.lanes_seq()[i as int],
// @index x[i]
// @contract pub fn swap_array<S: Simd>(mut x: S::u32s, y: S::u32s) -> (r: S::u32s) {
    ensures r.lanes_seq() == y.lanes_seq(),
// @deref *x = *y;
VERUS
python3 annotate.py "$tmp/lib.rs" "$tmp/proofs.rs" /dev/null > "$tmp/proven.rs"
"${VERUS:-verus}" --crate-type lib "$tmp/proven.rs"

# The generated lowering cannot accept a replacement RHS supplied in proof text.
sed -i '/^\/\/ @index x\[0\]/a\    x[0] = x[0];' "$tmp/proofs.rs"
if python3 annotate.py "$tmp/lib.rs" "$tmp/proofs.rs" /dev/null >/dev/null 2>&1; then
    echo 'Unexpectedly accepted a replacement index assignment' >&2
    exit 1
fi
