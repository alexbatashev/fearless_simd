// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Lane contracts shared by token, fixed-width and associated vector methods.

use crate::{proof_api::Method, types::ScalarType};
use std::fmt::Write as _;

pub(super) fn helpers() -> String {
    let mut out = r#"
pub open spec fn clip_lane(x: int, lo: int, hi: int) -> int {
    if x < lo { lo } else if x > hi { hi } else { x }
}

// The bit view is an observation of a float, including its NaN payload.
// Verus does not provide a spec for core's float::to_bits.
pub uninterp spec fn fp32_bits(x: f32) -> u32;
pub uninterp spec fn fp64_bits(x: f64) -> u64;

pub trait LaneBits: Copy {
    spec fn byte_width() -> int;
    spec fn raw(self) -> u64;
}
pub trait IntCast: LaneBits {
    spec fn number(self) -> int;
    spec fn low() -> int;
    spec fn high() -> int;
}

// Positive finite magnitudes are integral multiples of the least subnormal.
// Extending this formula one step to the infinity encoding supplies the
// upper neighbour for rounding the largest finite value.
pub open spec fn fp_pow(e: int) -> int
    decreases if e > 0 { e } else { 0int }
{
    if e <= 0 { 1 } else { 2 * fp_pow(e-1) }
}
pub open spec fn fp_unit(w:int) -> int { if w == 32 { fp_pow(149) } else { fp_pow(1074) } }
pub open spec fn fp_sign(w:int) -> int { if w == 32 { 2147483648 } else { 9223372036854775808 } }
pub open spec fn fp_frac(w:int) -> int { if w == 32 { 8388608 } else { 4503599627370496 } }
pub open spec fn fp_inf(w:int) -> int { fp_sign(w) - fp_frac(w) }
pub open spec fn fp_mag(x:u64,w:int) -> int { (x as int) % fp_sign(w) }
pub open spec fn fp_nan(x:u64,w:int) -> bool { fp_mag(x,w) > fp_inf(w) }
pub open spec fn fp_neg(x:u64,w:int) -> bool { x >= fp_sign(w) }
pub open spec fn fp_order(x:u64,w:int) -> int {
    if fp_neg(x,w) { -fp_mag(x,w) } else { fp_mag(x,w) }
}
pub open spec fn fp_scaled(m:int,w:int) -> int {
    let f = fp_frac(w);
    if m < f { m } else { (f + m % f) * fp_pow(m / f - 1) }
}
pub open spec fn fp_value(x:u64,w:int) -> int {
    let v = fp_scaled(fp_mag(x,w),w);
    if fp_neg(x,w) { -v } else { v }
}

// Compare twice the exact nonnegative magnitude (numerator / denominator)
// to the two neighbouring midpoints. Even encodings win exact ties.
pub open spec fn fp_nearest(num:int, den:int, m:int, w:int) -> bool {
    let v = fp_scaled(m,w);
    let lo = den * (v + fp_scaled(m-1,w));
    let hi = den * (v + fp_scaled(m+1,w));
    m <= fp_inf(w)
    && (m == 0 || 2*num > lo || (2*num == lo && m%2 == 0))
    && (m == fp_inf(w) || 2*num < hi || (2*num == hi && m%2 == 0))
}
pub open spec fn int_float_ok(x:int,z:u64,w:int) -> bool {
    fp_neg(z,w) == (x < 0)
    && fp_nearest((if x < 0 { -x } else { x }) * fp_unit(w),1,fp_mag(z,w),w)
}
pub open spec fn float_cast_ok(x:u64,w:int,z:u64,t:int) -> bool {
    if fp_nan(x,w) { fp_nan(z,t) }
    else { fp_neg(x,w) == fp_neg(z,t)
        && (if fp_mag(x,w) == fp_inf(w) { fp_mag(z,t) == fp_inf(t) }
            else { fp_nearest(fp_scaled(fp_mag(x,w),w) * fp_unit(t),fp_unit(w),fp_mag(z,t),t) }) }
}
pub open spec fn float_int_ok<T:IntCast>(x:u64,w:int,z:T,precise:bool) -> bool {
    let m = fp_scaled(fp_mag(x,w),w) / fp_unit(w);
    let v = if fp_neg(x,w) { -m } else { m };
    if precise {
        z.number() == (if fp_nan(x,w) { 0int } else { clip_lane(v,T::low(),T::high()) })
    } else {
        (!fp_nan(x,w) && T::low() <= v <= T::high()) ==> z.number() == v
    }
}
pub open spec fn fp_round(x:u64,w:int,z:u64,mode:int) -> bool {
    let u = fp_unit(w);
    let m = fp_scaled(fp_mag(x,w),w);
    let n = m / u;
    let rem = m % u;
    let up = match mode as u8 {
        0 => fp_neg(x,w) && rem != 0,
        1 => !fp_neg(x,w) && rem != 0,
        2 => 2*rem >= u,
        3 => 2*rem > u || (2*rem == u && n%2 == 1),
        _ => false,
    };
    if fp_nan(x,w) { fp_nan(z,w) }
    else if fp_mag(x,w) == fp_inf(w) { if mode == 5 { fp_nan(z,w) } else { z == x } }
    else { fp_mag(z,w) < fp_inf(w)
        && (mode == 5 && rem == 0 || fp_neg(z,w) == fp_neg(x,w))
        && fp_scaled(fp_mag(z,w),w) == (if mode == 5 { rem } else if up { (n+1)*u } else { n*u }) }
}
pub open spec fn fp_sqrt(x:u64,w:int,z:u64) -> bool {
    let m = fp_mag(z,w);
    let v = fp_scaled(m,w);
    let lo = v + fp_scaled(m-1,w);
    let hi = v + fp_scaled(m+1,w);
    let y = 4 * fp_scaled(fp_mag(x,w),w) * fp_unit(w);
    if fp_nan(x,w) || fp_order(x,w) < 0 { fp_nan(z,w) }
    else if fp_mag(x,w) == 0 || fp_mag(x,w) == fp_inf(w) { z == x }
    else { !fp_neg(z,w) && 0 < m < fp_inf(w)
        && (lo*lo < y || (lo*lo == y && m%2 == 0))
        && (hi*hi > y || (hi*hi == y && m%2 == 0)) }
}

pub open spec fn fp_signed_round(v:int,d:int,negative_zero:bool,z:u64,w:int) -> bool {
    fp_neg(z,w) == (v < 0 || (v == 0 && negative_zero))
    && fp_nearest(if v < 0 { -v } else { v },d,fp_mag(z,w),w)
}
pub open spec fn fp_toggle(x:u64,w:int) -> u64 {
    (if fp_neg(x,w) { fp_mag(x,w) } else { fp_mag(x,w)+fp_sign(w) }) as u64
}
pub open spec fn fp_add(x:u64,y:u64,z:u64,w:int) -> bool {
    let a = fp_mag(x,w);
    let b = fp_mag(y,w);
    let inf = fp_inf(w);
    if a > inf || b > inf || (a == inf && b == inf && x != y) { fp_nan(z,w) }
    else if a == inf { z == x }
    else if b == inf { z == y }
    else { fp_signed_round(fp_value(x,w)+fp_value(y,w),1,fp_neg(x,w) && fp_neg(y,w),z,w) }
}
pub open spec fn fp_mul_div(x:u64,y:u64,z:u64,w:int,div:bool) -> bool {
    let a = fp_mag(x,w);
    let b = fp_mag(y,w);
    let inf = fp_inf(w);
    let neg = fp_neg(x,w) != fp_neg(y,w);
    let large = if div { b == 0 } else { b == inf };
    let small = if div { b == inf } else { b == 0 };
    if a > inf || b > inf || (a == inf && small) || (a == 0 && large) { fp_nan(z,w) }
    else if a == inf || large { fp_neg(z,w) == neg && fp_mag(z,w) == inf }
    else if a == 0 || small { fp_neg(z,w) == neg && fp_mag(z,w) == 0 }
    else if div { fp_neg(z,w) == neg && fp_nearest(fp_scaled(a,w)*fp_unit(w),fp_scaled(b,w),fp_mag(z,w),w) }
    else { fp_neg(z,w) == neg && fp_nearest(fp_scaled(a,w)*fp_scaled(b,w),fp_unit(w),fp_mag(z,w),w) }
}
pub open spec fn fp_fused(x:u64,y:u64,c:u64,z:u64,w:int) -> bool {
    if fp_mag(x,w) >= fp_inf(w) || fp_mag(y,w) >= fp_inf(w) {
        exists|p:u64| #[trigger] fp_mul_div(x,y,p,w,false) && fp_add(p,c,z,w)
    } else if fp_nan(c,w) { fp_nan(z,w) }
    else if fp_mag(c,w) == fp_inf(w) { z == c }
    else {
        let v = fp_value(x,w) * fp_value(y,w) + fp_value(c,w) * fp_unit(w);
        fp_signed_round(v,fp_unit(w),(fp_neg(x,w) != fp_neg(y,w)) && fp_neg(c,w),z,w)
    }
}

// Recip estimates may flush tiny inputs to infinity and tiny outputs to
// zero. Apply the portable relative-error bound only in the normal range.
pub open spec fn fp_estimate(x:u64,z:u64,w:int) -> bool {
    let a = fp_mag(x,w);
    let m = fp_mag(z,w);
    let u = fp_unit(w);
    let v = fp_scaled(a,w);
    let y = fp_scaled(m,w);
    if fp_nan(x,w) { fp_nan(z,w) }
    else { fp_neg(z,w) == fp_neg(x,w) && m <= fp_inf(w)
        && (a == 0 ==> m == fp_inf(w))
        && (a == fp_inf(w) ==> m == 0)
        && (fp_frac(w) <= a < fp_inf(w) && 2*v * fp_frac(w) <= u*u
            ==> 255*u*u <= 256*y*v <= 257*u*u) }
}

// Production folds wide vectors by halves, then combines adjacent pairs
// in the last 128-bit block. A NaN result has no specified payload.
pub open spec fn fp_fold(xs:Seq<u64>,w:int,product:bool) -> u64
    decreases xs.len()
{
    if xs.len() <= 1 { xs[0] } else {
        let n = xs.len()/2;
        let next = Seq::new(n, |i:int| {
            let a = if xs.len()*w > 128 { xs[i] } else { xs[2*i] };
            let b = if xs.len()*w > 128 { xs[i+n] } else { xs[2*i+1] };
            if product { choose|v:u64| fp_mul_div(a,b,v,w,false) && v < 2*fp_sign(w) }
            else { choose|v:u64| fp_add(a,b,v,w) && v < 2*fp_sign(w) }
        });
        fp_fold(next,w,product)
    }
}

#[cfg(target_endian = "little")]
pub open spec fn byte_index(k:int,n:int) -> int { k }
#[cfg(target_endian = "big")]
pub open spec fn byte_index(k:int,n:int) -> int { n-1-k }
pub open spec fn lane_byte<T: LaneBits>(v: T, j: int) -> u8 {
    let k = j % T::byte_width();
    (v.raw() >> ((8 * byte_index(k,T::byte_width())) as u32)) as u8
}
pub open spec fn byte_at<T: LaneBits>(v: Seq<T>, j: int) -> u8 {
    lane_byte(v[j / T::byte_width()], j)
}
"#.to_string();
    for bits in [8, 16, 32, 64] {
        for prefix in ["i", "u", "f"] {
            if prefix == "f" && bits < 32 {
                continue;
            }
            let ty = format!("{prefix}{bits}");
            let raw = if prefix == "f" {
                format!("fp{bits}_bits(self)")
            } else {
                format!("(self as u{bits})")
            };
            writeln!(
                out,
                "impl LaneBits for {ty} {{
                open spec fn byte_width() -> int {{ {} }}
                open spec fn raw(self) -> u64 {{ {raw} as u64 }}
            }}",
                bits / 8
            )
            .unwrap();
            if prefix != "f" {
                writeln!(
                    out,
                    "impl IntCast for {ty} {{
                    open spec fn number(self) -> int {{ self as int }}
                    open spec fn low() -> int {{ {ty}::MIN as int }}
                    open spec fn high() -> int {{ {ty}::MAX as int }}
                }}"
                )
                .unwrap();
            }
        }
    }
    out
}

