// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Lane-wise IEEE semantics for the raw-bit F32 and F64 aliases.
use crate::semantics::{Call, view};

pub(crate) fn body(call: &Call<'_>) -> Option<String> {
    let (bits, fp) = match call.scalar {
        "f32" => (32, "Float32"),
        "f64" => (64, "Float"),
        _ => return None,
    };
    let op = call.op.strip_suffix("_assign").unwrap_or(call.op);
    let n = call.n;
    let v = call.view;
    let mask = view(&format!("mask{bits}"), n, call.native);
    let u = format!("UInt{bits}");
    let fmt = format!("binary{bits}");
    let result = format!("fp{bits}Result");
    let [a, b, c] = ["a", "b", "c"].map(|arg| format!("({fp}.ofBits {arg})"));
    let lanes = |arg: &str| format!("(Operand.read {v} {arg}).val");
    let x = lanes(call.x);
    let y = lanes(call.y);
    let build = |target: &str, expr: String| {
        if target == v && !matches!(op, "abs" | "neg" | "copysign") {
            format!("fpLanes {target} ({expr})")
        } else {
            format!("(do let vs ← checked {n} ({expr}); ok ({target}.make vs))")
        }
    };
    let unary = |target: &str, expr: String| {
        build(target, format!("List.map (fun (a : {u}) => {expr}) {x}"))
    };
    let binary = |target: &str, expr: String| {
        build(
            target,
            format!("List.zipWith (fun (a b : {u}) => {expr}) {x} {y}"),
        )
    };
    let ternary = |expr: String| {
        build(
            v,
            format!(
                "List.zipWith (fun (a : {u}) (bc : {u} × {u}) => let b := bc.1; let c := bc.2; {expr}) {x} ({y}.zip {})",
                lanes(call.z)
            ),
        )
    };
    let sign = 1u64 << (bits - 1);
    let m = format!("({fmt}.mag a.toNat)");
    Some(match op {
        "neg" => unary(v, format!("a ^^^ {sign}")),
        "abs" => unary(v, format!("a &&& {}", sign - 1)),
        "copysign" => binary(v, format!("(a &&& {}) ||| (b &&& {sign})", sign - 1)),
        "is_nan" => unary(&mask, format!("{fmt}.nan a.toNat")),
        "is_infinite" => unary(&mask, format!("{m} == {fmt}.inf")),
        "is_finite" => unary(&mask, format!("decide ({m} < {fmt}.inf)")),
        "is_normal" => unary(
            &mask,
            format!("decide ({fmt}.unitBit ≤ {m} ∧ {m} < {fmt}.inf)"),
        ),
        "is_subnormal" => unary(&mask, format!("decide (0 < {m} ∧ {m} < {fmt}.unitBit)")),
        "is_sign_positive" => unary(&mask, format!("decide (a.toNat < {fmt}.sign)")),
        "is_sign_negative" => unary(&mask, format!("decide (a.toNat ≥ {fmt}.sign)")),
        "simd_eq" => binary(&mask, format!("{a} == {b}")),
        "simd_ne" => binary(&mask, format!("{a} != {b}")),
        "simd_lt" => binary(&mask, format!("decide ({a} < {b})")),
        "simd_le" => binary(&mask, format!("decide ({a} ≤ {b})")),
        "simd_gt" => binary(&mask, format!("decide ({a} > {b})")),
        "simd_ge" => binary(&mask, format!("decide ({a} ≥ {b})")),
        "add" => binary(v, format!("{result} ({a} + {b})")),
        "sub" => binary(v, format!("{result} ({a} - {b})")),
        "mul" => binary(v, format!("{result} ({a} * {b})")),
        "div" => binary(v, format!("{result} ({a} / {b})")),
        "sqrt" => unary(v, format!("{result} ({fp}.sqrt {a})")),
        "recip" => unary(v, format!("{result} (1 / {a})")),
        "approximate_recip" | "to_degrees" | "to_radians" => unary(
            v,
            format!(
                "({fmt}.special {} a.toNat).map {u}.ofNat",
                op == "approximate_recip"
            ),
        ),
        "round_ties_even" | "round" | "ceil" | "floor" | "trunc" | "fract" => {
            let mode = match op {
                "round_ties_even" => "even",
                "round" => "away",
                "fract" => "trunc",
                _ => op,
            };
            let rounded = format!("{u}.ofNat ({fmt}.integral .{mode} a.toNat)");
            let value = if op == "fract" {
                format!("{result} ({a} - {fp}.ofBits ({rounded}))")
            } else {
                format!("some ({rounded})")
            };
            unary(v, format!("if {fmt}.nan a.toNat then none else {value}"))
        }
        "mul_add" | "mul_add_precise" | "mul_sub" | "mul_sub_precise" => {
            let (sign, prefix) = if op.contains("sub") {
                ("-", "-")
            } else {
                ("+", "")
            };
            let fused = format!("{result} ({fp}.fma {a} {b} ({prefix}{c}))");
            ternary(if op.ends_with("_precise") {
                fused
            } else {
                format!("fpAgree ({fused}) ({result} ({a} * {b} {sign} {c}))")
            })
        }
        "clamp" => ternary(format!(
            "if {fmt}.nan a.toNat || {fmt}.nan b.toNat || {fmt}.nan c.toNat || {fmt}.lt c.toNat b.toNat then none else (({fmt}.extreme true true a.toNat b.toNat).bind (fun v => {fmt}.extreme false true v c.toNat)).map {u}.ofNat"
        )),
        "reduce_sum" | "reduce_product" => {
            let symbol = if op == "reduce_sum" { "+" } else { "*" };
            format!(
                "fpRequire (fpReduce (fun (a b : {u}) => {result} ({a} {symbol} {b})) {} {n}.val {x})",
                128 / bits
            )
        }
        _ => {
            let kind = op.strip_prefix("reduce_").unwrap_or(op);
            if !matches!(kind, "max" | "min" | "max_precise" | "min_precise") {
                return None;
            }
            let flags = format!("{} {}", kind.starts_with("max"), kind.ends_with("precise"));
            if kind != op {
                format!(
                    "fpRequire (({fmt}.reduceExtreme {flags} ({x}.map {u}.toNat)).map {u}.ofNat)"
                )
            } else {
                binary(
                    v,
                    format!("({fmt}.extreme {flags} a.toNat b.toNat).map {u}.ofNat"),
                )
            }
        }
    })
}
