#!/usr/bin/env bash
# Typecheck the same public calls against production Rust and the Verus model.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/Cargo.toml" <<TOML
[package]
name = "surface"
edition = "2024"
[lib]
path = "lib.rs"
[dependencies]
fearless_simd = { path = "$PWD/../../../fearless_simd" }
[workspace]
TOML
cat > "$tmp/lib.rs" <<'RUST'
use fearless_simd::{prelude::*, u16x8, f32x4, u8x16, u32x4, u64x4, mask32x4, mask8x64, u8x64};

pub fn rezip<S:Simd>(x: u16x8<S>, y: u16x8<S>) -> (u16x8<S>,u16x8<S>) {
    let (a,b) = x.interleave(y);
    a.deinterleave(b)
}
pub fn wide<S:Simd>(s:S, bits:u64) -> bool {
    mask8x64::from_bitmask(s,bits).test(63)
}
pub fn minimum<S:Simd>(x: u8x64<S>) -> u8 {
    x.reduce_min()
}
pub fn clamp<S:Simd>(x: u16x8<S>) -> u16x8<S> {
    x.clamp(1u16,10u16)
}

pub fn same<S: Simd>(x: u64x4<S>) -> u64 {
    x.simd_eq(x).to_bitmask()
}

pub fn matches<S: Simd>(s: S, x: [u64; 4], t: u64) -> u64 {
    let v = u64x4::from_fn(s, |i| x[i]);
    v.simd_eq(u64x4::splat(s,t)).to_bitmask()
}

pub fn masked_min<S: Simd>(x: S::u32s, y: S::u32s, m: S::mask32s) -> S::u32s {
    m.select(x.min(y), x)
}

pub fn constructed<S: Simd, F: FnMut(usize) -> u64>(s: S, f: F) -> u64x4<S> {
    u64x4::from_fn(s, f)
}
pub fn native<S: Simd>(x: S::u32s, y: S::u32s) -> S::u32s {
    let m = x.simd_lt(y);
    m.select(x.min(y), x.saturating_add(y))
}
pub fn fixed<S: Simd>(x: u16x8<S>, y: u16x8<S>) -> u16x8<S> {
    (x + y).reverse().zip_low(y)
}
pub fn math<S: Simd>(x: f32x4<S>) -> f32x4<S> {
    x.approximate_recip().sqrt()
}
pub fn perm<S: Simd>(x: u8x16<S>, y: u8x16<S>) -> u8x16<S> {
    x.swizzle_dyn(y).rotate_elements_left::<3>()
}
pub fn cmp<S: Simd>(x: u32x4<S>, m: mask32x4<S>) -> u32x4<S> {
    x.expand(m).compress_merge(m, x)
}
pub fn token<S: Simd>(s: S, x: u32x4<S>) -> u32x4<S> {
    s.add_u32x4(x, x)
}
pub fn native_add<S: Simd>(x: S::u32s, y: S::u32s) -> S::u32s {
    x + y
}
pub fn compare_array<S: Simd>(x: S::u32s, y: S::u32s) -> S::mask32s {
    x.simd_gt(y.to_array())
}
pub fn active<S: Simd>(m: S::mask32s,n: S::mask32s) -> bool {
    (m & !n).any_true()
}
pub fn read<S: Simd>(s: S, x: &[u32]) -> u32x4<S> {
    u32x4::from_slice(s, x)
}
pub fn combine<S: Simd>(x: u16x8<S>) -> (u32x4<S>, u32x4<S>) {
    x.widen()
}
pub fn exact_overload<S: Simd>(s: S, x: u32x4<S>) -> mask32x4<S> {
    x.simd_gt(u32x4::simd_from(s, 1u32))
}
pub fn scalar<S: Simd>(x: u32x4<S>) -> u32x4<S> {
    7u32 + x
}
pub fn native_lane<S: Simd>(x: S::u32s, i: usize) -> u32 {
    x[i]
}
pub fn lane<S: Simd>(x: u16x8<S>) -> u16 {
    x[7]
}
pub fn mutable<S: Simd>(mut x: u16x8<S>, s: S, dest: &mut [u16]) {
    x += 2u16;
    x[0] = 9;
    let v = u16x8::load_array(s, [3; 8]);
    v.min(x).store_slice(dest);
}
pub fn filled<S: Simd>(s: S) -> S::u32s {
    S::u32s::simd_from(s, 42u32)
}
pub fn lifted<S: Simd>(s: S, x: u32) -> S::u32s {
    x.simd_into(s)
}
pub fn conversion<S: Simd>(x: f32x4<S>) -> u32x4<S> {
    x.to_int::<u32x4<S>>()
}
pub fn alternates<S: Simd>(s: S, a: &[u16]) -> [u16x8<S>; 4] {
    u16x8::load_four_interleaved(s, a)
}
RUST
cat > "$tmp/spec.rs" <<'VERUS'
pub open spec fn mm(b:bool, y:u32,x:u32) -> u32 {if b && y<x {y}else{x}}
// @contract pub fn rezip<S:Simd>(x: u16x8<S>, y: u16x8<S>) -> (r: (u16x8<S>,u16x8<S>)) {
    ensures r.0.lanes_seq() == x.lanes_seq(), r.1.lanes_seq() == y.lanes_seq(),