fn bytes(name: &str, token: bool, x: &str, len: &str, bits: usize) -> String {
    let n = format!("({len} * {})", bits / 8);
    let at = |j: &str| {
        if bits == 8 {
            format!("({x}[{j}] as u8)")
        } else {
            format!("byte_at({x}, {j})")
        }
    };
    let (size, dest, src): (String, String, String) = match name {
        "to_bytes" => (
            format!("r.lanes_seq().len() == {n}"),
            "r.lanes_seq()[i]".into(),
            at("i"),
        ),
        "from_bytes" => (
            format!("r.lanes_seq().len() == {len}"),
            "byte_at(r.lanes_seq(), i)".into(),
            "value.lanes_seq()[i]".into(),
        ),
        "bitcast" => (
            format!("r.lanes_seq().len() * U::Elem::byte_width() == {n}"),
            "byte_at(r.lanes_seq(), i)".into(),
            at("i"),
        ),
        _ => {
            let idx = if token {
                "indices.lanes_seq()[i]"
            } else {
                "indices.operand(i)"
            };
            let j = format!("({idx} as int)");
            let fallback = if name.ends_with("precise") {
                "0u8"
            } else {
                "result"
            };
            let src = if name.ends_with("within_blocks") {
                format!(
                    "if {j} < 16 {{ {} }} else {{ result }}",
                    at(&format!("i / 16 * 16 + {j}"))
                )
            } else if name.starts_with("concat") {
                let b = if token {
                    format!("byte_at(b.lanes_seq(), {j}-{n})")
                } else {
                    format!("lane_byte(rhs.operand(({j}-{n}) / {}), {j}-{n})", bits / 8)
                };
                format!(
                    "if {j} < {n} {{ {} }} else if {j} < 2*{n} {{ {b} }} else {{ {fallback} }}",
                    at(&j)
                )
            } else {
                format!("if {j} < {n} {{ {} }} else {{ {fallback} }}", at(&j))
            };
            let dest = if bits == 8 {
                "r.lanes_seq()[i] as u8"
            } else {
                "byte_at(r.lanes_seq(), i)"
            };
            (format!("r.lanes_seq().len() == {len}"), dest.into(), src)
        }
    };
    let trigger = if dest.starts_with("byte_at") {
        &dest
    } else {
        "r.lanes_seq()[i]"
    };
    format!(
        "{size}, forall|i:int| #![trigger {trigger}] 0 <= i < {n} ==> ({{ let result = {dest}; result == ({src}) }})"
    )
}

