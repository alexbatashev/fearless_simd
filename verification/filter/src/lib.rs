// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Direct, backend-generic SIMD kernels.

use fearless_simd::{prelude::*, u32x4};

/// Write the values strictly above `threshold` in input order and return their count.
/// Requires `out.len() >= input.len()`. The remaining output is unspecified.
pub fn filter<S: Simd>(s: S, input: &[u32], threshold: u32, out: &mut [u32]) -> usize {
    let mut i = 0;
    let mut n = 0;
    while input.len() - i >= 4 {
        let x = [input[i], input[i + 1], input[i + 2], input[i + 3]];
        let v = u32x4::simd_from(s, x);
        let mask = v.simd_gt(threshold);
        let m = [mask.test(0), mask.test(1), mask.test(2), mask.test(3)];
        let y = v.compress(mask).to_array();
        // n <= i, so a full store fits. Later stores overwrite the padding.
        out[n] = y[0];
        out[n + 1] = y[1];
        out[n + 2] = y[2];
        out[n + 3] = y[3];
        n += m[0] as usize + m[1] as usize + m[2] as usize + m[3] as usize;
        i += 4;
    }
    while i < input.len() {
        if input[i] > threshold {
            out[n] = input[i];
            n += 1;
        }
        i += 1;
    }
    n
}

/// Return the first input lane strictly above the threshold, or zero.
pub fn first_above<S: Simd>(s: S, x: [u32; 4], threshold: u32) -> u32 {
    let v = u32x4::simd_from(s, x);
    let mask = v.simd_gt(threshold);
    let y = v.compress(mask).to_array();
    y[0]
}

/// Pack the matching native-width lanes and retain their original selection mask.
pub fn pack_above<S: Simd>(_s: S, x: S::u32s, threshold: u32) -> (S::u32s, S::mask32s) {
    let mask = x.simd_gt(threshold);
    (x.compress(mask), mask)
}

#[cfg(kani)]
mod proofs;
