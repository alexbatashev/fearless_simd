// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Mixed call sites for type checking with production Rust and hax/Lean.
use fearless_simd::{f32x4, mask32x4, prelude::*, u8x16, u16x8, u32x4, u64x4};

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
pub fn active<S: Simd>(m: S::mask32s, n: S::mask32s) -> bool {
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
use fearless_simd::i16x8;
pub fn flip<S: Simd>(x: S::u32s, m: S::mask32s) -> (S::u32s, S::mask32s) {
    (x.reverse(), m.reverse())
}
pub fn counts<S: Simd>(x: S::u16s) -> S::u16s {
    x.count_ones().saturating_add(x)
}
pub fn both<S: Simd>(x: S::u32s, m: S::mask32s) -> (S::u32s, S::mask32s) {
    (x & x, m & m)
}
pub fn choose<S: Simd>(x: S::u8s, m: S::mask8s) -> S::u8s {
    m.select(x, !x)
}
pub fn f<S: Simd>(x: S::f32s) -> S::f32s {
    x.mul_add(x, x).sqrt()
}
pub fn insert<S: Simd>(x: &mut S::mask32s) {
    x.set(0, true);
}
pub fn bytes<S: Simd>(x: u32x4<S>) -> u8x16<S> {
    x.to_bytes()
}
pub fn scatter<S: Simd>(x: i16x8<S>, dest: &mut [i16]) {
    x.store_slice(dest);
}
pub fn convert<S: Simd>(x: u32x4<S>) -> f32x4<S> {
    x.to_float()
}
pub fn last<S: Simd>(m: S::mask32s) -> bool {
    m.test(S::u32s::LEN - 1)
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
pub fn literal<S: Simd>(_s: S, x: u32x4<S>) -> mask32x4<S> {
    x.simd_gt(2)
}
pub fn index<S: Simd>(mut x: S::u32s) -> u32 {
    x[0] = x[1];
    x[2]
}
pub fn lit<S: Simd>(s: S, x: S::u32s) -> S::mask32s {
    let y = S::u32s::simd_from(s, 1);
    (x + y).simd_gt(2)
}
pub fn native_compare<S: Simd>(x: S::u32s, y: S::u32s) -> S::mask32s {
    x.simd_gt(y)
}
pub fn build<S: Simd>(s: S) -> S::u32s {
    S::u32s::from_fn(s, |i| i as u32)
}
pub fn compare_array<S: Simd>(x: S::u32s, y: S::u32s) -> S::mask32s {
    x.simd_gt(y.to_array())
}

pub fn same<S: Simd>(x: u64x4<S>) -> u64 {
    x.simd_eq(x).to_bitmask()
}

pub fn matches<S: Simd>(s: S, x: [u64; 4], t: u64) -> u64 {
    let v = u64x4::from_fn(s, |i| x[i]);
    v.simd_eq(u64x4::splat(s, t)).to_bitmask()
}

pub fn masked_min<S: Simd>(x: S::u32s, y: S::u32s, m: S::mask32s) -> S::u32s {
    m.select(x.min(y), x)
}

pub fn shift_domain<S: Simd>(x: u32x4<S>, count: u32) -> u32x4<S> {
    x << count
}

pub fn mask_domain<S: Simd>(s: S, x: [i32; 4]) -> mask32x4<S> {
    mask32x4::simd_from(s, x)
}

// Same casts, scalar operations and mask count as a conflict-scan rotation.
pub fn rotation_bytes<S: Simd>(m: S::mask32s, i: usize) -> (u8, u8) {
    let n = m.to_bitmask().count_ones();
    (i as u8 + 4, 4 * n as u8)
}