/// Valid inputs for the checked arithmetic methods. The float narrowing
/// variants share one implementation and impose no range restriction.
pub(super) fn domain(m: &Method, token: bool, len: &str) -> String {
    let w = m.ty.scalar_bits;
    if m.name.starts_with("relaxed_narrow") {
        if m.ty.scalar == ScalarType::Float {
            return String::new();
        }
        let t = m.ty.scalar.rust_name(w / 2);
        let (lo, hi) = if token { ("a", "b") } else { ("self", "high") };
        return [lo,hi].map(|v|format!("forall|i:int| #![trigger {v}.lanes_seq()[i]] 0 <= i < {len} ==> {t}::MIN as int <= {v}.lanes_seq()[i] as int <= {t}::MAX as int")).join(", ");
    }
    let (a, b) = if token {
        ("b.lanes_seq()[i]", "c.lanes_seq()[i]")
    } else {
        ("min.operand(i)", "max.operand(i)")
    };
    let valid = if m.ty.scalar == ScalarType::Float {
        format!(
            "!fp_nan({a}.raw(),{w}) && !fp_nan({b}.raw(),{w}) && fp_order({a}.raw(),{w}) <= fp_order({b}.raw(),{w})"
        )
    } else {
        format!("{a} <= {b}")
    };
    format!("forall|i:int| #![trigger {a}] #![trigger {b}] 0 <= i < {len} ==> ({valid})")
}

