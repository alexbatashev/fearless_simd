// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use crate::filter;
use fearless_simd::*;

// Includes the production 16-byte compaction loop and its exit check.
#[kani::proof]
#[kani::unwind(17)]
fn stable_filter_sse2() {
    check_filter(sse2());
}

#[kani::proof]
#[kani::unwind(17)]
fn stable_filter_fallback() {
    check_filter(Fallback::new());
}

fn sse2() -> Sse2 {
    // SAFETY: the standard x86-64 ABI requires SSE, SSE2 and FXSR.
    unsafe { Sse2::assume_supported() }
}

fn check_filter<S: Simd>(s: S) {
    let input: [u32; 8] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= input.len());
    let threshold: u32 = kani::any();
    let mut out: [u32; 8] = kani::any();
    let count = filter(s, &input[..len], threshold, &mut out[..len]);

    let mut expected = 0;
    for &value in &input[..len] {
        if value > threshold {
            assert!(out[expected] == value);
            expected += 1;
        }
    }
    assert!(count == expected);
}

#[kani::proof]
#[kani::unwind(17)]
fn blocks_sse2() {
    check_blocks(sse2());
}

#[kani::proof]
#[kani::unwind(17)]
fn blocks_fallback() {
    check_blocks(Fallback::new());
}

fn check_blocks<S: Simd>(s: S) {
    let x: [u32; 4] = kani::any();
    let t: u32 = kani::any();
    let expected = x.into_iter().find(|&v| v > t).unwrap_or(0);
    assert!(crate::first_above(s, x, t) == expected);

    // Both concrete instantiations have four native u32 lanes.
    assert!(S::u32s::LEN == x.len());
    let (packed, mask) = crate::pack_above(s, S::u32s::from_slice(s, &x), t);
    let mut expected = [0; 4];
    let mut n = 0;
    for i in 0..4 {
        assert!(mask.test(i) == (x[i] > t));
        if x[i] > t {
            expected[n] = x[i];
            n += 1;
        }
    }
    assert!(packed.as_slice() == expected);
}

#[kani::proof]
#[kani::unwind(17)]
fn primitive_contracts() {
    let x: [u32; 4] = kani::any();
    let t: u32 = kani::any();
    let bits: u64 = kani::any();
    let s = sse2();
    let v = u32x4::simd_from(s, x);
    let gt = v.simd_gt(t);
    let mask = mask32x4::from_bitmask(s, bits);
    let mut expected = [0; 4];
    let mut n = 0;
    for i in 0..4 {
        assert!(gt.test(i) == (x[i] > t));
        if (bits >> i) & 1 == 1 {
            expected[n] = x[i];
            n += 1;
        }
    }
    assert!(v.compress(mask).to_array() == expected);
}
