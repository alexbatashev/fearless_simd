// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! One dependency for the executable SIMD API and its trusted Verus contracts.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(verus_keep_ghost))]
pub use production::*;

#[cfg(verus_keep_ghost)]
mod contracts {
    include!("primitives.rs");
}
#[cfg(verus_keep_ghost)]
pub use contracts::fearless_simd::*;