pub(super) fn law(m: &Method, name: &str, token: bool, len: &str, _sig: &str) -> Option<String> {
    let bits = m.ty.scalar_bits;
    let ty = m.ty.scalar_rust().to_string();
    let float = m.ty.scalar == ScalarType::Float;
    let mask = m.ty.scalar == ScalarType::Mask;
    let l = format!("({len} as int)");
    let a = if token { "a" } else { "self" };
    let x = format!("{a}.lanes_seq()");
    let lhs = format!("{x}[i]");
    let rhs = |i: &str| {
        if token {
            format!("b.lanes_seq()[{i}]")
        } else {
            format!("rhs.operand({i})")
        }
    };
    let b = rhs("i");
    let each = |n: &str, body: String| {
        format!(
            "r.lanes_seq().len() == {n}, forall|i:int| #![trigger r.lanes_seq()[i]] 0 <= i < {n} ==> ({{ let z = r.lanes_seq()[i]; {body} }})"
        )
    };
    let eq = |val: String| each(&l, format!("z == ({val})"));
    let cast = |v: &str, t: &str| format!("({v} as {t})");
    let clip =
        |v: &str, t: &str| format!("clip_lane({v}, {t}::MIN as int, {t}::MAX as int) as {t}");
    Some(match name {
        _ if name.starts_with("cast_mask") => eq("from.lanes_seq()[i]".into()),
        "cast_signed" => eq(cast(&lhs, &format!("i{bits}"))),
        "cast_unsigned" => eq(cast(&lhs, &format!("u{bits}"))),
        "to_bits" => eq(format!("fp{bits}_bits({lhs})")),
        "from_bits" => each(&l, format!("fp{bits}_bits(z) == bits.lanes_seq()[i]")),
        "to_bytes"
        | "from_bytes"
        | "bitcast"
        | "swizzle_dyn"
        | "swizzle_dyn_precise"
        | "swizzle_dyn_within_blocks"
        | "concat_swizzle_dyn"
        | "concat_swizzle_dyn_precise" => bytes(name, token, &x, &l, bits),
        "widen" | "widening_mul" | "widening_add" => {
            let t = m.ty.scalar.rust_name(bits * 2);
            let half = |k: usize| {
                let j = if k == 0 {
                    "i".into()
                } else {
                    format!("i+{l}/2")
                };
                let v = format!("{x}[{j}]");
                let val = match name {
                    "widening_mul" => format!("({v} * {}) as {t}", rhs(&j)),
                    "widening_add" => format!("({v} + {}) as {t}", rhs(&j)),
                    _ if mask => v.clone(),
                    _ => cast(&v, &t),
                };
                let z = format!("r.{k}.lanes_seq()[i]");
                let body = if float {
                    format!("float_cast_ok({v}.raw(),32,{z}.raw(),64)")
                } else {
                    format!("{z} == {val}")
                };
                format!(
                    "r.{k}.lanes_seq().len() == {l}/2, forall|i:int| #![trigger {z}] 0 <= i < {l}/2 ==> ({body})"
                )
            };
            format!("{}, {}", half(0), half(1))
        }
        "pairwise_dot_product" | "pairwise_widening_add" => {
            let t = m.ty.scalar.rust_name(bits * 2);
            let term = |j: &str| {
                if name == "pairwise_dot_product" {
                    format!("{x}[{j}] * {}", rhs(j))
                } else {
                    format!("{x}[{j}]")
                }
            };
            each(
                &format!("{l}/2"),
                format!("z == (({} + {}) as {t})", term("2*i"), term("2*i+1")),
            )
        }
        "narrow" | "saturating_narrow" | "relaxed_narrow" => {
            let high = if token { "b" } else { "high" };
            let t = m.ty.scalar.rust_name(bits / 2);
            let v = format!("(if i < {l} {{ {lhs} }} else {{ {high}.lanes_seq()[i-{l}] }})");
            let body = if mask {
                format!("z == {v}")
            } else if float {
                format!("float_cast_ok({v}.raw(),64,z.raw(),32)")
            } else if name == "saturating_narrow" {
                format!("z == ({})", clip(&format!("{v} as int"), &t))
            } else {
                format!("z == {}", cast(&v, &t))
            };
            each(&format!("2*{l}"), body)
        }
        "unsigned_abs" => eq(format!(
            "(if {lhs} < 0 {{ 0int - {lhs} }} else {{ {lhs} as int }}) as u{bits}"
        )),
        "clamp" if !float => {
            let (lo, hi) = if token {
                ("b.lanes_seq()[i]", "c.lanes_seq()[i]")
            } else {
                ("min.operand(i)", "max.operand(i)")
            };
            eq(format!(
                "clip_lane({lhs} as int,{lo} as int,{hi} as int) as {ty}"
            ))
        }
        "to_float" | "cvt_f32" | "cvt_f64" | "float_from" => {
            let input = if name == "float_from" {
                "x.lanes_seq()[i]"
            } else {
                &lhs
            };
            each(&l, format!("int_float_ok({input}.number(),z.raw(),{bits})"))
        }
        "truncate_from"
        | "truncate_from_precise"
        | "to_int"
        | "to_int_precise"
        | "cvt_i32"
        | "cvt_i32_precise"
        | "cvt_u32"
        | "cvt_u32_precise"
        | "cvt_i64"
        | "cvt_i64_precise"
        | "cvt_u64"
        | "cvt_u64_precise" => {
            let input = if name.starts_with("truncate") {
                "x.lanes_seq()[i]"
            } else {
                &lhs
            };
            each(
                &l,
                format!(
                    "float_int_ok({input}.raw(),{bits},z,{})",
                    name.ends_with("precise")
                ),
            )
        }
        "reduce_sum" | "reduce_product" if float => {
            format!(
                "({{ let v = fp_fold(Seq::new({l} as nat,|i:int| {x}[i].raw()),{bits},{}); if fp_nan(v,{bits}) {{ fp_nan(r.raw(),{bits}) }} else {{ r.raw() == v }} }})",
                name == "reduce_product"
            )
        }
        "reduce_min" | "reduce_max" | "reduce_min_precise" | "reduce_max_precise" if float => {
            let op = if name.starts_with("reduce_max") {
                ">="
            } else {
                "<="
            };
            let nan = format!("fp_nan({x}[i].raw(),{bits})");
            let exceptional = if name.ends_with("precise") {
                format!("({nan} && fp_mag({x}[i].raw(),{bits}) < fp_inf({bits})+fp_frac({bits})/2)")
            } else {
                nan.clone()
            };
            format!("(!(exists|i:int| #![trigger {x}[i]] 0 <= i < {l} && {exceptional})) ==> (if forall|i:int| #![trigger {x}[i]] 0 <= i < {l} ==> {nan} {{ fp_nan(r.raw(),{bits}) }} else {{
                !fp_nan(r.raw(),{bits}) && (exists|i:int| 0 <= i < {l} && r == {x}[i]) &&
                (forall|i:int| #![trigger {x}[i]] 0 <= i < {l} && !{nan} ==> fp_order(r.raw(),{bits}) {op} fp_order({x}[i].raw(),{bits}))
            }})")
        }
        _ if float => each(&l, float_law(name, token, bits, &lhs, &b)?),
        _ => return None,
    })
}

