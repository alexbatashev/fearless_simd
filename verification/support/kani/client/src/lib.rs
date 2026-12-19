// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use fearless_simd::{Fallback, prelude::*};

// Check every native type, including in release builds with stray proof flags.
const _: () = {
    let bits = if cfg!(all(kani, fearless_simd_expected_bits = "512")) {
        512
    } else if cfg!(all(kani, fearless_simd_expected_bits = "256")) {
        256
    } else {
        128
    };
    macro_rules! check_width {
        ($size:literal, $($ty:ident),+) => {
            $(assert!(<Fallback as Simd>::$ty::LEN * $size == bits);)+
        };
    }
    check_width!(8, u8s, i8s, mask8s);
    check_width!(16, u16s, i16s, mask16s);
    check_width!(32, u32s, i32s, f32s, mask32s);
    check_width!(64, u64s, i64s, f64s, mask64s);
};

pub fn toggle_above<S: Simd>(_s: S, x: S::u32s, threshold: u32, key: u32) -> S::u32s {
    x.simd_gt(threshold).select(x ^ key, x)
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(17)]
fn check_toggle() {
    type V = <Fallback as Simd>::u32s;
    let s = Fallback::new();
    let input: [u32; V::LEN] = kani::any();
    let threshold: u32 = kani::any();
    let key: u32 = kani::any();
    let out = toggle_above(s, V::from_slice(s, &input), threshold, key);
    for i in 0..V::LEN {
        let x = input[i];
        let expected = if x > threshold { x ^ key } else { x };
        assert!(out.as_slice()[i] == expected, "toggle lane mismatch");
    }
}