// @contract pub fn wide<S:Simd>(s:S, bits:u64) -> (r: bool) {
    ensures r == ((bits >> 63u32) & 1u64 == 1u64),
// @contract pub fn minimum<S:Simd>(x: u8x64<S>) -> (r: u8) {
    ensures forall|i:int| 0<=i<64 ==> r <= #[trigger] x.lanes_seq()[i],
// @contract pub fn clamp<S:Simd>(x: u16x8<S>) -> (r: u16x8<S>) {
    ensures forall|i:int| 0<=i<8 ==> 1<= #[trigger] r.lanes_seq()[i]<=10,
// @contract pub fn same<S: Simd>(x: u64x4<S>) -> (r: u64) {
    ensures r == 15,
// @contract pub fn matches<S: Simd>(s: S, x: [u64; 4], t: u64) -> (r: u64) {
    ensures r as int == (x[0]==t) as int+2*((x[1]==t) as int)+4*((x[2]==t) as int)+8*((x[3]==t) as int),
// @contract pub fn masked_min<S: Simd>(x: S::u32s, y: S::u32s, m: S::mask32s) -> (r: S::u32s) {
    ensures forall|i:int| 0<=i<S::u32s::LEN ==> #[trigger] r.lanes_seq()[i] == mm(m.lanes_seq()[i], y.lanes_seq()[i], x.lanes_seq()[i]),
// @closure let v = u64x4::from_fn(s, |i| x[i]);
    -> (a: u64) requires i < 4, ensures a == x[i as int],
// @contract pub fn constructed<S: Simd, F: FnMut(usize) -> u64>(s: S, f: F) -> (r: u64x4<S>) {
    requires forall|g:F,i:usize| i < 4 ==> #[trigger] g.requires((i,)),
    ensures r.lanes_seq().len() == 4,
// @contract pub fn read<S: Simd>(s: S, x: &[u32]) -> u32x4<S> {
    requires x.len() == 4,
// @contract pub fn native_lane<S: Simd>(x: S::u32s, i: usize) -> u32 {
    requires i < S::u32s::LEN,
// @contract pub fn mutable<S: Simd>(mut x: u16x8<S>, s: S, dest: &mut [u16]) {
    requires old(dest).len() == 8,
// @contract pub fn alternates<S: Simd>(s: S, a: &[u16]) -> [u16x8<S>; 4] {
    requires a.len() == 32,
VERUS
cargo check --manifest-path "$tmp/Cargo.toml" --offline
python3 annotate.py "$tmp/lib.rs" "$tmp/spec.rs" /dev/null > "$tmp/calls.rs"
"${VERUS:-verus}" --crate-type lib "$tmp/calls.rs"
cat > "$tmp/negative.rs" <<'RUST'
use fearless_simd::{prelude::*, u16x8};
pub fn wrong_mask<S: Simd>(x: fearless_simd::u64x4<S>) -> u64 {
    x.simd_eq(x).to_bitmask()
}
pub fn claim<S: Simd>(x: u16x8<S>) -> u16x8<S> {
    x.reverse()
}
pub fn excessive<S: Simd>(x: u16x8<S>) -> u16x8<S> {
    x << 16u32
}
pub fn bogus_sum<S: Simd>(x: u16x8<S>, y: u16x8<S>) -> u16x8<S> {
    x + y
}
pub fn out_of_range<S: Simd>(x: u16x8<S>) -> u16 {
    x[8]
}
pub fn short<S: Simd>(s: S) -> u16x8<S> {
    u16x8::from_slice(s, &[0; 7])
}
RUST
cat > "$tmp/rejected.rs" <<'VERUS'
// @contract pub fn wrong_mask<S: Simd>(x: fearless_simd::u64x4<S>) -> (m: u64) {
    ensures m == 7,
// @contract pub fn claim<S: Simd>(x: u16x8<S>) -> (y: u16x8<S>) {
    ensures y == x,
// @contract pub fn excessive<S: Simd>(x: u16x8<S>) -> (excessive_result: u16x8<S>) {
    ensures excessive_result == x,
// @contract pub fn bogus_sum<S: Simd>(x: u16x8<S>, y: u16x8<S>) -> (sum: u16x8<S>) {
    ensures sum == x,
VERUS
python3 annotate.py "$tmp/negative.rs" "$tmp/rejected.rs" /dev/null > "$tmp/invalid.rs"
if "${VERUS:-verus}" --crate-type lib "$tmp/invalid.rs" > "$tmp/log" 2>&1 ||
   ! grep -Fq 'postcondition not satisfied' "$tmp/log" ||
   ! grep -Fq 'm == 7' "$tmp/log" ||
   ! grep -Fq 'excessive_result == x' "$tmp/log" ||
   ! grep -Fq 'sum == x' "$tmp/log" ||
   ! grep -Fq 'x[8]' "$tmp/log" ||
   ! grep -Fq 'u16x8::from_slice(s, &[0; 7])' "$tmp/log"; then
    cat "$tmp/log"
    exit 1
fi
echo 'Verus rejected wrong equality, arithmetic, overshift, indexing and load claims'