fn float_law(name: &str, token: bool, w: usize, lhs: &str, b: &str) -> Option<String> {
    let x = format!("{lhs}.raw()");
    let y = format!("{b}.raw()");
    let m = format!("fp_mag({x},{w})");
    let sign = format!("fp_neg({x},{w})");
    let inf = format!("fp_inf({w})");
    let nan = format!("fp_nan({x},{w})");
    let ynan = format!("fp_nan({y},{w})");
    let cmp = |op: &str| format!("fp_order({x},{w}) {op} fp_order({y},{w})");
    Some(match name {
        "add" => format!("fp_add({x},{y},z.raw(),{w})"),
        "sub" => format!("fp_add({x},fp_toggle({y},{w}),z.raw(),{w})"),
        "mul" | "div" => format!("fp_mul_div({x},{y},z.raw(),{w},{})", name == "div"),
        "recip" => format!(
            "fp_mul_div({}u64,{x},z.raw(),{w},true)",
            if w == 32 {
                u64::from(1_f32.to_bits())
            } else {
                1_f64.to_bits()
            }
        ),
        "approximate_recip" => format!("fp_estimate({x},z.raw(),{w})"),
        "to_degrees" | "to_radians" => {
            // The documented precision is target dependent. Preserve special
            // values and sign without fixing the conversion constant.
            format!(
                "if {nan} {{ fp_nan(z.raw(),{w}) }} else if {m} == 0 || {m} == {inf} {{ z == {lhs} }} else {{ !fp_nan(z.raw(),{w}) && fp_neg(z.raw(),{w}) == {sign} }}"
            )
        }
        "mul_add" | "mul_sub" | "mul_add_precise" | "mul_sub_precise" => {
            let (factor, c) = if token {
                ("b.lanes_seq()[i].raw()", "c.lanes_seq()[i].raw()")
            } else {
                ("a.operand(i).raw()", "b.operand(i).raw()")
            };
            let addend = if name.starts_with("mul_sub") {
                format!("fp_toggle({c},{w})")
            } else {
                c.into()
            };
            let fused = format!("fp_fused({x},{factor},{addend},z.raw(),{w})");
            if name.ends_with("precise") {
                fused
            } else {
                format!(
                    "{fused} || (exists|p:u64| #[trigger] fp_mul_div({x},{factor},p,{w},false) && p < 2*fp_sign({w}) && fp_add(p,{addend},z.raw(),{w}))"
                )
            }
        }
        "is_nan" => format!("z == {nan}"),
        "is_infinite" => format!("z == ({m} == {inf})"),
        "is_finite" => format!("z == ({m} < {inf})"),
        "is_normal" => format!("z == (fp_frac({w}) <= {m} < {inf})"),
        "is_subnormal" => format!("z == (0 < {m} < fp_frac({w}))"),
        "is_sign_positive" => format!("z == !{sign}"),
        "is_sign_negative" => format!("z == {sign}"),
        "abs" => format!("z.raw() == {m}"),
        "neg" => format!("fp_mag(z.raw(),{w}) == {m} && fp_neg(z.raw(),{w}) != {sign}"),
        "copysign" => {
            format!("fp_mag(z.raw(),{w}) == {m} && fp_neg(z.raw(),{w}) == fp_neg({y},{w})")
        }
        "simd_ne" => format!("z == ({nan} || {ynan} || {})", cmp("!=")),
        "simd_eq" | "simd_lt" | "simd_le" | "simd_gt" | "simd_ge" => {
            let op = match name {
                "simd_eq" => "==",
                "simd_lt" => "<",
                "simd_le" => "<=",
                "simd_gt" => ">",
                _ => ">=",
            };
            format!("z == (!{nan} && !{ynan} && {})", cmp(op))
        }
        "min" | "max" | "min_precise" | "max_precise" => {
            let better = cmp(if name.starts_with("min") { "<" } else { ">" });
            let precise = name.ends_with("precise");
            format!("if {nan} && {ynan} {{ fp_nan(z.raw(),{w}) }}
                else if {nan} {{ z == {b} || ((!{precise} || {m} < {inf}+fp_frac({w})/2) && fp_nan(z.raw(),{w})) }}
                else if {ynan} {{ z == {lhs} || ((!{precise} || fp_mag({y},{w}) < {inf}+fp_frac({w})/2) && fp_nan(z.raw(),{w})) }}
                else if {} {{ z == {lhs} || z == {b} }}
                else if {better} {{ z == {lhs} }} else {{ z == {b} }}",cmp("=="))
        }
        "clamp" => {
            let (lo, hi) = if token {
                ("b.lanes_seq()[i]", "c.lanes_seq()[i]")
            } else {
                ("min.operand(i)", "max.operand(i)")
            };
            format!(
                "if {nan} {{ fp_nan(z.raw(),{w}) }} else {{ !fp_nan(z.raw(),{w}) && fp_order(z.raw(),{w}) == clip_lane(fp_order({x},{w}),fp_order({lo}.raw(),{w}),fp_order({hi}.raw(),{w})) }}"
            )
        }
        "compress" | "expand" => {
            let values = if token { "values" } else { "self" };
            if name == "compress" {
                format!(
                    "let p = packed({values}.lanes_seq(),mask.lanes_seq()); if i < p.len() {{ z == p[i] }} else {{ z.raw() == 0 }}"
                )
            } else {
                format!(
                    "if mask.lanes_seq()[i] {{ z == {values}.lanes_seq()[rank(mask.lanes_seq(),i)] }} else {{ z.raw() == 0 }}"
                )
            }
        }
        "floor" | "ceil" | "round" | "round_ties_even" | "trunc" | "fract" => {
            let mode = match name {
                "floor" => 0,
                "ceil" => 1,
                "round" => 2,
                "round_ties_even" => 3,
                "trunc" => 4,
                _ => 5,
            };
            format!("fp_round({x},{w},z.raw(),{mode})")
        }
        "sqrt" => format!("fp_sqrt({x},{w},z.raw())"),
        _ => return None,
    })
}
