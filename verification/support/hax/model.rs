// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// Signature-only dependency for Charon. The Lean definitions supply the semantics.
#![allow(non_camel_case_types, dead_code, unused_variables, non_snake_case)]

#[cfg(not(fearless_simd_hax))]
compile_error!("This signature crate is exclusively for hax extraction.");

#[derive(Copy, Clone)]
pub struct Sse2;

impl Sse2 {
    pub unsafe fn assume_supported() -> Self {
        unimplemented!()
    }
}

// Unselected functions still have to typecheck before Charon can select a
// generic kernel. These declarations are rejected if reachable from a root.
#[derive(Clone, Copy, Debug)]
pub struct Level;

impl Level {
    pub fn new() -> Self { unimplemented!() }
    pub const fn baseline() -> Self { unimplemented!() }
}

// Keep the token opaque to the Rust caller. No dispatch decision is modeled.
#[doc(hidden)]
pub fn unsupported_dispatch(_: Level) -> impl Simd { Sse2 }

#[macro_export]
macro_rules! dispatch {
    ($level:expr, $s:ident => $body:expr $(,)?) => ({
        let $s = $crate::unsupported_dispatch($level);
        $body
    });
}

// The recursive bound keeps the native types bundled in ordinary extractions.
// For selected kernels Charon must lift them into type parameters: Aeneas
// cannot join loop states containing unresolved associated types.
#[cfg(not(fearless_simd_hax_lift))]
pub trait Backend<S: Simd> {}
#[cfg(fearless_simd_hax_lift)]
pub trait Backend<S> {}
impl Backend<Sse2> for Sse2 {}

pub trait SimdInto<T,S> {
    fn simd_into(self, simd:S) -> T;
}
impl<T,S:Simd,U> SimdInto<T,S> for U {
    fn simd_into(self, _:S) -> T {unimplemented!()}
}

pub trait SimdFrom<T, S> {
    fn simd_from(simd: S, x: T) -> Self;
}
impl<T, S> SimdFrom<T, S> for T {
    fn simd_from(_: S, _: T) -> Self { unimplemented!() }
}

