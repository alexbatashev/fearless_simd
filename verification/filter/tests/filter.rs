// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use fearless_simd::*;
use pilot::{filter, first_above, pack_above};

#[test]
fn all_supported_backends() {
    run(Fallback::new());
    let level = Level::new();
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if let Some(s) = level.as_sse2() {
            run(s);
        }
        if let Some(s) = level.as_sse4_2() {
            run(s);
        }
        if let Some(s) = level.as_avx2() {
            run(s);
        }
        if let Some(s) = level.as_avx512() {
            run(s);
        }
    }
    #[cfg(target_arch = "aarch64")]
    if let Some(s) = level.as_neon() {
        run(s);
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    if let Some(s) = level.as_wasm_simd128() {
        run(s);
    }
}

fn run<S: Simd>(s: S) {
    eprintln!("checking {s:?} with {} lanes", S::u32s::LEN);
    primitive_contracts(s);
    every_pair_of_masks_and_every_tail(s);
    long_input_with_unsigned_boundaries_and_duplicates(s);
    native_packing(s);
}

fn native_packing<S: Simd>(s: S) {
    // All selection patterns, with distinct nonzero values across 128-bit blocks.
    let width = S::u32s::LEN;
    for bits in 0..(1 << width) {
        let v = S::u32s::from_fn(s, |i| {
            if bits & (1 << i) != 0 {
                u32::MAX - i as u32
            } else {
                42
            }
        });
        let (packed, mask) = pack_above(s, v, 42);
        let mut selected = v.as_slice().iter().copied().filter(|&x| x > 42);
        for i in 0..width {
            assert_eq!(mask.test(i), v[i] > 42);
            assert_eq!(packed[i], selected.next().unwrap_or(0));
        }
    }
}

fn primitive_contracts<S: Simd>(s: S) {
    let boundaries = [0, 1, i32::MAX as u32, 1 << 31, u32::MAX - 1, u32::MAX];
    for start in 0..boundaries.len() {
        let x = std::array::from_fn(|i| boundaries[(start + i) % boundaries.len()]);
        let v = u32x4::simd_from(s, x);
        for threshold in boundaries {
            let gt = v.simd_gt(threshold);
            assert_eq!(
                std::array::from_fn(|i| gt.test(i)),
                x.map(|v| v > threshold)
            );
            assert_eq!(
                first_above(s, x, threshold),
                x.into_iter().find(|&v| v > threshold).unwrap_or(0)
            );
        }
        for bits in 0..16 {
            let m: [bool; 4] = std::array::from_fn(|i| bits & (1 << i) != 0);
            let mut selected = x
                .into_iter()
                .zip(m)
                .filter_map(|(v, keep)| keep.then_some(v));
            let expected = std::array::from_fn(|_| selected.next().unwrap_or(0));
            assert_eq!(
                v.compress(mask32x4::from_bitmask(s, bits)).to_array(),
                expected
            );
        }
    }
}

fn check<S: Simd>(s: S, input: &[u32], threshold: u32) {
    let expected: Vec<_> = input.iter().copied().filter(|&v| v > threshold).collect();
    for capacity in [input.len(), input.len() + 5] {
        let mut out = vec![0xdead_beef; capacity];
        let count = filter(s, input, threshold, &mut out);
        assert_eq!(count, expected.len());
        assert_eq!(&out[..count], expected);
    }
}

fn every_pair_of_masks_and_every_tail<S: Simd>(s: S) {
    for bits in 0..256 {
        let x: [u32; 11] = std::array::from_fn(|i| {
            if bits & (1 << i) != 0 || i == 9 {
                100 + i as u32
            } else {
                42
            }
        });
        for len in 0..=x.len() {
            check(s, &x[..len], 42);
        }
    }
}

fn long_input_with_unsigned_boundaries_and_duplicates<S: Simd>(s: S) {
    let input: Vec<_> = [0, 1, u32::MAX, 1 << 31, 1 << 31, i32::MAX as u32]
        .into_iter()
        .cycle()
        .take(4099)
        .collect();
    for &threshold in &input[..6] {
        check(s, &input, threshold);
    }
}
