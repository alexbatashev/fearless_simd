// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Generate lane semantics for cross-type SIMD primitives.
use crate::semantics::{Call, view, width};
use regex::Regex;
use std::sync::LazyLock;

fn bits(s: &str) -> Option<usize> {
    s.trim_start_matches(char::is_alphabetic).parse().ok()
}

fn bounds(s: &str, size: usize) -> (i128, i128) {
    let signed = s.starts_with('i');
    let limit = 1i128 << (size - usize::from(signed));
    (if signed { -limit } else { 0 }, limit - 1)
}

fn vector_scalar(text: &str) -> Option<String> {
    static VECTOR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([iuf](?:8|16|32|64))(?:x\d+|s|\b)").unwrap());
    Some(VECTOR.captures(&text.to_lowercase())?[1].to_owned())
}

fn encode(s: &str, xs: &str) -> Option<String> {
    if s == "u8" {
        return Some(xs.into());
    }
    let bv = if s.starts_with('f') { "toBitVec" } else { "bv" };
    Some(format!(
        "({xs}.flatMap (fun a => laneBytes {} a.{bv}.toNat))",
        bits(s)? / 8
    ))
}

fn decode(s: &str, xs: &str) -> Option<String> {
    if s == "u8" {
        return Some(xs.into());
    }
    let size = bits(s)?;
    let build = if s.starts_with('f') {
        format!("UInt{size}.ofNat")
    } else {
        "(fun a => ⟨BitVec.ofNat _ a⟩)".into()
    };
    Some(format!("unpackBytes {} {build} {xs}", size / 8))
}

fn count(c: &Call<'_>, size: usize) -> Option<String> {
    let n = c.n.split('#').next()?.parse::<usize>().ok()?;
    Some(format!(
        "{}#usize",
        n.checked_mul(bits(c.scalar)?)?.checked_div(size)?
    ))
}

fn generic_output<'a>(c: &Call<'a>) -> Option<(String, &'a str)> {
    if !matches!(c.op, "bitcast" | "to_int" | "to_int_precise" | "to_float") {
        return None;
    }
    static OUTPUT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:RustM )?\(?([TU]\d*)\)?$").unwrap());
    let ty = OUTPUT.captures(c.out)?.get(1)?.as_str();
    let reg = match c.native {
        Some(d) => format!("{d}.vec"),
        None => format!("(identityView Std.U32 {})", count(c, 32)?),
    };
    Some((reg, ty))
}

pub(crate) fn binders(c: &Call<'_>) -> String {
    generic_output(c).map_or_else(String::new, |(reg, ty)| {
        format!(" [ConversionTarget {reg} {ty}]")
    })
}