pub trait Input32 {}
impl Input32 for u32 {}
impl Input32 for [u32; 4] {}
impl<S> Input32 for u32x4<S> {}
#[derive(Copy, Clone)] pub struct f32x4<S = Sse2>([f32;4],S);
impl<S: Simd> f32x4<S> { pub const LEN: usize=4;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[f32; 4] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [f32; 4] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [f32] { unimplemented!() }
pub fn as_slice(&self) -> &[f32] { unimplemented!() }
pub fn block_splat(block: f32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x4<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x4<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> f32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[f32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [f32; 4]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[f32; 4]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> f32 { unimplemented!() }
pub fn reduce_max_precise(self) -> f32 { unimplemented!() }
pub fn reduce_min(self) -> f32 { unimplemented!() }
pub fn reduce_min_precise(self) -> f32 { unimplemented!() }
pub fn reduce_product(self) -> f32 { unimplemented!() }
pub fn reduce_sum(self) -> f32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: f32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: f32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: f32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [f32; 4]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [f32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [f32; 4] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn approximate_recip(self) -> Self { unimplemented!() }
pub fn ceil(self) -> Self { unimplemented!() }
pub fn copysign(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn floor(self) -> Self { unimplemented!() }
pub fn fract(self) -> Self { unimplemented!() }
pub fn from_bits(bits: u32x4<S>) -> Self { unimplemented!() }
pub fn is_finite(self) -> mask32x4<S> { unimplemented!() }
pub fn is_infinite(self) -> mask32x4<S> { unimplemented!() }
pub fn is_nan(self) -> mask32x4<S> { unimplemented!() }
pub fn is_normal(self) -> mask32x4<S> { unimplemented!() }
pub fn is_sign_negative(self) -> mask32x4<S> { unimplemented!() }
pub fn is_sign_positive(self) -> mask32x4<S> { unimplemented!() }
pub fn is_subnormal(self) -> mask32x4<S> { unimplemented!() }
pub fn mul_add(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_add_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn recip(self) -> Self { unimplemented!() }
pub fn round(self) -> Self { unimplemented!() }
pub fn round_ties_even(self) -> Self { unimplemented!() }
pub fn sqrt(self) -> Self { unimplemented!() }
pub fn to_bits(self) -> u32x4<S> { unimplemented!() }
pub fn to_degrees(self) -> Self { unimplemented!() }
pub fn to_int<T>(self) -> T { unimplemented!() }
pub fn to_int_precise<T>(self) -> T { unimplemented!() }
pub fn to_radians(self) -> Self { unimplemented!() }
pub fn trunc(self) -> Self { unimplemented!() }
pub fn float_from<T>(x: T) -> Self { unimplemented!() }
pub fn widen(self) -> (f64x2<S>, f64x2<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> f32x8<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[f32]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [f32]) { unimplemented!() }
}
impl<S: Simd> From<f32x4<S>> for [f32; 4] {  fn from(value: f32x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for f32x4<S> { type Target=[f32; 4]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for f32x4<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for f32x4<S> { type Output=f32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for f32x4<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for f32x4<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for f32x4<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for f32x4<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f32> for f32x4<S> { type Output=Self; fn add(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<f32> for f32x4<S> {  fn add_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f32x4<S>> for f32 { type Output=f32x4<S>; fn add(self, rhs: f32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for f32x4<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for f32x4<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f32> for f32x4<S> { type Output=Self; fn sub(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<f32> for f32x4<S> {  fn sub_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f32x4<S>> for f32 { type Output=f32x4<S>; fn sub(self, rhs: f32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for f32x4<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for f32x4<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f32> for f32x4<S> { type Output=Self; fn mul(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<f32> for f32x4<S> {  fn mul_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f32x4<S>> for f32 { type Output=f32x4<S>; fn mul(self, rhs: f32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Div for f32x4<S> { type Output=Self; fn div(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign for f32x4<S> {  fn div_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f32> for f32x4<S> { type Output=Self; fn div(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign<f32> for f32x4<S> {  fn div_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f32x4<S>> for f32 { type Output=f32x4<S>; fn div(self, rhs: f32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> SimdFrom<[f32; 4], S> for f32x4<S> {fn simd_from(_:S,_:[f32; 4])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<f32, S> for f32x4<S> {fn simd_from(_:S,_:f32)->Self {unimplemented!()} }
pub trait Opsf32s<S, Vu8s, Vu32s, Vmask32s, Vf64s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=f32> + core::ops::Neg<Output=Self> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<f32,Output=Self> + core::ops::AddAssign<f32> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<f32,Output=Self> + core::ops::SubAssign<f32> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<f32,Output=Self> + core::ops::MulAssign<f32> + core::ops::Div<Output=Self> + core::ops::DivAssign + core::ops::Div<f32,Output=Self> + core::ops::DivAssign<f32> + SimdFrom<A, S> + SimdFrom<f32, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [f32] {unimplemented!()}
fn as_slice(&self) -> &[f32] {unimplemented!()}
fn block_splat(block: f32x4<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask32s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask32s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask32s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask32s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> f32) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[f32]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> f32 {unimplemented!()}
fn reduce_max_precise(self) -> f32 {unimplemented!()}
fn reduce_min(self) -> f32 {unimplemented!()}
fn reduce_min_precise(self) -> f32 {unimplemented!()}
fn reduce_product(self) -> f32 {unimplemented!()}
fn reduce_sum(self) -> f32 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: f32) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: f32) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: f32) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [f32]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn approximate_recip(self) -> Self {unimplemented!()}
fn ceil(self) -> Self {unimplemented!()}
fn copysign(self, rhs: impl Sized) -> Self {unimplemented!()}
fn floor(self) -> Self {unimplemented!()}
fn fract(self) -> Self {unimplemented!()}
fn from_bits(bits: Vu32s) -> Self {unimplemented!()}
fn is_finite(self) -> Vmask32s {unimplemented!()}
fn is_infinite(self) -> Vmask32s {unimplemented!()}
fn is_nan(self) -> Vmask32s {unimplemented!()}
fn is_normal(self) -> Vmask32s {unimplemented!()}
fn is_sign_negative(self) -> Vmask32s {unimplemented!()}
fn is_sign_positive(self) -> Vmask32s {unimplemented!()}
fn is_subnormal(self) -> Vmask32s {unimplemented!()}
fn mul_add(self, a: impl Sized, b: impl Sized) -> Self {unimplemented!()}
fn mul_add_precise(self, a: impl Sized, b: impl Sized) -> Self {unimplemented!()}
fn mul_sub(self, a: impl Sized, b: impl Sized) -> Self {unimplemented!()}
fn mul_sub_precise(self, a: impl Sized, b: impl Sized) -> Self {unimplemented!()}
fn recip(self) -> Self {unimplemented!()}
fn round(self) -> Self {unimplemented!()}
fn round_ties_even(self) -> Self {unimplemented!()}
fn sqrt(self) -> Self {unimplemented!()}
fn to_bits(self) -> Vu32s {unimplemented!()}
fn to_degrees(self) -> Self {unimplemented!()}
fn to_int<T>(self) -> T {unimplemented!()}
fn to_int_precise<T>(self) -> T {unimplemented!()}
fn to_radians(self) -> Self {unimplemented!()}
fn trunc(self) -> Self {unimplemented!()}
fn float_from<T>(x: T) -> Self {unimplemented!()}
fn widen(self) -> (Vf64s, Vf64s) {unimplemented!()}
 }
impl<S:Simd> Opsf32s<S, u8x16<S>, u32x4<S>, mask32x4<S>, f64x2<S>, [f32; 4]> for f32x4<S> { const LEN:usize=4; }
#[derive(Copy, Clone)] pub struct i8x16<S = Sse2>([i8;16],S);
impl<S: Simd> i8x16<S> { pub const LEN: usize=16;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i8; 16] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i8; 16] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i8] { unimplemented!() }
pub fn as_slice(&self) -> &[i8] { unimplemented!() }
pub fn block_splat(block: i8x16<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask8x16<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask8x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask8x16<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask8x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i8) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i8]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i8; 16]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i8; 16]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i8 { unimplemented!() }
pub fn reduce_max_precise(self) -> i8 { unimplemented!() }
pub fn reduce_min(self) -> i8 { unimplemented!() }
pub fn reduce_min_precise(self) -> i8 { unimplemented!() }
pub fn reduce_product(self) -> i8 { unimplemented!() }
pub fn reduce_sum(self) -> i8 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i8) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i8) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i8) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i8; 16]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i8]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i8; 16] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i8x16<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u8x16<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u8x16<S> { unimplemented!() }
pub fn widen(self) -> (i16x8<S>, i16x8<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i16x8<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i16x8<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i16x8<S>, i16x8<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i16x8<S>, i16x8<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> i8x32<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[i8]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [i8]) { unimplemented!() }
}
impl<S: Simd> From<i8x16<S>> for [i8; 16] {  fn from(value: i8x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i8x16<S> { type Target=[i8; 16]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i8x16<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i8x16<S> { type Output=i8; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i8x16<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i8x16<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i8x16<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i8x16<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i8> for i8x16<S> { type Output=Self; fn add(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i8> for i8x16<S> {  fn add_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i8x16<S>> for i8 { type Output=i8x16<S>; fn add(self, rhs: i8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i8x16<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i8x16<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i8> for i8x16<S> { type Output=Self; fn sub(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i8> for i8x16<S> {  fn sub_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i8x16<S>> for i8 { type Output=i8x16<S>; fn sub(self, rhs: i8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i8x16<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i8x16<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i8> for i8x16<S> { type Output=Self; fn mul(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i8> for i8x16<S> {  fn mul_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i8x16<S>> for i8 { type Output=i8x16<S>; fn mul(self, rhs: i8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i8x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i8x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i8> for i8x16<S> { type Output=Self; fn bitand(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i8> for i8x16<S> {  fn bitand_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i8x16<S>> for i8 { type Output=i8x16<S>; fn bitand(self, rhs: i8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i8x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i8x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i8> for i8x16<S> { type Output=Self; fn bitor(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i8> for i8x16<S> {  fn bitor_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i8x16<S>> for i8 { type Output=i8x16<S>; fn bitor(self, rhs: i8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i8x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i8x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i8> for i8x16<S> { type Output=Self; fn bitxor(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i8> for i8x16<S> {  fn bitxor_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i8x16<S>> for i8 { type Output=i8x16<S>; fn bitxor(self, rhs: i8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i8x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i8x16<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i8x16<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i8x16<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i8x16<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i8x16<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i8x16<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i8x16<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i8x16<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> SimdFrom<[i8; 16], S> for i8x16<S> {fn simd_from(_:S,_:[i8; 16])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<i8, S> for i8x16<S> {fn simd_from(_:S,_:i8)->Self {unimplemented!()} }
pub trait Opsi8s<S, Vi8s, Vu8s, Vmask8s, Vi16s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=i8> + core::ops::Neg<Output=Self> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<i8,Output=Self> + core::ops::AddAssign<i8> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<i8,Output=Self> + core::ops::SubAssign<i8> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<i8,Output=Self> + core::ops::MulAssign<i8> + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitAnd<i8,Output=Self> + core::ops::BitAndAssign<i8> + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitOr<i8,Output=Self> + core::ops::BitOrAssign<i8> + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::BitXor<i8,Output=Self> + core::ops::BitXorAssign<i8> + core::ops::Not<Output=Self> + core::ops::Shl<u32,Output=Self> + core::ops::ShlAssign<u32> + core::ops::Shl<Output=Self> + core::ops::ShlAssign + core::ops::Shr<u32,Output=Self> + core::ops::ShrAssign<u32> + core::ops::Shr<Output=Self> + core::ops::ShrAssign + SimdFrom<A, S> + SimdFrom<i8, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [i8] {unimplemented!()}
fn as_slice(&self) -> &[i8] {unimplemented!()}
fn block_splat(block: i8x16<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask8s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask8s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask8s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask8s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> i8) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[i8]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> i8 {unimplemented!()}
fn reduce_max_precise(self) -> i8 {unimplemented!()}
fn reduce_min(self) -> i8 {unimplemented!()}
fn reduce_min_precise(self) -> i8 {unimplemented!()}
fn reduce_product(self) -> i8 {unimplemented!()}
fn reduce_sum(self) -> i8 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: i8) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: i8) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: i8) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [i8]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn cast_signed(self) -> Vi8s {unimplemented!()}
fn cast_unsigned(self) -> Vu8s {unimplemented!()}
fn count_ones(self) -> Self {unimplemented!()}
fn count_zeros(self) -> Self {unimplemented!()}
fn reverse_bits(self) -> Self {unimplemented!()}
fn saturating_abs(self) -> Self {unimplemented!()}
fn saturating_add(self, rhs: impl Sized) -> Self {unimplemented!()}
fn saturating_neg(self) -> Self {unimplemented!()}
fn saturating_sub(self, rhs: impl Sized) -> Self {unimplemented!()}
fn swap_bytes(self) -> Self {unimplemented!()}
fn to_float<T>(self) -> T {unimplemented!()}
fn unsigned_abs(self) -> Vu8s {unimplemented!()}
fn widen(self) -> (Vi16s, Vi16s) {unimplemented!()}
fn pairwise_dot_product(self, rhs: impl Sized) -> Vi16s {unimplemented!()}
fn pairwise_widening_add(self) -> Vi16s {unimplemented!()}
fn widening_add(self, rhs: impl Sized) -> (Vi16s, Vi16s) {unimplemented!()}
fn widening_mul(self, rhs: impl Sized) -> (Vi16s, Vi16s) {unimplemented!()}
 }
impl<S:Simd> Opsi8s<S, i8x16<S>, u8x16<S>, mask8x16<S>, i16x8<S>, [i8; 16]> for i8x16<S> { const LEN:usize=16; }
#[derive(Copy, Clone)] pub struct u8x16<S = Sse2>([u8;16],S);
impl<S: Simd> u8x16<S> { pub const LEN: usize=16;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u8; 16] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u8; 16] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u8] { unimplemented!() }
pub fn as_slice(&self) -> &[u8] { unimplemented!() }
pub fn block_splat(block: u8x16<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask8x16<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask8x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask8x16<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask8x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u8) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u8]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u8; 16]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u8; 16]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u8 { unimplemented!() }
pub fn reduce_max_precise(self) -> u8 { unimplemented!() }
pub fn reduce_min(self) -> u8 { unimplemented!() }
pub fn reduce_min_precise(self) -> u8 { unimplemented!() }
pub fn reduce_product(self) -> u8 { unimplemented!() }
pub fn reduce_sum(self) -> u8 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u8) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u8) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask8x16<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u8) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u8; 16]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u8]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u8; 16] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i8x16<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u8x16<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u8x16<S> { unimplemented!() }
pub fn widen(self) -> (u16x8<S>, u16x8<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u16x8<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u16x8<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u16x8<S>, u16x8<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u16x8<S>, u16x8<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> u8x32<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[u8]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [u8]) { unimplemented!() }
}
impl<S: Simd> From<u8x16<S>> for [u8; 16] {  fn from(value: u8x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u8x16<S> { type Target=[u8; 16]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u8x16<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u8x16<S> { type Output=u8; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u8x16<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u8x16<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u8x16<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u8> for u8x16<S> { type Output=Self; fn add(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u8> for u8x16<S> {  fn add_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u8x16<S>> for u8 { type Output=u8x16<S>; fn add(self, rhs: u8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u8x16<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u8x16<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u8> for u8x16<S> { type Output=Self; fn sub(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u8> for u8x16<S> {  fn sub_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u8x16<S>> for u8 { type Output=u8x16<S>; fn sub(self, rhs: u8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u8x16<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u8x16<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u8> for u8x16<S> { type Output=Self; fn mul(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u8> for u8x16<S> {  fn mul_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u8x16<S>> for u8 { type Output=u8x16<S>; fn mul(self, rhs: u8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u8x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u8x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u8> for u8x16<S> { type Output=Self; fn bitand(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u8> for u8x16<S> {  fn bitand_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u8x16<S>> for u8 { type Output=u8x16<S>; fn bitand(self, rhs: u8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u8x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u8x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u8> for u8x16<S> { type Output=Self; fn bitor(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u8> for u8x16<S> {  fn bitor_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u8x16<S>> for u8 { type Output=u8x16<S>; fn bitor(self, rhs: u8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u8x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u8x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u8> for u8x16<S> { type Output=Self; fn bitxor(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u8> for u8x16<S> {  fn bitxor_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u8x16<S>> for u8 { type Output=u8x16<S>; fn bitxor(self, rhs: u8x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u8x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u8x16<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u8x16<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u8x16<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u8x16<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u8x16<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u8x16<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u8x16<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u8x16<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> SimdFrom<[u8; 16], S> for u8x16<S> {fn simd_from(_:S,_:[u8; 16])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<u8, S> for u8x16<S> {fn simd_from(_:S,_:u8)->Self {unimplemented!()} }
pub trait Opsu8s<S, Vi8s, Vu8s, Vmask8s, Vu16s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=u8> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<u8,Output=Self> + core::ops::AddAssign<u8> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<u8,Output=Self> + core::ops::SubAssign<u8> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<u8,Output=Self> + core::ops::MulAssign<u8> + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitAnd<u8,Output=Self> + core::ops::BitAndAssign<u8> + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitOr<u8,Output=Self> + core::ops::BitOrAssign<u8> + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::BitXor<u8,Output=Self> + core::ops::BitXorAssign<u8> + core::ops::Not<Output=Self> + core::ops::Shl<u32,Output=Self> + core::ops::ShlAssign<u32> + core::ops::Shl<Output=Self> + core::ops::ShlAssign + core::ops::Shr<u32,Output=Self> + core::ops::ShrAssign<u32> + core::ops::Shr<Output=Self> + core::ops::ShrAssign + SimdFrom<A, S> + SimdFrom<u8, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [u8] {unimplemented!()}
fn as_slice(&self) -> &[u8] {unimplemented!()}
fn block_splat(block: u8x16<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask8s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask8s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask8s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask8s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> u8) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[u8]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> u8 {unimplemented!()}
fn reduce_max_precise(self) -> u8 {unimplemented!()}
fn reduce_min(self) -> u8 {unimplemented!()}
fn reduce_min_precise(self) -> u8 {unimplemented!()}
fn reduce_product(self) -> u8 {unimplemented!()}
fn reduce_sum(self) -> u8 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: u8) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: u8) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask8s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: u8) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [u8]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn cast_signed(self) -> Vi8s {unimplemented!()}
fn cast_unsigned(self) -> Vu8s {unimplemented!()}
fn count_ones(self) -> Self {unimplemented!()}
fn count_zeros(self) -> Self {unimplemented!()}
fn reverse_bits(self) -> Self {unimplemented!()}
fn saturating_abs(self) -> Self {unimplemented!()}
fn saturating_add(self, rhs: impl Sized) -> Self {unimplemented!()}
fn saturating_neg(self) -> Self {unimplemented!()}
fn saturating_sub(self, rhs: impl Sized) -> Self {unimplemented!()}
fn swap_bytes(self) -> Self {unimplemented!()}
fn to_float<T>(self) -> T {unimplemented!()}
fn unsigned_abs(self) -> Vu8s {unimplemented!()}
fn widen(self) -> (Vu16s, Vu16s) {unimplemented!()}
fn pairwise_dot_product(self, rhs: impl Sized) -> Vu16s {unimplemented!()}
fn pairwise_widening_add(self) -> Vu16s {unimplemented!()}
fn widening_add(self, rhs: impl Sized) -> (Vu16s, Vu16s) {unimplemented!()}
fn widening_mul(self, rhs: impl Sized) -> (Vu16s, Vu16s) {unimplemented!()}
 }
impl<S:Simd> Opsu8s<S, i8x16<S>, u8x16<S>, mask8x16<S>, u16x8<S>, [u8; 16]> for u8x16<S> { const LEN:usize=16; }
#[derive(Copy, Clone)] pub struct mask8x16<S = Sse2>([bool;16],S);
impl<S: Simd> mask8x16<S> { pub const LEN: usize=16;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i8]) -> Self { unimplemented!() }
pub fn from_vector(vector: i8x16<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i8]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i8x16<S> { unimplemented!() }
pub fn widen(self) -> (mask16x8<S>, mask16x8<S>) { unimplemented!() }
}
impl<S: Simd> From<mask8x16<S>> for [i8; 16] {  fn from(value: mask8x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask16x16<S>> for mask8x16<S> {  fn from(value: mask16x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask32x16<S>> for mask8x16<S> {  fn from(value: mask32x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask8x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask8x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask8x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask8x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask8x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask8x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask8x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
pub trait Opsmask8s<S, Vi8s, Vmask16s>: Copy  + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::Not<Output=Self> { const LEN: usize; fn select<T>(self, if_true: T, if_false: T) -> T {unimplemented!()}
fn token(&self) -> S {unimplemented!()}
fn all_false(self) -> bool {unimplemented!()}
fn all_true(self) -> bool {unimplemented!()}
fn any_false(self) -> bool {unimplemented!()}
fn any_true(self) -> bool {unimplemented!()}
fn from_bitmask(simd: S, bits: u64) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[i8]) -> Self {unimplemented!()}
fn from_vector(vector: Vi8s) -> Self {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn set(&mut self, index: usize, value: bool) {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Self {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: bool) -> Self {unimplemented!()}
fn store_slice(&self, slice: &mut [i8]) {unimplemented!()}
fn test(&self, index: usize) -> bool {unimplemented!()}
fn to_bitmask(self) -> u64 {unimplemented!()}
fn to_vector(self) -> Vi8s {unimplemented!()}
fn widen(self) -> (Vmask16s, Vmask16s) {unimplemented!()}
 }
impl<S:Simd> Opsmask8s<S, i8x16<S>, mask16x8<S>> for mask8x16<S> { const LEN:usize=16; }
#[derive(Copy, Clone)] pub struct i16x8<S = Sse2>([i16;8],S);
impl<S: Simd> i16x8<S> { pub const LEN: usize=8;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i16; 8] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i16; 8] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i16] { unimplemented!() }
pub fn as_slice(&self) -> &[i16] { unimplemented!() }
pub fn block_splat(block: i16x8<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask16x8<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask16x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask16x8<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask16x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i16) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i16]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i16; 8]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i16; 8]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i16 { unimplemented!() }
pub fn reduce_max_precise(self) -> i16 { unimplemented!() }
pub fn reduce_min(self) -> i16 { unimplemented!() }
pub fn reduce_min_precise(self) -> i16 { unimplemented!() }
pub fn reduce_product(self) -> i16 { unimplemented!() }
pub fn reduce_sum(self) -> i16 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i16) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i16) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i16) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i16; 8]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i16]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i16; 8] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i16x8<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u16x8<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u16x8<S> { unimplemented!() }
pub fn widen(self) -> (i32x4<S>, i32x4<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i32x4<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i32x4<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i32x4<S>, i32x4<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i32x4<S>, i32x4<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> i8x16<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i8x16<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i8x16<S> { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> i16x16<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[i16]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [i16]) { unimplemented!() }
}
impl<S: Simd> From<i16x8<S>> for [i16; 8] {  fn from(value: i16x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i16x8<S> { type Target=[i16; 8]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i16x8<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i16x8<S> { type Output=i16; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i16x8<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i16x8<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i16x8<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i16x8<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i16> for i16x8<S> { type Output=Self; fn add(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i16> for i16x8<S> {  fn add_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i16x8<S>> for i16 { type Output=i16x8<S>; fn add(self, rhs: i16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i16x8<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i16x8<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i16> for i16x8<S> { type Output=Self; fn sub(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i16> for i16x8<S> {  fn sub_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i16x8<S>> for i16 { type Output=i16x8<S>; fn sub(self, rhs: i16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i16x8<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i16x8<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i16> for i16x8<S> { type Output=Self; fn mul(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i16> for i16x8<S> {  fn mul_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i16x8<S>> for i16 { type Output=i16x8<S>; fn mul(self, rhs: i16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i16x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i16x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i16> for i16x8<S> { type Output=Self; fn bitand(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i16> for i16x8<S> {  fn bitand_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i16x8<S>> for i16 { type Output=i16x8<S>; fn bitand(self, rhs: i16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i16x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i16x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i16> for i16x8<S> { type Output=Self; fn bitor(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i16> for i16x8<S> {  fn bitor_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i16x8<S>> for i16 { type Output=i16x8<S>; fn bitor(self, rhs: i16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i16x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i16x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i16> for i16x8<S> { type Output=Self; fn bitxor(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i16> for i16x8<S> {  fn bitxor_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i16x8<S>> for i16 { type Output=i16x8<S>; fn bitxor(self, rhs: i16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i16x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i16x8<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i16x8<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i16x8<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i16x8<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i16x8<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i16x8<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i16x8<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i16x8<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> SimdFrom<[i16; 8], S> for i16x8<S> {fn simd_from(_:S,_:[i16; 8])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<i16, S> for i16x8<S> {fn simd_from(_:S,_:i16)->Self {unimplemented!()} }
pub trait Opsi16s<S, Vi8s, Vu8s, Vi16s, Vu16s, Vmask16s, Vi32s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=i16> + core::ops::Neg<Output=Self> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<i16,Output=Self> + core::ops::AddAssign<i16> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<i16,Output=Self> + core::ops::SubAssign<i16> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<i16,Output=Self> + core::ops::MulAssign<i16> + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitAnd<i16,Output=Self> + core::ops::BitAndAssign<i16> + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitOr<i16,Output=Self> + core::ops::BitOrAssign<i16> + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::BitXor<i16,Output=Self> + core::ops::BitXorAssign<i16> + core::ops::Not<Output=Self> + core::ops::Shl<u32,Output=Self> + core::ops::ShlAssign<u32> + core::ops::Shl<Output=Self> + core::ops::ShlAssign + core::ops::Shr<u32,Output=Self> + core::ops::ShrAssign<u32> + core::ops::Shr<Output=Self> + core::ops::ShrAssign + SimdFrom<A, S> + SimdFrom<i16, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [i16] {unimplemented!()}
fn as_slice(&self) -> &[i16] {unimplemented!()}
fn block_splat(block: i16x8<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask16s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask16s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask16s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask16s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> i16) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[i16]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> i16 {unimplemented!()}
fn reduce_max_precise(self) -> i16 {unimplemented!()}
fn reduce_min(self) -> i16 {unimplemented!()}
fn reduce_min_precise(self) -> i16 {unimplemented!()}
fn reduce_product(self) -> i16 {unimplemented!()}
fn reduce_sum(self) -> i16 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: i16) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: i16) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: i16) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [i16]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn cast_signed(self) -> Vi16s {unimplemented!()}
fn cast_unsigned(self) -> Vu16s {unimplemented!()}
fn count_ones(self) -> Self {unimplemented!()}
fn count_zeros(self) -> Self {unimplemented!()}
fn reverse_bits(self) -> Self {unimplemented!()}
fn saturating_abs(self) -> Self {unimplemented!()}
fn saturating_add(self, rhs: impl Sized) -> Self {unimplemented!()}
fn saturating_neg(self) -> Self {unimplemented!()}
fn saturating_sub(self, rhs: impl Sized) -> Self {unimplemented!()}
fn swap_bytes(self) -> Self {unimplemented!()}
fn to_float<T>(self) -> T {unimplemented!()}
fn unsigned_abs(self) -> Vu16s {unimplemented!()}
fn widen(self) -> (Vi32s, Vi32s) {unimplemented!()}
fn pairwise_dot_product(self, rhs: impl Sized) -> Vi32s {unimplemented!()}
fn pairwise_widening_add(self) -> Vi32s {unimplemented!()}
fn widening_add(self, rhs: impl Sized) -> (Vi32s, Vi32s) {unimplemented!()}
fn widening_mul(self, rhs: impl Sized) -> (Vi32s, Vi32s) {unimplemented!()}
fn narrow(self, high: Self) -> Vi8s {unimplemented!()}
fn relaxed_narrow(self, high: Self) -> Vi8s {unimplemented!()}
fn saturating_narrow(self, high: Self) -> Vi8s {unimplemented!()}
 }
impl<S:Simd> Opsi16s<S, i8x16<S>, u8x16<S>, i16x8<S>, u16x8<S>, mask16x8<S>, i32x4<S>, [i16; 8]> for i16x8<S> { const LEN:usize=8; }
#[derive(Copy, Clone)] pub struct u16x8<S = Sse2>([u16;8],S);
impl<S: Simd> u16x8<S> { pub const LEN: usize=8;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u16; 8] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u16; 8] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u16] { unimplemented!() }
pub fn as_slice(&self) -> &[u16] { unimplemented!() }
pub fn block_splat(block: u16x8<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask16x8<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask16x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask16x8<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask16x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u16) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u16]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u16; 8]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u16; 8]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u16 { unimplemented!() }
pub fn reduce_max_precise(self) -> u16 { unimplemented!() }
pub fn reduce_min(self) -> u16 { unimplemented!() }
pub fn reduce_min_precise(self) -> u16 { unimplemented!() }
pub fn reduce_product(self) -> u16 { unimplemented!() }
pub fn reduce_sum(self) -> u16 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u16) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u16) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask16x8<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u16) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u16; 8]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u16]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u16; 8] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i16x8<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u16x8<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u16x8<S> { unimplemented!() }
pub fn widen(self) -> (u32x4<S>, u32x4<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u32x4<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u32x4<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u32x4<S>, u32x4<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u32x4<S>, u32x4<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> u8x16<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u8x16<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u8x16<S> { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> u16x16<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[u16]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [u16]) { unimplemented!() }
}
impl<S: Simd> From<u16x8<S>> for [u16; 8] {  fn from(value: u16x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u16x8<S> { type Target=[u16; 8]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u16x8<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u16x8<S> { type Output=u16; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u16x8<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u16x8<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u16x8<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u16> for u16x8<S> { type Output=Self; fn add(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u16> for u16x8<S> {  fn add_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u16x8<S>> for u16 { type Output=u16x8<S>; fn add(self, rhs: u16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u16x8<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u16x8<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u16> for u16x8<S> { type Output=Self; fn sub(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u16> for u16x8<S> {  fn sub_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u16x8<S>> for u16 { type Output=u16x8<S>; fn sub(self, rhs: u16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u16x8<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u16x8<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u16> for u16x8<S> { type Output=Self; fn mul(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u16> for u16x8<S> {  fn mul_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u16x8<S>> for u16 { type Output=u16x8<S>; fn mul(self, rhs: u16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u16x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u16x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u16> for u16x8<S> { type Output=Self; fn bitand(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u16> for u16x8<S> {  fn bitand_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u16x8<S>> for u16 { type Output=u16x8<S>; fn bitand(self, rhs: u16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u16x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u16x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u16> for u16x8<S> { type Output=Self; fn bitor(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u16> for u16x8<S> {  fn bitor_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u16x8<S>> for u16 { type Output=u16x8<S>; fn bitor(self, rhs: u16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u16x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u16x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u16> for u16x8<S> { type Output=Self; fn bitxor(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u16> for u16x8<S> {  fn bitxor_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u16x8<S>> for u16 { type Output=u16x8<S>; fn bitxor(self, rhs: u16x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u16x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u16x8<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u16x8<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u16x8<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u16x8<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u16x8<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u16x8<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u16x8<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u16x8<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> SimdFrom<[u16; 8], S> for u16x8<S> {fn simd_from(_:S,_:[u16; 8])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<u16, S> for u16x8<S> {fn simd_from(_:S,_:u16)->Self {unimplemented!()} }
pub trait Opsu16s<S, Vu8s, Vi16s, Vu16s, Vmask16s, Vu32s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=u16> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<u16,Output=Self> + core::ops::AddAssign<u16> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<u16,Output=Self> + core::ops::SubAssign<u16> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<u16,Output=Self> + core::ops::MulAssign<u16> + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitAnd<u16,Output=Self> + core::ops::BitAndAssign<u16> + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitOr<u16,Output=Self> + core::ops::BitOrAssign<u16> + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::BitXor<u16,Output=Self> + core::ops::BitXorAssign<u16> + core::ops::Not<Output=Self> + core::ops::Shl<u32,Output=Self> + core::ops::ShlAssign<u32> + core::ops::Shl<Output=Self> + core::ops::ShlAssign + core::ops::Shr<u32,Output=Self> + core::ops::ShrAssign<u32> + core::ops::Shr<Output=Self> + core::ops::ShrAssign + SimdFrom<A, S> + SimdFrom<u16, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [u16] {unimplemented!()}
fn as_slice(&self) -> &[u16] {unimplemented!()}
fn block_splat(block: u16x8<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask16s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask16s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask16s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask16s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> u16) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[u16]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> u16 {unimplemented!()}
fn reduce_max_precise(self) -> u16 {unimplemented!()}
fn reduce_min(self) -> u16 {unimplemented!()}
fn reduce_min_precise(self) -> u16 {unimplemented!()}
fn reduce_product(self) -> u16 {unimplemented!()}
fn reduce_sum(self) -> u16 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: u16) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: u16) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask16s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: u16) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [u16]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn cast_signed(self) -> Vi16s {unimplemented!()}
fn cast_unsigned(self) -> Vu16s {unimplemented!()}
fn count_ones(self) -> Self {unimplemented!()}
fn count_zeros(self) -> Self {unimplemented!()}
fn reverse_bits(self) -> Self {unimplemented!()}
fn saturating_abs(self) -> Self {unimplemented!()}
fn saturating_add(self, rhs: impl Sized) -> Self {unimplemented!()}
fn saturating_neg(self) -> Self {unimplemented!()}
fn saturating_sub(self, rhs: impl Sized) -> Self {unimplemented!()}
fn swap_bytes(self) -> Self {unimplemented!()}
fn to_float<T>(self) -> T {unimplemented!()}
fn unsigned_abs(self) -> Vu16s {unimplemented!()}
fn widen(self) -> (Vu32s, Vu32s) {unimplemented!()}
fn pairwise_dot_product(self, rhs: impl Sized) -> Vu32s {unimplemented!()}
fn pairwise_widening_add(self) -> Vu32s {unimplemented!()}
fn widening_add(self, rhs: impl Sized) -> (Vu32s, Vu32s) {unimplemented!()}
fn widening_mul(self, rhs: impl Sized) -> (Vu32s, Vu32s) {unimplemented!()}
fn narrow(self, high: Self) -> Vu8s {unimplemented!()}
fn relaxed_narrow(self, high: Self) -> Vu8s {unimplemented!()}
fn saturating_narrow(self, high: Self) -> Vu8s {unimplemented!()}
 }
impl<S:Simd> Opsu16s<S, u8x16<S>, i16x8<S>, u16x8<S>, mask16x8<S>, u32x4<S>, [u16; 8]> for u16x8<S> { const LEN:usize=8; }
#[derive(Copy, Clone)] pub struct mask16x8<S = Sse2>([bool;8],S);
impl<S: Simd> mask16x8<S> { pub const LEN: usize=8;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i16]) -> Self { unimplemented!() }
pub fn from_vector(vector: i16x8<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i16]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i16x8<S> { unimplemented!() }
pub fn widen(self) -> (mask32x4<S>, mask32x4<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> mask8x16<S> { unimplemented!() }
}
impl<S: Simd> From<mask16x8<S>> for [i16; 8] {  fn from(value: mask16x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask32x8<S>> for mask16x8<S> {  fn from(value: mask32x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask64x8<S>> for mask16x8<S> {  fn from(value: mask64x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask16x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask16x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask16x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask16x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask16x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask16x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask16x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
pub trait Opsmask16s<S, Vmask8s, Vi16s, Vmask32s>: Copy  + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::Not<Output=Self> { const LEN: usize; fn select<T>(self, if_true: T, if_false: T) -> T {unimplemented!()}
fn token(&self) -> S {unimplemented!()}
fn all_false(self) -> bool {unimplemented!()}
fn all_true(self) -> bool {unimplemented!()}
fn any_false(self) -> bool {unimplemented!()}
fn any_true(self) -> bool {unimplemented!()}
fn from_bitmask(simd: S, bits: u64) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[i16]) -> Self {unimplemented!()}
fn from_vector(vector: Vi16s) -> Self {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn set(&mut self, index: usize, value: bool) {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Self {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: bool) -> Self {unimplemented!()}
fn store_slice(&self, slice: &mut [i16]) {unimplemented!()}
fn test(&self, index: usize) -> bool {unimplemented!()}
fn to_bitmask(self) -> u64 {unimplemented!()}
fn to_vector(self) -> Vi16s {unimplemented!()}
fn widen(self) -> (Vmask32s, Vmask32s) {unimplemented!()}
fn narrow(self, high: Self) -> Vmask8s {unimplemented!()}
 }
impl<S:Simd> Opsmask16s<S, mask8x16<S>, i16x8<S>, mask32x4<S>> for mask16x8<S> { const LEN:usize=8; }
#[derive(Copy, Clone)] pub struct i32x4<S = Sse2>([i32;4],S);
impl<S: Simd> i32x4<S> { pub const LEN: usize=4;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i32; 4] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i32; 4] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i32] { unimplemented!() }
pub fn as_slice(&self) -> &[i32] { unimplemented!() }
pub fn block_splat(block: i32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x4<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x4<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i32; 4]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i32; 4]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i32 { unimplemented!() }
pub fn reduce_max_precise(self) -> i32 { unimplemented!() }
pub fn reduce_min(self) -> i32 { unimplemented!() }
pub fn reduce_min_precise(self) -> i32 { unimplemented!() }
pub fn reduce_product(self) -> i32 { unimplemented!() }
pub fn reduce_sum(self) -> i32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i32; 4]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i32; 4] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i32x4<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u32x4<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u32x4<S> { unimplemented!() }
pub fn truncate_from(x: f32x4<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f32x4<S>) -> Self { unimplemented!() }
pub fn widen(self) -> (i64x2<S>, i64x2<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i64x2<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i64x2<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i64x2<S>, i64x2<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i64x2<S>, i64x2<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> i16x8<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i16x8<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i16x8<S> { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> i32x8<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[i32]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [i32]) { unimplemented!() }
}
impl<S: Simd> From<i32x4<S>> for [i32; 4] {  fn from(value: i32x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i32x4<S> { type Target=[i32; 4]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i32x4<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i32x4<S> { type Output=i32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i32x4<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i32x4<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i32x4<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i32x4<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i32> for i32x4<S> { type Output=Self; fn add(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i32> for i32x4<S> {  fn add_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i32x4<S>> for i32 { type Output=i32x4<S>; fn add(self, rhs: i32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i32x4<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i32x4<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i32> for i32x4<S> { type Output=Self; fn sub(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i32> for i32x4<S> {  fn sub_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i32x4<S>> for i32 { type Output=i32x4<S>; fn sub(self, rhs: i32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i32x4<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i32x4<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i32> for i32x4<S> { type Output=Self; fn mul(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i32> for i32x4<S> {  fn mul_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i32x4<S>> for i32 { type Output=i32x4<S>; fn mul(self, rhs: i32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i32x4<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i32x4<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i32> for i32x4<S> { type Output=Self; fn bitand(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i32> for i32x4<S> {  fn bitand_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i32x4<S>> for i32 { type Output=i32x4<S>; fn bitand(self, rhs: i32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i32x4<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i32x4<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i32> for i32x4<S> { type Output=Self; fn bitor(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i32> for i32x4<S> {  fn bitor_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i32x4<S>> for i32 { type Output=i32x4<S>; fn bitor(self, rhs: i32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i32x4<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i32x4<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i32> for i32x4<S> { type Output=Self; fn bitxor(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i32> for i32x4<S> {  fn bitxor_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i32x4<S>> for i32 { type Output=i32x4<S>; fn bitxor(self, rhs: i32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i32x4<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i32x4<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i32x4<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i32x4<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i32x4<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i32x4<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i32x4<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i32x4<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i32x4<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> SimdFrom<[i32; 4], S> for i32x4<S> {fn simd_from(_:S,_:[i32; 4])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<i32, S> for i32x4<S> {fn simd_from(_:S,_:i32)->Self {unimplemented!()} }
pub trait Opsi32s<S, Vf32s, Vu8s, Vi16s, Vi32s, Vu32s, Vmask32s, Vi64s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=i32> + core::ops::Neg<Output=Self> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<i32,Output=Self> + core::ops::AddAssign<i32> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<i32,Output=Self> + core::ops::SubAssign<i32> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<i32,Output=Self> + core::ops::MulAssign<i32> + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitAnd<i32,Output=Self> + core::ops::BitAndAssign<i32> + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitOr<i32,Output=Self> + core::ops::BitOrAssign<i32> + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::BitXor<i32,Output=Self> + core::ops::BitXorAssign<i32> + core::ops::Not<Output=Self> + core::ops::Shl<u32,Output=Self> + core::ops::ShlAssign<u32> + core::ops::Shl<Output=Self> + core::ops::ShlAssign + core::ops::Shr<u32,Output=Self> + core::ops::ShrAssign<u32> + core::ops::Shr<Output=Self> + core::ops::ShrAssign + SimdFrom<A, S> + SimdFrom<i32, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [i32] {unimplemented!()}
fn as_slice(&self) -> &[i32] {unimplemented!()}
fn block_splat(block: i32x4<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask32s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask32s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask32s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask32s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> i32) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[i32]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> i32 {unimplemented!()}
fn reduce_max_precise(self) -> i32 {unimplemented!()}
fn reduce_min(self) -> i32 {unimplemented!()}
fn reduce_min_precise(self) -> i32 {unimplemented!()}
fn reduce_product(self) -> i32 {unimplemented!()}
fn reduce_sum(self) -> i32 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: i32) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: i32) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: i32) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [i32]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn cast_signed(self) -> Vi32s {unimplemented!()}
fn cast_unsigned(self) -> Vu32s {unimplemented!()}
fn count_ones(self) -> Self {unimplemented!()}
fn count_zeros(self) -> Self {unimplemented!()}
fn reverse_bits(self) -> Self {unimplemented!()}
fn saturating_abs(self) -> Self {unimplemented!()}
fn saturating_add(self, rhs: impl Sized) -> Self {unimplemented!()}
fn saturating_neg(self) -> Self {unimplemented!()}
fn saturating_sub(self, rhs: impl Sized) -> Self {unimplemented!()}
fn swap_bytes(self) -> Self {unimplemented!()}
fn to_float<T>(self) -> T {unimplemented!()}
fn unsigned_abs(self) -> Vu32s {unimplemented!()}
fn truncate_from(x: Vf32s) -> Self {unimplemented!()}
fn truncate_from_precise(x: Vf32s) -> Self {unimplemented!()}
fn widen(self) -> (Vi64s, Vi64s) {unimplemented!()}
fn pairwise_dot_product(self, rhs: impl Sized) -> Vi64s {unimplemented!()}
fn pairwise_widening_add(self) -> Vi64s {unimplemented!()}
fn widening_add(self, rhs: impl Sized) -> (Vi64s, Vi64s) {unimplemented!()}
fn widening_mul(self, rhs: impl Sized) -> (Vi64s, Vi64s) {unimplemented!()}
fn narrow(self, high: Self) -> Vi16s {unimplemented!()}
fn relaxed_narrow(self, high: Self) -> Vi16s {unimplemented!()}
fn saturating_narrow(self, high: Self) -> Vi16s {unimplemented!()}
 }
impl<S:Simd> Opsi32s<S, f32x4<S>, u8x16<S>, i16x8<S>, i32x4<S>, u32x4<S>, mask32x4<S>, i64x2<S>, [i32; 4]> for i32x4<S> { const LEN:usize=4; }
#[derive(Copy, Clone)] pub struct u32x4<S = Sse2>([u32;4],S);
impl<S: Simd> u32x4<S> { pub const LEN: usize=4;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T: Input32>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u32; 4] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u32; 4] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u32] { unimplemented!() }
pub fn as_slice(&self) -> &[u32] { unimplemented!() }
pub fn block_splat(block: u32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x4<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x4<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u32; 4]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u32; 4]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u32 { unimplemented!() }
pub fn reduce_max_precise(self) -> u32 { unimplemented!() }
pub fn reduce_min(self) -> u32 { unimplemented!() }
pub fn reduce_min_precise(self) -> u32 { unimplemented!() }
pub fn reduce_product(self) -> u32 { unimplemented!() }
pub fn reduce_sum(self) -> u32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Input32) -> mask32x4<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x4<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u32; 4]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u32; 4] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i32x4<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u32x4<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u32x4<S> { unimplemented!() }
pub fn truncate_from(x: f32x4<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f32x4<S>) -> Self { unimplemented!() }
pub fn widen(self) -> (u64x2<S>, u64x2<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u64x2<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u64x2<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u64x2<S>, u64x2<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u64x2<S>, u64x2<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> u16x8<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u16x8<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u16x8<S> { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> u32x8<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[u32]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [u32]) { unimplemented!() }
}
impl<S: Simd> From<u32x4<S>> for [u32; 4] {  fn from(value: u32x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u32x4<S> { type Target=[u32; 4]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u32x4<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u32x4<S> { type Output=u32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u32x4<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u32x4<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u32x4<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u32> for u32x4<S> { type Output=Self; fn add(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u32> for u32x4<S> {  fn add_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u32x4<S>> for u32 { type Output=u32x4<S>; fn add(self, rhs: u32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u32x4<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u32x4<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u32> for u32x4<S> { type Output=Self; fn sub(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u32> for u32x4<S> {  fn sub_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u32x4<S>> for u32 { type Output=u32x4<S>; fn sub(self, rhs: u32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u32x4<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u32x4<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u32> for u32x4<S> { type Output=Self; fn mul(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u32> for u32x4<S> {  fn mul_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u32x4<S>> for u32 { type Output=u32x4<S>; fn mul(self, rhs: u32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u32x4<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u32x4<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u32> for u32x4<S> { type Output=Self; fn bitand(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u32> for u32x4<S> {  fn bitand_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u32x4<S>> for u32 { type Output=u32x4<S>; fn bitand(self, rhs: u32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u32x4<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u32x4<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u32> for u32x4<S> { type Output=Self; fn bitor(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u32> for u32x4<S> {  fn bitor_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u32x4<S>> for u32 { type Output=u32x4<S>; fn bitor(self, rhs: u32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u32x4<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u32x4<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u32> for u32x4<S> { type Output=Self; fn bitxor(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u32> for u32x4<S> {  fn bitxor_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u32x4<S>> for u32 { type Output=u32x4<S>; fn bitxor(self, rhs: u32x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u32x4<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u32x4<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u32x4<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u32x4<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u32x4<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u32x4<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u32x4<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u32x4<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u32x4<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> SimdFrom<[u32; 4], S> for u32x4<S> {fn simd_from(_:S,_:[u32; 4])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<u32, S> for u32x4<S> {fn simd_from(_:S,_:u32)->Self {unimplemented!()} }
pub trait Opsu32s<S, Vf32s, Vu8s, Vu16s, Vi32s, Vu32s, Vmask32s, Vu64s, A>: Copy  + Input32 + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=u32> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<u32,Output=Self> + core::ops::AddAssign<u32> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<u32,Output=Self> + core::ops::SubAssign<u32> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<u32,Output=Self> + core::ops::MulAssign<u32> + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitAnd<u32,Output=Self> + core::ops::BitAndAssign<u32> + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitOr<u32,Output=Self> + core::ops::BitOrAssign<u32> + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::BitXor<u32,Output=Self> + core::ops::BitXorAssign<u32> + core::ops::Not<Output=Self> + core::ops::Shl<u32,Output=Self> + core::ops::ShlAssign<u32> + core::ops::Shl<Output=Self> + core::ops::ShlAssign + core::ops::Shr<u32,Output=Self> + core::ops::ShrAssign<u32> + core::ops::Shr<Output=Self> + core::ops::ShrAssign + SimdFrom<A, S> + SimdFrom<u32, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [u32] {unimplemented!()}
fn as_slice(&self) -> &[u32] {unimplemented!()}
fn block_splat(block: u32x4<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask32s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask32s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask32s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask32s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> u32) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[u32]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> u32 {unimplemented!()}
fn reduce_max_precise(self) -> u32 {unimplemented!()}
fn reduce_min(self) -> u32 {unimplemented!()}
fn reduce_min_precise(self) -> u32 {unimplemented!()}
fn reduce_product(self) -> u32 {unimplemented!()}
fn reduce_sum(self) -> u32 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: u32) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: u32) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_gt(self, rhs: impl Input32) -> Vmask32s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask32s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: u32) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [u32]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn cast_signed(self) -> Vi32s {unimplemented!()}
fn cast_unsigned(self) -> Vu32s {unimplemented!()}
fn count_ones(self) -> Self {unimplemented!()}
fn count_zeros(self) -> Self {unimplemented!()}
fn reverse_bits(self) -> Self {unimplemented!()}
fn saturating_abs(self) -> Self {unimplemented!()}
fn saturating_add(self, rhs: impl Sized) -> Self {unimplemented!()}
fn saturating_neg(self) -> Self {unimplemented!()}
fn saturating_sub(self, rhs: impl Sized) -> Self {unimplemented!()}
fn swap_bytes(self) -> Self {unimplemented!()}
fn to_float<T>(self) -> T {unimplemented!()}
fn unsigned_abs(self) -> Vu32s {unimplemented!()}
fn truncate_from(x: Vf32s) -> Self {unimplemented!()}
fn truncate_from_precise(x: Vf32s) -> Self {unimplemented!()}
fn widen(self) -> (Vu64s, Vu64s) {unimplemented!()}
fn pairwise_dot_product(self, rhs: impl Sized) -> Vu64s {unimplemented!()}
fn pairwise_widening_add(self) -> Vu64s {unimplemented!()}
fn widening_add(self, rhs: impl Sized) -> (Vu64s, Vu64s) {unimplemented!()}
fn widening_mul(self, rhs: impl Sized) -> (Vu64s, Vu64s) {unimplemented!()}
fn narrow(self, high: Self) -> Vu16s {unimplemented!()}
fn relaxed_narrow(self, high: Self) -> Vu16s {unimplemented!()}
fn saturating_narrow(self, high: Self) -> Vu16s {unimplemented!()}
 }
impl<S:Simd> Opsu32s<S, f32x4<S>, u8x16<S>, u16x8<S>, i32x4<S>, u32x4<S>, mask32x4<S>, u64x2<S>, [u32; 4]> for u32x4<S> { const LEN:usize=4; }
#[derive(Copy, Clone)] pub struct mask32x4<S = Sse2>([bool;4],S);
impl<S: Simd> mask32x4<S> { pub const LEN: usize=4;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i32]) -> Self { unimplemented!() }
pub fn from_vector(vector: i32x4<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i32]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i32x4<S> { unimplemented!() }
pub fn widen(self) -> (mask64x2<S>, mask64x2<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> mask16x8<S> { unimplemented!() }
}
impl<S: Simd> From<mask32x4<S>> for [i32; 4] {  fn from(value: mask32x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask64x4<S>> for mask32x4<S> {  fn from(value: mask64x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask32x4<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask32x4<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask32x4<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask32x4<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask32x4<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask32x4<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask32x4<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
pub trait Opsmask32s<S, Vmask16s, Vi32s, Vmask64s>: Copy  + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::Not<Output=Self> { const LEN: usize; fn select<T>(self, if_true: T, if_false: T) -> T {unimplemented!()}
fn token(&self) -> S {unimplemented!()}
fn all_false(self) -> bool {unimplemented!()}
fn all_true(self) -> bool {unimplemented!()}
fn any_false(self) -> bool {unimplemented!()}
fn any_true(self) -> bool {unimplemented!()}
fn from_bitmask(simd: S, bits: u64) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[i32]) -> Self {unimplemented!()}
fn from_vector(vector: Vi32s) -> Self {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn set(&mut self, index: usize, value: bool) {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Self {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: bool) -> Self {unimplemented!()}
fn store_slice(&self, slice: &mut [i32]) {unimplemented!()}
fn test(&self, index: usize) -> bool {unimplemented!()}
fn to_bitmask(self) -> u64 {unimplemented!()}
fn to_vector(self) -> Vi32s {unimplemented!()}
fn widen(self) -> (Vmask64s, Vmask64s) {unimplemented!()}
fn narrow(self, high: Self) -> Vmask16s {unimplemented!()}
 }
impl<S:Simd> Opsmask32s<S, mask16x8<S>, i32x4<S>, mask64x2<S>> for mask32x4<S> { const LEN:usize=4; }
#[derive(Copy, Clone)] pub struct f64x2<S = Sse2>([f64;2],S);
impl<S: Simd> f64x2<S> { pub const LEN: usize=2;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[f64; 2] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [f64; 2] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [f64] { unimplemented!() }
pub fn as_slice(&self) -> &[f64] { unimplemented!() }
pub fn block_splat(block: f64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x2<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x2<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x2<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x2<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> f64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[f64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [f64; 2]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[f64; 2]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> f64 { unimplemented!() }
pub fn reduce_max_precise(self) -> f64 { unimplemented!() }
pub fn reduce_min(self) -> f64 { unimplemented!() }
pub fn reduce_min_precise(self) -> f64 { unimplemented!() }
pub fn reduce_product(self) -> f64 { unimplemented!() }
pub fn reduce_sum(self) -> f64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: f64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: f64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: f64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [f64; 2]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [f64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [f64; 2] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn approximate_recip(self) -> Self { unimplemented!() }
pub fn ceil(self) -> Self { unimplemented!() }
pub fn copysign(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn floor(self) -> Self { unimplemented!() }
pub fn fract(self) -> Self { unimplemented!() }
pub fn from_bits(bits: u64x2<S>) -> Self { unimplemented!() }
pub fn is_finite(self) -> mask64x2<S> { unimplemented!() }
pub fn is_infinite(self) -> mask64x2<S> { unimplemented!() }
pub fn is_nan(self) -> mask64x2<S> { unimplemented!() }
pub fn is_normal(self) -> mask64x2<S> { unimplemented!() }
pub fn is_sign_negative(self) -> mask64x2<S> { unimplemented!() }
pub fn is_sign_positive(self) -> mask64x2<S> { unimplemented!() }
pub fn is_subnormal(self) -> mask64x2<S> { unimplemented!() }
pub fn mul_add(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_add_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn recip(self) -> Self { unimplemented!() }
pub fn round(self) -> Self { unimplemented!() }
pub fn round_ties_even(self) -> Self { unimplemented!() }
pub fn sqrt(self) -> Self { unimplemented!() }
pub fn to_bits(self) -> u64x2<S> { unimplemented!() }
pub fn to_degrees(self) -> Self { unimplemented!() }
pub fn to_int<T>(self) -> T { unimplemented!() }
pub fn to_int_precise<T>(self) -> T { unimplemented!() }
pub fn to_radians(self) -> Self { unimplemented!() }
pub fn trunc(self) -> Self { unimplemented!() }
pub fn float_from<T>(x: T) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> f32x4<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> f32x4<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> f32x4<S> { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> f64x4<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[f64]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [f64]) { unimplemented!() }
}
impl<S: Simd> From<f64x2<S>> for [f64; 2] {  fn from(value: f64x2<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for f64x2<S> { type Target=[f64; 2]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for f64x2<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for f64x2<S> { type Output=f64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for f64x2<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for f64x2<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for f64x2<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for f64x2<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f64> for f64x2<S> { type Output=Self; fn add(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<f64> for f64x2<S> {  fn add_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f64x2<S>> for f64 { type Output=f64x2<S>; fn add(self, rhs: f64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for f64x2<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for f64x2<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f64> for f64x2<S> { type Output=Self; fn sub(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<f64> for f64x2<S> {  fn sub_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f64x2<S>> for f64 { type Output=f64x2<S>; fn sub(self, rhs: f64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for f64x2<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for f64x2<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f64> for f64x2<S> { type Output=Self; fn mul(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<f64> for f64x2<S> {  fn mul_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f64x2<S>> for f64 { type Output=f64x2<S>; fn mul(self, rhs: f64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Div for f64x2<S> { type Output=Self; fn div(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign for f64x2<S> {  fn div_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f64> for f64x2<S> { type Output=Self; fn div(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign<f64> for f64x2<S> {  fn div_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f64x2<S>> for f64 { type Output=f64x2<S>; fn div(self, rhs: f64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> SimdFrom<[f64; 2], S> for f64x2<S> {fn simd_from(_:S,_:[f64; 2])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<f64, S> for f64x2<S> {fn simd_from(_:S,_:f64)->Self {unimplemented!()} }
pub trait Opsf64s<S, Vf32s, Vu8s, Vu64s, Vmask64s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=f64> + core::ops::Neg<Output=Self> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<f64,Output=Self> + core::ops::AddAssign<f64> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<f64,Output=Self> + core::ops::SubAssign<f64> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<f64,Output=Self> + core::ops::MulAssign<f64> + core::ops::Div<Output=Self> + core::ops::DivAssign + core::ops::Div<f64,Output=Self> + core::ops::DivAssign<f64> + SimdFrom<A, S> + SimdFrom<f64, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [f64] {unimplemented!()}
fn as_slice(&self) -> &[f64] {unimplemented!()}
fn block_splat(block: f64x2<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask64s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask64s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask64s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask64s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> f64) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[f64]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> f64 {unimplemented!()}
fn reduce_max_precise(self) -> f64 {unimplemented!()}
fn reduce_min(self) -> f64 {unimplemented!()}
fn reduce_min_precise(self) -> f64 {unimplemented!()}
fn reduce_product(self) -> f64 {unimplemented!()}
fn reduce_sum(self) -> f64 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: f64) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: f64) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: f64) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [f64]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn approximate_recip(self) -> Self {unimplemented!()}
fn ceil(self) -> Self {unimplemented!()}
fn copysign(self, rhs: impl Sized) -> Self {unimplemented!()}
fn floor(self) -> Self {unimplemented!()}
fn fract(self) -> Self {unimplemented!()}
fn from_bits(bits: Vu64s) -> Self {unimplemented!()}
fn is_finite(self) -> Vmask64s {unimplemented!()}
fn is_infinite(self) -> Vmask64s {unimplemented!()}
fn is_nan(self) -> Vmask64s {unimplemented!()}
fn is_normal(self) -> Vmask64s {unimplemented!()}
fn is_sign_negative(self) -> Vmask64s {unimplemented!()}
fn is_sign_positive(self) -> Vmask64s {unimplemented!()}
fn is_subnormal(self) -> Vmask64s {unimplemented!()}
fn mul_add(self, a: impl Sized, b: impl Sized) -> Self {unimplemented!()}
fn mul_add_precise(self, a: impl Sized, b: impl Sized) -> Self {unimplemented!()}
fn mul_sub(self, a: impl Sized, b: impl Sized) -> Self {unimplemented!()}
fn mul_sub_precise(self, a: impl Sized, b: impl Sized) -> Self {unimplemented!()}
fn recip(self) -> Self {unimplemented!()}
fn round(self) -> Self {unimplemented!()}
fn round_ties_even(self) -> Self {unimplemented!()}
fn sqrt(self) -> Self {unimplemented!()}
fn to_bits(self) -> Vu64s {unimplemented!()}
fn to_degrees(self) -> Self {unimplemented!()}
fn to_int<T>(self) -> T {unimplemented!()}
fn to_int_precise<T>(self) -> T {unimplemented!()}
fn to_radians(self) -> Self {unimplemented!()}
fn trunc(self) -> Self {unimplemented!()}
fn float_from<T>(x: T) -> Self {unimplemented!()}
fn narrow(self, high: Self) -> Vf32s {unimplemented!()}
fn relaxed_narrow(self, high: Self) -> Vf32s {unimplemented!()}
fn saturating_narrow(self, high: Self) -> Vf32s {unimplemented!()}
 }
impl<S:Simd> Opsf64s<S, f32x4<S>, u8x16<S>, u64x2<S>, mask64x2<S>, [f64; 2]> for f64x2<S> { const LEN:usize=2; }
#[derive(Copy, Clone)] pub struct i64x2<S = Sse2>([i64;2],S);
impl<S: Simd> i64x2<S> { pub const LEN: usize=2;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i64; 2] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i64; 2] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i64] { unimplemented!() }
pub fn as_slice(&self) -> &[i64] { unimplemented!() }
pub fn block_splat(block: i64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x2<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x2<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x2<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x2<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i64; 2]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i64; 2]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i64 { unimplemented!() }
pub fn reduce_max_precise(self) -> i64 { unimplemented!() }
pub fn reduce_min(self) -> i64 { unimplemented!() }
pub fn reduce_min_precise(self) -> i64 { unimplemented!() }
pub fn reduce_product(self) -> i64 { unimplemented!() }
pub fn reduce_sum(self) -> i64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i64; 2]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i64; 2] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i64x2<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u64x2<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u64x2<S> { unimplemented!() }
pub fn truncate_from(x: f64x2<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f64x2<S>) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> i32x4<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i32x4<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i32x4<S> { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> i64x4<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[i64]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [i64]) { unimplemented!() }
}
impl<S: Simd> From<i64x2<S>> for [i64; 2] {  fn from(value: i64x2<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i64x2<S> { type Target=[i64; 2]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i64x2<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i64x2<S> { type Output=i64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i64x2<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i64x2<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i64x2<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i64x2<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i64> for i64x2<S> { type Output=Self; fn add(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i64> for i64x2<S> {  fn add_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i64x2<S>> for i64 { type Output=i64x2<S>; fn add(self, rhs: i64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i64x2<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i64x2<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i64> for i64x2<S> { type Output=Self; fn sub(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i64> for i64x2<S> {  fn sub_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i64x2<S>> for i64 { type Output=i64x2<S>; fn sub(self, rhs: i64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i64x2<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i64x2<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i64> for i64x2<S> { type Output=Self; fn mul(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i64> for i64x2<S> {  fn mul_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i64x2<S>> for i64 { type Output=i64x2<S>; fn mul(self, rhs: i64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i64x2<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i64x2<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i64> for i64x2<S> { type Output=Self; fn bitand(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i64> for i64x2<S> {  fn bitand_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i64x2<S>> for i64 { type Output=i64x2<S>; fn bitand(self, rhs: i64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i64x2<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i64x2<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i64> for i64x2<S> { type Output=Self; fn bitor(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i64> for i64x2<S> {  fn bitor_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i64x2<S>> for i64 { type Output=i64x2<S>; fn bitor(self, rhs: i64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i64x2<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i64x2<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i64> for i64x2<S> { type Output=Self; fn bitxor(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i64> for i64x2<S> {  fn bitxor_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i64x2<S>> for i64 { type Output=i64x2<S>; fn bitxor(self, rhs: i64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i64x2<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i64x2<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i64x2<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i64x2<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i64x2<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i64x2<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i64x2<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i64x2<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i64x2<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> SimdFrom<[i64; 2], S> for i64x2<S> {fn simd_from(_:S,_:[i64; 2])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<i64, S> for i64x2<S> {fn simd_from(_:S,_:i64)->Self {unimplemented!()} }
pub trait Opsi64s<S, Vu8s, Vi32s, Vf64s, Vi64s, Vu64s, Vmask64s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=i64> + core::ops::Neg<Output=Self> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<i64,Output=Self> + core::ops::AddAssign<i64> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<i64,Output=Self> + core::ops::SubAssign<i64> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<i64,Output=Self> + core::ops::MulAssign<i64> + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitAnd<i64,Output=Self> + core::ops::BitAndAssign<i64> + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitOr<i64,Output=Self> + core::ops::BitOrAssign<i64> + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::BitXor<i64,Output=Self> + core::ops::BitXorAssign<i64> + core::ops::Not<Output=Self> + core::ops::Shl<u32,Output=Self> + core::ops::ShlAssign<u32> + core::ops::Shl<Output=Self> + core::ops::ShlAssign + core::ops::Shr<u32,Output=Self> + core::ops::ShrAssign<u32> + core::ops::Shr<Output=Self> + core::ops::ShrAssign + SimdFrom<A, S> + SimdFrom<i64, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [i64] {unimplemented!()}
fn as_slice(&self) -> &[i64] {unimplemented!()}
fn block_splat(block: i64x2<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask64s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask64s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask64s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask64s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> i64) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[i64]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> i64 {unimplemented!()}
fn reduce_max_precise(self) -> i64 {unimplemented!()}
fn reduce_min(self) -> i64 {unimplemented!()}
fn reduce_min_precise(self) -> i64 {unimplemented!()}
fn reduce_product(self) -> i64 {unimplemented!()}
fn reduce_sum(self) -> i64 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: i64) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: i64) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: i64) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [i64]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn cast_signed(self) -> Vi64s {unimplemented!()}
fn cast_unsigned(self) -> Vu64s {unimplemented!()}
fn count_ones(self) -> Self {unimplemented!()}
fn count_zeros(self) -> Self {unimplemented!()}
fn reverse_bits(self) -> Self {unimplemented!()}
fn saturating_abs(self) -> Self {unimplemented!()}
fn saturating_add(self, rhs: impl Sized) -> Self {unimplemented!()}
fn saturating_neg(self) -> Self {unimplemented!()}
fn saturating_sub(self, rhs: impl Sized) -> Self {unimplemented!()}
fn swap_bytes(self) -> Self {unimplemented!()}
fn to_float<T>(self) -> T {unimplemented!()}
fn unsigned_abs(self) -> Vu64s {unimplemented!()}
fn truncate_from(x: Vf64s) -> Self {unimplemented!()}
fn truncate_from_precise(x: Vf64s) -> Self {unimplemented!()}
fn narrow(self, high: Self) -> Vi32s {unimplemented!()}
fn relaxed_narrow(self, high: Self) -> Vi32s {unimplemented!()}
fn saturating_narrow(self, high: Self) -> Vi32s {unimplemented!()}
 }
impl<S:Simd> Opsi64s<S, u8x16<S>, i32x4<S>, f64x2<S>, i64x2<S>, u64x2<S>, mask64x2<S>, [i64; 2]> for i64x2<S> { const LEN:usize=2; }
#[derive(Copy, Clone)] pub struct u64x2<S = Sse2>([u64;2],S);
impl<S: Simd> u64x2<S> { pub const LEN: usize=2;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x16<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x16<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u64; 2] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u64; 2] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u64] { unimplemented!() }
pub fn as_slice(&self) -> &[u64] { unimplemented!() }
pub fn block_splat(block: u64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x2<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x2<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x2<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x2<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u64; 2]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u64; 2]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u64 { unimplemented!() }
pub fn reduce_max_precise(self) -> u64 { unimplemented!() }
pub fn reduce_min(self) -> u64 { unimplemented!() }
pub fn reduce_min_precise(self) -> u64 { unimplemented!() }
pub fn reduce_product(self) -> u64 { unimplemented!() }
pub fn reduce_sum(self) -> u64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x2<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u64; 2]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u64; 2] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i64x2<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u64x2<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u64x2<S> { unimplemented!() }
pub fn truncate_from(x: f64x2<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f64x2<S>) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> u32x4<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u32x4<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u32x4<S> { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> u64x4<S> { unimplemented!() }
pub fn load_four_interleaved(simd: S, src: &[u64]) -> [Self; 4] { unimplemented!() }
pub fn store_four_interleaved(vectors: [Self; 4], dest: &mut [u64]) { unimplemented!() }
}
impl<S: Simd> From<u64x2<S>> for [u64; 2] {  fn from(value: u64x2<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u64x2<S> { type Target=[u64; 2]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u64x2<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u64x2<S> { type Output=u64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u64x2<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u64x2<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u64x2<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u64> for u64x2<S> { type Output=Self; fn add(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u64> for u64x2<S> {  fn add_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u64x2<S>> for u64 { type Output=u64x2<S>; fn add(self, rhs: u64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u64x2<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u64x2<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u64> for u64x2<S> { type Output=Self; fn sub(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u64> for u64x2<S> {  fn sub_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u64x2<S>> for u64 { type Output=u64x2<S>; fn sub(self, rhs: u64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u64x2<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u64x2<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u64> for u64x2<S> { type Output=Self; fn mul(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u64> for u64x2<S> {  fn mul_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u64x2<S>> for u64 { type Output=u64x2<S>; fn mul(self, rhs: u64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u64x2<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u64x2<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u64> for u64x2<S> { type Output=Self; fn bitand(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u64> for u64x2<S> {  fn bitand_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u64x2<S>> for u64 { type Output=u64x2<S>; fn bitand(self, rhs: u64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u64x2<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u64x2<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u64> for u64x2<S> { type Output=Self; fn bitor(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u64> for u64x2<S> {  fn bitor_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u64x2<S>> for u64 { type Output=u64x2<S>; fn bitor(self, rhs: u64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u64x2<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u64x2<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u64> for u64x2<S> { type Output=Self; fn bitxor(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u64> for u64x2<S> {  fn bitxor_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u64x2<S>> for u64 { type Output=u64x2<S>; fn bitxor(self, rhs: u64x2<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u64x2<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u64x2<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u64x2<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u64x2<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u64x2<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u64x2<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u64x2<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u64x2<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u64x2<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> SimdFrom<[u64; 2], S> for u64x2<S> {fn simd_from(_:S,_:[u64; 2])->Self {unimplemented!()} }
impl<S: Simd> SimdFrom<u64, S> for u64x2<S> {fn simd_from(_:S,_:u64)->Self {unimplemented!()} }
pub trait Opsu64s<S, Vu8s, Vu32s, Vf64s, Vi64s, Vu64s, Vmask64s, A>: Copy  + core::ops::DerefMut<Target=A> + core::ops::IndexMut<usize,Output=u64> + core::ops::Add<Output=Self> + core::ops::AddAssign + core::ops::Add<u64,Output=Self> + core::ops::AddAssign<u64> + core::ops::Sub<Output=Self> + core::ops::SubAssign + core::ops::Sub<u64,Output=Self> + core::ops::SubAssign<u64> + core::ops::Mul<Output=Self> + core::ops::MulAssign + core::ops::Mul<u64,Output=Self> + core::ops::MulAssign<u64> + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitAnd<u64,Output=Self> + core::ops::BitAndAssign<u64> + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitOr<u64,Output=Self> + core::ops::BitOrAssign<u64> + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::BitXor<u64,Output=Self> + core::ops::BitXorAssign<u64> + core::ops::Not<Output=Self> + core::ops::Shl<u32,Output=Self> + core::ops::ShlAssign<u32> + core::ops::Shl<Output=Self> + core::ops::ShlAssign + core::ops::Shr<u32,Output=Self> + core::ops::ShrAssign<u32> + core::ops::Shr<Output=Self> + core::ops::ShrAssign + SimdFrom<A, S> + SimdFrom<u64, S> { const LEN: usize; fn token(&self) -> S {unimplemented!()}
fn bitcast<U>(self) -> U {unimplemented!()}
fn from_bytes(value: Vu8s) -> Self {unimplemented!()}
fn to_bytes(self) -> Vu8s {unimplemented!()}
fn abs(self) -> Self {unimplemented!()}
fn as_array(&self) -> &A {unimplemented!()}
fn as_mut_array(&mut self) -> &mut A {unimplemented!()}
fn as_mut_slice(&mut self) -> &mut [u64] {unimplemented!()}
fn as_slice(&self) -> &[u64] {unimplemented!()}
fn block_splat(block: u64x2<S>) -> Self {unimplemented!()}
fn clamp(self, min: impl Sized, max: impl Sized) -> Self {unimplemented!()}
fn compress(self, mask: Vmask64s) -> Self {unimplemented!()}
fn compress_merge(self, mask: Vmask64s, merge: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self {unimplemented!()}
fn deinterleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn expand(self, mask: Vmask64s) -> Self {unimplemented!()}
fn expand_merge(self, mask: Vmask64s, merge: impl Sized) -> Self {unimplemented!()}
fn from_fn(simd: S, f: impl FnMut(usize) -> u64) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[u64]) -> Self {unimplemented!()}
fn interleave(self, rhs: impl Sized) -> (Self, Self) {unimplemented!()}
fn load_array(simd: S, val: A) -> Self {unimplemented!()}
fn load_array_ref(simd: S, val: &A) -> Self {unimplemented!()}
fn max(self, rhs: impl Sized) -> Self {unimplemented!()}
fn max_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min(self, rhs: impl Sized) -> Self {unimplemented!()}
fn min_precise(self, rhs: impl Sized) -> Self {unimplemented!()}
fn reduce_max(self) -> u64 {unimplemented!()}
fn reduce_max_precise(self) -> u64 {unimplemented!()}
fn reduce_min(self) -> u64 {unimplemented!()}
fn reduce_min_precise(self) -> u64 {unimplemented!()}
fn reduce_product(self) -> u64 {unimplemented!()}
fn reduce_sum(self) -> u64 {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn shift_elements_left<const OFFSET: usize>(self, padding: u64) -> Self {unimplemented!()}
fn shift_elements_right<const OFFSET: usize>(self, padding: u64) -> Self {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_ge(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_gt(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_le(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_lt(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Vmask64s {unimplemented!()}
fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: u64) -> Self {unimplemented!()}
fn store_array(self, dest: &mut A) {unimplemented!()}
fn store_slice(&self, slice: &mut [u64]) {unimplemented!()}
fn swizzle_dyn(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_precise(self, indices: impl Sized) -> Self {unimplemented!()}
fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self {unimplemented!()}
fn to_array(self) -> A {unimplemented!()}
fn unzip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn unzip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_high(self, rhs: impl Sized) -> Self {unimplemented!()}
fn zip_low(self, rhs: impl Sized) -> Self {unimplemented!()}
fn cast_signed(self) -> Vi64s {unimplemented!()}
fn cast_unsigned(self) -> Vu64s {unimplemented!()}
fn count_ones(self) -> Self {unimplemented!()}
fn count_zeros(self) -> Self {unimplemented!()}
fn reverse_bits(self) -> Self {unimplemented!()}
fn saturating_abs(self) -> Self {unimplemented!()}
fn saturating_add(self, rhs: impl Sized) -> Self {unimplemented!()}
fn saturating_neg(self) -> Self {unimplemented!()}
fn saturating_sub(self, rhs: impl Sized) -> Self {unimplemented!()}
fn swap_bytes(self) -> Self {unimplemented!()}
fn to_float<T>(self) -> T {unimplemented!()}
fn unsigned_abs(self) -> Vu64s {unimplemented!()}
fn truncate_from(x: Vf64s) -> Self {unimplemented!()}
fn truncate_from_precise(x: Vf64s) -> Self {unimplemented!()}
fn narrow(self, high: Self) -> Vu32s {unimplemented!()}
fn relaxed_narrow(self, high: Self) -> Vu32s {unimplemented!()}
fn saturating_narrow(self, high: Self) -> Vu32s {unimplemented!()}
 }
impl<S:Simd> Opsu64s<S, u8x16<S>, u32x4<S>, f64x2<S>, i64x2<S>, u64x2<S>, mask64x2<S>, [u64; 2]> for u64x2<S> { const LEN:usize=2; }
#[derive(Copy, Clone)] pub struct mask64x2<S = Sse2>([bool;2],S);
impl<S: Simd> mask64x2<S> { pub const LEN: usize=2;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i64]) -> Self { unimplemented!() }
pub fn from_vector(vector: i64x2<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i64]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i64x2<S> { unimplemented!() }
pub fn narrow(self, high: Self) -> mask32x4<S> { unimplemented!() }
}
impl<S: Simd> From<mask64x2<S>> for [i64; 2] {  fn from(value: mask64x2<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask64x2<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask64x2<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask64x2<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask64x2<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask64x2<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask64x2<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask64x2<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
pub trait Opsmask64s<S, Vmask32s, Vi64s>: Copy  + core::ops::BitAnd<Output=Self> + core::ops::BitAndAssign + core::ops::BitOr<Output=Self> + core::ops::BitOrAssign + core::ops::BitXor<Output=Self> + core::ops::BitXorAssign + core::ops::Not<Output=Self> { const LEN: usize; fn select<T>(self, if_true: T, if_false: T) -> T {unimplemented!()}
fn token(&self) -> S {unimplemented!()}
fn all_false(self) -> bool {unimplemented!()}
fn all_true(self) -> bool {unimplemented!()}
fn any_false(self) -> bool {unimplemented!()}
fn any_true(self) -> bool {unimplemented!()}
fn from_bitmask(simd: S, bits: u64) -> Self {unimplemented!()}
fn from_slice(simd: S, slice: &[i64]) -> Self {unimplemented!()}
fn from_vector(vector: Vi64s) -> Self {unimplemented!()}
fn reverse(self) -> Self {unimplemented!()}
fn rotate_elements_left<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn rotate_elements_right<const OFFSET: usize>(self) -> Self {unimplemented!()}
fn set(&mut self, index: usize, value: bool) {unimplemented!()}
fn simd_eq(self, rhs: impl Sized) -> Self {unimplemented!()}
fn simd_ne(self, rhs: impl Sized) -> Self {unimplemented!()}
fn splat(simd: S, val: bool) -> Self {unimplemented!()}
fn store_slice(&self, slice: &mut [i64]) {unimplemented!()}
fn test(&self, index: usize) -> bool {unimplemented!()}
fn to_bitmask(self) -> u64 {unimplemented!()}
fn to_vector(self) -> Vi64s {unimplemented!()}
fn narrow(self, high: Self) -> Vmask32s {unimplemented!()}
 }
impl<S:Simd> Opsmask64s<S, mask32x4<S>, i64x2<S>> for mask64x2<S> { const LEN:usize=2; }
#[derive(Copy, Clone)] pub struct f32x8<S = Sse2>([f32;8],S);
impl<S: Simd> f32x8<S> { pub const LEN: usize=8;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[f32; 8] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [f32; 8] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [f32] { unimplemented!() }
pub fn as_slice(&self) -> &[f32] { unimplemented!() }
pub fn block_splat(block: f32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x8<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x8<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> f32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[f32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [f32; 8]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[f32; 8]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> f32 { unimplemented!() }
pub fn reduce_max_precise(self) -> f32 { unimplemented!() }
pub fn reduce_min(self) -> f32 { unimplemented!() }
pub fn reduce_min_precise(self) -> f32 { unimplemented!() }
pub fn reduce_product(self) -> f32 { unimplemented!() }
pub fn reduce_sum(self) -> f32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: f32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: f32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: f32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [f32; 8]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [f32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [f32; 8] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn approximate_recip(self) -> Self { unimplemented!() }
pub fn ceil(self) -> Self { unimplemented!() }
pub fn copysign(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn floor(self) -> Self { unimplemented!() }
pub fn fract(self) -> Self { unimplemented!() }
pub fn from_bits(bits: u32x8<S>) -> Self { unimplemented!() }
pub fn is_finite(self) -> mask32x8<S> { unimplemented!() }
pub fn is_infinite(self) -> mask32x8<S> { unimplemented!() }
pub fn is_nan(self) -> mask32x8<S> { unimplemented!() }
pub fn is_normal(self) -> mask32x8<S> { unimplemented!() }
pub fn is_sign_negative(self) -> mask32x8<S> { unimplemented!() }
pub fn is_sign_positive(self) -> mask32x8<S> { unimplemented!() }
pub fn is_subnormal(self) -> mask32x8<S> { unimplemented!() }
pub fn mul_add(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_add_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn recip(self) -> Self { unimplemented!() }
pub fn round(self) -> Self { unimplemented!() }
pub fn round_ties_even(self) -> Self { unimplemented!() }
pub fn sqrt(self) -> Self { unimplemented!() }
pub fn to_bits(self) -> u32x8<S> { unimplemented!() }
pub fn to_degrees(self) -> Self { unimplemented!() }
pub fn to_int<T>(self) -> T { unimplemented!() }
pub fn to_int_precise<T>(self) -> T { unimplemented!() }
pub fn to_radians(self) -> Self { unimplemented!() }
pub fn trunc(self) -> Self { unimplemented!() }
pub fn float_from<T>(x: T) -> Self { unimplemented!() }
pub fn widen(self) -> (f64x4<S>, f64x4<S>) { unimplemented!() }
pub fn split(self) -> (f32x4<S>, f32x4<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> f32x16<S> { unimplemented!() }
}
impl<S: Simd> From<f32x8<S>> for [f32; 8] {  fn from(value: f32x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for f32x8<S> { type Target=[f32; 8]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for f32x8<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for f32x8<S> { type Output=f32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for f32x8<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for f32x8<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for f32x8<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for f32x8<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f32> for f32x8<S> { type Output=Self; fn add(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<f32> for f32x8<S> {  fn add_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f32x8<S>> for f32 { type Output=f32x8<S>; fn add(self, rhs: f32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for f32x8<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for f32x8<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f32> for f32x8<S> { type Output=Self; fn sub(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<f32> for f32x8<S> {  fn sub_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f32x8<S>> for f32 { type Output=f32x8<S>; fn sub(self, rhs: f32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for f32x8<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for f32x8<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f32> for f32x8<S> { type Output=Self; fn mul(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<f32> for f32x8<S> {  fn mul_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f32x8<S>> for f32 { type Output=f32x8<S>; fn mul(self, rhs: f32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Div for f32x8<S> { type Output=Self; fn div(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign for f32x8<S> {  fn div_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f32> for f32x8<S> { type Output=Self; fn div(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign<f32> for f32x8<S> {  fn div_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f32x8<S>> for f32 { type Output=f32x8<S>; fn div(self, rhs: f32x8<S>) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct i8x32<S = Sse2>([i8;32],S);
impl<S: Simd> i8x32<S> { pub const LEN: usize=32;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i8; 32] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i8; 32] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i8] { unimplemented!() }
pub fn as_slice(&self) -> &[i8] { unimplemented!() }
pub fn block_splat(block: i8x16<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask8x32<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask8x32<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask8x32<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask8x32<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i8) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i8]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i8; 32]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i8; 32]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i8 { unimplemented!() }
pub fn reduce_max_precise(self) -> i8 { unimplemented!() }
pub fn reduce_min(self) -> i8 { unimplemented!() }
pub fn reduce_min_precise(self) -> i8 { unimplemented!() }
pub fn reduce_product(self) -> i8 { unimplemented!() }
pub fn reduce_sum(self) -> i8 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i8) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i8) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i8) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i8; 32]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i8]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i8; 32] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i8x32<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u8x32<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u8x32<S> { unimplemented!() }
pub fn widen(self) -> (i16x16<S>, i16x16<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i16x16<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i16x16<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i16x16<S>, i16x16<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i16x16<S>, i16x16<S>) { unimplemented!() }
pub fn split(self) -> (i8x16<S>, i8x16<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> i8x64<S> { unimplemented!() }
}
impl<S: Simd> From<i8x32<S>> for [i8; 32] {  fn from(value: i8x32<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i8x32<S> { type Target=[i8; 32]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i8x32<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i8x32<S> { type Output=i8; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i8x32<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i8x32<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i8x32<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i8x32<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i8> for i8x32<S> { type Output=Self; fn add(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i8> for i8x32<S> {  fn add_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i8x32<S>> for i8 { type Output=i8x32<S>; fn add(self, rhs: i8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i8x32<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i8x32<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i8> for i8x32<S> { type Output=Self; fn sub(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i8> for i8x32<S> {  fn sub_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i8x32<S>> for i8 { type Output=i8x32<S>; fn sub(self, rhs: i8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i8x32<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i8x32<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i8> for i8x32<S> { type Output=Self; fn mul(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i8> for i8x32<S> {  fn mul_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i8x32<S>> for i8 { type Output=i8x32<S>; fn mul(self, rhs: i8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i8x32<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i8x32<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i8> for i8x32<S> { type Output=Self; fn bitand(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i8> for i8x32<S> {  fn bitand_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i8x32<S>> for i8 { type Output=i8x32<S>; fn bitand(self, rhs: i8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i8x32<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i8x32<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i8> for i8x32<S> { type Output=Self; fn bitor(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i8> for i8x32<S> {  fn bitor_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i8x32<S>> for i8 { type Output=i8x32<S>; fn bitor(self, rhs: i8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i8x32<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i8x32<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i8> for i8x32<S> { type Output=Self; fn bitxor(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i8> for i8x32<S> {  fn bitxor_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i8x32<S>> for i8 { type Output=i8x32<S>; fn bitxor(self, rhs: i8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i8x32<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i8x32<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i8x32<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i8x32<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i8x32<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i8x32<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i8x32<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i8x32<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i8x32<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct u8x32<S = Sse2>([u8;32],S);
impl<S: Simd> u8x32<S> { pub const LEN: usize=32;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u8; 32] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u8; 32] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u8] { unimplemented!() }
pub fn as_slice(&self) -> &[u8] { unimplemented!() }
pub fn block_splat(block: u8x16<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask8x32<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask8x32<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask8x32<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask8x32<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u8) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u8]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u8; 32]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u8; 32]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u8 { unimplemented!() }
pub fn reduce_max_precise(self) -> u8 { unimplemented!() }
pub fn reduce_min(self) -> u8 { unimplemented!() }
pub fn reduce_min_precise(self) -> u8 { unimplemented!() }
pub fn reduce_product(self) -> u8 { unimplemented!() }
pub fn reduce_sum(self) -> u8 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u8) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u8) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask8x32<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u8) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u8; 32]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u8]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u8; 32] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i8x32<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u8x32<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u8x32<S> { unimplemented!() }
pub fn widen(self) -> (u16x16<S>, u16x16<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u16x16<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u16x16<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u16x16<S>, u16x16<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u16x16<S>, u16x16<S>) { unimplemented!() }
pub fn split(self) -> (u8x16<S>, u8x16<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> u8x64<S> { unimplemented!() }
}
impl<S: Simd> From<u8x32<S>> for [u8; 32] {  fn from(value: u8x32<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u8x32<S> { type Target=[u8; 32]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u8x32<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u8x32<S> { type Output=u8; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u8x32<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u8x32<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u8x32<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u8> for u8x32<S> { type Output=Self; fn add(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u8> for u8x32<S> {  fn add_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u8x32<S>> for u8 { type Output=u8x32<S>; fn add(self, rhs: u8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u8x32<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u8x32<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u8> for u8x32<S> { type Output=Self; fn sub(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u8> for u8x32<S> {  fn sub_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u8x32<S>> for u8 { type Output=u8x32<S>; fn sub(self, rhs: u8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u8x32<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u8x32<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u8> for u8x32<S> { type Output=Self; fn mul(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u8> for u8x32<S> {  fn mul_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u8x32<S>> for u8 { type Output=u8x32<S>; fn mul(self, rhs: u8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u8x32<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u8x32<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u8> for u8x32<S> { type Output=Self; fn bitand(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u8> for u8x32<S> {  fn bitand_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u8x32<S>> for u8 { type Output=u8x32<S>; fn bitand(self, rhs: u8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u8x32<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u8x32<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u8> for u8x32<S> { type Output=Self; fn bitor(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u8> for u8x32<S> {  fn bitor_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u8x32<S>> for u8 { type Output=u8x32<S>; fn bitor(self, rhs: u8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u8x32<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u8x32<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u8> for u8x32<S> { type Output=Self; fn bitxor(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u8> for u8x32<S> {  fn bitxor_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u8x32<S>> for u8 { type Output=u8x32<S>; fn bitxor(self, rhs: u8x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u8x32<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u8x32<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u8x32<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u8x32<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u8x32<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u8x32<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u8x32<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u8x32<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u8x32<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct mask8x32<S = Sse2>([bool;32],S);
impl<S: Simd> mask8x32<S> { pub const LEN: usize=32;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i8]) -> Self { unimplemented!() }
pub fn from_vector(vector: i8x32<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i8]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i8x32<S> { unimplemented!() }
pub fn widen(self) -> (mask16x16<S>, mask16x16<S>) { unimplemented!() }
}
impl<S: Simd> From<mask8x32<S>> for [i8; 32] {  fn from(value: mask8x32<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask16x32<S>> for mask8x32<S> {  fn from(value: mask16x32<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask8x32<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask8x32<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask8x32<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask8x32<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask8x32<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask8x32<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask8x32<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct i16x16<S = Sse2>([i16;16],S);
impl<S: Simd> i16x16<S> { pub const LEN: usize=16;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i16; 16] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i16; 16] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i16] { unimplemented!() }
pub fn as_slice(&self) -> &[i16] { unimplemented!() }
pub fn block_splat(block: i16x8<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask16x16<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask16x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask16x16<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask16x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i16) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i16]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i16; 16]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i16; 16]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i16 { unimplemented!() }
pub fn reduce_max_precise(self) -> i16 { unimplemented!() }
pub fn reduce_min(self) -> i16 { unimplemented!() }
pub fn reduce_min_precise(self) -> i16 { unimplemented!() }
pub fn reduce_product(self) -> i16 { unimplemented!() }
pub fn reduce_sum(self) -> i16 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i16) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i16) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i16) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i16; 16]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i16]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i16; 16] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i16x16<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u16x16<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u16x16<S> { unimplemented!() }
pub fn widen(self) -> (i32x8<S>, i32x8<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i32x8<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i32x8<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i32x8<S>, i32x8<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i32x8<S>, i32x8<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> i8x32<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i8x32<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i8x32<S> { unimplemented!() }
pub fn split(self) -> (i16x8<S>, i16x8<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> i16x32<S> { unimplemented!() }
}
impl<S: Simd> From<i16x16<S>> for [i16; 16] {  fn from(value: i16x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i16x16<S> { type Target=[i16; 16]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i16x16<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i16x16<S> { type Output=i16; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i16x16<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i16x16<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i16x16<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i16x16<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i16> for i16x16<S> { type Output=Self; fn add(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i16> for i16x16<S> {  fn add_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i16x16<S>> for i16 { type Output=i16x16<S>; fn add(self, rhs: i16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i16x16<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i16x16<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i16> for i16x16<S> { type Output=Self; fn sub(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i16> for i16x16<S> {  fn sub_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i16x16<S>> for i16 { type Output=i16x16<S>; fn sub(self, rhs: i16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i16x16<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i16x16<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i16> for i16x16<S> { type Output=Self; fn mul(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i16> for i16x16<S> {  fn mul_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i16x16<S>> for i16 { type Output=i16x16<S>; fn mul(self, rhs: i16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i16x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i16x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i16> for i16x16<S> { type Output=Self; fn bitand(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i16> for i16x16<S> {  fn bitand_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i16x16<S>> for i16 { type Output=i16x16<S>; fn bitand(self, rhs: i16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i16x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i16x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i16> for i16x16<S> { type Output=Self; fn bitor(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i16> for i16x16<S> {  fn bitor_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i16x16<S>> for i16 { type Output=i16x16<S>; fn bitor(self, rhs: i16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i16x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i16x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i16> for i16x16<S> { type Output=Self; fn bitxor(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i16> for i16x16<S> {  fn bitxor_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i16x16<S>> for i16 { type Output=i16x16<S>; fn bitxor(self, rhs: i16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i16x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i16x16<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i16x16<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i16x16<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i16x16<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i16x16<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i16x16<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i16x16<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i16x16<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct u16x16<S = Sse2>([u16;16],S);
impl<S: Simd> u16x16<S> { pub const LEN: usize=16;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u16; 16] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u16; 16] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u16] { unimplemented!() }
pub fn as_slice(&self) -> &[u16] { unimplemented!() }
pub fn block_splat(block: u16x8<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask16x16<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask16x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask16x16<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask16x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u16) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u16]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u16; 16]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u16; 16]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u16 { unimplemented!() }
pub fn reduce_max_precise(self) -> u16 { unimplemented!() }
pub fn reduce_min(self) -> u16 { unimplemented!() }
pub fn reduce_min_precise(self) -> u16 { unimplemented!() }
pub fn reduce_product(self) -> u16 { unimplemented!() }
pub fn reduce_sum(self) -> u16 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u16) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u16) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask16x16<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u16) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u16; 16]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u16]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u16; 16] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i16x16<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u16x16<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u16x16<S> { unimplemented!() }
pub fn widen(self) -> (u32x8<S>, u32x8<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u32x8<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u32x8<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u32x8<S>, u32x8<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u32x8<S>, u32x8<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> u8x32<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u8x32<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u8x32<S> { unimplemented!() }
pub fn split(self) -> (u16x8<S>, u16x8<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> u16x32<S> { unimplemented!() }
}
impl<S: Simd> From<u16x16<S>> for [u16; 16] {  fn from(value: u16x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u16x16<S> { type Target=[u16; 16]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u16x16<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u16x16<S> { type Output=u16; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u16x16<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u16x16<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u16x16<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u16> for u16x16<S> { type Output=Self; fn add(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u16> for u16x16<S> {  fn add_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u16x16<S>> for u16 { type Output=u16x16<S>; fn add(self, rhs: u16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u16x16<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u16x16<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u16> for u16x16<S> { type Output=Self; fn sub(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u16> for u16x16<S> {  fn sub_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u16x16<S>> for u16 { type Output=u16x16<S>; fn sub(self, rhs: u16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u16x16<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u16x16<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u16> for u16x16<S> { type Output=Self; fn mul(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u16> for u16x16<S> {  fn mul_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u16x16<S>> for u16 { type Output=u16x16<S>; fn mul(self, rhs: u16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u16x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u16x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u16> for u16x16<S> { type Output=Self; fn bitand(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u16> for u16x16<S> {  fn bitand_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u16x16<S>> for u16 { type Output=u16x16<S>; fn bitand(self, rhs: u16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u16x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u16x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u16> for u16x16<S> { type Output=Self; fn bitor(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u16> for u16x16<S> {  fn bitor_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u16x16<S>> for u16 { type Output=u16x16<S>; fn bitor(self, rhs: u16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u16x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u16x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u16> for u16x16<S> { type Output=Self; fn bitxor(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u16> for u16x16<S> {  fn bitxor_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u16x16<S>> for u16 { type Output=u16x16<S>; fn bitxor(self, rhs: u16x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u16x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u16x16<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u16x16<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u16x16<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u16x16<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u16x16<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u16x16<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u16x16<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u16x16<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct mask16x16<S = Sse2>([bool;16],S);
impl<S: Simd> mask16x16<S> { pub const LEN: usize=16;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i16]) -> Self { unimplemented!() }
pub fn from_vector(vector: i16x16<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i16]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i16x16<S> { unimplemented!() }
pub fn widen(self) -> (mask32x8<S>, mask32x8<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> mask8x32<S> { unimplemented!() }
}
impl<S: Simd> From<mask16x16<S>> for [i16; 16] {  fn from(value: mask16x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask8x16<S>> for mask16x16<S> {  fn from(value: mask8x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask32x16<S>> for mask16x16<S> {  fn from(value: mask32x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask16x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask16x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask16x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask16x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask16x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask16x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask16x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct i32x8<S = Sse2>([i32;8],S);
impl<S: Simd> i32x8<S> { pub const LEN: usize=8;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i32; 8] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i32; 8] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i32] { unimplemented!() }
pub fn as_slice(&self) -> &[i32] { unimplemented!() }
pub fn block_splat(block: i32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x8<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x8<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i32; 8]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i32; 8]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i32 { unimplemented!() }
pub fn reduce_max_precise(self) -> i32 { unimplemented!() }
pub fn reduce_min(self) -> i32 { unimplemented!() }
pub fn reduce_min_precise(self) -> i32 { unimplemented!() }
pub fn reduce_product(self) -> i32 { unimplemented!() }
pub fn reduce_sum(self) -> i32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i32; 8]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i32; 8] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i32x8<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u32x8<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u32x8<S> { unimplemented!() }
pub fn truncate_from(x: f32x8<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f32x8<S>) -> Self { unimplemented!() }
pub fn widen(self) -> (i64x4<S>, i64x4<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i64x4<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i64x4<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i64x4<S>, i64x4<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i64x4<S>, i64x4<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> i16x16<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i16x16<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i16x16<S> { unimplemented!() }
pub fn split(self) -> (i32x4<S>, i32x4<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> i32x16<S> { unimplemented!() }
}
impl<S: Simd> From<i32x8<S>> for [i32; 8] {  fn from(value: i32x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i32x8<S> { type Target=[i32; 8]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i32x8<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i32x8<S> { type Output=i32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i32x8<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i32x8<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i32x8<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i32x8<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i32> for i32x8<S> { type Output=Self; fn add(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i32> for i32x8<S> {  fn add_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i32x8<S>> for i32 { type Output=i32x8<S>; fn add(self, rhs: i32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i32x8<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i32x8<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i32> for i32x8<S> { type Output=Self; fn sub(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i32> for i32x8<S> {  fn sub_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i32x8<S>> for i32 { type Output=i32x8<S>; fn sub(self, rhs: i32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i32x8<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i32x8<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i32> for i32x8<S> { type Output=Self; fn mul(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i32> for i32x8<S> {  fn mul_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i32x8<S>> for i32 { type Output=i32x8<S>; fn mul(self, rhs: i32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i32x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i32x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i32> for i32x8<S> { type Output=Self; fn bitand(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i32> for i32x8<S> {  fn bitand_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i32x8<S>> for i32 { type Output=i32x8<S>; fn bitand(self, rhs: i32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i32x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i32x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i32> for i32x8<S> { type Output=Self; fn bitor(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i32> for i32x8<S> {  fn bitor_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i32x8<S>> for i32 { type Output=i32x8<S>; fn bitor(self, rhs: i32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i32x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i32x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i32> for i32x8<S> { type Output=Self; fn bitxor(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i32> for i32x8<S> {  fn bitxor_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i32x8<S>> for i32 { type Output=i32x8<S>; fn bitxor(self, rhs: i32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i32x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i32x8<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i32x8<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i32x8<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i32x8<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i32x8<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i32x8<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i32x8<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i32x8<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct u32x8<S = Sse2>([u32;8],S);
impl<S: Simd> u32x8<S> { pub const LEN: usize=8;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u32; 8] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u32; 8] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u32] { unimplemented!() }
pub fn as_slice(&self) -> &[u32] { unimplemented!() }
pub fn block_splat(block: u32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x8<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x8<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u32; 8]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u32; 8]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u32 { unimplemented!() }
pub fn reduce_max_precise(self) -> u32 { unimplemented!() }
pub fn reduce_min(self) -> u32 { unimplemented!() }
pub fn reduce_min_precise(self) -> u32 { unimplemented!() }
pub fn reduce_product(self) -> u32 { unimplemented!() }
pub fn reduce_sum(self) -> u32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x8<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u32; 8]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u32; 8] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i32x8<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u32x8<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u32x8<S> { unimplemented!() }
pub fn truncate_from(x: f32x8<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f32x8<S>) -> Self { unimplemented!() }
pub fn widen(self) -> (u64x4<S>, u64x4<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u64x4<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u64x4<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u64x4<S>, u64x4<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u64x4<S>, u64x4<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> u16x16<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u16x16<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u16x16<S> { unimplemented!() }
pub fn split(self) -> (u32x4<S>, u32x4<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> u32x16<S> { unimplemented!() }
}
impl<S: Simd> From<u32x8<S>> for [u32; 8] {  fn from(value: u32x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u32x8<S> { type Target=[u32; 8]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u32x8<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u32x8<S> { type Output=u32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u32x8<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u32x8<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u32x8<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u32> for u32x8<S> { type Output=Self; fn add(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u32> for u32x8<S> {  fn add_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u32x8<S>> for u32 { type Output=u32x8<S>; fn add(self, rhs: u32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u32x8<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u32x8<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u32> for u32x8<S> { type Output=Self; fn sub(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u32> for u32x8<S> {  fn sub_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u32x8<S>> for u32 { type Output=u32x8<S>; fn sub(self, rhs: u32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u32x8<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u32x8<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u32> for u32x8<S> { type Output=Self; fn mul(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u32> for u32x8<S> {  fn mul_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u32x8<S>> for u32 { type Output=u32x8<S>; fn mul(self, rhs: u32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u32x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u32x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u32> for u32x8<S> { type Output=Self; fn bitand(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u32> for u32x8<S> {  fn bitand_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u32x8<S>> for u32 { type Output=u32x8<S>; fn bitand(self, rhs: u32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u32x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u32x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u32> for u32x8<S> { type Output=Self; fn bitor(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u32> for u32x8<S> {  fn bitor_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u32x8<S>> for u32 { type Output=u32x8<S>; fn bitor(self, rhs: u32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u32x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u32x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u32> for u32x8<S> { type Output=Self; fn bitxor(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u32> for u32x8<S> {  fn bitxor_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u32x8<S>> for u32 { type Output=u32x8<S>; fn bitxor(self, rhs: u32x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u32x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u32x8<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u32x8<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u32x8<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u32x8<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u32x8<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u32x8<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u32x8<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u32x8<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct mask32x8<S = Sse2>([bool;8],S);
impl<S: Simd> mask32x8<S> { pub const LEN: usize=8;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i32]) -> Self { unimplemented!() }
pub fn from_vector(vector: i32x8<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i32]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i32x8<S> { unimplemented!() }
pub fn widen(self) -> (mask64x4<S>, mask64x4<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> mask16x16<S> { unimplemented!() }
}
impl<S: Simd> From<mask32x8<S>> for [i32; 8] {  fn from(value: mask32x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask16x8<S>> for mask32x8<S> {  fn from(value: mask16x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask64x8<S>> for mask32x8<S> {  fn from(value: mask64x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask32x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask32x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask32x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask32x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask32x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask32x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask32x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct f64x4<S = Sse2>([f64;4],S);
impl<S: Simd> f64x4<S> { pub const LEN: usize=4;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[f64; 4] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [f64; 4] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [f64] { unimplemented!() }
pub fn as_slice(&self) -> &[f64] { unimplemented!() }
pub fn block_splat(block: f64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x4<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x4<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> f64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[f64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [f64; 4]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[f64; 4]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> f64 { unimplemented!() }
pub fn reduce_max_precise(self) -> f64 { unimplemented!() }
pub fn reduce_min(self) -> f64 { unimplemented!() }
pub fn reduce_min_precise(self) -> f64 { unimplemented!() }
pub fn reduce_product(self) -> f64 { unimplemented!() }
pub fn reduce_sum(self) -> f64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: f64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: f64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: f64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [f64; 4]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [f64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [f64; 4] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn approximate_recip(self) -> Self { unimplemented!() }
pub fn ceil(self) -> Self { unimplemented!() }
pub fn copysign(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn floor(self) -> Self { unimplemented!() }
pub fn fract(self) -> Self { unimplemented!() }
pub fn from_bits(bits: u64x4<S>) -> Self { unimplemented!() }
pub fn is_finite(self) -> mask64x4<S> { unimplemented!() }
pub fn is_infinite(self) -> mask64x4<S> { unimplemented!() }
pub fn is_nan(self) -> mask64x4<S> { unimplemented!() }
pub fn is_normal(self) -> mask64x4<S> { unimplemented!() }
pub fn is_sign_negative(self) -> mask64x4<S> { unimplemented!() }
pub fn is_sign_positive(self) -> mask64x4<S> { unimplemented!() }
pub fn is_subnormal(self) -> mask64x4<S> { unimplemented!() }
pub fn mul_add(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_add_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn recip(self) -> Self { unimplemented!() }
pub fn round(self) -> Self { unimplemented!() }
pub fn round_ties_even(self) -> Self { unimplemented!() }
pub fn sqrt(self) -> Self { unimplemented!() }
pub fn to_bits(self) -> u64x4<S> { unimplemented!() }
pub fn to_degrees(self) -> Self { unimplemented!() }
pub fn to_int<T>(self) -> T { unimplemented!() }
pub fn to_int_precise<T>(self) -> T { unimplemented!() }
pub fn to_radians(self) -> Self { unimplemented!() }
pub fn trunc(self) -> Self { unimplemented!() }
pub fn float_from<T>(x: T) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> f32x8<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> f32x8<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> f32x8<S> { unimplemented!() }
pub fn split(self) -> (f64x2<S>, f64x2<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> f64x8<S> { unimplemented!() }
}
impl<S: Simd> From<f64x4<S>> for [f64; 4] {  fn from(value: f64x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for f64x4<S> { type Target=[f64; 4]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for f64x4<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for f64x4<S> { type Output=f64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for f64x4<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for f64x4<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for f64x4<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for f64x4<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f64> for f64x4<S> { type Output=Self; fn add(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<f64> for f64x4<S> {  fn add_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f64x4<S>> for f64 { type Output=f64x4<S>; fn add(self, rhs: f64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for f64x4<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for f64x4<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f64> for f64x4<S> { type Output=Self; fn sub(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<f64> for f64x4<S> {  fn sub_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f64x4<S>> for f64 { type Output=f64x4<S>; fn sub(self, rhs: f64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for f64x4<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for f64x4<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f64> for f64x4<S> { type Output=Self; fn mul(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<f64> for f64x4<S> {  fn mul_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f64x4<S>> for f64 { type Output=f64x4<S>; fn mul(self, rhs: f64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Div for f64x4<S> { type Output=Self; fn div(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign for f64x4<S> {  fn div_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f64> for f64x4<S> { type Output=Self; fn div(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign<f64> for f64x4<S> {  fn div_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f64x4<S>> for f64 { type Output=f64x4<S>; fn div(self, rhs: f64x4<S>) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct i64x4<S = Sse2>([i64;4],S);
impl<S: Simd> i64x4<S> { pub const LEN: usize=4;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i64; 4] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i64; 4] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i64] { unimplemented!() }
pub fn as_slice(&self) -> &[i64] { unimplemented!() }
pub fn block_splat(block: i64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x4<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x4<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i64; 4]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i64; 4]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i64 { unimplemented!() }
pub fn reduce_max_precise(self) -> i64 { unimplemented!() }
pub fn reduce_min(self) -> i64 { unimplemented!() }
pub fn reduce_min_precise(self) -> i64 { unimplemented!() }
pub fn reduce_product(self) -> i64 { unimplemented!() }
pub fn reduce_sum(self) -> i64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i64; 4]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i64; 4] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i64x4<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u64x4<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u64x4<S> { unimplemented!() }
pub fn truncate_from(x: f64x4<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f64x4<S>) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> i32x8<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i32x8<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i32x8<S> { unimplemented!() }
pub fn split(self) -> (i64x2<S>, i64x2<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> i64x8<S> { unimplemented!() }
}
impl<S: Simd> From<i64x4<S>> for [i64; 4] {  fn from(value: i64x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i64x4<S> { type Target=[i64; 4]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i64x4<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i64x4<S> { type Output=i64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i64x4<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i64x4<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i64x4<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i64x4<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i64> for i64x4<S> { type Output=Self; fn add(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i64> for i64x4<S> {  fn add_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i64x4<S>> for i64 { type Output=i64x4<S>; fn add(self, rhs: i64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i64x4<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i64x4<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i64> for i64x4<S> { type Output=Self; fn sub(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i64> for i64x4<S> {  fn sub_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i64x4<S>> for i64 { type Output=i64x4<S>; fn sub(self, rhs: i64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i64x4<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i64x4<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i64> for i64x4<S> { type Output=Self; fn mul(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i64> for i64x4<S> {  fn mul_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i64x4<S>> for i64 { type Output=i64x4<S>; fn mul(self, rhs: i64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i64x4<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i64x4<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i64> for i64x4<S> { type Output=Self; fn bitand(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i64> for i64x4<S> {  fn bitand_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i64x4<S>> for i64 { type Output=i64x4<S>; fn bitand(self, rhs: i64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i64x4<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i64x4<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i64> for i64x4<S> { type Output=Self; fn bitor(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i64> for i64x4<S> {  fn bitor_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i64x4<S>> for i64 { type Output=i64x4<S>; fn bitor(self, rhs: i64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i64x4<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i64x4<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i64> for i64x4<S> { type Output=Self; fn bitxor(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i64> for i64x4<S> {  fn bitxor_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i64x4<S>> for i64 { type Output=i64x4<S>; fn bitxor(self, rhs: i64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i64x4<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i64x4<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i64x4<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i64x4<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i64x4<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i64x4<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i64x4<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i64x4<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i64x4<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct u64x4<S = Sse2>([u64;4],S);
impl<S: Simd> u64x4<S> { pub const LEN: usize=4;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x32<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x32<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u64; 4] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u64; 4] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u64] { unimplemented!() }
pub fn as_slice(&self) -> &[u64] { unimplemented!() }
pub fn block_splat(block: u64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x4<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x4<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x4<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u64; 4]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u64; 4]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u64 { unimplemented!() }
pub fn reduce_max_precise(self) -> u64 { unimplemented!() }
pub fn reduce_min(self) -> u64 { unimplemented!() }
pub fn reduce_min_precise(self) -> u64 { unimplemented!() }
pub fn reduce_product(self) -> u64 { unimplemented!() }
pub fn reduce_sum(self) -> u64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x4<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u64; 4]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u64; 4] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i64x4<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u64x4<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u64x4<S> { unimplemented!() }
pub fn truncate_from(x: f64x4<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f64x4<S>) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> u32x8<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u32x8<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u32x8<S> { unimplemented!() }
pub fn split(self) -> (u64x2<S>, u64x2<S>) { unimplemented!() }
pub fn combine(self, rhs: impl Sized) -> u64x8<S> { unimplemented!() }
}
impl<S: Simd> From<u64x4<S>> for [u64; 4] {  fn from(value: u64x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u64x4<S> { type Target=[u64; 4]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u64x4<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u64x4<S> { type Output=u64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u64x4<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u64x4<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u64x4<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u64> for u64x4<S> { type Output=Self; fn add(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u64> for u64x4<S> {  fn add_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u64x4<S>> for u64 { type Output=u64x4<S>; fn add(self, rhs: u64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u64x4<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u64x4<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u64> for u64x4<S> { type Output=Self; fn sub(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u64> for u64x4<S> {  fn sub_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u64x4<S>> for u64 { type Output=u64x4<S>; fn sub(self, rhs: u64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u64x4<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u64x4<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u64> for u64x4<S> { type Output=Self; fn mul(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u64> for u64x4<S> {  fn mul_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u64x4<S>> for u64 { type Output=u64x4<S>; fn mul(self, rhs: u64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u64x4<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u64x4<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u64> for u64x4<S> { type Output=Self; fn bitand(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u64> for u64x4<S> {  fn bitand_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u64x4<S>> for u64 { type Output=u64x4<S>; fn bitand(self, rhs: u64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u64x4<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u64x4<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u64> for u64x4<S> { type Output=Self; fn bitor(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u64> for u64x4<S> {  fn bitor_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u64x4<S>> for u64 { type Output=u64x4<S>; fn bitor(self, rhs: u64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u64x4<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u64x4<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u64> for u64x4<S> { type Output=Self; fn bitxor(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u64> for u64x4<S> {  fn bitxor_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u64x4<S>> for u64 { type Output=u64x4<S>; fn bitxor(self, rhs: u64x4<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u64x4<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u64x4<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u64x4<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u64x4<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u64x4<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u64x4<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u64x4<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u64x4<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u64x4<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct mask64x4<S = Sse2>([bool;4],S);
impl<S: Simd> mask64x4<S> { pub const LEN: usize=4;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i64]) -> Self { unimplemented!() }
pub fn from_vector(vector: i64x4<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i64]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i64x4<S> { unimplemented!() }
pub fn narrow(self, high: Self) -> mask32x8<S> { unimplemented!() }
}
impl<S: Simd> From<mask64x4<S>> for [i64; 4] {  fn from(value: mask64x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask32x4<S>> for mask64x4<S> {  fn from(value: mask32x4<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask64x4<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask64x4<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask64x4<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask64x4<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask64x4<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask64x4<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask64x4<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct f32x16<S = Sse2>([f32;16],S);
impl<S: Simd> f32x16<S> { pub const LEN: usize=16;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[f32; 16] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [f32; 16] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [f32] { unimplemented!() }
pub fn as_slice(&self) -> &[f32] { unimplemented!() }
pub fn block_splat(block: f32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x16<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x16<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> f32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[f32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [f32; 16]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[f32; 16]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> f32 { unimplemented!() }
pub fn reduce_max_precise(self) -> f32 { unimplemented!() }
pub fn reduce_min(self) -> f32 { unimplemented!() }
pub fn reduce_min_precise(self) -> f32 { unimplemented!() }
pub fn reduce_product(self) -> f32 { unimplemented!() }
pub fn reduce_sum(self) -> f32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: f32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: f32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: f32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [f32; 16]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [f32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [f32; 16] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn approximate_recip(self) -> Self { unimplemented!() }
pub fn ceil(self) -> Self { unimplemented!() }
pub fn copysign(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn floor(self) -> Self { unimplemented!() }
pub fn fract(self) -> Self { unimplemented!() }
pub fn from_bits(bits: u32x16<S>) -> Self { unimplemented!() }
pub fn is_finite(self) -> mask32x16<S> { unimplemented!() }
pub fn is_infinite(self) -> mask32x16<S> { unimplemented!() }
pub fn is_nan(self) -> mask32x16<S> { unimplemented!() }
pub fn is_normal(self) -> mask32x16<S> { unimplemented!() }
pub fn is_sign_negative(self) -> mask32x16<S> { unimplemented!() }
pub fn is_sign_positive(self) -> mask32x16<S> { unimplemented!() }
pub fn is_subnormal(self) -> mask32x16<S> { unimplemented!() }
pub fn mul_add(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_add_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn recip(self) -> Self { unimplemented!() }
pub fn round(self) -> Self { unimplemented!() }
pub fn round_ties_even(self) -> Self { unimplemented!() }
pub fn sqrt(self) -> Self { unimplemented!() }
pub fn to_bits(self) -> u32x16<S> { unimplemented!() }
pub fn to_degrees(self) -> Self { unimplemented!() }
pub fn to_int<T>(self) -> T { unimplemented!() }
pub fn to_int_precise<T>(self) -> T { unimplemented!() }
pub fn to_radians(self) -> Self { unimplemented!() }
pub fn trunc(self) -> Self { unimplemented!() }
pub fn float_from<T>(x: T) -> Self { unimplemented!() }
pub fn widen(self) -> (f64x8<S>, f64x8<S>) { unimplemented!() }
pub fn split(self) -> (f32x8<S>, f32x8<S>) { unimplemented!() }
}
impl<S: Simd> From<f32x16<S>> for [f32; 16] {  fn from(value: f32x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for f32x16<S> { type Target=[f32; 16]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for f32x16<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for f32x16<S> { type Output=f32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for f32x16<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for f32x16<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for f32x16<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for f32x16<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f32> for f32x16<S> { type Output=Self; fn add(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<f32> for f32x16<S> {  fn add_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f32x16<S>> for f32 { type Output=f32x16<S>; fn add(self, rhs: f32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for f32x16<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for f32x16<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f32> for f32x16<S> { type Output=Self; fn sub(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<f32> for f32x16<S> {  fn sub_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f32x16<S>> for f32 { type Output=f32x16<S>; fn sub(self, rhs: f32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for f32x16<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for f32x16<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f32> for f32x16<S> { type Output=Self; fn mul(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<f32> for f32x16<S> {  fn mul_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f32x16<S>> for f32 { type Output=f32x16<S>; fn mul(self, rhs: f32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Div for f32x16<S> { type Output=Self; fn div(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign for f32x16<S> {  fn div_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f32> for f32x16<S> { type Output=Self; fn div(self, rhs: f32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign<f32> for f32x16<S> {  fn div_assign(&mut self, rhs: f32) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f32x16<S>> for f32 { type Output=f32x16<S>; fn div(self, rhs: f32x16<S>) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct i8x64<S = Sse2>([i8;64],S);
impl<S: Simd> i8x64<S> { pub const LEN: usize=64;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i8; 64] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i8; 64] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i8] { unimplemented!() }
pub fn as_slice(&self) -> &[i8] { unimplemented!() }
pub fn block_splat(block: i8x16<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask8x64<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask8x64<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask8x64<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask8x64<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i8) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i8]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i8; 64]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i8; 64]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i8 { unimplemented!() }
pub fn reduce_max_precise(self) -> i8 { unimplemented!() }
pub fn reduce_min(self) -> i8 { unimplemented!() }
pub fn reduce_min_precise(self) -> i8 { unimplemented!() }
pub fn reduce_product(self) -> i8 { unimplemented!() }
pub fn reduce_sum(self) -> i8 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i8) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i8) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i8) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i8; 64]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i8]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i8; 64] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i8x64<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u8x64<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u8x64<S> { unimplemented!() }
pub fn widen(self) -> (i16x32<S>, i16x32<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i16x32<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i16x32<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i16x32<S>, i16x32<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i16x32<S>, i16x32<S>) { unimplemented!() }
pub fn split(self) -> (i8x32<S>, i8x32<S>) { unimplemented!() }
}
impl<S: Simd> From<i8x64<S>> for [i8; 64] {  fn from(value: i8x64<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i8x64<S> { type Target=[i8; 64]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i8x64<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i8x64<S> { type Output=i8; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i8x64<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i8x64<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i8x64<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i8x64<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i8> for i8x64<S> { type Output=Self; fn add(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i8> for i8x64<S> {  fn add_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i8x64<S>> for i8 { type Output=i8x64<S>; fn add(self, rhs: i8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i8x64<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i8x64<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i8> for i8x64<S> { type Output=Self; fn sub(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i8> for i8x64<S> {  fn sub_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i8x64<S>> for i8 { type Output=i8x64<S>; fn sub(self, rhs: i8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i8x64<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i8x64<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i8> for i8x64<S> { type Output=Self; fn mul(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i8> for i8x64<S> {  fn mul_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i8x64<S>> for i8 { type Output=i8x64<S>; fn mul(self, rhs: i8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i8x64<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i8x64<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i8> for i8x64<S> { type Output=Self; fn bitand(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i8> for i8x64<S> {  fn bitand_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i8x64<S>> for i8 { type Output=i8x64<S>; fn bitand(self, rhs: i8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i8x64<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i8x64<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i8> for i8x64<S> { type Output=Self; fn bitor(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i8> for i8x64<S> {  fn bitor_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i8x64<S>> for i8 { type Output=i8x64<S>; fn bitor(self, rhs: i8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i8x64<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i8x64<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i8> for i8x64<S> { type Output=Self; fn bitxor(self, rhs: i8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i8> for i8x64<S> {  fn bitxor_assign(&mut self, rhs: i8) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i8x64<S>> for i8 { type Output=i8x64<S>; fn bitxor(self, rhs: i8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i8x64<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i8x64<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i8x64<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i8x64<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i8x64<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i8x64<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i8x64<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i8x64<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i8x64<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct u8x64<S = Sse2>([u8;64],S);
impl<S: Simd> u8x64<S> { pub const LEN: usize=64;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u8; 64] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u8; 64] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u8] { unimplemented!() }
pub fn as_slice(&self) -> &[u8] { unimplemented!() }
pub fn block_splat(block: u8x16<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask8x64<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask8x64<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask8x64<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask8x64<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u8) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u8]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u8; 64]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u8; 64]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u8 { unimplemented!() }
pub fn reduce_max_precise(self) -> u8 { unimplemented!() }
pub fn reduce_min(self) -> u8 { unimplemented!() }
pub fn reduce_min_precise(self) -> u8 { unimplemented!() }
pub fn reduce_product(self) -> u8 { unimplemented!() }
pub fn reduce_sum(self) -> u8 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u8) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u8) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask8x64<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u8) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u8; 64]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u8]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u8; 64] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i8x64<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u8x64<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u8x64<S> { unimplemented!() }
pub fn widen(self) -> (u16x32<S>, u16x32<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u16x32<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u16x32<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u16x32<S>, u16x32<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u16x32<S>, u16x32<S>) { unimplemented!() }
pub fn split(self) -> (u8x32<S>, u8x32<S>) { unimplemented!() }
}
impl<S: Simd> From<u8x64<S>> for [u8; 64] {  fn from(value: u8x64<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u8x64<S> { type Target=[u8; 64]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u8x64<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u8x64<S> { type Output=u8; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u8x64<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u8x64<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u8x64<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u8> for u8x64<S> { type Output=Self; fn add(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u8> for u8x64<S> {  fn add_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u8x64<S>> for u8 { type Output=u8x64<S>; fn add(self, rhs: u8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u8x64<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u8x64<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u8> for u8x64<S> { type Output=Self; fn sub(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u8> for u8x64<S> {  fn sub_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u8x64<S>> for u8 { type Output=u8x64<S>; fn sub(self, rhs: u8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u8x64<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u8x64<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u8> for u8x64<S> { type Output=Self; fn mul(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u8> for u8x64<S> {  fn mul_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u8x64<S>> for u8 { type Output=u8x64<S>; fn mul(self, rhs: u8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u8x64<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u8x64<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u8> for u8x64<S> { type Output=Self; fn bitand(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u8> for u8x64<S> {  fn bitand_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u8x64<S>> for u8 { type Output=u8x64<S>; fn bitand(self, rhs: u8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u8x64<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u8x64<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u8> for u8x64<S> { type Output=Self; fn bitor(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u8> for u8x64<S> {  fn bitor_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u8x64<S>> for u8 { type Output=u8x64<S>; fn bitor(self, rhs: u8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u8x64<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u8x64<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u8> for u8x64<S> { type Output=Self; fn bitxor(self, rhs: u8) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u8> for u8x64<S> {  fn bitxor_assign(&mut self, rhs: u8) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u8x64<S>> for u8 { type Output=u8x64<S>; fn bitxor(self, rhs: u8x64<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u8x64<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u8x64<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u8x64<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u8x64<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u8x64<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u8x64<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u8x64<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u8x64<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u8x64<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct mask8x64<S = Sse2>([bool;64],S);
impl<S: Simd> mask8x64<S> { pub const LEN: usize=64;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i8]) -> Self { unimplemented!() }
pub fn from_vector(vector: i8x64<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i8]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i8x64<S> { unimplemented!() }
pub fn widen(self) -> (mask16x32<S>, mask16x32<S>) { unimplemented!() }
}
impl<S: Simd> From<mask8x64<S>> for [i8; 64] {  fn from(value: mask8x64<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask8x64<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask8x64<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask8x64<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask8x64<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask8x64<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask8x64<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask8x64<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct i16x32<S = Sse2>([i16;32],S);
impl<S: Simd> i16x32<S> { pub const LEN: usize=32;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i16; 32] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i16; 32] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i16] { unimplemented!() }
pub fn as_slice(&self) -> &[i16] { unimplemented!() }
pub fn block_splat(block: i16x8<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask16x32<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask16x32<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask16x32<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask16x32<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i16) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i16]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i16; 32]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i16; 32]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i16 { unimplemented!() }
pub fn reduce_max_precise(self) -> i16 { unimplemented!() }
pub fn reduce_min(self) -> i16 { unimplemented!() }
pub fn reduce_min_precise(self) -> i16 { unimplemented!() }
pub fn reduce_product(self) -> i16 { unimplemented!() }
pub fn reduce_sum(self) -> i16 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i16) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i16) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i16) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i16; 32]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i16]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i16; 32] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i16x32<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u16x32<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u16x32<S> { unimplemented!() }
pub fn widen(self) -> (i32x16<S>, i32x16<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i32x16<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i32x16<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i32x16<S>, i32x16<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i32x16<S>, i32x16<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> i8x64<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i8x64<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i8x64<S> { unimplemented!() }
pub fn split(self) -> (i16x16<S>, i16x16<S>) { unimplemented!() }
}
impl<S: Simd> From<i16x32<S>> for [i16; 32] {  fn from(value: i16x32<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i16x32<S> { type Target=[i16; 32]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i16x32<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i16x32<S> { type Output=i16; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i16x32<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i16x32<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i16x32<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i16x32<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i16> for i16x32<S> { type Output=Self; fn add(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i16> for i16x32<S> {  fn add_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i16x32<S>> for i16 { type Output=i16x32<S>; fn add(self, rhs: i16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i16x32<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i16x32<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i16> for i16x32<S> { type Output=Self; fn sub(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i16> for i16x32<S> {  fn sub_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i16x32<S>> for i16 { type Output=i16x32<S>; fn sub(self, rhs: i16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i16x32<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i16x32<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i16> for i16x32<S> { type Output=Self; fn mul(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i16> for i16x32<S> {  fn mul_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i16x32<S>> for i16 { type Output=i16x32<S>; fn mul(self, rhs: i16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i16x32<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i16x32<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i16> for i16x32<S> { type Output=Self; fn bitand(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i16> for i16x32<S> {  fn bitand_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i16x32<S>> for i16 { type Output=i16x32<S>; fn bitand(self, rhs: i16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i16x32<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i16x32<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i16> for i16x32<S> { type Output=Self; fn bitor(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i16> for i16x32<S> {  fn bitor_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i16x32<S>> for i16 { type Output=i16x32<S>; fn bitor(self, rhs: i16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i16x32<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i16x32<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i16> for i16x32<S> { type Output=Self; fn bitxor(self, rhs: i16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i16> for i16x32<S> {  fn bitxor_assign(&mut self, rhs: i16) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i16x32<S>> for i16 { type Output=i16x32<S>; fn bitxor(self, rhs: i16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i16x32<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i16x32<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i16x32<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i16x32<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i16x32<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i16x32<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i16x32<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i16x32<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i16x32<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct u16x32<S = Sse2>([u16;32],S);
impl<S: Simd> u16x32<S> { pub const LEN: usize=32;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u16; 32] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u16; 32] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u16] { unimplemented!() }
pub fn as_slice(&self) -> &[u16] { unimplemented!() }
pub fn block_splat(block: u16x8<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask16x32<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask16x32<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask16x32<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask16x32<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u16) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u16]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u16; 32]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u16; 32]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u16 { unimplemented!() }
pub fn reduce_max_precise(self) -> u16 { unimplemented!() }
pub fn reduce_min(self) -> u16 { unimplemented!() }
pub fn reduce_min_precise(self) -> u16 { unimplemented!() }
pub fn reduce_product(self) -> u16 { unimplemented!() }
pub fn reduce_sum(self) -> u16 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u16) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u16) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask16x32<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u16) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u16; 32]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u16]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u16; 32] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i16x32<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u16x32<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u16x32<S> { unimplemented!() }
pub fn widen(self) -> (u32x16<S>, u32x16<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u32x16<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u32x16<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u32x16<S>, u32x16<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u32x16<S>, u32x16<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> u8x64<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u8x64<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u8x64<S> { unimplemented!() }
pub fn split(self) -> (u16x16<S>, u16x16<S>) { unimplemented!() }
}
impl<S: Simd> From<u16x32<S>> for [u16; 32] {  fn from(value: u16x32<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u16x32<S> { type Target=[u16; 32]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u16x32<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u16x32<S> { type Output=u16; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u16x32<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u16x32<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u16x32<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u16> for u16x32<S> { type Output=Self; fn add(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u16> for u16x32<S> {  fn add_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u16x32<S>> for u16 { type Output=u16x32<S>; fn add(self, rhs: u16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u16x32<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u16x32<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u16> for u16x32<S> { type Output=Self; fn sub(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u16> for u16x32<S> {  fn sub_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u16x32<S>> for u16 { type Output=u16x32<S>; fn sub(self, rhs: u16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u16x32<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u16x32<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u16> for u16x32<S> { type Output=Self; fn mul(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u16> for u16x32<S> {  fn mul_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u16x32<S>> for u16 { type Output=u16x32<S>; fn mul(self, rhs: u16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u16x32<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u16x32<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u16> for u16x32<S> { type Output=Self; fn bitand(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u16> for u16x32<S> {  fn bitand_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u16x32<S>> for u16 { type Output=u16x32<S>; fn bitand(self, rhs: u16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u16x32<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u16x32<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u16> for u16x32<S> { type Output=Self; fn bitor(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u16> for u16x32<S> {  fn bitor_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u16x32<S>> for u16 { type Output=u16x32<S>; fn bitor(self, rhs: u16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u16x32<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u16x32<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u16> for u16x32<S> { type Output=Self; fn bitxor(self, rhs: u16) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u16> for u16x32<S> {  fn bitxor_assign(&mut self, rhs: u16) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u16x32<S>> for u16 { type Output=u16x32<S>; fn bitxor(self, rhs: u16x32<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u16x32<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u16x32<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u16x32<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u16x32<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u16x32<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u16x32<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u16x32<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u16x32<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u16x32<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct mask16x32<S = Sse2>([bool;32],S);
impl<S: Simd> mask16x32<S> { pub const LEN: usize=32;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i16]) -> Self { unimplemented!() }
pub fn from_vector(vector: i16x32<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i16]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i16x32<S> { unimplemented!() }
pub fn widen(self) -> (mask32x16<S>, mask32x16<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> mask8x64<S> { unimplemented!() }
}
impl<S: Simd> From<mask16x32<S>> for [i16; 32] {  fn from(value: mask16x32<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask8x32<S>> for mask16x32<S> {  fn from(value: mask8x32<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask16x32<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask16x32<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask16x32<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask16x32<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask16x32<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask16x32<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask16x32<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct i32x16<S = Sse2>([i32;16],S);
impl<S: Simd> i32x16<S> { pub const LEN: usize=16;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i32; 16] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i32; 16] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i32] { unimplemented!() }
pub fn as_slice(&self) -> &[i32] { unimplemented!() }
pub fn block_splat(block: i32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x16<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x16<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i32; 16]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i32; 16]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i32 { unimplemented!() }
pub fn reduce_max_precise(self) -> i32 { unimplemented!() }
pub fn reduce_min(self) -> i32 { unimplemented!() }
pub fn reduce_min_precise(self) -> i32 { unimplemented!() }
pub fn reduce_product(self) -> i32 { unimplemented!() }
pub fn reduce_sum(self) -> i32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i32; 16]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i32; 16] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i32x16<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u32x16<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u32x16<S> { unimplemented!() }
pub fn truncate_from(x: f32x16<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f32x16<S>) -> Self { unimplemented!() }
pub fn widen(self) -> (i64x8<S>, i64x8<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> i64x8<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> i64x8<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (i64x8<S>, i64x8<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (i64x8<S>, i64x8<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> i16x32<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i16x32<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i16x32<S> { unimplemented!() }
pub fn split(self) -> (i32x8<S>, i32x8<S>) { unimplemented!() }
}
impl<S: Simd> From<i32x16<S>> for [i32; 16] {  fn from(value: i32x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i32x16<S> { type Target=[i32; 16]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i32x16<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i32x16<S> { type Output=i32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i32x16<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i32x16<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i32x16<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i32x16<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i32> for i32x16<S> { type Output=Self; fn add(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i32> for i32x16<S> {  fn add_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i32x16<S>> for i32 { type Output=i32x16<S>; fn add(self, rhs: i32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i32x16<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i32x16<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i32> for i32x16<S> { type Output=Self; fn sub(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i32> for i32x16<S> {  fn sub_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i32x16<S>> for i32 { type Output=i32x16<S>; fn sub(self, rhs: i32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i32x16<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i32x16<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i32> for i32x16<S> { type Output=Self; fn mul(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i32> for i32x16<S> {  fn mul_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i32x16<S>> for i32 { type Output=i32x16<S>; fn mul(self, rhs: i32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i32x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i32x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i32> for i32x16<S> { type Output=Self; fn bitand(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i32> for i32x16<S> {  fn bitand_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i32x16<S>> for i32 { type Output=i32x16<S>; fn bitand(self, rhs: i32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i32x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i32x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i32> for i32x16<S> { type Output=Self; fn bitor(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i32> for i32x16<S> {  fn bitor_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i32x16<S>> for i32 { type Output=i32x16<S>; fn bitor(self, rhs: i32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i32x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i32x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i32> for i32x16<S> { type Output=Self; fn bitxor(self, rhs: i32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i32> for i32x16<S> {  fn bitxor_assign(&mut self, rhs: i32) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i32x16<S>> for i32 { type Output=i32x16<S>; fn bitxor(self, rhs: i32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i32x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i32x16<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i32x16<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i32x16<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i32x16<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i32x16<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i32x16<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i32x16<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i32x16<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct u32x16<S = Sse2>([u32;16],S);
impl<S: Simd> u32x16<S> { pub const LEN: usize=16;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u32; 16] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u32; 16] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u32] { unimplemented!() }
pub fn as_slice(&self) -> &[u32] { unimplemented!() }
pub fn block_splat(block: u32x4<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask32x16<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask32x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask32x16<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask32x16<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u32) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u32]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u32; 16]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u32; 16]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u32 { unimplemented!() }
pub fn reduce_max_precise(self) -> u32 { unimplemented!() }
pub fn reduce_min(self) -> u32 { unimplemented!() }
pub fn reduce_min_precise(self) -> u32 { unimplemented!() }
pub fn reduce_product(self) -> u32 { unimplemented!() }
pub fn reduce_sum(self) -> u32 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u32) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u32) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask32x16<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u32) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u32; 16]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u32]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u32; 16] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i32x16<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u32x16<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u32x16<S> { unimplemented!() }
pub fn truncate_from(x: f32x16<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f32x16<S>) -> Self { unimplemented!() }
pub fn widen(self) -> (u64x8<S>, u64x8<S>) { unimplemented!() }
pub fn pairwise_dot_product(self, rhs: impl Sized) -> u64x8<S> { unimplemented!() }
pub fn pairwise_widening_add(self) -> u64x8<S> { unimplemented!() }
pub fn widening_add(self, rhs: impl Sized) -> (u64x8<S>, u64x8<S>) { unimplemented!() }
pub fn widening_mul(self, rhs: impl Sized) -> (u64x8<S>, u64x8<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> u16x32<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u16x32<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u16x32<S> { unimplemented!() }
pub fn split(self) -> (u32x8<S>, u32x8<S>) { unimplemented!() }
}
impl<S: Simd> From<u32x16<S>> for [u32; 16] {  fn from(value: u32x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u32x16<S> { type Target=[u32; 16]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u32x16<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u32x16<S> { type Output=u32; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u32x16<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u32x16<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u32x16<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u32> for u32x16<S> { type Output=Self; fn add(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u32> for u32x16<S> {  fn add_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u32x16<S>> for u32 { type Output=u32x16<S>; fn add(self, rhs: u32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u32x16<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u32x16<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u32> for u32x16<S> { type Output=Self; fn sub(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u32> for u32x16<S> {  fn sub_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u32x16<S>> for u32 { type Output=u32x16<S>; fn sub(self, rhs: u32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u32x16<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u32x16<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u32> for u32x16<S> { type Output=Self; fn mul(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u32> for u32x16<S> {  fn mul_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u32x16<S>> for u32 { type Output=u32x16<S>; fn mul(self, rhs: u32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u32x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u32x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u32> for u32x16<S> { type Output=Self; fn bitand(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u32> for u32x16<S> {  fn bitand_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u32x16<S>> for u32 { type Output=u32x16<S>; fn bitand(self, rhs: u32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u32x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u32x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u32> for u32x16<S> { type Output=Self; fn bitor(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u32> for u32x16<S> {  fn bitor_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u32x16<S>> for u32 { type Output=u32x16<S>; fn bitor(self, rhs: u32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u32x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u32x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u32> for u32x16<S> { type Output=Self; fn bitxor(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u32> for u32x16<S> {  fn bitxor_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u32x16<S>> for u32 { type Output=u32x16<S>; fn bitxor(self, rhs: u32x16<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u32x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u32x16<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u32x16<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u32x16<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u32x16<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u32x16<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u32x16<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u32x16<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u32x16<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct mask32x16<S = Sse2>([bool;16],S);
impl<S: Simd> mask32x16<S> { pub const LEN: usize=16;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i32]) -> Self { unimplemented!() }
pub fn from_vector(vector: i32x16<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i32]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i32x16<S> { unimplemented!() }
pub fn widen(self) -> (mask64x8<S>, mask64x8<S>) { unimplemented!() }
pub fn narrow(self, high: Self) -> mask16x32<S> { unimplemented!() }
}
impl<S: Simd> From<mask32x16<S>> for [i32; 16] {  fn from(value: mask32x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask8x16<S>> for mask32x16<S> {  fn from(value: mask8x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask16x16<S>> for mask32x16<S> {  fn from(value: mask16x16<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask32x16<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask32x16<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask32x16<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask32x16<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask32x16<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask32x16<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask32x16<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct f64x8<S = Sse2>([f64;8],S);
impl<S: Simd> f64x8<S> { pub const LEN: usize=8;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[f64; 8] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [f64; 8] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [f64] { unimplemented!() }
pub fn as_slice(&self) -> &[f64] { unimplemented!() }
pub fn block_splat(block: f64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x8<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x8<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> f64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[f64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [f64; 8]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[f64; 8]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> f64 { unimplemented!() }
pub fn reduce_max_precise(self) -> f64 { unimplemented!() }
pub fn reduce_min(self) -> f64 { unimplemented!() }
pub fn reduce_min_precise(self) -> f64 { unimplemented!() }
pub fn reduce_product(self) -> f64 { unimplemented!() }
pub fn reduce_sum(self) -> f64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: f64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: f64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: f64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [f64; 8]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [f64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [f64; 8] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn approximate_recip(self) -> Self { unimplemented!() }
pub fn ceil(self) -> Self { unimplemented!() }
pub fn copysign(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn floor(self) -> Self { unimplemented!() }
pub fn fract(self) -> Self { unimplemented!() }
pub fn from_bits(bits: u64x8<S>) -> Self { unimplemented!() }
pub fn is_finite(self) -> mask64x8<S> { unimplemented!() }
pub fn is_infinite(self) -> mask64x8<S> { unimplemented!() }
pub fn is_nan(self) -> mask64x8<S> { unimplemented!() }
pub fn is_normal(self) -> mask64x8<S> { unimplemented!() }
pub fn is_sign_negative(self) -> mask64x8<S> { unimplemented!() }
pub fn is_sign_positive(self) -> mask64x8<S> { unimplemented!() }
pub fn is_subnormal(self) -> mask64x8<S> { unimplemented!() }
pub fn mul_add(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_add_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn mul_sub_precise(self, a: impl Sized, b: impl Sized) -> Self { unimplemented!() }
pub fn recip(self) -> Self { unimplemented!() }
pub fn round(self) -> Self { unimplemented!() }
pub fn round_ties_even(self) -> Self { unimplemented!() }
pub fn sqrt(self) -> Self { unimplemented!() }
pub fn to_bits(self) -> u64x8<S> { unimplemented!() }
pub fn to_degrees(self) -> Self { unimplemented!() }
pub fn to_int<T>(self) -> T { unimplemented!() }
pub fn to_int_precise<T>(self) -> T { unimplemented!() }
pub fn to_radians(self) -> Self { unimplemented!() }
pub fn trunc(self) -> Self { unimplemented!() }
pub fn float_from<T>(x: T) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> f32x16<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> f32x16<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> f32x16<S> { unimplemented!() }
pub fn split(self) -> (f64x4<S>, f64x4<S>) { unimplemented!() }
}
impl<S: Simd> From<f64x8<S>> for [f64; 8] {  fn from(value: f64x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for f64x8<S> { type Target=[f64; 8]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for f64x8<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for f64x8<S> { type Output=f64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for f64x8<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for f64x8<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for f64x8<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for f64x8<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f64> for f64x8<S> { type Output=Self; fn add(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<f64> for f64x8<S> {  fn add_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<f64x8<S>> for f64 { type Output=f64x8<S>; fn add(self, rhs: f64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for f64x8<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for f64x8<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f64> for f64x8<S> { type Output=Self; fn sub(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<f64> for f64x8<S> {  fn sub_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<f64x8<S>> for f64 { type Output=f64x8<S>; fn sub(self, rhs: f64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for f64x8<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for f64x8<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f64> for f64x8<S> { type Output=Self; fn mul(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<f64> for f64x8<S> {  fn mul_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<f64x8<S>> for f64 { type Output=f64x8<S>; fn mul(self, rhs: f64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Div for f64x8<S> { type Output=Self; fn div(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign for f64x8<S> {  fn div_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f64> for f64x8<S> { type Output=Self; fn div(self, rhs: f64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::DivAssign<f64> for f64x8<S> {  fn div_assign(&mut self, rhs: f64) {unimplemented!()} }
impl<S: Simd> core::ops::Div<f64x8<S>> for f64 { type Output=f64x8<S>; fn div(self, rhs: f64x8<S>) -> Self::Output {unimplemented!()} }
#[derive(Copy, Clone)] pub struct i64x8<S = Sse2>([i64;8],S);
impl<S: Simd> i64x8<S> { pub const LEN: usize=8;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[i64; 8] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [i64; 8] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [i64] { unimplemented!() }
pub fn as_slice(&self) -> &[i64] { unimplemented!() }
pub fn block_splat(block: i64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x8<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x8<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> i64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [i64; 8]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[i64; 8]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> i64 { unimplemented!() }
pub fn reduce_max_precise(self) -> i64 { unimplemented!() }
pub fn reduce_min(self) -> i64 { unimplemented!() }
pub fn reduce_min_precise(self) -> i64 { unimplemented!() }
pub fn reduce_product(self) -> i64 { unimplemented!() }
pub fn reduce_sum(self) -> i64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: i64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: i64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: i64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [i64; 8]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [i64; 8] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i64x8<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u64x8<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u64x8<S> { unimplemented!() }
pub fn truncate_from(x: f64x8<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f64x8<S>) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> i32x16<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> i32x16<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> i32x16<S> { unimplemented!() }
pub fn split(self) -> (i64x4<S>, i64x4<S>) { unimplemented!() }
}
impl<S: Simd> From<i64x8<S>> for [i64; 8] {  fn from(value: i64x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for i64x8<S> { type Target=[i64; 8]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for i64x8<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for i64x8<S> { type Output=i64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for i64x8<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Neg for i64x8<S> { type Output=Self; fn neg(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for i64x8<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for i64x8<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i64> for i64x8<S> { type Output=Self; fn add(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<i64> for i64x8<S> {  fn add_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<i64x8<S>> for i64 { type Output=i64x8<S>; fn add(self, rhs: i64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for i64x8<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for i64x8<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i64> for i64x8<S> { type Output=Self; fn sub(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<i64> for i64x8<S> {  fn sub_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<i64x8<S>> for i64 { type Output=i64x8<S>; fn sub(self, rhs: i64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for i64x8<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for i64x8<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i64> for i64x8<S> { type Output=Self; fn mul(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<i64> for i64x8<S> {  fn mul_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<i64x8<S>> for i64 { type Output=i64x8<S>; fn mul(self, rhs: i64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for i64x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for i64x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i64> for i64x8<S> { type Output=Self; fn bitand(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<i64> for i64x8<S> {  fn bitand_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<i64x8<S>> for i64 { type Output=i64x8<S>; fn bitand(self, rhs: i64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for i64x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for i64x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i64> for i64x8<S> { type Output=Self; fn bitor(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<i64> for i64x8<S> {  fn bitor_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<i64x8<S>> for i64 { type Output=i64x8<S>; fn bitor(self, rhs: i64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for i64x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for i64x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i64> for i64x8<S> { type Output=Self; fn bitxor(self, rhs: i64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<i64> for i64x8<S> {  fn bitxor_assign(&mut self, rhs: i64) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<i64x8<S>> for i64 { type Output=i64x8<S>; fn bitxor(self, rhs: i64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for i64x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for i64x8<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for i64x8<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for i64x8<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for i64x8<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for i64x8<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for i64x8<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for i64x8<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for i64x8<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct u64x8<S = Sse2>([u64;8],S);
impl<S: Simd> u64x8<S> { pub const LEN: usize=8;
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn bitcast<U>(self) -> U { unimplemented!() }
pub fn from_bytes(value: u8x64<S>) -> Self { unimplemented!() }
pub fn to_bytes(self) -> u8x64<S> { unimplemented!() }
pub fn abs(self) -> Self { unimplemented!() }
pub fn as_array(&self) -> &[u64; 8] { unimplemented!() }
pub fn as_mut_array(&mut self) -> &mut [u64; 8] { unimplemented!() }
pub fn as_mut_slice(&mut self) -> &mut [u64] { unimplemented!() }
pub fn as_slice(&self) -> &[u64] { unimplemented!() }
pub fn block_splat(block: u64x2<S>) -> Self { unimplemented!() }
pub fn clamp(self, min: impl Sized, max: impl Sized) -> Self { unimplemented!() }
pub fn compress(self, mask: mask64x8<S>) -> Self { unimplemented!() }
pub fn compress_merge(self, mask: mask64x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn concat_swizzle_dyn_precise(self, rhs: impl Sized, indices: impl Sized) -> Self { unimplemented!() }
pub fn deinterleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn expand(self, mask: mask64x8<S>) -> Self { unimplemented!() }
pub fn expand_merge(self, mask: mask64x8<S>, merge: impl Sized) -> Self { unimplemented!() }
pub fn from_fn(simd: S, f: impl FnMut(usize) -> u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[u64]) -> Self { unimplemented!() }
pub fn interleave(self, rhs: impl Sized) -> (Self, Self) { unimplemented!() }
pub fn load_array(simd: S, val: [u64; 8]) -> Self { unimplemented!() }
pub fn load_array_ref(simd: S, val: &[u64; 8]) -> Self { unimplemented!() }
pub fn max(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn max_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn min_precise(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn reduce_max(self) -> u64 { unimplemented!() }
pub fn reduce_max_precise(self) -> u64 { unimplemented!() }
pub fn reduce_min(self) -> u64 { unimplemented!() }
pub fn reduce_min_precise(self) -> u64 { unimplemented!() }
pub fn reduce_product(self) -> u64 { unimplemented!() }
pub fn reduce_sum(self) -> u64 { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn shift_elements_left<const OFFSET: usize>(self, padding: u64) -> Self { unimplemented!() }
pub fn shift_elements_right<const OFFSET: usize>(self, padding: u64) -> Self { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_ge(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_gt(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_le(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_lt(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> mask64x8<S> { unimplemented!() }
pub fn slide<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn slide_within_blocks<const SHIFT: usize>(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: u64) -> Self { unimplemented!() }
pub fn store_array(self, dest: &mut [u64; 8]) { unimplemented!() }
pub fn store_slice(&self, slice: &mut [u64]) { unimplemented!() }
pub fn swizzle_dyn(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_precise(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn swizzle_dyn_within_blocks(self, indices: impl Sized) -> Self { unimplemented!() }
pub fn to_array(self) -> [u64; 8] { unimplemented!() }
pub fn unzip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn unzip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_high(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn zip_low(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn cast_signed(self) -> i64x8<S> { unimplemented!() }
pub fn cast_unsigned(self) -> u64x8<S> { unimplemented!() }
pub fn count_ones(self) -> Self { unimplemented!() }
pub fn count_zeros(self) -> Self { unimplemented!() }
pub fn reverse_bits(self) -> Self { unimplemented!() }
pub fn saturating_abs(self) -> Self { unimplemented!() }
pub fn saturating_add(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn saturating_neg(self) -> Self { unimplemented!() }
pub fn saturating_sub(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn swap_bytes(self) -> Self { unimplemented!() }
pub fn to_float<T>(self) -> T { unimplemented!() }
pub fn unsigned_abs(self) -> u64x8<S> { unimplemented!() }
pub fn truncate_from(x: f64x8<S>) -> Self { unimplemented!() }
pub fn truncate_from_precise(x: f64x8<S>) -> Self { unimplemented!() }
pub fn narrow(self, high: Self) -> u32x16<S> { unimplemented!() }
pub fn relaxed_narrow(self, high: Self) -> u32x16<S> { unimplemented!() }
pub fn saturating_narrow(self, high: Self) -> u32x16<S> { unimplemented!() }
pub fn split(self) -> (u64x4<S>, u64x4<S>) { unimplemented!() }
}
impl<S: Simd> From<u64x8<S>> for [u64; 8] {  fn from(value: u64x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::Deref for u64x8<S> { type Target=[u64; 8]; fn deref(&self) -> &Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::DerefMut for u64x8<S> {  fn deref_mut(&mut self) -> &mut Self::Target {unimplemented!()} }
impl<S: Simd> core::ops::Index<usize> for u64x8<S> { type Output=u64; fn index(&self, i: usize) -> &Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::IndexMut<usize> for u64x8<S> {  fn index_mut(&mut self, i: usize) -> &mut Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Add for u64x8<S> { type Output=Self; fn add(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign for u64x8<S> {  fn add_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u64> for u64x8<S> { type Output=Self; fn add(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::AddAssign<u64> for u64x8<S> {  fn add_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Add<u64x8<S>> for u64 { type Output=u64x8<S>; fn add(self, rhs: u64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Sub for u64x8<S> { type Output=Self; fn sub(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign for u64x8<S> {  fn sub_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u64> for u64x8<S> { type Output=Self; fn sub(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::SubAssign<u64> for u64x8<S> {  fn sub_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Sub<u64x8<S>> for u64 { type Output=u64x8<S>; fn sub(self, rhs: u64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Mul for u64x8<S> { type Output=Self; fn mul(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign for u64x8<S> {  fn mul_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u64> for u64x8<S> { type Output=Self; fn mul(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::MulAssign<u64> for u64x8<S> {  fn mul_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::Mul<u64x8<S>> for u64 { type Output=u64x8<S>; fn mul(self, rhs: u64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for u64x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for u64x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u64> for u64x8<S> { type Output=Self; fn bitand(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign<u64> for u64x8<S> {  fn bitand_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd<u64x8<S>> for u64 { type Output=u64x8<S>; fn bitand(self, rhs: u64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for u64x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for u64x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u64> for u64x8<S> { type Output=Self; fn bitor(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign<u64> for u64x8<S> {  fn bitor_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr<u64x8<S>> for u64 { type Output=u64x8<S>; fn bitor(self, rhs: u64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for u64x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for u64x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u64> for u64x8<S> { type Output=Self; fn bitxor(self, rhs: u64) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign<u64> for u64x8<S> {  fn bitxor_assign(&mut self, rhs: u64) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor<u64x8<S>> for u64 { type Output=u64x8<S>; fn bitxor(self, rhs: u64x8<S>) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Not for u64x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::Shl<u32> for u64x8<S> { type Output=Self; fn shl(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign<u32> for u64x8<S> {  fn shl_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shl for u64x8<S> { type Output=Self; fn shl(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShlAssign for u64x8<S> {  fn shl_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Shr<u32> for u64x8<S> { type Output=Self; fn shr(self, rhs: u32) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign<u32> for u64x8<S> {  fn shr_assign(&mut self, rhs: u32) {unimplemented!()} }
impl<S: Simd> core::ops::Shr for u64x8<S> { type Output=Self; fn shr(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::ShrAssign for u64x8<S> {  fn shr_assign(&mut self, rhs: Self) {unimplemented!()} }
#[derive(Copy, Clone)] pub struct mask64x8<S = Sse2>([bool;8],S);
impl<S: Simd> mask64x8<S> { pub const LEN: usize=8;
pub fn select<T>(self, if_true: T, if_false: T) -> T { unimplemented!() }
pub fn token(&self) -> S { unimplemented!() }
pub fn simd_from<T>(simd: S, x: T) -> Self { unimplemented!() }
pub fn all_false(self) -> bool { unimplemented!() }
pub fn all_true(self) -> bool { unimplemented!() }
pub fn any_false(self) -> bool { unimplemented!() }
pub fn any_true(self) -> bool { unimplemented!() }
pub fn from_bitmask(simd: S, bits: u64) -> Self { unimplemented!() }
pub fn from_slice(simd: S, slice: &[i64]) -> Self { unimplemented!() }
pub fn from_vector(vector: i64x8<S>) -> Self { unimplemented!() }
pub fn reverse(self) -> Self { unimplemented!() }
pub fn rotate_elements_left<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn rotate_elements_right<const OFFSET: usize>(self) -> Self { unimplemented!() }
pub fn set(&mut self, index: usize, value: bool) { unimplemented!() }
pub fn simd_eq(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn simd_ne(self, rhs: impl Sized) -> Self { unimplemented!() }
pub fn splat(simd: S, val: bool) -> Self { unimplemented!() }
pub fn store_slice(&self, slice: &mut [i64]) { unimplemented!() }
pub fn test(&self, index: usize) -> bool { unimplemented!() }
pub fn to_bitmask(self) -> u64 { unimplemented!() }
pub fn to_vector(self) -> i64x8<S> { unimplemented!() }
pub fn narrow(self, high: Self) -> mask32x16<S> { unimplemented!() }
}
impl<S: Simd> From<mask64x8<S>> for [i64; 8] {  fn from(value: mask64x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask16x8<S>> for mask64x8<S> {  fn from(value: mask16x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> From<mask32x8<S>> for mask64x8<S> {  fn from(value: mask32x8<S>) -> Self {unimplemented!()} }
impl<S: Simd> core::ops::BitAnd for mask64x8<S> { type Output=Self; fn bitand(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitAndAssign for mask64x8<S> {  fn bitand_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitOr for mask64x8<S> { type Output=Self; fn bitor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitOrAssign for mask64x8<S> {  fn bitor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::BitXor for mask64x8<S> { type Output=Self; fn bitxor(self, rhs: Self) -> Self::Output {unimplemented!()} }
impl<S: Simd> core::ops::BitXorAssign for mask64x8<S> {  fn bitxor_assign(&mut self, rhs: Self) {unimplemented!()} }
impl<S: Simd> core::ops::Not for mask64x8<S> { type Output=Self; fn not(self) -> Self::Output {unimplemented!()} }
pub trait Simd: Copy + Backend<Self> { type Arrf32s: Copy + AsRef<[f32]>;
type f32s: Opsf32s<Self, Self::u8s, Self::u32s, Self::mask32s, Self::f64s, Self::Arrf32s>;
type Arri8s: Copy + AsRef<[i8]>;
type i8s: Opsi8s<Self, Self::i8s, Self::u8s, Self::mask8s, Self::i16s, Self::Arri8s>;
type Arru8s: Copy + AsRef<[u8]>;
type u8s: Opsu8s<Self, Self::i8s, Self::u8s, Self::mask8s, Self::u16s, Self::Arru8s>;
type mask8s: Opsmask8s<Self, Self::i8s, Self::mask16s>;
type Arri16s: Copy + AsRef<[i16]>;
type i16s: Opsi16s<Self, Self::i8s, Self::u8s, Self::i16s, Self::u16s, Self::mask16s, Self::i32s, Self::Arri16s>;
type Arru16s: Copy + AsRef<[u16]>;
type u16s: Opsu16s<Self, Self::u8s, Self::i16s, Self::u16s, Self::mask16s, Self::u32s, Self::Arru16s>;
type mask16s: Opsmask16s<Self, Self::mask8s, Self::i16s, Self::mask32s>;
type Arri32s: Copy + AsRef<[i32]>;
type i32s: Opsi32s<Self, Self::f32s, Self::u8s, Self::i16s, Self::i32s, Self::u32s, Self::mask32s, Self::i64s, Self::Arri32s>;
type Arru32s: Copy + AsRef<[u32]> + Input32;
type u32s: Opsu32s<Self, Self::f32s, Self::u8s, Self::u16s, Self::i32s, Self::u32s, Self::mask32s, Self::u64s, Self::Arru32s>;
type mask32s: Opsmask32s<Self, Self::mask16s, Self::i32s, Self::mask64s>;
type Arrf64s: Copy + AsRef<[f64]>;
type f64s: Opsf64s<Self, Self::f32s, Self::u8s, Self::u64s, Self::mask64s, Self::Arrf64s>;
type Arri64s: Copy + AsRef<[i64]>;
type i64s: Opsi64s<Self, Self::u8s, Self::i32s, Self::f64s, Self::i64s, Self::u64s, Self::mask64s, Self::Arri64s>;
type Arru64s: Copy + AsRef<[u64]>;
type u64s: Opsu64s<Self, Self::u8s, Self::u32s, Self::f64s, Self::i64s, Self::u64s, Self::mask64s, Self::Arru64s>;
type mask64s: Opsmask64s<Self, Self::mask32s, Self::i64s>;
fn abs_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn splat_f32x4(self, val: f32) -> f32x4<Self> {unimplemented!()}
fn reverse_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn slide_f32x4<const SHIFT: usize>(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn slide_within_blocks_f32x4<const SHIFT: usize>(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_f32x4(self, a: f32x4<Self>, indices: u8x16<Self>) -> f32x4<Self> {unimplemented!()}
fn swizzle_dyn_f32x4(self, a: f32x4<Self>, indices: u8x16<Self>) -> f32x4<Self> {unimplemented!()}
fn swizzle_dyn_precise_f32x4(self, a: f32x4<Self>, indices: u8x16<Self>) -> f32x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_f32x4(self, a: f32x4<Self>, b: f32x4<Self>, indices: u8x16<Self>) -> f32x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_f32x4(self, a: f32x4<Self>, b: f32x4<Self>, indices: u8x16<Self>) -> f32x4<Self> {unimplemented!()}
fn compress_f32x4(self, values: f32x4<Self>, mask: mask32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn compress_merge_f32x4(self, values: f32x4<Self>, mask: mask32x4<Self>, merge: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn expand_f32x4(self, values: f32x4<Self>, mask: mask32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn expand_merge_f32x4(self, values: f32x4<Self>, mask: mask32x4<Self>, merge: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn neg_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn sqrt_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn approximate_recip_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn add_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn sub_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn mul_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn div_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn copysign_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn reduce_max_f32x4(self, a: f32x4<Self>) -> f32 {unimplemented!()}
fn reduce_min_f32x4(self, a: f32x4<Self>) -> f32 {unimplemented!()}
fn reduce_max_precise_f32x4(self, a: f32x4<Self>) -> f32 {unimplemented!()}
fn reduce_min_precise_f32x4(self, a: f32x4<Self>) -> f32 {unimplemented!()}
fn reduce_sum_f32x4(self, a: f32x4<Self>) -> f32 {unimplemented!()}
fn reduce_product_f32x4(self, a: f32x4<Self>) -> f32 {unimplemented!()}
fn max_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn min_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn max_precise_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn min_precise_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn clamp_f32x4(self, a: f32x4<Self>, b: f32x4<Self>, c: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn simd_eq_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_ne_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_lt_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_le_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_ge_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_gt_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn zip_low_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn zip_high_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn unzip_low_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn unzip_high_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn interleave_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> (f32x4<Self>, f32x4<Self>) {unimplemented!()}
fn deinterleave_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> (f32x4<Self>, f32x4<Self>) {unimplemented!()}
fn mul_add_f32x4(self, a: f32x4<Self>, b: f32x4<Self>, c: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn mul_add_precise_f32x4(self, a: f32x4<Self>, b: f32x4<Self>, c: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn mul_sub_f32x4(self, a: f32x4<Self>, b: f32x4<Self>, c: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn mul_sub_precise_f32x4(self, a: f32x4<Self>, b: f32x4<Self>, c: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn floor_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn ceil_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn round_ties_even_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn round_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn fract_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn trunc_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn to_degrees_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn to_radians_f32x4(self, a: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn is_nan_f32x4(self, a: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn is_infinite_f32x4(self, a: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn is_finite_f32x4(self, a: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn is_subnormal_f32x4(self, a: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn is_normal_f32x4(self, a: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn is_sign_positive_f32x4(self, a: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn is_sign_negative_f32x4(self, a: f32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn select_f32x4(self, a: mask32x4<Self>, b: f32x4<Self>, c: f32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn combine_f32x4(self, a: f32x4<Self>, b: f32x4<Self>) -> f32x8<Self> {unimplemented!()}
fn load_four_interleaved_f32x4(self, src: &[f32; 16usize]) -> [f32x4<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_f32x4(self, vectors: [f32x4<Self>; 4usize], dest: &mut [f32; 16usize]) -> () {unimplemented!()}
fn widen_f32x4(self, a: f32x4<Self>) -> (f64x2<Self>, f64x2<Self>) {unimplemented!()}
fn cvt_u32_f32x4(self, a: f32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn cvt_u32_precise_f32x4(self, a: f32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn cvt_i32_f32x4(self, a: f32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn cvt_i32_precise_f32x4(self, a: f32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn abs_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn splat_i8x16(self, val: i8) -> i8x16<Self> {unimplemented!()}
fn reverse_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn slide_i8x16<const SHIFT: usize>(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn slide_within_blocks_i8x16<const SHIFT: usize>(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i8x16(self, a: i8x16<Self>, indices: u8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn swizzle_dyn_i8x16(self, a: i8x16<Self>, indices: u8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn swizzle_dyn_precise_i8x16(self, a: i8x16<Self>, indices: u8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_i8x16(self, a: i8x16<Self>, b: i8x16<Self>, indices: u8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i8x16(self, a: i8x16<Self>, b: i8x16<Self>, indices: u8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn compress_i8x16(self, values: i8x16<Self>, mask: mask8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn compress_merge_i8x16(self, values: i8x16<Self>, mask: mask8x16<Self>, merge: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn expand_i8x16(self, values: i8x16<Self>, mask: mask8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn expand_merge_i8x16(self, values: i8x16<Self>, mask: mask8x16<Self>, merge: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn count_ones_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn count_zeros_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn swap_bytes_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn reverse_bits_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn add_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn saturating_add_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn sub_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn saturating_sub_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn saturating_neg_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn saturating_abs_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn mul_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn and_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn or_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn xor_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn not_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn shl_i8x16(self, a: i8x16<Self>, shift: u32) -> i8x16<Self> {unimplemented!()}
fn shlv_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn shr_i8x16(self, a: i8x16<Self>, shift: u32) -> i8x16<Self> {unimplemented!()}
fn shrv_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn reduce_max_i8x16(self, a: i8x16<Self>) -> i8 {unimplemented!()}
fn reduce_min_i8x16(self, a: i8x16<Self>) -> i8 {unimplemented!()}
fn reduce_sum_i8x16(self, a: i8x16<Self>) -> i8 {unimplemented!()}
fn reduce_product_i8x16(self, a: i8x16<Self>) -> i8 {unimplemented!()}
fn max_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn min_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn clamp_i8x16(self, a: i8x16<Self>, b: i8x16<Self>, c: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn simd_eq_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_ne_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_lt_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_le_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_ge_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_gt_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn zip_low_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn zip_high_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn unzip_low_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn unzip_high_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn interleave_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> (i8x16<Self>, i8x16<Self>) {unimplemented!()}
fn deinterleave_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> (i8x16<Self>, i8x16<Self>) {unimplemented!()}
fn select_i8x16(self, a: mask8x16<Self>, b: i8x16<Self>, c: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn combine_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i8x32<Self> {unimplemented!()}
fn neg_i8x16(self, a: i8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn load_four_interleaved_i8x16(self, src: &[i8; 64usize]) -> [i8x16<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_i8x16(self, vectors: [i8x16<Self>; 4usize], dest: &mut [i8; 64usize]) -> () {unimplemented!()}
fn widen_i8x16(self, a: i8x16<Self>) -> (i16x8<Self>, i16x8<Self>) {unimplemented!()}
fn widening_mul_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> (i16x8<Self>, i16x8<Self>) {unimplemented!()}
fn widening_add_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> (i16x8<Self>, i16x8<Self>) {unimplemented!()}
fn pairwise_widening_add_i8x16(self, a: i8x16<Self>) -> i16x8<Self> {unimplemented!()}
fn pairwise_dot_product_i8x16(self, a: i8x16<Self>, b: i8x16<Self>) -> i16x8<Self> {unimplemented!()}
fn abs_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn splat_u8x16(self, val: u8) -> u8x16<Self> {unimplemented!()}
fn reverse_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn slide_u8x16<const SHIFT: usize>(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn slide_within_blocks_u8x16<const SHIFT: usize>(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u8x16(self, a: u8x16<Self>, indices: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn swizzle_dyn_u8x16(self, a: u8x16<Self>, indices: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn swizzle_dyn_precise_u8x16(self, a: u8x16<Self>, indices: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_u8x16(self, a: u8x16<Self>, b: u8x16<Self>, indices: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u8x16(self, a: u8x16<Self>, b: u8x16<Self>, indices: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn compress_u8x16(self, values: u8x16<Self>, mask: mask8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn compress_merge_u8x16(self, values: u8x16<Self>, mask: mask8x16<Self>, merge: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn expand_u8x16(self, values: u8x16<Self>, mask: mask8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn expand_merge_u8x16(self, values: u8x16<Self>, mask: mask8x16<Self>, merge: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn count_ones_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn count_zeros_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn swap_bytes_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn reverse_bits_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn add_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn saturating_add_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn sub_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn saturating_sub_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn saturating_neg_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn saturating_abs_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn mul_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn and_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn or_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn xor_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn not_u8x16(self, a: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn shl_u8x16(self, a: u8x16<Self>, shift: u32) -> u8x16<Self> {unimplemented!()}
fn shlv_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn shr_u8x16(self, a: u8x16<Self>, shift: u32) -> u8x16<Self> {unimplemented!()}
fn shrv_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn reduce_max_u8x16(self, a: u8x16<Self>) -> u8 {unimplemented!()}
fn reduce_min_u8x16(self, a: u8x16<Self>) -> u8 {unimplemented!()}
fn reduce_sum_u8x16(self, a: u8x16<Self>) -> u8 {unimplemented!()}
fn reduce_product_u8x16(self, a: u8x16<Self>) -> u8 {unimplemented!()}
fn max_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn min_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn clamp_u8x16(self, a: u8x16<Self>, b: u8x16<Self>, c: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn simd_eq_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_ne_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_lt_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_le_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_ge_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_gt_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn zip_low_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn zip_high_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn unzip_low_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn unzip_high_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn interleave_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> (u8x16<Self>, u8x16<Self>) {unimplemented!()}
fn deinterleave_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> (u8x16<Self>, u8x16<Self>) {unimplemented!()}
fn select_u8x16(self, a: mask8x16<Self>, b: u8x16<Self>, c: u8x16<Self>) -> u8x16<Self> {unimplemented!()}
fn combine_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u8x32<Self> {unimplemented!()}
fn load_four_interleaved_u8x16(self, src: &[u8; 64usize]) -> [u8x16<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_u8x16(self, vectors: [u8x16<Self>; 4usize], dest: &mut [u8; 64usize]) -> () {unimplemented!()}
fn widen_u8x16(self, a: u8x16<Self>) -> (u16x8<Self>, u16x8<Self>) {unimplemented!()}
fn widening_mul_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> (u16x8<Self>, u16x8<Self>) {unimplemented!()}
fn widening_add_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> (u16x8<Self>, u16x8<Self>) {unimplemented!()}
fn pairwise_widening_add_u8x16(self, a: u8x16<Self>) -> u16x8<Self> {unimplemented!()}
fn pairwise_dot_product_u8x16(self, a: u8x16<Self>, b: u8x16<Self>) -> u16x8<Self> {unimplemented!()}
fn splat_mask8x16(self, val: bool) -> mask8x16<Self> {unimplemented!()}
fn from_bitmask_mask8x16(self, bits: u64) -> mask8x16<Self> {unimplemented!()}
fn to_bitmask_mask8x16(self, a: mask8x16<Self>) -> u64 {unimplemented!()}
fn from_vector_mask8x16(self, vector: i8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn to_vector_mask8x16(self, a: mask8x16<Self>) -> i8x16<Self> {unimplemented!()}
fn set_mask8x16(self, a: &mut mask8x16<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask8x16<const OFFSET: usize>(self, a: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn rotate_elements_right_mask8x16<const OFFSET: usize>(self, a: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn and_mask8x16(self, a: mask8x16<Self>, b: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn or_mask8x16(self, a: mask8x16<Self>, b: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn xor_mask8x16(self, a: mask8x16<Self>, b: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn not_mask8x16(self, a: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn reverse_mask8x16(self, a: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn select_mask8x16(self, a: mask8x16<Self>, b: mask8x16<Self>, c: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_eq_mask8x16(self, a: mask8x16<Self>, b: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn simd_ne_mask8x16(self, a: mask8x16<Self>, b: mask8x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn any_true_mask8x16(self, a: mask8x16<Self>) -> bool {unimplemented!()}
fn all_true_mask8x16(self, a: mask8x16<Self>) -> bool {unimplemented!()}
fn any_false_mask8x16(self, a: mask8x16<Self>) -> bool {unimplemented!()}
fn all_false_mask8x16(self, a: mask8x16<Self>) -> bool {unimplemented!()}
fn combine_mask8x16(self, a: mask8x16<Self>, b: mask8x16<Self>) -> mask8x32<Self> {unimplemented!()}
fn widen_mask8x16(self, a: mask8x16<Self>) -> (mask16x8<Self>, mask16x8<Self>) {unimplemented!()}
fn abs_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn splat_i16x8(self, val: i16) -> i16x8<Self> {unimplemented!()}
fn reverse_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn slide_i16x8<const SHIFT: usize>(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn slide_within_blocks_i16x8<const SHIFT: usize>(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i16x8(self, a: i16x8<Self>, indices: u8x16<Self>) -> i16x8<Self> {unimplemented!()}
fn swizzle_dyn_i16x8(self, a: i16x8<Self>, indices: u8x16<Self>) -> i16x8<Self> {unimplemented!()}
fn swizzle_dyn_precise_i16x8(self, a: i16x8<Self>, indices: u8x16<Self>) -> i16x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_i16x8(self, a: i16x8<Self>, b: i16x8<Self>, indices: u8x16<Self>) -> i16x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i16x8(self, a: i16x8<Self>, b: i16x8<Self>, indices: u8x16<Self>) -> i16x8<Self> {unimplemented!()}
fn compress_i16x8(self, values: i16x8<Self>, mask: mask16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn compress_merge_i16x8(self, values: i16x8<Self>, mask: mask16x8<Self>, merge: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn expand_i16x8(self, values: i16x8<Self>, mask: mask16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn expand_merge_i16x8(self, values: i16x8<Self>, mask: mask16x8<Self>, merge: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn count_ones_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn count_zeros_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn swap_bytes_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn reverse_bits_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn add_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn saturating_add_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn sub_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn saturating_sub_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn saturating_neg_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn saturating_abs_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn mul_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn and_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn or_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn xor_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn not_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn shl_i16x8(self, a: i16x8<Self>, shift: u32) -> i16x8<Self> {unimplemented!()}
fn shlv_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn shr_i16x8(self, a: i16x8<Self>, shift: u32) -> i16x8<Self> {unimplemented!()}
fn shrv_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn reduce_max_i16x8(self, a: i16x8<Self>) -> i16 {unimplemented!()}
fn reduce_min_i16x8(self, a: i16x8<Self>) -> i16 {unimplemented!()}
fn reduce_sum_i16x8(self, a: i16x8<Self>) -> i16 {unimplemented!()}
fn reduce_product_i16x8(self, a: i16x8<Self>) -> i16 {unimplemented!()}
fn max_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn min_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn clamp_i16x8(self, a: i16x8<Self>, b: i16x8<Self>, c: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn simd_eq_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_ne_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_lt_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_le_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_ge_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_gt_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn zip_low_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn zip_high_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn unzip_low_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn unzip_high_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn interleave_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> (i16x8<Self>, i16x8<Self>) {unimplemented!()}
fn deinterleave_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> (i16x8<Self>, i16x8<Self>) {unimplemented!()}
fn select_i16x8(self, a: mask16x8<Self>, b: i16x8<Self>, c: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn combine_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i16x16<Self> {unimplemented!()}
fn neg_i16x8(self, a: i16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn load_four_interleaved_i16x8(self, src: &[i16; 32usize]) -> [i16x8<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_i16x8(self, vectors: [i16x8<Self>; 4usize], dest: &mut [i16; 32usize]) -> () {unimplemented!()}
fn widen_i16x8(self, a: i16x8<Self>) -> (i32x4<Self>, i32x4<Self>) {unimplemented!()}
fn widening_mul_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> (i32x4<Self>, i32x4<Self>) {unimplemented!()}
fn widening_add_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> (i32x4<Self>, i32x4<Self>) {unimplemented!()}
fn pairwise_widening_add_i16x8(self, a: i16x8<Self>) -> i32x4<Self> {unimplemented!()}
fn pairwise_dot_product_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i32x4<Self> {unimplemented!()}
fn narrow_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i8x16<Self> {unimplemented!()}
fn saturating_narrow_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i8x16<Self> {unimplemented!()}
fn relaxed_narrow_i16x8(self, a: i16x8<Self>, b: i16x8<Self>) -> i8x16<Self> {unimplemented!()}
fn abs_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn splat_u16x8(self, val: u16) -> u16x8<Self> {unimplemented!()}
fn reverse_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn slide_u16x8<const SHIFT: usize>(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn slide_within_blocks_u16x8<const SHIFT: usize>(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u16x8(self, a: u16x8<Self>, indices: u8x16<Self>) -> u16x8<Self> {unimplemented!()}
fn swizzle_dyn_u16x8(self, a: u16x8<Self>, indices: u8x16<Self>) -> u16x8<Self> {unimplemented!()}
fn swizzle_dyn_precise_u16x8(self, a: u16x8<Self>, indices: u8x16<Self>) -> u16x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_u16x8(self, a: u16x8<Self>, b: u16x8<Self>, indices: u8x16<Self>) -> u16x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u16x8(self, a: u16x8<Self>, b: u16x8<Self>, indices: u8x16<Self>) -> u16x8<Self> {unimplemented!()}
fn compress_u16x8(self, values: u16x8<Self>, mask: mask16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn compress_merge_u16x8(self, values: u16x8<Self>, mask: mask16x8<Self>, merge: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn expand_u16x8(self, values: u16x8<Self>, mask: mask16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn expand_merge_u16x8(self, values: u16x8<Self>, mask: mask16x8<Self>, merge: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn count_ones_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn count_zeros_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn swap_bytes_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn reverse_bits_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn add_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn saturating_add_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn sub_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn saturating_sub_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn saturating_neg_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn saturating_abs_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn mul_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn and_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn or_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn xor_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn not_u16x8(self, a: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn shl_u16x8(self, a: u16x8<Self>, shift: u32) -> u16x8<Self> {unimplemented!()}
fn shlv_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn shr_u16x8(self, a: u16x8<Self>, shift: u32) -> u16x8<Self> {unimplemented!()}
fn shrv_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn reduce_max_u16x8(self, a: u16x8<Self>) -> u16 {unimplemented!()}
fn reduce_min_u16x8(self, a: u16x8<Self>) -> u16 {unimplemented!()}
fn reduce_sum_u16x8(self, a: u16x8<Self>) -> u16 {unimplemented!()}
fn reduce_product_u16x8(self, a: u16x8<Self>) -> u16 {unimplemented!()}
fn max_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn min_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn clamp_u16x8(self, a: u16x8<Self>, b: u16x8<Self>, c: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn simd_eq_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_ne_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_lt_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_le_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_ge_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_gt_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn zip_low_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn zip_high_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn unzip_low_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn unzip_high_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn interleave_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> (u16x8<Self>, u16x8<Self>) {unimplemented!()}
fn deinterleave_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> (u16x8<Self>, u16x8<Self>) {unimplemented!()}
fn select_u16x8(self, a: mask16x8<Self>, b: u16x8<Self>, c: u16x8<Self>) -> u16x8<Self> {unimplemented!()}
fn combine_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u16x16<Self> {unimplemented!()}
fn load_four_interleaved_u16x8(self, src: &[u16; 32usize]) -> [u16x8<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_u16x8(self, vectors: [u16x8<Self>; 4usize], dest: &mut [u16; 32usize]) -> () {unimplemented!()}
fn widen_u16x8(self, a: u16x8<Self>) -> (u32x4<Self>, u32x4<Self>) {unimplemented!()}
fn widening_mul_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> (u32x4<Self>, u32x4<Self>) {unimplemented!()}
fn widening_add_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> (u32x4<Self>, u32x4<Self>) {unimplemented!()}
fn pairwise_widening_add_u16x8(self, a: u16x8<Self>) -> u32x4<Self> {unimplemented!()}
fn pairwise_dot_product_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u32x4<Self> {unimplemented!()}
fn narrow_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u8x16<Self> {unimplemented!()}
fn saturating_narrow_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u8x16<Self> {unimplemented!()}
fn relaxed_narrow_u16x8(self, a: u16x8<Self>, b: u16x8<Self>) -> u8x16<Self> {unimplemented!()}
fn splat_mask16x8(self, val: bool) -> mask16x8<Self> {unimplemented!()}
fn from_bitmask_mask16x8(self, bits: u64) -> mask16x8<Self> {unimplemented!()}
fn to_bitmask_mask16x8(self, a: mask16x8<Self>) -> u64 {unimplemented!()}
fn from_vector_mask16x8(self, vector: i16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn to_vector_mask16x8(self, a: mask16x8<Self>) -> i16x8<Self> {unimplemented!()}
fn set_mask16x8(self, a: &mut mask16x8<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask16x8<const OFFSET: usize>(self, a: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn rotate_elements_right_mask16x8<const OFFSET: usize>(self, a: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn and_mask16x8(self, a: mask16x8<Self>, b: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn or_mask16x8(self, a: mask16x8<Self>, b: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn xor_mask16x8(self, a: mask16x8<Self>, b: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn not_mask16x8(self, a: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn reverse_mask16x8(self, a: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn select_mask16x8(self, a: mask16x8<Self>, b: mask16x8<Self>, c: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_eq_mask16x8(self, a: mask16x8<Self>, b: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn simd_ne_mask16x8(self, a: mask16x8<Self>, b: mask16x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn any_true_mask16x8(self, a: mask16x8<Self>) -> bool {unimplemented!()}
fn all_true_mask16x8(self, a: mask16x8<Self>) -> bool {unimplemented!()}
fn any_false_mask16x8(self, a: mask16x8<Self>) -> bool {unimplemented!()}
fn all_false_mask16x8(self, a: mask16x8<Self>) -> bool {unimplemented!()}
fn combine_mask16x8(self, a: mask16x8<Self>, b: mask16x8<Self>) -> mask16x16<Self> {unimplemented!()}
fn widen_mask16x8(self, a: mask16x8<Self>) -> (mask32x4<Self>, mask32x4<Self>) {unimplemented!()}
fn narrow_mask16x8(self, a: mask16x8<Self>, b: mask16x8<Self>) -> mask8x16<Self> {unimplemented!()}
fn abs_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn splat_i32x4(self, val: i32) -> i32x4<Self> {unimplemented!()}
fn reverse_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn slide_i32x4<const SHIFT: usize>(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn slide_within_blocks_i32x4<const SHIFT: usize>(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i32x4(self, a: i32x4<Self>, indices: u8x16<Self>) -> i32x4<Self> {unimplemented!()}
fn swizzle_dyn_i32x4(self, a: i32x4<Self>, indices: u8x16<Self>) -> i32x4<Self> {unimplemented!()}
fn swizzle_dyn_precise_i32x4(self, a: i32x4<Self>, indices: u8x16<Self>) -> i32x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_i32x4(self, a: i32x4<Self>, b: i32x4<Self>, indices: u8x16<Self>) -> i32x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i32x4(self, a: i32x4<Self>, b: i32x4<Self>, indices: u8x16<Self>) -> i32x4<Self> {unimplemented!()}
fn compress_i32x4(self, values: i32x4<Self>, mask: mask32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn compress_merge_i32x4(self, values: i32x4<Self>, mask: mask32x4<Self>, merge: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn expand_i32x4(self, values: i32x4<Self>, mask: mask32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn expand_merge_i32x4(self, values: i32x4<Self>, mask: mask32x4<Self>, merge: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn count_ones_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn count_zeros_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn swap_bytes_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn reverse_bits_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn add_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn saturating_add_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn sub_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn saturating_sub_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn saturating_neg_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn saturating_abs_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn mul_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn and_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn or_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn xor_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn not_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn shl_i32x4(self, a: i32x4<Self>, shift: u32) -> i32x4<Self> {unimplemented!()}
fn shlv_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn shr_i32x4(self, a: i32x4<Self>, shift: u32) -> i32x4<Self> {unimplemented!()}
fn shrv_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn reduce_max_i32x4(self, a: i32x4<Self>) -> i32 {unimplemented!()}
fn reduce_min_i32x4(self, a: i32x4<Self>) -> i32 {unimplemented!()}
fn reduce_sum_i32x4(self, a: i32x4<Self>) -> i32 {unimplemented!()}
fn reduce_product_i32x4(self, a: i32x4<Self>) -> i32 {unimplemented!()}
fn max_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn min_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn clamp_i32x4(self, a: i32x4<Self>, b: i32x4<Self>, c: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn simd_eq_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_ne_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_lt_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_le_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_ge_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_gt_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn zip_low_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn zip_high_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn unzip_low_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn unzip_high_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn interleave_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> (i32x4<Self>, i32x4<Self>) {unimplemented!()}
fn deinterleave_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> (i32x4<Self>, i32x4<Self>) {unimplemented!()}
fn select_i32x4(self, a: mask32x4<Self>, b: i32x4<Self>, c: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn combine_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i32x8<Self> {unimplemented!()}
fn neg_i32x4(self, a: i32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn load_four_interleaved_i32x4(self, src: &[i32; 16usize]) -> [i32x4<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_i32x4(self, vectors: [i32x4<Self>; 4usize], dest: &mut [i32; 16usize]) -> () {unimplemented!()}
fn widen_i32x4(self, a: i32x4<Self>) -> (i64x2<Self>, i64x2<Self>) {unimplemented!()}
fn widening_mul_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> (i64x2<Self>, i64x2<Self>) {unimplemented!()}
fn widening_add_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> (i64x2<Self>, i64x2<Self>) {unimplemented!()}
fn pairwise_widening_add_i32x4(self, a: i32x4<Self>) -> i64x2<Self> {unimplemented!()}
fn pairwise_dot_product_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i64x2<Self> {unimplemented!()}
fn narrow_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i16x8<Self> {unimplemented!()}
fn saturating_narrow_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i16x8<Self> {unimplemented!()}
fn relaxed_narrow_i32x4(self, a: i32x4<Self>, b: i32x4<Self>) -> i16x8<Self> {unimplemented!()}
fn cvt_f32_i32x4(self, a: i32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn abs_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn splat_u32x4(self, val: u32) -> u32x4<Self> {unimplemented!()}
fn reverse_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn slide_u32x4<const SHIFT: usize>(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn slide_within_blocks_u32x4<const SHIFT: usize>(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u32x4(self, a: u32x4<Self>, indices: u8x16<Self>) -> u32x4<Self> {unimplemented!()}
fn swizzle_dyn_u32x4(self, a: u32x4<Self>, indices: u8x16<Self>) -> u32x4<Self> {unimplemented!()}
fn swizzle_dyn_precise_u32x4(self, a: u32x4<Self>, indices: u8x16<Self>) -> u32x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_u32x4(self, a: u32x4<Self>, b: u32x4<Self>, indices: u8x16<Self>) -> u32x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u32x4(self, a: u32x4<Self>, b: u32x4<Self>, indices: u8x16<Self>) -> u32x4<Self> {unimplemented!()}
fn compress_u32x4(self, values: u32x4<Self>, mask: mask32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn compress_merge_u32x4(self, values: u32x4<Self>, mask: mask32x4<Self>, merge: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn expand_u32x4(self, values: u32x4<Self>, mask: mask32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn expand_merge_u32x4(self, values: u32x4<Self>, mask: mask32x4<Self>, merge: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn count_ones_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn count_zeros_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn swap_bytes_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn reverse_bits_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn add_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn saturating_add_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn sub_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn saturating_sub_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn saturating_neg_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn saturating_abs_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn mul_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn and_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn or_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn xor_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn not_u32x4(self, a: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn shl_u32x4(self, a: u32x4<Self>, shift: u32) -> u32x4<Self> {unimplemented!()}
fn shlv_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn shr_u32x4(self, a: u32x4<Self>, shift: u32) -> u32x4<Self> {unimplemented!()}
fn shrv_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn reduce_max_u32x4(self, a: u32x4<Self>) -> u32 {unimplemented!()}
fn reduce_min_u32x4(self, a: u32x4<Self>) -> u32 {unimplemented!()}
fn reduce_sum_u32x4(self, a: u32x4<Self>) -> u32 {unimplemented!()}
fn reduce_product_u32x4(self, a: u32x4<Self>) -> u32 {unimplemented!()}
fn max_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn min_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn clamp_u32x4(self, a: u32x4<Self>, b: u32x4<Self>, c: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn simd_eq_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_ne_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_lt_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_le_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_ge_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_gt_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn zip_low_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn zip_high_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn unzip_low_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn unzip_high_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn interleave_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> (u32x4<Self>, u32x4<Self>) {unimplemented!()}
fn deinterleave_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> (u32x4<Self>, u32x4<Self>) {unimplemented!()}
fn select_u32x4(self, a: mask32x4<Self>, b: u32x4<Self>, c: u32x4<Self>) -> u32x4<Self> {unimplemented!()}
fn combine_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u32x8<Self> {unimplemented!()}
fn load_four_interleaved_u32x4(self, src: &[u32; 16usize]) -> [u32x4<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_u32x4(self, vectors: [u32x4<Self>; 4usize], dest: &mut [u32; 16usize]) -> () {unimplemented!()}
fn widen_u32x4(self, a: u32x4<Self>) -> (u64x2<Self>, u64x2<Self>) {unimplemented!()}
fn widening_mul_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> (u64x2<Self>, u64x2<Self>) {unimplemented!()}
fn widening_add_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> (u64x2<Self>, u64x2<Self>) {unimplemented!()}
fn pairwise_widening_add_u32x4(self, a: u32x4<Self>) -> u64x2<Self> {unimplemented!()}
fn pairwise_dot_product_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u64x2<Self> {unimplemented!()}
fn narrow_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u16x8<Self> {unimplemented!()}
fn saturating_narrow_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u16x8<Self> {unimplemented!()}
fn relaxed_narrow_u32x4(self, a: u32x4<Self>, b: u32x4<Self>) -> u16x8<Self> {unimplemented!()}
fn cvt_f32_u32x4(self, a: u32x4<Self>) -> f32x4<Self> {unimplemented!()}
fn splat_mask32x4(self, val: bool) -> mask32x4<Self> {unimplemented!()}
fn from_bitmask_mask32x4(self, bits: u64) -> mask32x4<Self> {unimplemented!()}
fn to_bitmask_mask32x4(self, a: mask32x4<Self>) -> u64 {unimplemented!()}
fn from_vector_mask32x4(self, vector: i32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn to_vector_mask32x4(self, a: mask32x4<Self>) -> i32x4<Self> {unimplemented!()}
fn set_mask32x4(self, a: &mut mask32x4<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask32x4<const OFFSET: usize>(self, a: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn rotate_elements_right_mask32x4<const OFFSET: usize>(self, a: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn and_mask32x4(self, a: mask32x4<Self>, b: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn or_mask32x4(self, a: mask32x4<Self>, b: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn xor_mask32x4(self, a: mask32x4<Self>, b: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn not_mask32x4(self, a: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn reverse_mask32x4(self, a: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn select_mask32x4(self, a: mask32x4<Self>, b: mask32x4<Self>, c: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_eq_mask32x4(self, a: mask32x4<Self>, b: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn simd_ne_mask32x4(self, a: mask32x4<Self>, b: mask32x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn any_true_mask32x4(self, a: mask32x4<Self>) -> bool {unimplemented!()}
fn all_true_mask32x4(self, a: mask32x4<Self>) -> bool {unimplemented!()}
fn any_false_mask32x4(self, a: mask32x4<Self>) -> bool {unimplemented!()}
fn all_false_mask32x4(self, a: mask32x4<Self>) -> bool {unimplemented!()}
fn combine_mask32x4(self, a: mask32x4<Self>, b: mask32x4<Self>) -> mask32x8<Self> {unimplemented!()}
fn widen_mask32x4(self, a: mask32x4<Self>) -> (mask64x2<Self>, mask64x2<Self>) {unimplemented!()}
fn narrow_mask32x4(self, a: mask32x4<Self>, b: mask32x4<Self>) -> mask16x8<Self> {unimplemented!()}
fn abs_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn splat_f64x2(self, val: f64) -> f64x2<Self> {unimplemented!()}
fn reverse_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn slide_f64x2<const SHIFT: usize>(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn slide_within_blocks_f64x2<const SHIFT: usize>(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_f64x2(self, a: f64x2<Self>, indices: u8x16<Self>) -> f64x2<Self> {unimplemented!()}
fn swizzle_dyn_f64x2(self, a: f64x2<Self>, indices: u8x16<Self>) -> f64x2<Self> {unimplemented!()}
fn swizzle_dyn_precise_f64x2(self, a: f64x2<Self>, indices: u8x16<Self>) -> f64x2<Self> {unimplemented!()}
fn concat_swizzle_dyn_f64x2(self, a: f64x2<Self>, b: f64x2<Self>, indices: u8x16<Self>) -> f64x2<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_f64x2(self, a: f64x2<Self>, b: f64x2<Self>, indices: u8x16<Self>) -> f64x2<Self> {unimplemented!()}
fn compress_f64x2(self, values: f64x2<Self>, mask: mask64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn compress_merge_f64x2(self, values: f64x2<Self>, mask: mask64x2<Self>, merge: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn expand_f64x2(self, values: f64x2<Self>, mask: mask64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn expand_merge_f64x2(self, values: f64x2<Self>, mask: mask64x2<Self>, merge: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn neg_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn sqrt_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn approximate_recip_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn add_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn sub_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn mul_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn div_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn copysign_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn reduce_max_f64x2(self, a: f64x2<Self>) -> f64 {unimplemented!()}
fn reduce_min_f64x2(self, a: f64x2<Self>) -> f64 {unimplemented!()}
fn reduce_max_precise_f64x2(self, a: f64x2<Self>) -> f64 {unimplemented!()}
fn reduce_min_precise_f64x2(self, a: f64x2<Self>) -> f64 {unimplemented!()}
fn reduce_sum_f64x2(self, a: f64x2<Self>) -> f64 {unimplemented!()}
fn reduce_product_f64x2(self, a: f64x2<Self>) -> f64 {unimplemented!()}
fn max_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn min_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn max_precise_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn min_precise_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn clamp_f64x2(self, a: f64x2<Self>, b: f64x2<Self>, c: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn simd_eq_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_ne_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_lt_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_le_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_ge_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_gt_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn zip_low_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn zip_high_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn unzip_low_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn unzip_high_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn interleave_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> (f64x2<Self>, f64x2<Self>) {unimplemented!()}
fn deinterleave_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> (f64x2<Self>, f64x2<Self>) {unimplemented!()}
fn mul_add_f64x2(self, a: f64x2<Self>, b: f64x2<Self>, c: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn mul_add_precise_f64x2(self, a: f64x2<Self>, b: f64x2<Self>, c: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn mul_sub_f64x2(self, a: f64x2<Self>, b: f64x2<Self>, c: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn mul_sub_precise_f64x2(self, a: f64x2<Self>, b: f64x2<Self>, c: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn floor_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn ceil_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn round_ties_even_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn round_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn fract_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn trunc_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn to_degrees_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn to_radians_f64x2(self, a: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn is_nan_f64x2(self, a: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn is_infinite_f64x2(self, a: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn is_finite_f64x2(self, a: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn is_subnormal_f64x2(self, a: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn is_normal_f64x2(self, a: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn is_sign_positive_f64x2(self, a: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn is_sign_negative_f64x2(self, a: f64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn select_f64x2(self, a: mask64x2<Self>, b: f64x2<Self>, c: f64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn combine_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f64x4<Self> {unimplemented!()}
fn load_four_interleaved_f64x2(self, src: &[f64; 8usize]) -> [f64x2<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_f64x2(self, vectors: [f64x2<Self>; 4usize], dest: &mut [f64; 8usize]) -> () {unimplemented!()}
fn narrow_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f32x4<Self> {unimplemented!()}
fn saturating_narrow_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f32x4<Self> {unimplemented!()}
fn relaxed_narrow_f64x2(self, a: f64x2<Self>, b: f64x2<Self>) -> f32x4<Self> {unimplemented!()}
fn cvt_u64_f64x2(self, a: f64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn cvt_u64_precise_f64x2(self, a: f64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn cvt_i64_f64x2(self, a: f64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn cvt_i64_precise_f64x2(self, a: f64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn abs_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn splat_i64x2(self, val: i64) -> i64x2<Self> {unimplemented!()}
fn reverse_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn slide_i64x2<const SHIFT: usize>(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn slide_within_blocks_i64x2<const SHIFT: usize>(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i64x2(self, a: i64x2<Self>, indices: u8x16<Self>) -> i64x2<Self> {unimplemented!()}
fn swizzle_dyn_i64x2(self, a: i64x2<Self>, indices: u8x16<Self>) -> i64x2<Self> {unimplemented!()}
fn swizzle_dyn_precise_i64x2(self, a: i64x2<Self>, indices: u8x16<Self>) -> i64x2<Self> {unimplemented!()}
fn concat_swizzle_dyn_i64x2(self, a: i64x2<Self>, b: i64x2<Self>, indices: u8x16<Self>) -> i64x2<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i64x2(self, a: i64x2<Self>, b: i64x2<Self>, indices: u8x16<Self>) -> i64x2<Self> {unimplemented!()}
fn compress_i64x2(self, values: i64x2<Self>, mask: mask64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn compress_merge_i64x2(self, values: i64x2<Self>, mask: mask64x2<Self>, merge: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn expand_i64x2(self, values: i64x2<Self>, mask: mask64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn expand_merge_i64x2(self, values: i64x2<Self>, mask: mask64x2<Self>, merge: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn count_ones_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn count_zeros_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn swap_bytes_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn reverse_bits_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn add_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn saturating_add_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn sub_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn saturating_sub_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn saturating_neg_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn saturating_abs_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn mul_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn and_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn or_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn xor_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn not_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn shl_i64x2(self, a: i64x2<Self>, shift: u32) -> i64x2<Self> {unimplemented!()}
fn shlv_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn shr_i64x2(self, a: i64x2<Self>, shift: u32) -> i64x2<Self> {unimplemented!()}
fn shrv_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn reduce_max_i64x2(self, a: i64x2<Self>) -> i64 {unimplemented!()}
fn reduce_min_i64x2(self, a: i64x2<Self>) -> i64 {unimplemented!()}
fn reduce_sum_i64x2(self, a: i64x2<Self>) -> i64 {unimplemented!()}
fn reduce_product_i64x2(self, a: i64x2<Self>) -> i64 {unimplemented!()}
fn max_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn min_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn clamp_i64x2(self, a: i64x2<Self>, b: i64x2<Self>, c: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn simd_eq_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_ne_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_lt_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_le_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_ge_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_gt_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn zip_low_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn zip_high_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn unzip_low_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn unzip_high_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn interleave_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> (i64x2<Self>, i64x2<Self>) {unimplemented!()}
fn deinterleave_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> (i64x2<Self>, i64x2<Self>) {unimplemented!()}
fn select_i64x2(self, a: mask64x2<Self>, b: i64x2<Self>, c: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn combine_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i64x4<Self> {unimplemented!()}
fn neg_i64x2(self, a: i64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn load_four_interleaved_i64x2(self, src: &[i64; 8usize]) -> [i64x2<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_i64x2(self, vectors: [i64x2<Self>; 4usize], dest: &mut [i64; 8usize]) -> () {unimplemented!()}
fn narrow_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i32x4<Self> {unimplemented!()}
fn saturating_narrow_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i32x4<Self> {unimplemented!()}
fn relaxed_narrow_i64x2(self, a: i64x2<Self>, b: i64x2<Self>) -> i32x4<Self> {unimplemented!()}
fn cvt_f64_i64x2(self, a: i64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn abs_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn splat_u64x2(self, val: u64) -> u64x2<Self> {unimplemented!()}
fn reverse_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn slide_u64x2<const SHIFT: usize>(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn slide_within_blocks_u64x2<const SHIFT: usize>(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u64x2(self, a: u64x2<Self>, indices: u8x16<Self>) -> u64x2<Self> {unimplemented!()}
fn swizzle_dyn_u64x2(self, a: u64x2<Self>, indices: u8x16<Self>) -> u64x2<Self> {unimplemented!()}
fn swizzle_dyn_precise_u64x2(self, a: u64x2<Self>, indices: u8x16<Self>) -> u64x2<Self> {unimplemented!()}
fn concat_swizzle_dyn_u64x2(self, a: u64x2<Self>, b: u64x2<Self>, indices: u8x16<Self>) -> u64x2<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u64x2(self, a: u64x2<Self>, b: u64x2<Self>, indices: u8x16<Self>) -> u64x2<Self> {unimplemented!()}
fn compress_u64x2(self, values: u64x2<Self>, mask: mask64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn compress_merge_u64x2(self, values: u64x2<Self>, mask: mask64x2<Self>, merge: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn expand_u64x2(self, values: u64x2<Self>, mask: mask64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn expand_merge_u64x2(self, values: u64x2<Self>, mask: mask64x2<Self>, merge: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn count_ones_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn count_zeros_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn swap_bytes_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn reverse_bits_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn add_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn saturating_add_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn sub_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn saturating_sub_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn saturating_neg_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn saturating_abs_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn mul_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn and_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn or_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn xor_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn not_u64x2(self, a: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn shl_u64x2(self, a: u64x2<Self>, shift: u32) -> u64x2<Self> {unimplemented!()}
fn shlv_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn shr_u64x2(self, a: u64x2<Self>, shift: u32) -> u64x2<Self> {unimplemented!()}
fn shrv_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn reduce_max_u64x2(self, a: u64x2<Self>) -> u64 {unimplemented!()}
fn reduce_min_u64x2(self, a: u64x2<Self>) -> u64 {unimplemented!()}
fn reduce_sum_u64x2(self, a: u64x2<Self>) -> u64 {unimplemented!()}
fn reduce_product_u64x2(self, a: u64x2<Self>) -> u64 {unimplemented!()}
fn max_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn min_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn clamp_u64x2(self, a: u64x2<Self>, b: u64x2<Self>, c: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn simd_eq_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_ne_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_lt_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_le_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_ge_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_gt_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn zip_low_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn zip_high_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn unzip_low_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn unzip_high_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn interleave_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> (u64x2<Self>, u64x2<Self>) {unimplemented!()}
fn deinterleave_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> (u64x2<Self>, u64x2<Self>) {unimplemented!()}
fn select_u64x2(self, a: mask64x2<Self>, b: u64x2<Self>, c: u64x2<Self>) -> u64x2<Self> {unimplemented!()}
fn combine_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u64x4<Self> {unimplemented!()}
fn load_four_interleaved_u64x2(self, src: &[u64; 8usize]) -> [u64x2<Self>; 4usize] {unimplemented!()}
fn store_four_interleaved_u64x2(self, vectors: [u64x2<Self>; 4usize], dest: &mut [u64; 8usize]) -> () {unimplemented!()}
fn narrow_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u32x4<Self> {unimplemented!()}
fn saturating_narrow_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u32x4<Self> {unimplemented!()}
fn relaxed_narrow_u64x2(self, a: u64x2<Self>, b: u64x2<Self>) -> u32x4<Self> {unimplemented!()}
fn cvt_f64_u64x2(self, a: u64x2<Self>) -> f64x2<Self> {unimplemented!()}
fn splat_mask64x2(self, val: bool) -> mask64x2<Self> {unimplemented!()}
fn from_bitmask_mask64x2(self, bits: u64) -> mask64x2<Self> {unimplemented!()}
fn to_bitmask_mask64x2(self, a: mask64x2<Self>) -> u64 {unimplemented!()}
fn from_vector_mask64x2(self, vector: i64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn to_vector_mask64x2(self, a: mask64x2<Self>) -> i64x2<Self> {unimplemented!()}
fn set_mask64x2(self, a: &mut mask64x2<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask64x2<const OFFSET: usize>(self, a: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn rotate_elements_right_mask64x2<const OFFSET: usize>(self, a: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn and_mask64x2(self, a: mask64x2<Self>, b: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn or_mask64x2(self, a: mask64x2<Self>, b: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn xor_mask64x2(self, a: mask64x2<Self>, b: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn not_mask64x2(self, a: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn reverse_mask64x2(self, a: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn select_mask64x2(self, a: mask64x2<Self>, b: mask64x2<Self>, c: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_eq_mask64x2(self, a: mask64x2<Self>, b: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn simd_ne_mask64x2(self, a: mask64x2<Self>, b: mask64x2<Self>) -> mask64x2<Self> {unimplemented!()}
fn any_true_mask64x2(self, a: mask64x2<Self>) -> bool {unimplemented!()}
fn all_true_mask64x2(self, a: mask64x2<Self>) -> bool {unimplemented!()}
fn any_false_mask64x2(self, a: mask64x2<Self>) -> bool {unimplemented!()}
fn all_false_mask64x2(self, a: mask64x2<Self>) -> bool {unimplemented!()}
fn combine_mask64x2(self, a: mask64x2<Self>, b: mask64x2<Self>) -> mask64x4<Self> {unimplemented!()}
fn narrow_mask64x2(self, a: mask64x2<Self>, b: mask64x2<Self>) -> mask32x4<Self> {unimplemented!()}
fn abs_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn splat_f32x8(self, val: f32) -> f32x8<Self> {unimplemented!()}
fn reverse_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn slide_f32x8<const SHIFT: usize>(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn slide_within_blocks_f32x8<const SHIFT: usize>(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_f32x8(self, a: f32x8<Self>, indices: u8x32<Self>) -> f32x8<Self> {unimplemented!()}
fn swizzle_dyn_f32x8(self, a: f32x8<Self>, indices: u8x32<Self>) -> f32x8<Self> {unimplemented!()}
fn swizzle_dyn_precise_f32x8(self, a: f32x8<Self>, indices: u8x32<Self>) -> f32x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_f32x8(self, a: f32x8<Self>, b: f32x8<Self>, indices: u8x32<Self>) -> f32x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_f32x8(self, a: f32x8<Self>, b: f32x8<Self>, indices: u8x32<Self>) -> f32x8<Self> {unimplemented!()}
fn compress_f32x8(self, values: f32x8<Self>, mask: mask32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn compress_merge_f32x8(self, values: f32x8<Self>, mask: mask32x8<Self>, merge: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn expand_f32x8(self, values: f32x8<Self>, mask: mask32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn expand_merge_f32x8(self, values: f32x8<Self>, mask: mask32x8<Self>, merge: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn neg_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn sqrt_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn approximate_recip_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn add_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn sub_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn mul_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn div_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn copysign_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn reduce_max_f32x8(self, a: f32x8<Self>) -> f32 {unimplemented!()}
fn reduce_min_f32x8(self, a: f32x8<Self>) -> f32 {unimplemented!()}
fn reduce_max_precise_f32x8(self, a: f32x8<Self>) -> f32 {unimplemented!()}
fn reduce_min_precise_f32x8(self, a: f32x8<Self>) -> f32 {unimplemented!()}
fn reduce_sum_f32x8(self, a: f32x8<Self>) -> f32 {unimplemented!()}
fn reduce_product_f32x8(self, a: f32x8<Self>) -> f32 {unimplemented!()}
fn max_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn min_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn max_precise_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn min_precise_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn clamp_f32x8(self, a: f32x8<Self>, b: f32x8<Self>, c: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn simd_eq_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_ne_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_lt_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_le_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_ge_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_gt_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn zip_low_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn zip_high_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn unzip_low_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn unzip_high_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn interleave_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> (f32x8<Self>, f32x8<Self>) {unimplemented!()}
fn deinterleave_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> (f32x8<Self>, f32x8<Self>) {unimplemented!()}
fn mul_add_f32x8(self, a: f32x8<Self>, b: f32x8<Self>, c: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn mul_add_precise_f32x8(self, a: f32x8<Self>, b: f32x8<Self>, c: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn mul_sub_f32x8(self, a: f32x8<Self>, b: f32x8<Self>, c: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn mul_sub_precise_f32x8(self, a: f32x8<Self>, b: f32x8<Self>, c: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn floor_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn ceil_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn round_ties_even_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn round_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn fract_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn trunc_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn to_degrees_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn to_radians_f32x8(self, a: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn is_nan_f32x8(self, a: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn is_infinite_f32x8(self, a: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn is_finite_f32x8(self, a: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn is_subnormal_f32x8(self, a: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn is_normal_f32x8(self, a: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn is_sign_positive_f32x8(self, a: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn is_sign_negative_f32x8(self, a: f32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn select_f32x8(self, a: mask32x8<Self>, b: f32x8<Self>, c: f32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn combine_f32x8(self, a: f32x8<Self>, b: f32x8<Self>) -> f32x16<Self> {unimplemented!()}
fn split_f32x8(self, a: f32x8<Self>) -> (f32x4<Self>, f32x4<Self>) {unimplemented!()}
fn widen_f32x8(self, a: f32x8<Self>) -> (f64x4<Self>, f64x4<Self>) {unimplemented!()}
fn cvt_u32_f32x8(self, a: f32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn cvt_u32_precise_f32x8(self, a: f32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn cvt_i32_f32x8(self, a: f32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn cvt_i32_precise_f32x8(self, a: f32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn abs_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn splat_i8x32(self, val: i8) -> i8x32<Self> {unimplemented!()}
fn reverse_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn slide_i8x32<const SHIFT: usize>(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn slide_within_blocks_i8x32<const SHIFT: usize>(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i8x32(self, a: i8x32<Self>, indices: u8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn swizzle_dyn_i8x32(self, a: i8x32<Self>, indices: u8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn swizzle_dyn_precise_i8x32(self, a: i8x32<Self>, indices: u8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn concat_swizzle_dyn_i8x32(self, a: i8x32<Self>, b: i8x32<Self>, indices: u8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i8x32(self, a: i8x32<Self>, b: i8x32<Self>, indices: u8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn compress_i8x32(self, values: i8x32<Self>, mask: mask8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn compress_merge_i8x32(self, values: i8x32<Self>, mask: mask8x32<Self>, merge: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn expand_i8x32(self, values: i8x32<Self>, mask: mask8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn expand_merge_i8x32(self, values: i8x32<Self>, mask: mask8x32<Self>, merge: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn count_ones_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn count_zeros_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn swap_bytes_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn reverse_bits_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn add_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn saturating_add_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn sub_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn saturating_sub_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn saturating_neg_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn saturating_abs_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn mul_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn and_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn or_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn xor_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn not_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn shl_i8x32(self, a: i8x32<Self>, shift: u32) -> i8x32<Self> {unimplemented!()}
fn shlv_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn shr_i8x32(self, a: i8x32<Self>, shift: u32) -> i8x32<Self> {unimplemented!()}
fn shrv_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn reduce_max_i8x32(self, a: i8x32<Self>) -> i8 {unimplemented!()}
fn reduce_min_i8x32(self, a: i8x32<Self>) -> i8 {unimplemented!()}
fn reduce_sum_i8x32(self, a: i8x32<Self>) -> i8 {unimplemented!()}
fn reduce_product_i8x32(self, a: i8x32<Self>) -> i8 {unimplemented!()}
fn max_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn min_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn clamp_i8x32(self, a: i8x32<Self>, b: i8x32<Self>, c: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn simd_eq_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_ne_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_lt_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_le_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_ge_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_gt_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn zip_low_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn zip_high_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn unzip_low_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn unzip_high_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn interleave_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> (i8x32<Self>, i8x32<Self>) {unimplemented!()}
fn deinterleave_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> (i8x32<Self>, i8x32<Self>) {unimplemented!()}
fn select_i8x32(self, a: mask8x32<Self>, b: i8x32<Self>, c: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn combine_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i8x64<Self> {unimplemented!()}
fn split_i8x32(self, a: i8x32<Self>) -> (i8x16<Self>, i8x16<Self>) {unimplemented!()}
fn neg_i8x32(self, a: i8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn widen_i8x32(self, a: i8x32<Self>) -> (i16x16<Self>, i16x16<Self>) {unimplemented!()}
fn widening_mul_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> (i16x16<Self>, i16x16<Self>) {unimplemented!()}
fn widening_add_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> (i16x16<Self>, i16x16<Self>) {unimplemented!()}
fn pairwise_widening_add_i8x32(self, a: i8x32<Self>) -> i16x16<Self> {unimplemented!()}
fn pairwise_dot_product_i8x32(self, a: i8x32<Self>, b: i8x32<Self>) -> i16x16<Self> {unimplemented!()}
fn abs_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn splat_u8x32(self, val: u8) -> u8x32<Self> {unimplemented!()}
fn reverse_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn slide_u8x32<const SHIFT: usize>(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn slide_within_blocks_u8x32<const SHIFT: usize>(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u8x32(self, a: u8x32<Self>, indices: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn swizzle_dyn_u8x32(self, a: u8x32<Self>, indices: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn swizzle_dyn_precise_u8x32(self, a: u8x32<Self>, indices: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn concat_swizzle_dyn_u8x32(self, a: u8x32<Self>, b: u8x32<Self>, indices: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u8x32(self, a: u8x32<Self>, b: u8x32<Self>, indices: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn compress_u8x32(self, values: u8x32<Self>, mask: mask8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn compress_merge_u8x32(self, values: u8x32<Self>, mask: mask8x32<Self>, merge: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn expand_u8x32(self, values: u8x32<Self>, mask: mask8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn expand_merge_u8x32(self, values: u8x32<Self>, mask: mask8x32<Self>, merge: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn count_ones_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn count_zeros_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn swap_bytes_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn reverse_bits_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn add_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn saturating_add_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn sub_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn saturating_sub_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn saturating_neg_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn saturating_abs_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn mul_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn and_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn or_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn xor_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn not_u8x32(self, a: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn shl_u8x32(self, a: u8x32<Self>, shift: u32) -> u8x32<Self> {unimplemented!()}
fn shlv_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn shr_u8x32(self, a: u8x32<Self>, shift: u32) -> u8x32<Self> {unimplemented!()}
fn shrv_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn reduce_max_u8x32(self, a: u8x32<Self>) -> u8 {unimplemented!()}
fn reduce_min_u8x32(self, a: u8x32<Self>) -> u8 {unimplemented!()}
fn reduce_sum_u8x32(self, a: u8x32<Self>) -> u8 {unimplemented!()}
fn reduce_product_u8x32(self, a: u8x32<Self>) -> u8 {unimplemented!()}
fn max_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn min_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn clamp_u8x32(self, a: u8x32<Self>, b: u8x32<Self>, c: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn simd_eq_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_ne_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_lt_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_le_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_ge_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_gt_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn zip_low_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn zip_high_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn unzip_low_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn unzip_high_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn interleave_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> (u8x32<Self>, u8x32<Self>) {unimplemented!()}
fn deinterleave_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> (u8x32<Self>, u8x32<Self>) {unimplemented!()}
fn select_u8x32(self, a: mask8x32<Self>, b: u8x32<Self>, c: u8x32<Self>) -> u8x32<Self> {unimplemented!()}
fn combine_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u8x64<Self> {unimplemented!()}
fn split_u8x32(self, a: u8x32<Self>) -> (u8x16<Self>, u8x16<Self>) {unimplemented!()}
fn widen_u8x32(self, a: u8x32<Self>) -> (u16x16<Self>, u16x16<Self>) {unimplemented!()}
fn widening_mul_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> (u16x16<Self>, u16x16<Self>) {unimplemented!()}
fn widening_add_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> (u16x16<Self>, u16x16<Self>) {unimplemented!()}
fn pairwise_widening_add_u8x32(self, a: u8x32<Self>) -> u16x16<Self> {unimplemented!()}
fn pairwise_dot_product_u8x32(self, a: u8x32<Self>, b: u8x32<Self>) -> u16x16<Self> {unimplemented!()}
fn splat_mask8x32(self, val: bool) -> mask8x32<Self> {unimplemented!()}
fn from_bitmask_mask8x32(self, bits: u64) -> mask8x32<Self> {unimplemented!()}
fn to_bitmask_mask8x32(self, a: mask8x32<Self>) -> u64 {unimplemented!()}
fn from_vector_mask8x32(self, vector: i8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn to_vector_mask8x32(self, a: mask8x32<Self>) -> i8x32<Self> {unimplemented!()}
fn set_mask8x32(self, a: &mut mask8x32<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask8x32<const OFFSET: usize>(self, a: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn rotate_elements_right_mask8x32<const OFFSET: usize>(self, a: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn and_mask8x32(self, a: mask8x32<Self>, b: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn or_mask8x32(self, a: mask8x32<Self>, b: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn xor_mask8x32(self, a: mask8x32<Self>, b: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn not_mask8x32(self, a: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn reverse_mask8x32(self, a: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn select_mask8x32(self, a: mask8x32<Self>, b: mask8x32<Self>, c: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_eq_mask8x32(self, a: mask8x32<Self>, b: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn simd_ne_mask8x32(self, a: mask8x32<Self>, b: mask8x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn any_true_mask8x32(self, a: mask8x32<Self>) -> bool {unimplemented!()}
fn all_true_mask8x32(self, a: mask8x32<Self>) -> bool {unimplemented!()}
fn any_false_mask8x32(self, a: mask8x32<Self>) -> bool {unimplemented!()}
fn all_false_mask8x32(self, a: mask8x32<Self>) -> bool {unimplemented!()}
fn combine_mask8x32(self, a: mask8x32<Self>, b: mask8x32<Self>) -> mask8x64<Self> {unimplemented!()}
fn split_mask8x32(self, a: mask8x32<Self>) -> (mask8x16<Self>, mask8x16<Self>) {unimplemented!()}
fn widen_mask8x32(self, a: mask8x32<Self>) -> (mask16x16<Self>, mask16x16<Self>) {unimplemented!()}
fn abs_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn splat_i16x16(self, val: i16) -> i16x16<Self> {unimplemented!()}
fn reverse_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn slide_i16x16<const SHIFT: usize>(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn slide_within_blocks_i16x16<const SHIFT: usize>(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i16x16(self, a: i16x16<Self>, indices: u8x32<Self>) -> i16x16<Self> {unimplemented!()}
fn swizzle_dyn_i16x16(self, a: i16x16<Self>, indices: u8x32<Self>) -> i16x16<Self> {unimplemented!()}
fn swizzle_dyn_precise_i16x16(self, a: i16x16<Self>, indices: u8x32<Self>) -> i16x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_i16x16(self, a: i16x16<Self>, b: i16x16<Self>, indices: u8x32<Self>) -> i16x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i16x16(self, a: i16x16<Self>, b: i16x16<Self>, indices: u8x32<Self>) -> i16x16<Self> {unimplemented!()}
fn compress_i16x16(self, values: i16x16<Self>, mask: mask16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn compress_merge_i16x16(self, values: i16x16<Self>, mask: mask16x16<Self>, merge: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn expand_i16x16(self, values: i16x16<Self>, mask: mask16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn expand_merge_i16x16(self, values: i16x16<Self>, mask: mask16x16<Self>, merge: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn count_ones_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn count_zeros_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn swap_bytes_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn reverse_bits_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn add_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn saturating_add_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn sub_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn saturating_sub_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn saturating_neg_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn saturating_abs_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn mul_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn and_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn or_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn xor_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn not_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn shl_i16x16(self, a: i16x16<Self>, shift: u32) -> i16x16<Self> {unimplemented!()}
fn shlv_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn shr_i16x16(self, a: i16x16<Self>, shift: u32) -> i16x16<Self> {unimplemented!()}
fn shrv_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn reduce_max_i16x16(self, a: i16x16<Self>) -> i16 {unimplemented!()}
fn reduce_min_i16x16(self, a: i16x16<Self>) -> i16 {unimplemented!()}
fn reduce_sum_i16x16(self, a: i16x16<Self>) -> i16 {unimplemented!()}
fn reduce_product_i16x16(self, a: i16x16<Self>) -> i16 {unimplemented!()}
fn max_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn min_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn clamp_i16x16(self, a: i16x16<Self>, b: i16x16<Self>, c: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn simd_eq_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_ne_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_lt_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_le_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_ge_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_gt_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn zip_low_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn zip_high_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn unzip_low_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn unzip_high_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn interleave_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> (i16x16<Self>, i16x16<Self>) {unimplemented!()}
fn deinterleave_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> (i16x16<Self>, i16x16<Self>) {unimplemented!()}
fn select_i16x16(self, a: mask16x16<Self>, b: i16x16<Self>, c: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn combine_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i16x32<Self> {unimplemented!()}
fn split_i16x16(self, a: i16x16<Self>) -> (i16x8<Self>, i16x8<Self>) {unimplemented!()}
fn neg_i16x16(self, a: i16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn widen_i16x16(self, a: i16x16<Self>) -> (i32x8<Self>, i32x8<Self>) {unimplemented!()}
fn widening_mul_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> (i32x8<Self>, i32x8<Self>) {unimplemented!()}
fn widening_add_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> (i32x8<Self>, i32x8<Self>) {unimplemented!()}
fn pairwise_widening_add_i16x16(self, a: i16x16<Self>) -> i32x8<Self> {unimplemented!()}
fn pairwise_dot_product_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i32x8<Self> {unimplemented!()}
fn narrow_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i8x32<Self> {unimplemented!()}
fn saturating_narrow_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i8x32<Self> {unimplemented!()}
fn relaxed_narrow_i16x16(self, a: i16x16<Self>, b: i16x16<Self>) -> i8x32<Self> {unimplemented!()}
fn abs_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn splat_u16x16(self, val: u16) -> u16x16<Self> {unimplemented!()}
fn reverse_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn slide_u16x16<const SHIFT: usize>(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn slide_within_blocks_u16x16<const SHIFT: usize>(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u16x16(self, a: u16x16<Self>, indices: u8x32<Self>) -> u16x16<Self> {unimplemented!()}
fn swizzle_dyn_u16x16(self, a: u16x16<Self>, indices: u8x32<Self>) -> u16x16<Self> {unimplemented!()}
fn swizzle_dyn_precise_u16x16(self, a: u16x16<Self>, indices: u8x32<Self>) -> u16x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_u16x16(self, a: u16x16<Self>, b: u16x16<Self>, indices: u8x32<Self>) -> u16x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u16x16(self, a: u16x16<Self>, b: u16x16<Self>, indices: u8x32<Self>) -> u16x16<Self> {unimplemented!()}
fn compress_u16x16(self, values: u16x16<Self>, mask: mask16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn compress_merge_u16x16(self, values: u16x16<Self>, mask: mask16x16<Self>, merge: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn expand_u16x16(self, values: u16x16<Self>, mask: mask16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn expand_merge_u16x16(self, values: u16x16<Self>, mask: mask16x16<Self>, merge: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn count_ones_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn count_zeros_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn swap_bytes_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn reverse_bits_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn add_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn saturating_add_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn sub_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn saturating_sub_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn saturating_neg_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn saturating_abs_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn mul_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn and_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn or_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn xor_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn not_u16x16(self, a: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn shl_u16x16(self, a: u16x16<Self>, shift: u32) -> u16x16<Self> {unimplemented!()}
fn shlv_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn shr_u16x16(self, a: u16x16<Self>, shift: u32) -> u16x16<Self> {unimplemented!()}
fn shrv_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn reduce_max_u16x16(self, a: u16x16<Self>) -> u16 {unimplemented!()}
fn reduce_min_u16x16(self, a: u16x16<Self>) -> u16 {unimplemented!()}
fn reduce_sum_u16x16(self, a: u16x16<Self>) -> u16 {unimplemented!()}
fn reduce_product_u16x16(self, a: u16x16<Self>) -> u16 {unimplemented!()}
fn max_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn min_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn clamp_u16x16(self, a: u16x16<Self>, b: u16x16<Self>, c: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn simd_eq_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_ne_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_lt_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_le_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_ge_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_gt_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn zip_low_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn zip_high_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn unzip_low_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn unzip_high_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn interleave_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> (u16x16<Self>, u16x16<Self>) {unimplemented!()}
fn deinterleave_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> (u16x16<Self>, u16x16<Self>) {unimplemented!()}
fn select_u16x16(self, a: mask16x16<Self>, b: u16x16<Self>, c: u16x16<Self>) -> u16x16<Self> {unimplemented!()}
fn combine_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u16x32<Self> {unimplemented!()}
fn split_u16x16(self, a: u16x16<Self>) -> (u16x8<Self>, u16x8<Self>) {unimplemented!()}
fn widen_u16x16(self, a: u16x16<Self>) -> (u32x8<Self>, u32x8<Self>) {unimplemented!()}
fn widening_mul_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> (u32x8<Self>, u32x8<Self>) {unimplemented!()}
fn widening_add_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> (u32x8<Self>, u32x8<Self>) {unimplemented!()}
fn pairwise_widening_add_u16x16(self, a: u16x16<Self>) -> u32x8<Self> {unimplemented!()}
fn pairwise_dot_product_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u32x8<Self> {unimplemented!()}
fn narrow_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u8x32<Self> {unimplemented!()}
fn saturating_narrow_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u8x32<Self> {unimplemented!()}
fn relaxed_narrow_u16x16(self, a: u16x16<Self>, b: u16x16<Self>) -> u8x32<Self> {unimplemented!()}
fn splat_mask16x16(self, val: bool) -> mask16x16<Self> {unimplemented!()}
fn from_bitmask_mask16x16(self, bits: u64) -> mask16x16<Self> {unimplemented!()}
fn to_bitmask_mask16x16(self, a: mask16x16<Self>) -> u64 {unimplemented!()}
fn from_vector_mask16x16(self, vector: i16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn to_vector_mask16x16(self, a: mask16x16<Self>) -> i16x16<Self> {unimplemented!()}
fn set_mask16x16(self, a: &mut mask16x16<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask16x16<const OFFSET: usize>(self, a: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn rotate_elements_right_mask16x16<const OFFSET: usize>(self, a: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn and_mask16x16(self, a: mask16x16<Self>, b: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn or_mask16x16(self, a: mask16x16<Self>, b: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn xor_mask16x16(self, a: mask16x16<Self>, b: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn not_mask16x16(self, a: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn reverse_mask16x16(self, a: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn select_mask16x16(self, a: mask16x16<Self>, b: mask16x16<Self>, c: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_eq_mask16x16(self, a: mask16x16<Self>, b: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn simd_ne_mask16x16(self, a: mask16x16<Self>, b: mask16x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn any_true_mask16x16(self, a: mask16x16<Self>) -> bool {unimplemented!()}
fn all_true_mask16x16(self, a: mask16x16<Self>) -> bool {unimplemented!()}
fn any_false_mask16x16(self, a: mask16x16<Self>) -> bool {unimplemented!()}
fn all_false_mask16x16(self, a: mask16x16<Self>) -> bool {unimplemented!()}
fn combine_mask16x16(self, a: mask16x16<Self>, b: mask16x16<Self>) -> mask16x32<Self> {unimplemented!()}
fn split_mask16x16(self, a: mask16x16<Self>) -> (mask16x8<Self>, mask16x8<Self>) {unimplemented!()}
fn widen_mask16x16(self, a: mask16x16<Self>) -> (mask32x8<Self>, mask32x8<Self>) {unimplemented!()}
fn narrow_mask16x16(self, a: mask16x16<Self>, b: mask16x16<Self>) -> mask8x32<Self> {unimplemented!()}
fn abs_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn splat_i32x8(self, val: i32) -> i32x8<Self> {unimplemented!()}
fn reverse_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn slide_i32x8<const SHIFT: usize>(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn slide_within_blocks_i32x8<const SHIFT: usize>(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i32x8(self, a: i32x8<Self>, indices: u8x32<Self>) -> i32x8<Self> {unimplemented!()}
fn swizzle_dyn_i32x8(self, a: i32x8<Self>, indices: u8x32<Self>) -> i32x8<Self> {unimplemented!()}
fn swizzle_dyn_precise_i32x8(self, a: i32x8<Self>, indices: u8x32<Self>) -> i32x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_i32x8(self, a: i32x8<Self>, b: i32x8<Self>, indices: u8x32<Self>) -> i32x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i32x8(self, a: i32x8<Self>, b: i32x8<Self>, indices: u8x32<Self>) -> i32x8<Self> {unimplemented!()}
fn compress_i32x8(self, values: i32x8<Self>, mask: mask32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn compress_merge_i32x8(self, values: i32x8<Self>, mask: mask32x8<Self>, merge: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn expand_i32x8(self, values: i32x8<Self>, mask: mask32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn expand_merge_i32x8(self, values: i32x8<Self>, mask: mask32x8<Self>, merge: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn count_ones_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn count_zeros_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn swap_bytes_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn reverse_bits_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn add_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn saturating_add_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn sub_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn saturating_sub_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn saturating_neg_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn saturating_abs_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn mul_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn and_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn or_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn xor_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn not_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn shl_i32x8(self, a: i32x8<Self>, shift: u32) -> i32x8<Self> {unimplemented!()}
fn shlv_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn shr_i32x8(self, a: i32x8<Self>, shift: u32) -> i32x8<Self> {unimplemented!()}
fn shrv_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn reduce_max_i32x8(self, a: i32x8<Self>) -> i32 {unimplemented!()}
fn reduce_min_i32x8(self, a: i32x8<Self>) -> i32 {unimplemented!()}
fn reduce_sum_i32x8(self, a: i32x8<Self>) -> i32 {unimplemented!()}
fn reduce_product_i32x8(self, a: i32x8<Self>) -> i32 {unimplemented!()}
fn max_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn min_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn clamp_i32x8(self, a: i32x8<Self>, b: i32x8<Self>, c: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn simd_eq_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_ne_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_lt_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_le_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_ge_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_gt_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn zip_low_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn zip_high_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn unzip_low_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn unzip_high_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn interleave_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> (i32x8<Self>, i32x8<Self>) {unimplemented!()}
fn deinterleave_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> (i32x8<Self>, i32x8<Self>) {unimplemented!()}
fn select_i32x8(self, a: mask32x8<Self>, b: i32x8<Self>, c: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn combine_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i32x16<Self> {unimplemented!()}
fn split_i32x8(self, a: i32x8<Self>) -> (i32x4<Self>, i32x4<Self>) {unimplemented!()}
fn neg_i32x8(self, a: i32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn widen_i32x8(self, a: i32x8<Self>) -> (i64x4<Self>, i64x4<Self>) {unimplemented!()}
fn widening_mul_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> (i64x4<Self>, i64x4<Self>) {unimplemented!()}
fn widening_add_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> (i64x4<Self>, i64x4<Self>) {unimplemented!()}
fn pairwise_widening_add_i32x8(self, a: i32x8<Self>) -> i64x4<Self> {unimplemented!()}
fn pairwise_dot_product_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i64x4<Self> {unimplemented!()}
fn narrow_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i16x16<Self> {unimplemented!()}
fn saturating_narrow_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i16x16<Self> {unimplemented!()}
fn relaxed_narrow_i32x8(self, a: i32x8<Self>, b: i32x8<Self>) -> i16x16<Self> {unimplemented!()}
fn cvt_f32_i32x8(self, a: i32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn abs_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn splat_u32x8(self, val: u32) -> u32x8<Self> {unimplemented!()}
fn reverse_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn slide_u32x8<const SHIFT: usize>(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn slide_within_blocks_u32x8<const SHIFT: usize>(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u32x8(self, a: u32x8<Self>, indices: u8x32<Self>) -> u32x8<Self> {unimplemented!()}
fn swizzle_dyn_u32x8(self, a: u32x8<Self>, indices: u8x32<Self>) -> u32x8<Self> {unimplemented!()}
fn swizzle_dyn_precise_u32x8(self, a: u32x8<Self>, indices: u8x32<Self>) -> u32x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_u32x8(self, a: u32x8<Self>, b: u32x8<Self>, indices: u8x32<Self>) -> u32x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u32x8(self, a: u32x8<Self>, b: u32x8<Self>, indices: u8x32<Self>) -> u32x8<Self> {unimplemented!()}
fn compress_u32x8(self, values: u32x8<Self>, mask: mask32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn compress_merge_u32x8(self, values: u32x8<Self>, mask: mask32x8<Self>, merge: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn expand_u32x8(self, values: u32x8<Self>, mask: mask32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn expand_merge_u32x8(self, values: u32x8<Self>, mask: mask32x8<Self>, merge: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn count_ones_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn count_zeros_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn swap_bytes_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn reverse_bits_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn add_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn saturating_add_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn sub_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn saturating_sub_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn saturating_neg_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn saturating_abs_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn mul_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn and_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn or_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn xor_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn not_u32x8(self, a: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn shl_u32x8(self, a: u32x8<Self>, shift: u32) -> u32x8<Self> {unimplemented!()}
fn shlv_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn shr_u32x8(self, a: u32x8<Self>, shift: u32) -> u32x8<Self> {unimplemented!()}
fn shrv_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn reduce_max_u32x8(self, a: u32x8<Self>) -> u32 {unimplemented!()}
fn reduce_min_u32x8(self, a: u32x8<Self>) -> u32 {unimplemented!()}
fn reduce_sum_u32x8(self, a: u32x8<Self>) -> u32 {unimplemented!()}
fn reduce_product_u32x8(self, a: u32x8<Self>) -> u32 {unimplemented!()}
fn max_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn min_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn clamp_u32x8(self, a: u32x8<Self>, b: u32x8<Self>, c: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn simd_eq_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_ne_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_lt_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_le_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_ge_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_gt_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn zip_low_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn zip_high_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn unzip_low_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn unzip_high_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn interleave_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> (u32x8<Self>, u32x8<Self>) {unimplemented!()}
fn deinterleave_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> (u32x8<Self>, u32x8<Self>) {unimplemented!()}
fn select_u32x8(self, a: mask32x8<Self>, b: u32x8<Self>, c: u32x8<Self>) -> u32x8<Self> {unimplemented!()}
fn combine_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u32x16<Self> {unimplemented!()}
fn split_u32x8(self, a: u32x8<Self>) -> (u32x4<Self>, u32x4<Self>) {unimplemented!()}
fn widen_u32x8(self, a: u32x8<Self>) -> (u64x4<Self>, u64x4<Self>) {unimplemented!()}
fn widening_mul_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> (u64x4<Self>, u64x4<Self>) {unimplemented!()}
fn widening_add_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> (u64x4<Self>, u64x4<Self>) {unimplemented!()}
fn pairwise_widening_add_u32x8(self, a: u32x8<Self>) -> u64x4<Self> {unimplemented!()}
fn pairwise_dot_product_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u64x4<Self> {unimplemented!()}
fn narrow_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u16x16<Self> {unimplemented!()}
fn saturating_narrow_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u16x16<Self> {unimplemented!()}
fn relaxed_narrow_u32x8(self, a: u32x8<Self>, b: u32x8<Self>) -> u16x16<Self> {unimplemented!()}
fn cvt_f32_u32x8(self, a: u32x8<Self>) -> f32x8<Self> {unimplemented!()}
fn splat_mask32x8(self, val: bool) -> mask32x8<Self> {unimplemented!()}
fn from_bitmask_mask32x8(self, bits: u64) -> mask32x8<Self> {unimplemented!()}
fn to_bitmask_mask32x8(self, a: mask32x8<Self>) -> u64 {unimplemented!()}
fn from_vector_mask32x8(self, vector: i32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn to_vector_mask32x8(self, a: mask32x8<Self>) -> i32x8<Self> {unimplemented!()}
fn set_mask32x8(self, a: &mut mask32x8<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask32x8<const OFFSET: usize>(self, a: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn rotate_elements_right_mask32x8<const OFFSET: usize>(self, a: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn and_mask32x8(self, a: mask32x8<Self>, b: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn or_mask32x8(self, a: mask32x8<Self>, b: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn xor_mask32x8(self, a: mask32x8<Self>, b: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn not_mask32x8(self, a: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn reverse_mask32x8(self, a: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn select_mask32x8(self, a: mask32x8<Self>, b: mask32x8<Self>, c: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_eq_mask32x8(self, a: mask32x8<Self>, b: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn simd_ne_mask32x8(self, a: mask32x8<Self>, b: mask32x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn any_true_mask32x8(self, a: mask32x8<Self>) -> bool {unimplemented!()}
fn all_true_mask32x8(self, a: mask32x8<Self>) -> bool {unimplemented!()}
fn any_false_mask32x8(self, a: mask32x8<Self>) -> bool {unimplemented!()}
fn all_false_mask32x8(self, a: mask32x8<Self>) -> bool {unimplemented!()}
fn combine_mask32x8(self, a: mask32x8<Self>, b: mask32x8<Self>) -> mask32x16<Self> {unimplemented!()}
fn split_mask32x8(self, a: mask32x8<Self>) -> (mask32x4<Self>, mask32x4<Self>) {unimplemented!()}
fn widen_mask32x8(self, a: mask32x8<Self>) -> (mask64x4<Self>, mask64x4<Self>) {unimplemented!()}
fn narrow_mask32x8(self, a: mask32x8<Self>, b: mask32x8<Self>) -> mask16x16<Self> {unimplemented!()}
fn abs_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn splat_f64x4(self, val: f64) -> f64x4<Self> {unimplemented!()}
fn reverse_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn slide_f64x4<const SHIFT: usize>(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn slide_within_blocks_f64x4<const SHIFT: usize>(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_f64x4(self, a: f64x4<Self>, indices: u8x32<Self>) -> f64x4<Self> {unimplemented!()}
fn swizzle_dyn_f64x4(self, a: f64x4<Self>, indices: u8x32<Self>) -> f64x4<Self> {unimplemented!()}
fn swizzle_dyn_precise_f64x4(self, a: f64x4<Self>, indices: u8x32<Self>) -> f64x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_f64x4(self, a: f64x4<Self>, b: f64x4<Self>, indices: u8x32<Self>) -> f64x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_f64x4(self, a: f64x4<Self>, b: f64x4<Self>, indices: u8x32<Self>) -> f64x4<Self> {unimplemented!()}
fn compress_f64x4(self, values: f64x4<Self>, mask: mask64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn compress_merge_f64x4(self, values: f64x4<Self>, mask: mask64x4<Self>, merge: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn expand_f64x4(self, values: f64x4<Self>, mask: mask64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn expand_merge_f64x4(self, values: f64x4<Self>, mask: mask64x4<Self>, merge: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn neg_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn sqrt_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn approximate_recip_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn add_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn sub_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn mul_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn div_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn copysign_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn reduce_max_f64x4(self, a: f64x4<Self>) -> f64 {unimplemented!()}
fn reduce_min_f64x4(self, a: f64x4<Self>) -> f64 {unimplemented!()}
fn reduce_max_precise_f64x4(self, a: f64x4<Self>) -> f64 {unimplemented!()}
fn reduce_min_precise_f64x4(self, a: f64x4<Self>) -> f64 {unimplemented!()}
fn reduce_sum_f64x4(self, a: f64x4<Self>) -> f64 {unimplemented!()}
fn reduce_product_f64x4(self, a: f64x4<Self>) -> f64 {unimplemented!()}
fn max_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn min_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn max_precise_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn min_precise_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn clamp_f64x4(self, a: f64x4<Self>, b: f64x4<Self>, c: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn simd_eq_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_ne_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_lt_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_le_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_ge_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_gt_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn zip_low_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn zip_high_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn unzip_low_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn unzip_high_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn interleave_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> (f64x4<Self>, f64x4<Self>) {unimplemented!()}
fn deinterleave_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> (f64x4<Self>, f64x4<Self>) {unimplemented!()}
fn mul_add_f64x4(self, a: f64x4<Self>, b: f64x4<Self>, c: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn mul_add_precise_f64x4(self, a: f64x4<Self>, b: f64x4<Self>, c: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn mul_sub_f64x4(self, a: f64x4<Self>, b: f64x4<Self>, c: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn mul_sub_precise_f64x4(self, a: f64x4<Self>, b: f64x4<Self>, c: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn floor_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn ceil_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn round_ties_even_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn round_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn fract_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn trunc_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn to_degrees_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn to_radians_f64x4(self, a: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn is_nan_f64x4(self, a: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn is_infinite_f64x4(self, a: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn is_finite_f64x4(self, a: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn is_subnormal_f64x4(self, a: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn is_normal_f64x4(self, a: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn is_sign_positive_f64x4(self, a: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn is_sign_negative_f64x4(self, a: f64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn select_f64x4(self, a: mask64x4<Self>, b: f64x4<Self>, c: f64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn combine_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f64x8<Self> {unimplemented!()}
fn split_f64x4(self, a: f64x4<Self>) -> (f64x2<Self>, f64x2<Self>) {unimplemented!()}
fn narrow_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f32x8<Self> {unimplemented!()}
fn saturating_narrow_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f32x8<Self> {unimplemented!()}
fn relaxed_narrow_f64x4(self, a: f64x4<Self>, b: f64x4<Self>) -> f32x8<Self> {unimplemented!()}
fn cvt_u64_f64x4(self, a: f64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn cvt_u64_precise_f64x4(self, a: f64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn cvt_i64_f64x4(self, a: f64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn cvt_i64_precise_f64x4(self, a: f64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn abs_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn splat_i64x4(self, val: i64) -> i64x4<Self> {unimplemented!()}
fn reverse_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn slide_i64x4<const SHIFT: usize>(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn slide_within_blocks_i64x4<const SHIFT: usize>(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i64x4(self, a: i64x4<Self>, indices: u8x32<Self>) -> i64x4<Self> {unimplemented!()}
fn swizzle_dyn_i64x4(self, a: i64x4<Self>, indices: u8x32<Self>) -> i64x4<Self> {unimplemented!()}
fn swizzle_dyn_precise_i64x4(self, a: i64x4<Self>, indices: u8x32<Self>) -> i64x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_i64x4(self, a: i64x4<Self>, b: i64x4<Self>, indices: u8x32<Self>) -> i64x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i64x4(self, a: i64x4<Self>, b: i64x4<Self>, indices: u8x32<Self>) -> i64x4<Self> {unimplemented!()}
fn compress_i64x4(self, values: i64x4<Self>, mask: mask64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn compress_merge_i64x4(self, values: i64x4<Self>, mask: mask64x4<Self>, merge: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn expand_i64x4(self, values: i64x4<Self>, mask: mask64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn expand_merge_i64x4(self, values: i64x4<Self>, mask: mask64x4<Self>, merge: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn count_ones_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn count_zeros_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn swap_bytes_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn reverse_bits_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn add_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn saturating_add_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn sub_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn saturating_sub_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn saturating_neg_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn saturating_abs_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn mul_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn and_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn or_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn xor_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn not_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn shl_i64x4(self, a: i64x4<Self>, shift: u32) -> i64x4<Self> {unimplemented!()}
fn shlv_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn shr_i64x4(self, a: i64x4<Self>, shift: u32) -> i64x4<Self> {unimplemented!()}
fn shrv_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn reduce_max_i64x4(self, a: i64x4<Self>) -> i64 {unimplemented!()}
fn reduce_min_i64x4(self, a: i64x4<Self>) -> i64 {unimplemented!()}
fn reduce_sum_i64x4(self, a: i64x4<Self>) -> i64 {unimplemented!()}
fn reduce_product_i64x4(self, a: i64x4<Self>) -> i64 {unimplemented!()}
fn max_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn min_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn clamp_i64x4(self, a: i64x4<Self>, b: i64x4<Self>, c: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn simd_eq_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_ne_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_lt_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_le_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_ge_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_gt_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn zip_low_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn zip_high_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn unzip_low_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn unzip_high_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn interleave_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> (i64x4<Self>, i64x4<Self>) {unimplemented!()}
fn deinterleave_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> (i64x4<Self>, i64x4<Self>) {unimplemented!()}
fn select_i64x4(self, a: mask64x4<Self>, b: i64x4<Self>, c: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn combine_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i64x8<Self> {unimplemented!()}
fn split_i64x4(self, a: i64x4<Self>) -> (i64x2<Self>, i64x2<Self>) {unimplemented!()}
fn neg_i64x4(self, a: i64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn narrow_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i32x8<Self> {unimplemented!()}
fn saturating_narrow_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i32x8<Self> {unimplemented!()}
fn relaxed_narrow_i64x4(self, a: i64x4<Self>, b: i64x4<Self>) -> i32x8<Self> {unimplemented!()}
fn cvt_f64_i64x4(self, a: i64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn abs_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn splat_u64x4(self, val: u64) -> u64x4<Self> {unimplemented!()}
fn reverse_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn slide_u64x4<const SHIFT: usize>(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn slide_within_blocks_u64x4<const SHIFT: usize>(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u64x4(self, a: u64x4<Self>, indices: u8x32<Self>) -> u64x4<Self> {unimplemented!()}
fn swizzle_dyn_u64x4(self, a: u64x4<Self>, indices: u8x32<Self>) -> u64x4<Self> {unimplemented!()}
fn swizzle_dyn_precise_u64x4(self, a: u64x4<Self>, indices: u8x32<Self>) -> u64x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_u64x4(self, a: u64x4<Self>, b: u64x4<Self>, indices: u8x32<Self>) -> u64x4<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u64x4(self, a: u64x4<Self>, b: u64x4<Self>, indices: u8x32<Self>) -> u64x4<Self> {unimplemented!()}
fn compress_u64x4(self, values: u64x4<Self>, mask: mask64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn compress_merge_u64x4(self, values: u64x4<Self>, mask: mask64x4<Self>, merge: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn expand_u64x4(self, values: u64x4<Self>, mask: mask64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn expand_merge_u64x4(self, values: u64x4<Self>, mask: mask64x4<Self>, merge: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn count_ones_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn count_zeros_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn swap_bytes_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn reverse_bits_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn add_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn saturating_add_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn sub_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn saturating_sub_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn saturating_neg_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn saturating_abs_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn mul_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn and_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn or_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn xor_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn not_u64x4(self, a: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn shl_u64x4(self, a: u64x4<Self>, shift: u32) -> u64x4<Self> {unimplemented!()}
fn shlv_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn shr_u64x4(self, a: u64x4<Self>, shift: u32) -> u64x4<Self> {unimplemented!()}
fn shrv_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn reduce_max_u64x4(self, a: u64x4<Self>) -> u64 {unimplemented!()}
fn reduce_min_u64x4(self, a: u64x4<Self>) -> u64 {unimplemented!()}
fn reduce_sum_u64x4(self, a: u64x4<Self>) -> u64 {unimplemented!()}
fn reduce_product_u64x4(self, a: u64x4<Self>) -> u64 {unimplemented!()}
fn max_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn min_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn clamp_u64x4(self, a: u64x4<Self>, b: u64x4<Self>, c: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn simd_eq_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_ne_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_lt_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_le_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_ge_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_gt_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn zip_low_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn zip_high_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn unzip_low_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn unzip_high_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn interleave_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> (u64x4<Self>, u64x4<Self>) {unimplemented!()}
fn deinterleave_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> (u64x4<Self>, u64x4<Self>) {unimplemented!()}
fn select_u64x4(self, a: mask64x4<Self>, b: u64x4<Self>, c: u64x4<Self>) -> u64x4<Self> {unimplemented!()}
fn combine_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u64x8<Self> {unimplemented!()}
fn split_u64x4(self, a: u64x4<Self>) -> (u64x2<Self>, u64x2<Self>) {unimplemented!()}
fn narrow_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u32x8<Self> {unimplemented!()}
fn saturating_narrow_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u32x8<Self> {unimplemented!()}
fn relaxed_narrow_u64x4(self, a: u64x4<Self>, b: u64x4<Self>) -> u32x8<Self> {unimplemented!()}
fn cvt_f64_u64x4(self, a: u64x4<Self>) -> f64x4<Self> {unimplemented!()}
fn splat_mask64x4(self, val: bool) -> mask64x4<Self> {unimplemented!()}
fn from_bitmask_mask64x4(self, bits: u64) -> mask64x4<Self> {unimplemented!()}
fn to_bitmask_mask64x4(self, a: mask64x4<Self>) -> u64 {unimplemented!()}
fn from_vector_mask64x4(self, vector: i64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn to_vector_mask64x4(self, a: mask64x4<Self>) -> i64x4<Self> {unimplemented!()}
fn set_mask64x4(self, a: &mut mask64x4<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask64x4<const OFFSET: usize>(self, a: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn rotate_elements_right_mask64x4<const OFFSET: usize>(self, a: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn and_mask64x4(self, a: mask64x4<Self>, b: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn or_mask64x4(self, a: mask64x4<Self>, b: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn xor_mask64x4(self, a: mask64x4<Self>, b: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn not_mask64x4(self, a: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn reverse_mask64x4(self, a: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn select_mask64x4(self, a: mask64x4<Self>, b: mask64x4<Self>, c: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_eq_mask64x4(self, a: mask64x4<Self>, b: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn simd_ne_mask64x4(self, a: mask64x4<Self>, b: mask64x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn any_true_mask64x4(self, a: mask64x4<Self>) -> bool {unimplemented!()}
fn all_true_mask64x4(self, a: mask64x4<Self>) -> bool {unimplemented!()}
fn any_false_mask64x4(self, a: mask64x4<Self>) -> bool {unimplemented!()}
fn all_false_mask64x4(self, a: mask64x4<Self>) -> bool {unimplemented!()}
fn combine_mask64x4(self, a: mask64x4<Self>, b: mask64x4<Self>) -> mask64x8<Self> {unimplemented!()}
fn split_mask64x4(self, a: mask64x4<Self>) -> (mask64x2<Self>, mask64x2<Self>) {unimplemented!()}
fn narrow_mask64x4(self, a: mask64x4<Self>, b: mask64x4<Self>) -> mask32x8<Self> {unimplemented!()}
fn abs_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn splat_f32x16(self, val: f32) -> f32x16<Self> {unimplemented!()}
fn reverse_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn slide_f32x16<const SHIFT: usize>(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn slide_within_blocks_f32x16<const SHIFT: usize>(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_f32x16(self, a: f32x16<Self>, indices: u8x64<Self>) -> f32x16<Self> {unimplemented!()}
fn swizzle_dyn_f32x16(self, a: f32x16<Self>, indices: u8x64<Self>) -> f32x16<Self> {unimplemented!()}
fn swizzle_dyn_precise_f32x16(self, a: f32x16<Self>, indices: u8x64<Self>) -> f32x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_f32x16(self, a: f32x16<Self>, b: f32x16<Self>, indices: u8x64<Self>) -> f32x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_f32x16(self, a: f32x16<Self>, b: f32x16<Self>, indices: u8x64<Self>) -> f32x16<Self> {unimplemented!()}
fn compress_f32x16(self, values: f32x16<Self>, mask: mask32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn compress_merge_f32x16(self, values: f32x16<Self>, mask: mask32x16<Self>, merge: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn expand_f32x16(self, values: f32x16<Self>, mask: mask32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn expand_merge_f32x16(self, values: f32x16<Self>, mask: mask32x16<Self>, merge: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn neg_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn sqrt_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn approximate_recip_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn add_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn sub_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn mul_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn div_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn copysign_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn reduce_max_f32x16(self, a: f32x16<Self>) -> f32 {unimplemented!()}
fn reduce_min_f32x16(self, a: f32x16<Self>) -> f32 {unimplemented!()}
fn reduce_max_precise_f32x16(self, a: f32x16<Self>) -> f32 {unimplemented!()}
fn reduce_min_precise_f32x16(self, a: f32x16<Self>) -> f32 {unimplemented!()}
fn reduce_sum_f32x16(self, a: f32x16<Self>) -> f32 {unimplemented!()}
fn reduce_product_f32x16(self, a: f32x16<Self>) -> f32 {unimplemented!()}
fn max_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn min_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn max_precise_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn min_precise_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn clamp_f32x16(self, a: f32x16<Self>, b: f32x16<Self>, c: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn simd_eq_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_ne_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_lt_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_le_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_ge_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_gt_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn zip_low_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn zip_high_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn unzip_low_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn unzip_high_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn interleave_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> (f32x16<Self>, f32x16<Self>) {unimplemented!()}
fn deinterleave_f32x16(self, a: f32x16<Self>, b: f32x16<Self>) -> (f32x16<Self>, f32x16<Self>) {unimplemented!()}
fn mul_add_f32x16(self, a: f32x16<Self>, b: f32x16<Self>, c: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn mul_add_precise_f32x16(self, a: f32x16<Self>, b: f32x16<Self>, c: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn mul_sub_f32x16(self, a: f32x16<Self>, b: f32x16<Self>, c: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn mul_sub_precise_f32x16(self, a: f32x16<Self>, b: f32x16<Self>, c: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn floor_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn ceil_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn round_ties_even_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn round_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn fract_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn trunc_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn to_degrees_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn to_radians_f32x16(self, a: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn is_nan_f32x16(self, a: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn is_infinite_f32x16(self, a: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn is_finite_f32x16(self, a: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn is_subnormal_f32x16(self, a: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn is_normal_f32x16(self, a: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn is_sign_positive_f32x16(self, a: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn is_sign_negative_f32x16(self, a: f32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn select_f32x16(self, a: mask32x16<Self>, b: f32x16<Self>, c: f32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn split_f32x16(self, a: f32x16<Self>) -> (f32x8<Self>, f32x8<Self>) {unimplemented!()}
fn widen_f32x16(self, a: f32x16<Self>) -> (f64x8<Self>, f64x8<Self>) {unimplemented!()}
fn cvt_u32_f32x16(self, a: f32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn cvt_u32_precise_f32x16(self, a: f32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn cvt_i32_f32x16(self, a: f32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn cvt_i32_precise_f32x16(self, a: f32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn abs_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn splat_i8x64(self, val: i8) -> i8x64<Self> {unimplemented!()}
fn reverse_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn slide_i8x64<const SHIFT: usize>(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn slide_within_blocks_i8x64<const SHIFT: usize>(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i8x64(self, a: i8x64<Self>, indices: u8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn swizzle_dyn_i8x64(self, a: i8x64<Self>, indices: u8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn swizzle_dyn_precise_i8x64(self, a: i8x64<Self>, indices: u8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn concat_swizzle_dyn_i8x64(self, a: i8x64<Self>, b: i8x64<Self>, indices: u8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i8x64(self, a: i8x64<Self>, b: i8x64<Self>, indices: u8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn compress_i8x64(self, values: i8x64<Self>, mask: mask8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn compress_merge_i8x64(self, values: i8x64<Self>, mask: mask8x64<Self>, merge: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn expand_i8x64(self, values: i8x64<Self>, mask: mask8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn expand_merge_i8x64(self, values: i8x64<Self>, mask: mask8x64<Self>, merge: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn count_ones_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn count_zeros_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn swap_bytes_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn reverse_bits_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn add_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn saturating_add_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn sub_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn saturating_sub_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn saturating_neg_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn saturating_abs_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn mul_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn and_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn or_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn xor_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn not_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn shl_i8x64(self, a: i8x64<Self>, shift: u32) -> i8x64<Self> {unimplemented!()}
fn shlv_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn shr_i8x64(self, a: i8x64<Self>, shift: u32) -> i8x64<Self> {unimplemented!()}
fn shrv_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn reduce_max_i8x64(self, a: i8x64<Self>) -> i8 {unimplemented!()}
fn reduce_min_i8x64(self, a: i8x64<Self>) -> i8 {unimplemented!()}
fn reduce_sum_i8x64(self, a: i8x64<Self>) -> i8 {unimplemented!()}
fn reduce_product_i8x64(self, a: i8x64<Self>) -> i8 {unimplemented!()}
fn max_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn min_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn clamp_i8x64(self, a: i8x64<Self>, b: i8x64<Self>, c: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn simd_eq_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_ne_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_lt_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_le_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_ge_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_gt_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn zip_low_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn zip_high_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn unzip_low_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn unzip_high_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn interleave_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> (i8x64<Self>, i8x64<Self>) {unimplemented!()}
fn deinterleave_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> (i8x64<Self>, i8x64<Self>) {unimplemented!()}
fn select_i8x64(self, a: mask8x64<Self>, b: i8x64<Self>, c: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn split_i8x64(self, a: i8x64<Self>) -> (i8x32<Self>, i8x32<Self>) {unimplemented!()}
fn neg_i8x64(self, a: i8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn widen_i8x64(self, a: i8x64<Self>) -> (i16x32<Self>, i16x32<Self>) {unimplemented!()}
fn widening_mul_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> (i16x32<Self>, i16x32<Self>) {unimplemented!()}
fn widening_add_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> (i16x32<Self>, i16x32<Self>) {unimplemented!()}
fn pairwise_widening_add_i8x64(self, a: i8x64<Self>) -> i16x32<Self> {unimplemented!()}
fn pairwise_dot_product_i8x64(self, a: i8x64<Self>, b: i8x64<Self>) -> i16x32<Self> {unimplemented!()}
fn abs_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn splat_u8x64(self, val: u8) -> u8x64<Self> {unimplemented!()}
fn reverse_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn slide_u8x64<const SHIFT: usize>(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn slide_within_blocks_u8x64<const SHIFT: usize>(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u8x64(self, a: u8x64<Self>, indices: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn swizzle_dyn_u8x64(self, a: u8x64<Self>, indices: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn swizzle_dyn_precise_u8x64(self, a: u8x64<Self>, indices: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn concat_swizzle_dyn_u8x64(self, a: u8x64<Self>, b: u8x64<Self>, indices: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u8x64(self, a: u8x64<Self>, b: u8x64<Self>, indices: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn compress_u8x64(self, values: u8x64<Self>, mask: mask8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn compress_merge_u8x64(self, values: u8x64<Self>, mask: mask8x64<Self>, merge: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn expand_u8x64(self, values: u8x64<Self>, mask: mask8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn expand_merge_u8x64(self, values: u8x64<Self>, mask: mask8x64<Self>, merge: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn count_ones_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn count_zeros_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn swap_bytes_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn reverse_bits_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn add_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn saturating_add_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn sub_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn saturating_sub_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn saturating_neg_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn saturating_abs_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn mul_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn and_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn or_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn xor_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn not_u8x64(self, a: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn shl_u8x64(self, a: u8x64<Self>, shift: u32) -> u8x64<Self> {unimplemented!()}
fn shlv_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn shr_u8x64(self, a: u8x64<Self>, shift: u32) -> u8x64<Self> {unimplemented!()}
fn shrv_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn reduce_max_u8x64(self, a: u8x64<Self>) -> u8 {unimplemented!()}
fn reduce_min_u8x64(self, a: u8x64<Self>) -> u8 {unimplemented!()}
fn reduce_sum_u8x64(self, a: u8x64<Self>) -> u8 {unimplemented!()}
fn reduce_product_u8x64(self, a: u8x64<Self>) -> u8 {unimplemented!()}
fn max_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn min_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn clamp_u8x64(self, a: u8x64<Self>, b: u8x64<Self>, c: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn simd_eq_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_ne_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_lt_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_le_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_ge_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_gt_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn zip_low_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn zip_high_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn unzip_low_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn unzip_high_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn interleave_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> (u8x64<Self>, u8x64<Self>) {unimplemented!()}
fn deinterleave_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> (u8x64<Self>, u8x64<Self>) {unimplemented!()}
fn select_u8x64(self, a: mask8x64<Self>, b: u8x64<Self>, c: u8x64<Self>) -> u8x64<Self> {unimplemented!()}
fn split_u8x64(self, a: u8x64<Self>) -> (u8x32<Self>, u8x32<Self>) {unimplemented!()}
fn widen_u8x64(self, a: u8x64<Self>) -> (u16x32<Self>, u16x32<Self>) {unimplemented!()}
fn widening_mul_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> (u16x32<Self>, u16x32<Self>) {unimplemented!()}
fn widening_add_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> (u16x32<Self>, u16x32<Self>) {unimplemented!()}
fn pairwise_widening_add_u8x64(self, a: u8x64<Self>) -> u16x32<Self> {unimplemented!()}
fn pairwise_dot_product_u8x64(self, a: u8x64<Self>, b: u8x64<Self>) -> u16x32<Self> {unimplemented!()}
fn splat_mask8x64(self, val: bool) -> mask8x64<Self> {unimplemented!()}
fn from_bitmask_mask8x64(self, bits: u64) -> mask8x64<Self> {unimplemented!()}
fn to_bitmask_mask8x64(self, a: mask8x64<Self>) -> u64 {unimplemented!()}
fn from_vector_mask8x64(self, vector: i8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn to_vector_mask8x64(self, a: mask8x64<Self>) -> i8x64<Self> {unimplemented!()}
fn set_mask8x64(self, a: &mut mask8x64<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask8x64<const OFFSET: usize>(self, a: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn rotate_elements_right_mask8x64<const OFFSET: usize>(self, a: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn and_mask8x64(self, a: mask8x64<Self>, b: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn or_mask8x64(self, a: mask8x64<Self>, b: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn xor_mask8x64(self, a: mask8x64<Self>, b: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn not_mask8x64(self, a: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn reverse_mask8x64(self, a: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn select_mask8x64(self, a: mask8x64<Self>, b: mask8x64<Self>, c: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_eq_mask8x64(self, a: mask8x64<Self>, b: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn simd_ne_mask8x64(self, a: mask8x64<Self>, b: mask8x64<Self>) -> mask8x64<Self> {unimplemented!()}
fn any_true_mask8x64(self, a: mask8x64<Self>) -> bool {unimplemented!()}
fn all_true_mask8x64(self, a: mask8x64<Self>) -> bool {unimplemented!()}
fn any_false_mask8x64(self, a: mask8x64<Self>) -> bool {unimplemented!()}
fn all_false_mask8x64(self, a: mask8x64<Self>) -> bool {unimplemented!()}
fn split_mask8x64(self, a: mask8x64<Self>) -> (mask8x32<Self>, mask8x32<Self>) {unimplemented!()}
fn widen_mask8x64(self, a: mask8x64<Self>) -> (mask16x32<Self>, mask16x32<Self>) {unimplemented!()}
fn abs_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn splat_i16x32(self, val: i16) -> i16x32<Self> {unimplemented!()}
fn reverse_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn slide_i16x32<const SHIFT: usize>(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn slide_within_blocks_i16x32<const SHIFT: usize>(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i16x32(self, a: i16x32<Self>, indices: u8x64<Self>) -> i16x32<Self> {unimplemented!()}
fn swizzle_dyn_i16x32(self, a: i16x32<Self>, indices: u8x64<Self>) -> i16x32<Self> {unimplemented!()}
fn swizzle_dyn_precise_i16x32(self, a: i16x32<Self>, indices: u8x64<Self>) -> i16x32<Self> {unimplemented!()}
fn concat_swizzle_dyn_i16x32(self, a: i16x32<Self>, b: i16x32<Self>, indices: u8x64<Self>) -> i16x32<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i16x32(self, a: i16x32<Self>, b: i16x32<Self>, indices: u8x64<Self>) -> i16x32<Self> {unimplemented!()}
fn compress_i16x32(self, values: i16x32<Self>, mask: mask16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn compress_merge_i16x32(self, values: i16x32<Self>, mask: mask16x32<Self>, merge: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn expand_i16x32(self, values: i16x32<Self>, mask: mask16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn expand_merge_i16x32(self, values: i16x32<Self>, mask: mask16x32<Self>, merge: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn count_ones_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn count_zeros_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn swap_bytes_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn reverse_bits_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn add_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn saturating_add_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn sub_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn saturating_sub_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn saturating_neg_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn saturating_abs_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn mul_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn and_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn or_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn xor_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn not_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn shl_i16x32(self, a: i16x32<Self>, shift: u32) -> i16x32<Self> {unimplemented!()}
fn shlv_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn shr_i16x32(self, a: i16x32<Self>, shift: u32) -> i16x32<Self> {unimplemented!()}
fn shrv_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn reduce_max_i16x32(self, a: i16x32<Self>) -> i16 {unimplemented!()}
fn reduce_min_i16x32(self, a: i16x32<Self>) -> i16 {unimplemented!()}
fn reduce_sum_i16x32(self, a: i16x32<Self>) -> i16 {unimplemented!()}
fn reduce_product_i16x32(self, a: i16x32<Self>) -> i16 {unimplemented!()}
fn max_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn min_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn clamp_i16x32(self, a: i16x32<Self>, b: i16x32<Self>, c: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn simd_eq_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_ne_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_lt_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_le_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_ge_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_gt_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn zip_low_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn zip_high_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn unzip_low_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn unzip_high_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn interleave_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> (i16x32<Self>, i16x32<Self>) {unimplemented!()}
fn deinterleave_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> (i16x32<Self>, i16x32<Self>) {unimplemented!()}
fn select_i16x32(self, a: mask16x32<Self>, b: i16x32<Self>, c: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn split_i16x32(self, a: i16x32<Self>) -> (i16x16<Self>, i16x16<Self>) {unimplemented!()}
fn neg_i16x32(self, a: i16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn widen_i16x32(self, a: i16x32<Self>) -> (i32x16<Self>, i32x16<Self>) {unimplemented!()}
fn widening_mul_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> (i32x16<Self>, i32x16<Self>) {unimplemented!()}
fn widening_add_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> (i32x16<Self>, i32x16<Self>) {unimplemented!()}
fn pairwise_widening_add_i16x32(self, a: i16x32<Self>) -> i32x16<Self> {unimplemented!()}
fn pairwise_dot_product_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i32x16<Self> {unimplemented!()}
fn narrow_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i8x64<Self> {unimplemented!()}
fn saturating_narrow_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i8x64<Self> {unimplemented!()}
fn relaxed_narrow_i16x32(self, a: i16x32<Self>, b: i16x32<Self>) -> i8x64<Self> {unimplemented!()}
fn abs_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn splat_u16x32(self, val: u16) -> u16x32<Self> {unimplemented!()}
fn reverse_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn slide_u16x32<const SHIFT: usize>(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn slide_within_blocks_u16x32<const SHIFT: usize>(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u16x32(self, a: u16x32<Self>, indices: u8x64<Self>) -> u16x32<Self> {unimplemented!()}
fn swizzle_dyn_u16x32(self, a: u16x32<Self>, indices: u8x64<Self>) -> u16x32<Self> {unimplemented!()}
fn swizzle_dyn_precise_u16x32(self, a: u16x32<Self>, indices: u8x64<Self>) -> u16x32<Self> {unimplemented!()}
fn concat_swizzle_dyn_u16x32(self, a: u16x32<Self>, b: u16x32<Self>, indices: u8x64<Self>) -> u16x32<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u16x32(self, a: u16x32<Self>, b: u16x32<Self>, indices: u8x64<Self>) -> u16x32<Self> {unimplemented!()}
fn compress_u16x32(self, values: u16x32<Self>, mask: mask16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn compress_merge_u16x32(self, values: u16x32<Self>, mask: mask16x32<Self>, merge: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn expand_u16x32(self, values: u16x32<Self>, mask: mask16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn expand_merge_u16x32(self, values: u16x32<Self>, mask: mask16x32<Self>, merge: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn count_ones_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn count_zeros_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn swap_bytes_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn reverse_bits_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn add_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn saturating_add_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn sub_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn saturating_sub_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn saturating_neg_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn saturating_abs_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn mul_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn and_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn or_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn xor_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn not_u16x32(self, a: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn shl_u16x32(self, a: u16x32<Self>, shift: u32) -> u16x32<Self> {unimplemented!()}
fn shlv_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn shr_u16x32(self, a: u16x32<Self>, shift: u32) -> u16x32<Self> {unimplemented!()}
fn shrv_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn reduce_max_u16x32(self, a: u16x32<Self>) -> u16 {unimplemented!()}
fn reduce_min_u16x32(self, a: u16x32<Self>) -> u16 {unimplemented!()}
fn reduce_sum_u16x32(self, a: u16x32<Self>) -> u16 {unimplemented!()}
fn reduce_product_u16x32(self, a: u16x32<Self>) -> u16 {unimplemented!()}
fn max_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn min_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn clamp_u16x32(self, a: u16x32<Self>, b: u16x32<Self>, c: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn simd_eq_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_ne_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_lt_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_le_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_ge_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_gt_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn zip_low_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn zip_high_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn unzip_low_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn unzip_high_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn interleave_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> (u16x32<Self>, u16x32<Self>) {unimplemented!()}
fn deinterleave_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> (u16x32<Self>, u16x32<Self>) {unimplemented!()}
fn select_u16x32(self, a: mask16x32<Self>, b: u16x32<Self>, c: u16x32<Self>) -> u16x32<Self> {unimplemented!()}
fn split_u16x32(self, a: u16x32<Self>) -> (u16x16<Self>, u16x16<Self>) {unimplemented!()}
fn widen_u16x32(self, a: u16x32<Self>) -> (u32x16<Self>, u32x16<Self>) {unimplemented!()}
fn widening_mul_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> (u32x16<Self>, u32x16<Self>) {unimplemented!()}
fn widening_add_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> (u32x16<Self>, u32x16<Self>) {unimplemented!()}
fn pairwise_widening_add_u16x32(self, a: u16x32<Self>) -> u32x16<Self> {unimplemented!()}
fn pairwise_dot_product_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u32x16<Self> {unimplemented!()}
fn narrow_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u8x64<Self> {unimplemented!()}
fn saturating_narrow_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u8x64<Self> {unimplemented!()}
fn relaxed_narrow_u16x32(self, a: u16x32<Self>, b: u16x32<Self>) -> u8x64<Self> {unimplemented!()}
fn splat_mask16x32(self, val: bool) -> mask16x32<Self> {unimplemented!()}
fn from_bitmask_mask16x32(self, bits: u64) -> mask16x32<Self> {unimplemented!()}
fn to_bitmask_mask16x32(self, a: mask16x32<Self>) -> u64 {unimplemented!()}
fn from_vector_mask16x32(self, vector: i16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn to_vector_mask16x32(self, a: mask16x32<Self>) -> i16x32<Self> {unimplemented!()}
fn set_mask16x32(self, a: &mut mask16x32<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask16x32<const OFFSET: usize>(self, a: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn rotate_elements_right_mask16x32<const OFFSET: usize>(self, a: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn and_mask16x32(self, a: mask16x32<Self>, b: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn or_mask16x32(self, a: mask16x32<Self>, b: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn xor_mask16x32(self, a: mask16x32<Self>, b: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn not_mask16x32(self, a: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn reverse_mask16x32(self, a: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn select_mask16x32(self, a: mask16x32<Self>, b: mask16x32<Self>, c: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_eq_mask16x32(self, a: mask16x32<Self>, b: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn simd_ne_mask16x32(self, a: mask16x32<Self>, b: mask16x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn any_true_mask16x32(self, a: mask16x32<Self>) -> bool {unimplemented!()}
fn all_true_mask16x32(self, a: mask16x32<Self>) -> bool {unimplemented!()}
fn any_false_mask16x32(self, a: mask16x32<Self>) -> bool {unimplemented!()}
fn all_false_mask16x32(self, a: mask16x32<Self>) -> bool {unimplemented!()}
fn split_mask16x32(self, a: mask16x32<Self>) -> (mask16x16<Self>, mask16x16<Self>) {unimplemented!()}
fn widen_mask16x32(self, a: mask16x32<Self>) -> (mask32x16<Self>, mask32x16<Self>) {unimplemented!()}
fn narrow_mask16x32(self, a: mask16x32<Self>, b: mask16x32<Self>) -> mask8x64<Self> {unimplemented!()}
fn abs_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn splat_i32x16(self, val: i32) -> i32x16<Self> {unimplemented!()}
fn reverse_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn slide_i32x16<const SHIFT: usize>(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn slide_within_blocks_i32x16<const SHIFT: usize>(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i32x16(self, a: i32x16<Self>, indices: u8x64<Self>) -> i32x16<Self> {unimplemented!()}
fn swizzle_dyn_i32x16(self, a: i32x16<Self>, indices: u8x64<Self>) -> i32x16<Self> {unimplemented!()}
fn swizzle_dyn_precise_i32x16(self, a: i32x16<Self>, indices: u8x64<Self>) -> i32x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_i32x16(self, a: i32x16<Self>, b: i32x16<Self>, indices: u8x64<Self>) -> i32x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i32x16(self, a: i32x16<Self>, b: i32x16<Self>, indices: u8x64<Self>) -> i32x16<Self> {unimplemented!()}
fn compress_i32x16(self, values: i32x16<Self>, mask: mask32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn compress_merge_i32x16(self, values: i32x16<Self>, mask: mask32x16<Self>, merge: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn expand_i32x16(self, values: i32x16<Self>, mask: mask32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn expand_merge_i32x16(self, values: i32x16<Self>, mask: mask32x16<Self>, merge: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn count_ones_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn count_zeros_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn swap_bytes_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn reverse_bits_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn add_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn saturating_add_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn sub_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn saturating_sub_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn saturating_neg_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn saturating_abs_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn mul_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn and_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn or_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn xor_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn not_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn shl_i32x16(self, a: i32x16<Self>, shift: u32) -> i32x16<Self> {unimplemented!()}
fn shlv_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn shr_i32x16(self, a: i32x16<Self>, shift: u32) -> i32x16<Self> {unimplemented!()}
fn shrv_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn reduce_max_i32x16(self, a: i32x16<Self>) -> i32 {unimplemented!()}
fn reduce_min_i32x16(self, a: i32x16<Self>) -> i32 {unimplemented!()}
fn reduce_sum_i32x16(self, a: i32x16<Self>) -> i32 {unimplemented!()}
fn reduce_product_i32x16(self, a: i32x16<Self>) -> i32 {unimplemented!()}
fn max_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn min_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn clamp_i32x16(self, a: i32x16<Self>, b: i32x16<Self>, c: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn simd_eq_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_ne_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_lt_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_le_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_ge_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_gt_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn zip_low_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn zip_high_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn unzip_low_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn unzip_high_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn interleave_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> (i32x16<Self>, i32x16<Self>) {unimplemented!()}
fn deinterleave_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> (i32x16<Self>, i32x16<Self>) {unimplemented!()}
fn select_i32x16(self, a: mask32x16<Self>, b: i32x16<Self>, c: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn split_i32x16(self, a: i32x16<Self>) -> (i32x8<Self>, i32x8<Self>) {unimplemented!()}
fn neg_i32x16(self, a: i32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn widen_i32x16(self, a: i32x16<Self>) -> (i64x8<Self>, i64x8<Self>) {unimplemented!()}
fn widening_mul_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> (i64x8<Self>, i64x8<Self>) {unimplemented!()}
fn widening_add_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> (i64x8<Self>, i64x8<Self>) {unimplemented!()}
fn pairwise_widening_add_i32x16(self, a: i32x16<Self>) -> i64x8<Self> {unimplemented!()}
fn pairwise_dot_product_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i64x8<Self> {unimplemented!()}
fn narrow_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i16x32<Self> {unimplemented!()}
fn saturating_narrow_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i16x32<Self> {unimplemented!()}
fn relaxed_narrow_i32x16(self, a: i32x16<Self>, b: i32x16<Self>) -> i16x32<Self> {unimplemented!()}
fn cvt_f32_i32x16(self, a: i32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn abs_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn splat_u32x16(self, val: u32) -> u32x16<Self> {unimplemented!()}
fn reverse_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn slide_u32x16<const SHIFT: usize>(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn slide_within_blocks_u32x16<const SHIFT: usize>(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u32x16(self, a: u32x16<Self>, indices: u8x64<Self>) -> u32x16<Self> {unimplemented!()}
fn swizzle_dyn_u32x16(self, a: u32x16<Self>, indices: u8x64<Self>) -> u32x16<Self> {unimplemented!()}
fn swizzle_dyn_precise_u32x16(self, a: u32x16<Self>, indices: u8x64<Self>) -> u32x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_u32x16(self, a: u32x16<Self>, b: u32x16<Self>, indices: u8x64<Self>) -> u32x16<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u32x16(self, a: u32x16<Self>, b: u32x16<Self>, indices: u8x64<Self>) -> u32x16<Self> {unimplemented!()}
fn compress_u32x16(self, values: u32x16<Self>, mask: mask32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn compress_merge_u32x16(self, values: u32x16<Self>, mask: mask32x16<Self>, merge: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn expand_u32x16(self, values: u32x16<Self>, mask: mask32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn expand_merge_u32x16(self, values: u32x16<Self>, mask: mask32x16<Self>, merge: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn count_ones_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn count_zeros_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn swap_bytes_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn reverse_bits_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn add_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn saturating_add_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn sub_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn saturating_sub_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn saturating_neg_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn saturating_abs_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn mul_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn and_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn or_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn xor_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn not_u32x16(self, a: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn shl_u32x16(self, a: u32x16<Self>, shift: u32) -> u32x16<Self> {unimplemented!()}
fn shlv_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn shr_u32x16(self, a: u32x16<Self>, shift: u32) -> u32x16<Self> {unimplemented!()}
fn shrv_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn reduce_max_u32x16(self, a: u32x16<Self>) -> u32 {unimplemented!()}
fn reduce_min_u32x16(self, a: u32x16<Self>) -> u32 {unimplemented!()}
fn reduce_sum_u32x16(self, a: u32x16<Self>) -> u32 {unimplemented!()}
fn reduce_product_u32x16(self, a: u32x16<Self>) -> u32 {unimplemented!()}
fn max_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn min_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn clamp_u32x16(self, a: u32x16<Self>, b: u32x16<Self>, c: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn simd_eq_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_ne_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_lt_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_le_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_ge_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_gt_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn zip_low_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn zip_high_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn unzip_low_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn unzip_high_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn interleave_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> (u32x16<Self>, u32x16<Self>) {unimplemented!()}
fn deinterleave_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> (u32x16<Self>, u32x16<Self>) {unimplemented!()}
fn select_u32x16(self, a: mask32x16<Self>, b: u32x16<Self>, c: u32x16<Self>) -> u32x16<Self> {unimplemented!()}
fn split_u32x16(self, a: u32x16<Self>) -> (u32x8<Self>, u32x8<Self>) {unimplemented!()}
fn widen_u32x16(self, a: u32x16<Self>) -> (u64x8<Self>, u64x8<Self>) {unimplemented!()}
fn widening_mul_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> (u64x8<Self>, u64x8<Self>) {unimplemented!()}
fn widening_add_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> (u64x8<Self>, u64x8<Self>) {unimplemented!()}
fn pairwise_widening_add_u32x16(self, a: u32x16<Self>) -> u64x8<Self> {unimplemented!()}
fn pairwise_dot_product_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u64x8<Self> {unimplemented!()}
fn narrow_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u16x32<Self> {unimplemented!()}
fn saturating_narrow_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u16x32<Self> {unimplemented!()}
fn relaxed_narrow_u32x16(self, a: u32x16<Self>, b: u32x16<Self>) -> u16x32<Self> {unimplemented!()}
fn cvt_f32_u32x16(self, a: u32x16<Self>) -> f32x16<Self> {unimplemented!()}
fn splat_mask32x16(self, val: bool) -> mask32x16<Self> {unimplemented!()}
fn from_bitmask_mask32x16(self, bits: u64) -> mask32x16<Self> {unimplemented!()}
fn to_bitmask_mask32x16(self, a: mask32x16<Self>) -> u64 {unimplemented!()}
fn from_vector_mask32x16(self, vector: i32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn to_vector_mask32x16(self, a: mask32x16<Self>) -> i32x16<Self> {unimplemented!()}
fn set_mask32x16(self, a: &mut mask32x16<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask32x16<const OFFSET: usize>(self, a: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn rotate_elements_right_mask32x16<const OFFSET: usize>(self, a: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn and_mask32x16(self, a: mask32x16<Self>, b: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn or_mask32x16(self, a: mask32x16<Self>, b: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn xor_mask32x16(self, a: mask32x16<Self>, b: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn not_mask32x16(self, a: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn reverse_mask32x16(self, a: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn select_mask32x16(self, a: mask32x16<Self>, b: mask32x16<Self>, c: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_eq_mask32x16(self, a: mask32x16<Self>, b: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn simd_ne_mask32x16(self, a: mask32x16<Self>, b: mask32x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn any_true_mask32x16(self, a: mask32x16<Self>) -> bool {unimplemented!()}
fn all_true_mask32x16(self, a: mask32x16<Self>) -> bool {unimplemented!()}
fn any_false_mask32x16(self, a: mask32x16<Self>) -> bool {unimplemented!()}
fn all_false_mask32x16(self, a: mask32x16<Self>) -> bool {unimplemented!()}
fn split_mask32x16(self, a: mask32x16<Self>) -> (mask32x8<Self>, mask32x8<Self>) {unimplemented!()}
fn widen_mask32x16(self, a: mask32x16<Self>) -> (mask64x8<Self>, mask64x8<Self>) {unimplemented!()}
fn narrow_mask32x16(self, a: mask32x16<Self>, b: mask32x16<Self>) -> mask16x32<Self> {unimplemented!()}
fn abs_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn splat_f64x8(self, val: f64) -> f64x8<Self> {unimplemented!()}
fn reverse_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn slide_f64x8<const SHIFT: usize>(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn slide_within_blocks_f64x8<const SHIFT: usize>(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_f64x8(self, a: f64x8<Self>, indices: u8x64<Self>) -> f64x8<Self> {unimplemented!()}
fn swizzle_dyn_f64x8(self, a: f64x8<Self>, indices: u8x64<Self>) -> f64x8<Self> {unimplemented!()}
fn swizzle_dyn_precise_f64x8(self, a: f64x8<Self>, indices: u8x64<Self>) -> f64x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_f64x8(self, a: f64x8<Self>, b: f64x8<Self>, indices: u8x64<Self>) -> f64x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_f64x8(self, a: f64x8<Self>, b: f64x8<Self>, indices: u8x64<Self>) -> f64x8<Self> {unimplemented!()}
fn compress_f64x8(self, values: f64x8<Self>, mask: mask64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn compress_merge_f64x8(self, values: f64x8<Self>, mask: mask64x8<Self>, merge: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn expand_f64x8(self, values: f64x8<Self>, mask: mask64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn expand_merge_f64x8(self, values: f64x8<Self>, mask: mask64x8<Self>, merge: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn neg_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn sqrt_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn approximate_recip_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn add_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn sub_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn mul_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn div_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn copysign_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn reduce_max_f64x8(self, a: f64x8<Self>) -> f64 {unimplemented!()}
fn reduce_min_f64x8(self, a: f64x8<Self>) -> f64 {unimplemented!()}
fn reduce_max_precise_f64x8(self, a: f64x8<Self>) -> f64 {unimplemented!()}
fn reduce_min_precise_f64x8(self, a: f64x8<Self>) -> f64 {unimplemented!()}
fn reduce_sum_f64x8(self, a: f64x8<Self>) -> f64 {unimplemented!()}
fn reduce_product_f64x8(self, a: f64x8<Self>) -> f64 {unimplemented!()}
fn max_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn min_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn max_precise_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn min_precise_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn clamp_f64x8(self, a: f64x8<Self>, b: f64x8<Self>, c: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn simd_eq_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_ne_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_lt_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_le_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_ge_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_gt_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn zip_low_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn zip_high_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn unzip_low_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn unzip_high_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn interleave_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> (f64x8<Self>, f64x8<Self>) {unimplemented!()}
fn deinterleave_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> (f64x8<Self>, f64x8<Self>) {unimplemented!()}
fn mul_add_f64x8(self, a: f64x8<Self>, b: f64x8<Self>, c: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn mul_add_precise_f64x8(self, a: f64x8<Self>, b: f64x8<Self>, c: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn mul_sub_f64x8(self, a: f64x8<Self>, b: f64x8<Self>, c: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn mul_sub_precise_f64x8(self, a: f64x8<Self>, b: f64x8<Self>, c: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn floor_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn ceil_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn round_ties_even_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn round_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn fract_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn trunc_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn to_degrees_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn to_radians_f64x8(self, a: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn is_nan_f64x8(self, a: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn is_infinite_f64x8(self, a: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn is_finite_f64x8(self, a: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn is_subnormal_f64x8(self, a: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn is_normal_f64x8(self, a: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn is_sign_positive_f64x8(self, a: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn is_sign_negative_f64x8(self, a: f64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn select_f64x8(self, a: mask64x8<Self>, b: f64x8<Self>, c: f64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn split_f64x8(self, a: f64x8<Self>) -> (f64x4<Self>, f64x4<Self>) {unimplemented!()}
fn narrow_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f32x16<Self> {unimplemented!()}
fn saturating_narrow_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f32x16<Self> {unimplemented!()}
fn relaxed_narrow_f64x8(self, a: f64x8<Self>, b: f64x8<Self>) -> f32x16<Self> {unimplemented!()}
fn cvt_u64_f64x8(self, a: f64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn cvt_u64_precise_f64x8(self, a: f64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn cvt_i64_f64x8(self, a: f64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn cvt_i64_precise_f64x8(self, a: f64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn abs_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn splat_i64x8(self, val: i64) -> i64x8<Self> {unimplemented!()}
fn reverse_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn slide_i64x8<const SHIFT: usize>(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn slide_within_blocks_i64x8<const SHIFT: usize>(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_i64x8(self, a: i64x8<Self>, indices: u8x64<Self>) -> i64x8<Self> {unimplemented!()}
fn swizzle_dyn_i64x8(self, a: i64x8<Self>, indices: u8x64<Self>) -> i64x8<Self> {unimplemented!()}
fn swizzle_dyn_precise_i64x8(self, a: i64x8<Self>, indices: u8x64<Self>) -> i64x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_i64x8(self, a: i64x8<Self>, b: i64x8<Self>, indices: u8x64<Self>) -> i64x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_i64x8(self, a: i64x8<Self>, b: i64x8<Self>, indices: u8x64<Self>) -> i64x8<Self> {unimplemented!()}
fn compress_i64x8(self, values: i64x8<Self>, mask: mask64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn compress_merge_i64x8(self, values: i64x8<Self>, mask: mask64x8<Self>, merge: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn expand_i64x8(self, values: i64x8<Self>, mask: mask64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn expand_merge_i64x8(self, values: i64x8<Self>, mask: mask64x8<Self>, merge: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn count_ones_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn count_zeros_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn swap_bytes_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn reverse_bits_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn add_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn saturating_add_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn sub_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn saturating_sub_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn saturating_neg_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn saturating_abs_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn mul_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn and_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn or_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn xor_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn not_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn shl_i64x8(self, a: i64x8<Self>, shift: u32) -> i64x8<Self> {unimplemented!()}
fn shlv_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn shr_i64x8(self, a: i64x8<Self>, shift: u32) -> i64x8<Self> {unimplemented!()}
fn shrv_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn reduce_max_i64x8(self, a: i64x8<Self>) -> i64 {unimplemented!()}
fn reduce_min_i64x8(self, a: i64x8<Self>) -> i64 {unimplemented!()}
fn reduce_sum_i64x8(self, a: i64x8<Self>) -> i64 {unimplemented!()}
fn reduce_product_i64x8(self, a: i64x8<Self>) -> i64 {unimplemented!()}
fn max_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn min_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn clamp_i64x8(self, a: i64x8<Self>, b: i64x8<Self>, c: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn simd_eq_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_ne_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_lt_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_le_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_ge_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_gt_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn zip_low_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn zip_high_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn unzip_low_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn unzip_high_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn interleave_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> (i64x8<Self>, i64x8<Self>) {unimplemented!()}
fn deinterleave_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> (i64x8<Self>, i64x8<Self>) {unimplemented!()}
fn select_i64x8(self, a: mask64x8<Self>, b: i64x8<Self>, c: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn split_i64x8(self, a: i64x8<Self>) -> (i64x4<Self>, i64x4<Self>) {unimplemented!()}
fn neg_i64x8(self, a: i64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn narrow_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i32x16<Self> {unimplemented!()}
fn saturating_narrow_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i32x16<Self> {unimplemented!()}
fn relaxed_narrow_i64x8(self, a: i64x8<Self>, b: i64x8<Self>) -> i32x16<Self> {unimplemented!()}
fn cvt_f64_i64x8(self, a: i64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn abs_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn splat_u64x8(self, val: u64) -> u64x8<Self> {unimplemented!()}
fn reverse_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn slide_u64x8<const SHIFT: usize>(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn slide_within_blocks_u64x8<const SHIFT: usize>(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn swizzle_dyn_within_blocks_u64x8(self, a: u64x8<Self>, indices: u8x64<Self>) -> u64x8<Self> {unimplemented!()}
fn swizzle_dyn_u64x8(self, a: u64x8<Self>, indices: u8x64<Self>) -> u64x8<Self> {unimplemented!()}
fn swizzle_dyn_precise_u64x8(self, a: u64x8<Self>, indices: u8x64<Self>) -> u64x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_u64x8(self, a: u64x8<Self>, b: u64x8<Self>, indices: u8x64<Self>) -> u64x8<Self> {unimplemented!()}
fn concat_swizzle_dyn_precise_u64x8(self, a: u64x8<Self>, b: u64x8<Self>, indices: u8x64<Self>) -> u64x8<Self> {unimplemented!()}
fn compress_u64x8(self, values: u64x8<Self>, mask: mask64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn compress_merge_u64x8(self, values: u64x8<Self>, mask: mask64x8<Self>, merge: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn expand_u64x8(self, values: u64x8<Self>, mask: mask64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn expand_merge_u64x8(self, values: u64x8<Self>, mask: mask64x8<Self>, merge: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn count_ones_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn count_zeros_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn swap_bytes_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn reverse_bits_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn add_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn saturating_add_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn sub_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn saturating_sub_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn saturating_neg_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn saturating_abs_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn mul_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn and_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn or_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn xor_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn not_u64x8(self, a: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn shl_u64x8(self, a: u64x8<Self>, shift: u32) -> u64x8<Self> {unimplemented!()}
fn shlv_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn shr_u64x8(self, a: u64x8<Self>, shift: u32) -> u64x8<Self> {unimplemented!()}
fn shrv_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn reduce_max_u64x8(self, a: u64x8<Self>) -> u64 {unimplemented!()}
fn reduce_min_u64x8(self, a: u64x8<Self>) -> u64 {unimplemented!()}
fn reduce_sum_u64x8(self, a: u64x8<Self>) -> u64 {unimplemented!()}
fn reduce_product_u64x8(self, a: u64x8<Self>) -> u64 {unimplemented!()}
fn max_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn min_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn clamp_u64x8(self, a: u64x8<Self>, b: u64x8<Self>, c: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn simd_eq_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_ne_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_lt_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_le_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_ge_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_gt_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn zip_low_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn zip_high_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn unzip_low_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn unzip_high_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn interleave_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> (u64x8<Self>, u64x8<Self>) {unimplemented!()}
fn deinterleave_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> (u64x8<Self>, u64x8<Self>) {unimplemented!()}
fn select_u64x8(self, a: mask64x8<Self>, b: u64x8<Self>, c: u64x8<Self>) -> u64x8<Self> {unimplemented!()}
fn split_u64x8(self, a: u64x8<Self>) -> (u64x4<Self>, u64x4<Self>) {unimplemented!()}
fn narrow_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u32x16<Self> {unimplemented!()}
fn saturating_narrow_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u32x16<Self> {unimplemented!()}
fn relaxed_narrow_u64x8(self, a: u64x8<Self>, b: u64x8<Self>) -> u32x16<Self> {unimplemented!()}
fn cvt_f64_u64x8(self, a: u64x8<Self>) -> f64x8<Self> {unimplemented!()}
fn splat_mask64x8(self, val: bool) -> mask64x8<Self> {unimplemented!()}
fn from_bitmask_mask64x8(self, bits: u64) -> mask64x8<Self> {unimplemented!()}
fn to_bitmask_mask64x8(self, a: mask64x8<Self>) -> u64 {unimplemented!()}
fn from_vector_mask64x8(self, vector: i64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn to_vector_mask64x8(self, a: mask64x8<Self>) -> i64x8<Self> {unimplemented!()}
fn set_mask64x8(self, a: &mut mask64x8<Self>, index: usize, value: bool) -> () {unimplemented!()}
fn rotate_elements_left_mask64x8<const OFFSET: usize>(self, a: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn rotate_elements_right_mask64x8<const OFFSET: usize>(self, a: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn and_mask64x8(self, a: mask64x8<Self>, b: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn or_mask64x8(self, a: mask64x8<Self>, b: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn xor_mask64x8(self, a: mask64x8<Self>, b: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn not_mask64x8(self, a: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn reverse_mask64x8(self, a: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn select_mask64x8(self, a: mask64x8<Self>, b: mask64x8<Self>, c: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_eq_mask64x8(self, a: mask64x8<Self>, b: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn simd_ne_mask64x8(self, a: mask64x8<Self>, b: mask64x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn any_true_mask64x8(self, a: mask64x8<Self>) -> bool {unimplemented!()}
fn all_true_mask64x8(self, a: mask64x8<Self>) -> bool {unimplemented!()}
fn any_false_mask64x8(self, a: mask64x8<Self>) -> bool {unimplemented!()}
fn all_false_mask64x8(self, a: mask64x8<Self>) -> bool {unimplemented!()}
fn split_mask64x8(self, a: mask64x8<Self>) -> (mask64x4<Self>, mask64x4<Self>) {unimplemented!()}
fn narrow_mask64x8(self, a: mask64x8<Self>, b: mask64x8<Self>) -> mask32x16<Self> {unimplemented!()}
fn cast_mask8x16_to_mask16x16(self, from: mask8x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn cast_mask8x16_to_mask32x16(self, from: mask8x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn cast_mask16x8_to_mask32x8(self, from: mask16x8<Self>) -> mask32x8<Self> {unimplemented!()}
fn cast_mask16x8_to_mask64x8(self, from: mask16x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn cast_mask32x4_to_mask64x4(self, from: mask32x4<Self>) -> mask64x4<Self> {unimplemented!()}
fn cast_mask8x32_to_mask16x32(self, from: mask8x32<Self>) -> mask16x32<Self> {unimplemented!()}
fn cast_mask16x16_to_mask8x16(self, from: mask16x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn cast_mask16x16_to_mask32x16(self, from: mask16x16<Self>) -> mask32x16<Self> {unimplemented!()}
fn cast_mask32x8_to_mask16x8(self, from: mask32x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn cast_mask32x8_to_mask64x8(self, from: mask32x8<Self>) -> mask64x8<Self> {unimplemented!()}
fn cast_mask64x4_to_mask32x4(self, from: mask64x4<Self>) -> mask32x4<Self> {unimplemented!()}
fn cast_mask16x32_to_mask8x32(self, from: mask16x32<Self>) -> mask8x32<Self> {unimplemented!()}
fn cast_mask32x16_to_mask8x16(self, from: mask32x16<Self>) -> mask8x16<Self> {unimplemented!()}
fn cast_mask32x16_to_mask16x16(self, from: mask32x16<Self>) -> mask16x16<Self> {unimplemented!()}
fn cast_mask64x8_to_mask16x8(self, from: mask64x8<Self>) -> mask16x8<Self> {unimplemented!()}
fn cast_mask64x8_to_mask32x8(self, from: mask64x8<Self>) -> mask32x8<Self> {unimplemented!()}
 }
impl Simd for Sse2 { type Arrf32s=[f32; 4];
type f32s=f32x4<Self>;
type Arri8s=[i8; 16];
type i8s=i8x16<Self>;
type Arru8s=[u8; 16];
type u8s=u8x16<Self>;
type mask8s=mask8x16<Self>;
type Arri16s=[i16; 8];
type i16s=i16x8<Self>;
type Arru16s=[u16; 8];
type u16s=u16x8<Self>;
type mask16s=mask16x8<Self>;
type Arri32s=[i32; 4];
type i32s=i32x4<Self>;
type Arru32s=[u32; 4];
type u32s=u32x4<Self>;
type mask32s=mask32x4<Self>;
type Arrf64s=[f64; 2];
type f64s=f64x2<Self>;
type Arri64s=[i64; 2];
type i64s=i64x2<Self>;
type Arru64s=[u64; 2];
type u64s=u64x2<Self>;
type mask64s=mask64x2<Self>;
 }
pub mod prelude {pub use super::{Simd,SimdInto,SimdFrom, Opsf32s, Opsi8s, Opsu8s, Opsmask8s, Opsi16s, Opsu16s, Opsmask16s, Opsi32s, Opsu32s, Opsmask32s, Opsf64s, Opsi64s, Opsu64s, Opsmask64s};}
