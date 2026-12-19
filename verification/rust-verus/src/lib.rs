// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use fearless_simd::{prelude::*, u64x4};
use vstd::prelude::*;

verus! {
pub fn same<S: Simd>(x: u64x4<S>) -> (bits: u64)
    ensures bits == 15,
{
    x.simd_eq(x).to_bitmask()
}

pub fn masked_min<S: Simd>(x: S::u32s, y: S::u32s, m: S::mask32s) -> (r: S::u32s)
    ensures forall|i: int| 0 <= i < S::u32s::LEN ==>
        #[trigger] r.lanes_seq()[i] == if m.lanes_seq()[i] && y.lanes_seq()[i] < x.lanes_seq()[i] {
            y.lanes_seq()[i]
        } else {
            x.lanes_seq()[i]
        },
{
    m.select(x.min(y), x)
}
}

#[cfg(test)]
mod tests {
    use super::*;
    use fearless_simd::{Fallback, mask32x4, u32x4};

    #[test]
    fn production_kernel() {
        let s = Fallback::new();
        assert_eq!(same(u64x4::simd_from(s, [0, 1, 42, u64::MAX])), 15);
        let x = u32x4::simd_from(s, [9, 8, 7, 6]);
        let y = u32x4::simd_from(s, [1, 2, 8, 3]);
        let m = mask32x4::from_bitmask(s, 0b1101);
        assert_eq!(masked_min::<Fallback>(x, y, m).to_array(), [1, 8, 7, 3]);
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(5)]
fn check_same() {
    let v = u64x4::simd_from(fearless_simd::Fallback::new(), kani::any::<[u64; 4]>());
    assert_eq!(same(v), 15);
}