pub(crate) fn body(c: &Call<'_>) -> Option<String> {
    if c.x.is_empty() {
        return None;
    }
    let op = c.op;
    let s = c.scalar;
    let size = bits(s)?;
    let kind = s.trim_end_matches(char::is_numeric);
    let other = |scalar: &str| -> Option<String> {
        let n = match c.native {
            Some(d) => width(scalar, d),
            None => count(c, bits(scalar)?)?,
        };
        Some(view(scalar, &n, c.native))
    };
    let lanes = |v: &str, arg: &str, operand: bool| {
        if operand && c.generic {
            format!("(Operand.read {v} {arg}).val")
        } else {
            format!("({v}.read {arg}).val")
        }
    };
    let result =
        |scalar: &str, expr: String| Some(format!("convertLanes {} ({expr})", other(scalar)?));
    let xs = lanes(c.view, c.x, false);
    let ys = lanes(c.view, c.y, true);
    let signed = format!("i{size}");
    let unsigned = format!("u{size}");
    let precise = op.ends_with("_precise");
    let params = if size == 32 { "23 8" } else { "52 11" };
    static CAST_MASK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^cast_mask\d+x\d+_to$").unwrap());
    match op {
        _ if CAST_MASK.is_match(op) => return Some(format!("ok {}", c.x)),
        "from_vector" => {
            let src = lanes(&other(&signed)?, c.x, false);
            return Some(format!(
                "maskLanes ({src}.map (fun a => a.val)) >>= convertLanes {}",
                c.view
            ));
        }
        "to_vector" => {
            return result(
                &signed,
                format!("{xs}.map (fun a => ⟨BitVec.ofInt _ (if a then -1 else 0)⟩)"),
            );
        }
        "cast_signed" | "cast_unsigned" => {
            return result(
                if op == "cast_signed" {
                    &signed
                } else {
                    &unsigned
                },
                format!("{xs}.map (fun a => ⟨a.bv⟩)"),
            );
        }
        "from_bits" => {
            let src = lanes(&other(&unsigned)?, c.x, false);
            return result(s, format!("{src}.map (fun a => UInt{size}.ofBitVec a.bv)"));
        }
        "to_bits" => return result(&unsigned, format!("{xs}.map (fun a => ⟨a.toBitVec⟩)")),
        "from_bytes" => return result(s, decode(s, &lanes(&other("u8")?, c.x, false))?),
        "to_bytes" => return result("u8", encode(s, &xs)?),
        "bitcast" => {
            let bytes = encode(s, &xs)?;
            if let Some((reg, ty)) = generic_output(c) {
                return Some(format!("bitcastTo {reg} {ty} {bytes}"));
            }
            let dst = vector_scalar(c.out)?;
            return result(&dst, decode(&dst, &bytes)?);
        }
        _ if op.starts_with("swizzle_dyn") || op.starts_with("concat_swizzle_dyn") => {
            let concat = op.starts_with("concat");
            let idx = lanes(&other("u8")?, if concat { c.z } else { c.y }, true);
            let values = if concat {
                format!("({xs} ++ {ys})")
            } else {
                xs
            };
            let src = encode(s, &values)?;
            let block = op.ends_with("_within_blocks");
            let data = format!(r#"(swizzleBytes "{op}" {block} {precise} {src} {idx})"#);
            let converted = result(s, decode(s, &data)?)?;
            return Some(if precise {
                converted
            } else {
                format!(
                    "if swizzleValid {block} {src} {idx} then {converted} else fail Error.panic"
                )
            });
        }
        "widen"
        | "widening_mul"
        | "widening_add"
        | "pairwise_widening_add"
        | "pairwise_dot_product" => {
            let dst = other(&format!("{kind}{}", size * 2))?;
            let pairwise = op.starts_with("pairwise");
            let values = match kind {
                "mask" => xs,
                "f" => {
                    return Some(format!(
                        "if {xs}.any (fun a => binary32.nan a.toNat) then fail Error.panic else widenHalves {dst} ({xs}.map (fun a => (Float32.ofBits a).toFloat.toBits))"
                    ));
                }
                _ => {
                    let mut ints = if c.y.is_empty() {
                        format!("({xs}.map (fun a => (a.val : Int)))")
                    } else {
                        let symbol = if op == "widening_add" { "+" } else { "*" };
                        format!(
                            "(List.zipWith (fun a b => (a.val : Int) {symbol} (b.val : Int)) {xs} {ys})"
                        )
                    };
                    if pairwise {
                        ints = format!("(adjacentSums {ints})")
                    }
                    format!("{ints}.map (fun a => ⟨BitVec.ofInt _ a⟩)")
                }
            };
            let build = if pairwise {
                "convertLanes"
            } else {
                "widenHalves"
            };
            return Some(format!("{build} {dst} ({values})"));
        }
        "narrow" | "saturating_narrow" | "relaxed_narrow" => {
            let dst = format!("{kind}{}", size / 2);
            let src = format!("({xs} ++ {ys})");
            if kind == "mask" {
                return result(&dst, src);
            }
            if kind == "f" {
                return Some(format!(
                    "if {src}.any (fun a => binary64.nan a.toNat) then fail Error.panic else convertLanes {} ({src}.map (fun a => (Float.ofBits a).toFloat32.toBits))",
                    other(&dst)?
                ));
            }
            let (lo, hi) = bounds(&dst, size / 2);
            let ints = format!("{src}.map (fun a => (a.val : Int))");
            if op == "relaxed_narrow" {
                return Some(format!(
                    "(let ns := {ints}; let fits := fun a => decide (({lo} : Int) ≤ a ∧ a ≤ {hi}); if ns.all fits then convertLanes {} (ns.map (fun a => ⟨BitVec.ofInt _ a⟩)) else fail Error.panic)",
                    other(&dst)?
                ));
            }
            let value = if op == "saturating_narrow" {
                format!("Max.max ({lo}) (Min.min {hi} a)")
            } else {
                "a".into()
            };
            return result(
                &dst,
                format!("({ints}).map (fun a => ⟨BitVec.ofInt _ ({value})⟩)"),
            );
        }
        _ => {}
    }

    let output = generic_output(c);
    let float = format!("f{size}");
    let inferred;
    let (src, dst) = match op {
        "float_from" => {
            inferred = vector_scalar(c.types.first().copied().unwrap_or(c.sig))?;
            (inferred.as_str(), s)
        }
        "to_float" => (s, float.as_str()),
        _ if op.starts_with("truncate_from") => (float.as_str(), s),
        _ if op.starts_with("cvt_") => (s, op.split('_').nth(1)?),
        _ if op.starts_with("to_int") => {
            if let Some((reg, ty)) = output {
                return Some(format!(
                    "truncateTo {reg} {ty} {params} {precise} ({xs}.map (fun a => a.toNat))"
                ));
            }
            inferred = vector_scalar(c.out)?;
            (s, inferred.as_str())
        }
        _ => return None,
    };
    if !matches!(size, 32 | 64) || bits(src)? != bits(dst)? {
        return None;
    }
    let values = lanes(&other(src)?, c.x, false);
    if dst.starts_with('f') && src.starts_with(['i', 'u']) {
        let ty = if src.starts_with('u') { "UInt" } else { "Int" };
        let cast = if size == 32 { "toFloat32" } else { "toFloat" };
        let value = format!("({ty}{size}.ofBitVec a.bv).{cast}.toBits");
        if let Some((reg, ty)) = output {
            return Some(format!(
                "ConversionTarget.build (v := {reg}) (T := {ty}) ({values}.map (fun a => ({value}.toNat : Int)))"
            ));
        }
        return result(dst, format!("{values}.map (fun a => {value})"));
    }
    if src.starts_with('f') && dst.starts_with(['i', 'u']) {
        let (lo, hi) = bounds(dst, size);
        return Some(format!(
            "truncateLanes {params} ({lo}) {hi} {precise} ({values}.map (fun a => a.toNat)) >>= fun ns => convertLanes {} (ns.map (fun a => ⟨BitVec.ofInt _ a⟩))",
            other(dst)?
        ));
    }
    None
}
