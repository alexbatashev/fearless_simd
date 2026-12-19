// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Resolve imported SIMD signatures to typed Lean definitions. This module
//! only sees Aeneas declarations, never the body of the algorithm under proof.

use std::{fmt::Write as _, sync::LazyLock};

use anyhow::{Context, Result, bail, ensure};
use regex::Regex;

use crate::{conversions, floats};

static SHAPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"((?:[ufi]|mask)(?:8|16|32|64))x(\d+)").unwrap());
static NATIVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:Arr)?((?:[ufi]|mask)(?:8|16|32|64))s$").unwrap());
static CALLBACK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\((\w+)\s*:\s*(?:CoreModels\.)?core.ops.function.FnMut").unwrap()
});
static CONSTANT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\((\w+)\s*:\s*Std.Usize\)").unwrap());

pub(crate) fn element(s: &str) -> String {
    if s.starts_with("mask") {
        "Bool".into()
    } else {
        format!("Std.{}", s.to_uppercase())
    }
}

fn bits(s: &str) -> usize {
    // All scalar names are validated by the fixed/native entry points.
    s.trim_start_matches(char::is_alphabetic).parse().unwrap()
}

pub(crate) fn width(s: &str, d: &str) -> String {
    match bits(s) {
        32 => format!("{d}.width"),
        b => format!("(usize ({d}.width.val * 32 / {b}))"),
    }
}

pub(crate) fn view(s: &str, n: &str, d: Option<&str>) -> String {
    match (d, s) {
        (Some(d), "u32") => format!("{d}.vec"),
        (Some(d), "mask32") => format!("{d}.mask"),
        _ => format!("(identityView {} {n})", element(s)),
    }
}

pub(crate) fn native_type(name: &str) -> Option<String> {
    let c = NATIVE.captures(name)?;
    Some(format!(
        "Std.Array {} {}",
        element(&c[1]),
        width(&c[1], "d")
    ))
}

/// Context shared with the cross-width and floating-point renderers.
pub(crate) struct Call<'a> {
    pub op: &'a str,
    pub scalar: &'a str,
    pub n: &'a str,
    pub x: &'a str,
    pub y: &'a str,
    pub z: &'a str,
    pub view: &'a str,
    pub native: Option<&'a str>,
    pub constant: Option<&'a str>,
    pub generic: bool,
    pub sig: &'a str,
    pub types: &'a [&'a str],
    pub out: &'a str,
}

fn shift_expr(s: &str, op: &str, amount: &str) -> String {
    let b = bits(s);
    if op.starts_with("shr") && s.starts_with('i') {
        format!("a.bv.sshiftRight ({amount} % {b})")
    } else {
        let operator = if op.starts_with("shl") { "<<<" } else { ">>>" };
        format!("a.bv {operator} ({amount} % {b})")
    }
}

fn arithmetic(op: &str, s: &str) -> Option<String> {
    if s.starts_with("mask") {
        return Some(
            match op {
                "bitand" => "a && b",
                "bitor" => "a || b",
                "bitxor" => "xor a b",
                "not" => "!a",
                _ => return None,
            }
            .into(),
        );
    }
    if s.starts_with('f') {
        return None;
    }
    let signed = s.starts_with('i');
    let tag = if signed { "IScalar" } else { "UScalar" };
    let size = bits(s);
    Some(match op {
        "add" | "sub" | "mul" => format!("{tag}.wrapping_{op} a b"),
        "min" | "min_precise" => "if a.val ≤ b.val then a else b".into(),
        "max" | "max_precise" => "if a.val ≥ b.val then a else b".into(),
        "bitand" => "⟨a.bv &&& b.bv⟩".into(),
        "bitor" => "⟨a.bv ||| b.bv⟩".into(),
        "bitxor" => "⟨a.bv ^^^ b.bv⟩".into(),
        "not" => "⟨~~~a.bv⟩".into(),
        "neg" => "⟨-a.bv⟩".into(),
        "reverse_bits" => "⟨a.bv.reverse⟩".into(),
        "shl" | "shr" | "shlv" | "shrv" => format!("⟨{}⟩", shift_expr(s, op, "b.bv.toNat")),
        "count_ones" | "count_zeros" => {
            let test = if op == "count_ones" { "id" } else { "Bool.not" };
            format!(
                "⟨BitVec.ofNat _ ((List.range {size}).countP (fun i => {test} (a.bv.getLsbD i)))⟩"
            )
        }
        "saturating_add" | "saturating_sub" | "saturating_neg" | "saturating_abs" | "abs"
        | "unsigned_abs" => {
            if !signed && op.ends_with("abs") {
                return Some("a".into());
            }
            let mut expr = match op {
                "saturating_add" => "a.val + b.val",
                "saturating_sub" => "a.val - b.val",
                "saturating_neg" => "-a.val",
                _ => "if a.val < 0 then -a.val else a.val",
            }
            .to_owned();
            if op.starts_with("saturating") {
                let limit = 1_i128 << (size - usize::from(signed));
                let lo = if signed { -limit } else { 0 };
                let hi = limit - 1;
                expr = format!("Max.max ({lo}) (Min.min {hi} ({expr}))");
            }
            format!("⟨BitVec.ofInt _ ({expr} : Int)⟩")
        }
        _ => return None,
    })
}

fn model(c: &Call<'_>, callback: Option<&str>) -> Option<String> {
    let (op, s, n, x, y, z, v, d) = (c.op, c.scalar, c.n, c.x, c.y, c.z, c.view, c.native);
    let inst = d.unwrap_or("SimdInst");
    let mask = view(&format!("mask{}", bits(s)), n, d);
    let e = element(s);
    let xs = format!("({v}.read {x}).val");
    let result = format!("{v}.make");
    let rhs = |y: &str| {
        if c.generic {
            format!("(Operand.read {v} {y}).val")
        } else {
            format!("({v}.read {y}).val")
        }
    };
    let ys = rhs(y);
    let build_as =
        |body: String, out: &str| format!("(do let a ← checked {n} ({body}); ok ({out}.make a))");
    let build = |body: String| build_as(body, v);
    let is_mask = s.starts_with("mask");
    Some(match op {
        "token" => format!("ok {inst}.token"),
        "as_mut_array" | "deref_mut" => format!("ok ({v}.read {x}, {v}.make)"),
        "as_mut_slice" => format!("mutableSlice {v} {x}"),
        "from" if is_mask => build_as(
            format!("{xs}.map (fun b => ⟨BitVec.ofInt _ (if b then -1 else 0)⟩)"),
            &view(&format!("i{}", bits(s)), n, d),
        ),
        "deref" | "from" | "to_array" | "as_array" | "store_array" => format!("ok ({v}.read {x})"),
        "float_from" if d.is_some() && s == "f32" => {
            format!("NativeFloatFrom.run (d := {inst}) {x}")
        }
        "float_from" => format!("FloatFrom.run {x}"),
        "LEN" => format!("ok {n}"),
        "load_array" | "load_array_ref" => format!("ok ({result} {x})"),
        "splat" => format!("ok ({result} (fill {n} {x}))"),
        "simd_from" if is_mask => {
            format!("(do let a ← MaskArg.read (n := {n}) {x}; ok ({result} a))")
        }
        "simd_from" => format!("ok ({result} (Operand.read {v} {x}))"),
        "from_slice" if is_mask => {
            format!("(do let a ← canonicalMask {n} {x}.val; ok ({result} a))")
        }
        "store_slice" if is_mask => format!("writeMask ({v}.read {x}) {y}"),
        "from_fn" => format!(
            "(do let a ← makeLanes {n} {} {x}; ok ({result} a))",
            callback?
        ),
        "index" | "test" => format!("({v}.read {x}).index_usize {y}"),
        "index_mut" => format!("indexWrite {v} {x} {y}"),
        "from_slice" => build(format!("{x}.val")),
        "as_slice" => format!("ok ({v}.read {x}).to_slice"),
        "store_slice" => format!(
            "if {y}.val.length = {n}.val then ok ({v}.read {x}).to_slice else fail Error.panic"
        ),
        "to_bitmask" => format!("ok (maskBits {xs})"),
        "from_bitmask" => format!("ok ({result} (maskFromBits {n} {x}))"),
        "set" => format!(
            "if {y}.val < {n}.val then ok ({result} (({v}.read {x}).set {y} {z})) else fail Error.panic"
        ),
        "select" if !c.generic => build(format!("masked {x}.val {y}.val {z}.val")),
        "select" => format!("Selectable.select (d := {inst}) ({v}.read {x}) {y} {z}"),
        "any_true" | "all_true" | "any_false" | "all_false" => {
            let (q, b) = op.split_once('_')?;
            let pred = if b == "true" { "id" } else { "Bool.not" };
            format!("ok ({xs}.{q} {pred})")
        }
        "reverse" => build(format!("{xs}.reverse")),
        "rotate_elements_left" | "rotate_elements_right" => {
            let dir = if op.ends_with("left") {
                "Left"
            } else {
                "Right"
            };
            build(format!("{xs}.rotate{dir} {}.val", c.constant?))
        }
        "compress" | "expand" | "compress_merge" | "expand_merge" => {
            let padding = if z.is_empty() {
                format!("(List.replicate {n}.val (default : {e}))")
            } else {
                rhs(z)
            };
            let base = op.split('_').next()?;
            build(format!("{base}Merge {xs} ({mask}.read {y}).val {padding}"))
        }
        "shift_elements_left" | "shift_elements_right" => {
            let k = format!("(Min.min {}.val {n}.val)", c.constant?);
            if op.ends_with("left") {
                build(format!("{xs}.drop {k} ++ List.replicate {k} {y}"))
            } else {
                build(format!(
                    "List.replicate {k} {y} ++ {xs}.take ({n}.val - {k})"
                ))
            }
        }
        "slide" | "slide_within_blocks" => {
            let block = if op == "slide" {
                format!("{n}.val")
            } else {
                (128 / bits(s)).to_string()
            };
            let shift = c.constant?;
            let body = build(format!("slide {block} {shift}.val {xs} {ys}"));
            format!("if {shift}.val ≤ {block} then {body} else fail Error.panic")
        }
        "combine" => format!("checked {}#usize ({xs} ++ {ys})", fixed_len(n)? * 2),
        "split" => {
            let half = fixed_len(n)? / 2;
            format!(
                "(do let l ← checked {half}#usize ({xs}.take {half}); let r ← checked {half}#usize ({xs}.drop {half}); ok (l, r))"
            )
        }
        "interleave" | "deinterleave" => format!("pairs {v} {} {xs} {ys}", op == "interleave"),
        "block_splat" => build(format!(
            "(List.replicate ({n}.val / {x}.val.length) {x}.val).flatten"
        )),
        "load_four_interleaved" => format!("fourLoad {n} {x}.val"),
        "store_four_interleaved" if c.out.contains("Slice") => format!("fourStoreSlice {x} {y}"),
        "store_four_interleaved" => format!("fourStore {x} {y}"),
        "swap_bytes" => build(format!(
            "List.map (fun (a : {e}) => ⟨BitVec.ofNat _ (reverseBytes {} a.bv.toNat)⟩) {xs}",
            bits(s) / 8
        )),
        "clamp" if !s.starts_with('f') => {
            let zs = rhs(z);
            let body = build(format!(
                "List.zipWith (fun (a : {e}) (p : {e} × {e}) => if a < p.1 then p.1 else if p.2 < a then p.2 else a) {xs} ({ys}.zip {zs})"
            ));
            format!(
                "if (List.zipWith (fun (a b : {e}) => decide (a ≤ b)) {ys} {zs}).all id then {body} else fail Error.panic"
            )
        }
        _ if op.starts_with("simd_") && !s.starts_with('f') => {
            let cmp = match op {
                "simd_eq" => "=",
                "simd_ne" => "≠",
                "simd_lt" => "<",
                "simd_le" => "≤",
                "simd_gt" => ">",
                "simd_ge" => "≥",
                _ => return None,
            };
            build_as(
                format!("List.zipWith (fun (a b : {e}) => decide (a {cmp} b)) {xs} {ys}"),
                &mask,
            )
        }
        "zip_low" | "zip_high" => {
            let half = if op == "zip_low" { "take" } else { "drop" };
            build(format!(
                "(({xs}.zip {ys}).flatMap (fun p => [p.1,p.2])).{half} {n}.val"
            ))
        }
        "unzip_low" | "unzip_high" => {
            let parity = usize::from(op == "unzip_high");
            build(format!(
                "(({xs} ++ {ys}).zipIdx.filter (fun p => p.2 % 2 == {parity})).map Prod.fst"
            ))
        }
        _ if op.starts_with("reduce_") => {
            let term = arithmetic(
                match op {
                    "reduce_sum" => "add",
                    "reduce_product" => "mul",
                    _ => op.strip_prefix("reduce_")?,
                },
                s,
            )?;
            format!(
                "match {xs} with | [] => fail Error.panic | a :: rest => ok (rest.foldl (fun (a b : {e}) => {term}) a)"
            )
        }
        _ => {
            let op = op.strip_suffix("_assign").unwrap_or(op);
            let term = arithmetic(op, s)?;
            if y.is_empty() {
                let out = if op == "unsigned_abs" {
                    view(&format!("u{}", bits(s)), n, d)
                } else {
                    v.to_owned()
                };
                build_as(format!("List.map (fun (a : {e}) => {term}) {xs}"), &out)
            } else {
                build(format!(
                    "List.zipWith (fun (a b : {e}) => {term}) {xs} {ys}"
                ))
            }
        }
    })
}

fn fixed_len(n: &str) -> Option<usize> {
    n.strip_suffix("#usize")?.parse().ok()
}

/// Aeneas binders and function-valued arguments may themselves contain colons
/// and arrows. Split only at the requested top-level delimiter.
fn split_outer(s: &str, delim: char) -> Result<Vec<&str>> {
    let mut depth = 0usize;
    let mut start = 0;
    let mut items = Vec::new();
    for (i, c) in s.char_indices() {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth = depth.checked_sub(1).context("unbalanced Lean signature")?,
            _ if c == delim && depth == 0 => {
                items.push(s[start..i].trim());
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    ensure!(depth == 0, "unbalanced Lean signature: {s}");
    items.push(s[start..].trim());
    Ok(items)
}

fn operator_name(trait_name: &str) -> String {
    let mut op = String::new();
    for c in trait_name.chars() {
        if c.is_ascii_uppercase() && !op.is_empty() {
            op.push('_');
        }
        op.push(c.to_ascii_lowercase());
    }
    op.replace("bit_", "bit")
}

fn operand_class(
    op: &str,
    ty: &str,
    s: &str,
    n: &str,
    d: Option<&str>,
    indices: bool,
) -> Option<(String, bool)> {
    let inst = d.unwrap_or("SimdInst");
    let extra = match op {
        "float_from" => {
            let binder = if d.is_some() && s == "f32" {
                format!("[NativeFloatFrom {inst} {ty}]")
            } else {
                format!("[FloatFrom {ty} (Std.Array {} {n})]", element(s))
            };
            return Some((binder, false));
        }
        "simd_from" if s.starts_with("mask") => {
            return Some((format!("[MaskArg {ty} {n}]"), false));
        }
        "select" => format!("[Selectable {ty} {n} ({inst})]"),
        _ if indices => {
            let count = match d {
                Some(d) => width("u8", d),
                None => format!("{}#usize", fixed_len(n)? * bits(s) / 8),
            };
            format!("[Operand {ty} (Std.Array Std.U8 {count}) Std.U8 {count}]")
        }
        "mul_add"
        | "mul_sub"
        | "mul_add_precise"
        | "mul_sub_precise"
        | "copysign"
        | "clamp"
        | "combine"
        | "interleave"
        | "deinterleave"
        | "slide"
        | "slide_within_blocks"
        | "widening_add"
        | "widening_mul"
        | "pairwise_dot_product"
        | "concat_swizzle_dyn"
        | "concat_swizzle_dyn_precise"
        | "min"
        | "max"
        | "min_precise"
        | "max_precise"
        | "saturating_add"
        | "saturating_sub"
        | "compress_merge"
        | "expand_merge"
        | "zip_low"
        | "zip_high"
        | "unzip_low"
        | "unzip_high" => operand(ty, s, n, d),
        _ if op.starts_with("simd_") => operand(ty, s, n, d),
        _ => return None,
    };
    Some((extra, true))
}

fn operand(ty: &str, s: &str, n: &str, d: Option<&str>) -> String {
    let e = element(s);
    let vec = match d {
        Some(d) => format!("{d}.{s}s"),
        None => format!("(Std.Array {e} {n})"),
    };
    format!("[Operand {ty} {vec} {e} {n}]")
}

/// Convert the external type declaration to a definition without modifying
/// callers. Preserve argument order, especially for scalar-left operations.
fn define(decl: &str, s: &str, n: &str, op: &str, d: Option<&str>) -> Result<String> {
    let decl_body = decl
        .strip_prefix("axiom ")
        .context("expected an Aeneas external signature")?;
    let parts = split_outer(decl_body, ':')?;
    let [name, signature] = parts.as_slice() else {
        bail!("unrecognized SIMD signature: {decl}")
    };
    let mut head = (*name).to_owned();
    let normalized = signature.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut sig = normalized.as_str();
    if let Some(tail) = sig.strip_prefix("forall ") {
        let (binders, rest) = tail
            .split_once(", ")
            .context("invalid quantified SIMD signature")?;
        write!(head, " {binders}")?;
        sig = rest;
    }
    let constant = CONSTANT.captures(&head).map(|c| c[1].to_owned());
    let callback = CALLBACK.captures(&head).map(|c| c[1].to_owned());
    let v = view(s, n, d);
    let is_op = sig.starts_with("CoreModels.core.ops.");
    let mut types = Vec::new();
    let mut args: Vec<String>;
    let mut generic = false;
    let out;
    let operator;
    let mut op = op;
    let elem = element(s);
    let trait_arg = sig.split_whitespace().nth(2);
    if is_op || sig.starts_with("fearless_simd.SimdFrom") {
        if sig.contains(".deref.DerefMut") {
            return Ok(format!(
                "def {head} : {sig} := ⟨⟨fun x => ok ({v}.read x)⟩, fun x => ok ({v}.read x, {v}.make)⟩"
            ));
        }
        if sig.contains(".index.IndexMut") {
            return Ok(format!("def {head} : {sig} := indexOps {v}"));
        }
        if sig.starts_with("fearless_simd.SimdFrom") {
            let value = if sig.contains("Arr") {
                "x".into()
            } else {
                format!("fill {n} x")
            };
            return Ok(format!(
                "def {head} : {sig} := ⟨fun _ x => ok ({v}.make ({value}))⟩"
            ));
        }
        let trait_name = sig
            .split_whitespace()
            .next()
            .unwrap()
            .rsplit('.')
            .next()
            .unwrap();
        operator = operator_name(trait_name);
        op = operator.as_str();
        let base = op.strip_suffix("_assign").unwrap_or(op);
        ensure!(
            matches!(
                base,
                "add"
                    | "sub"
                    | "mul"
                    | "div"
                    | "bitand"
                    | "bitor"
                    | "bitxor"
                    | "neg"
                    | "not"
                    | "shl"
                    | "shr"
            ),
            "unrecognized SIMD operator: {decl}"
        );
        args = vec!["x".into()];
        if !matches!(op, "neg" | "not") {
            let rhs = if !matches!(base, "shl" | "shr") && trait_arg == Some(&elem) {
                format!("({v}.make (fill {n} y))")
            } else {
                "y".into()
            };
            args.push(rhs);
        }
        out = sig;
    } else {
        types = split_outer(sig, '→')?;
        out = types.pop().context("missing signature result")?;
        ensure!(out.starts_with("RustM "), "expected RustM result: {decl}");
        args = Vec::new();
        for (i, ty) in types.iter().enumerate() {
            write!(head, " (x{i} : {ty})")?;
            args.push(format!("x{i}"));
        }
        if types.first() == Some(&"S") {
            types.remove(0);
            args.remove(0);
        }
        if head.contains(".Insts.CoreOps") && !is_shift(op) {
            for (arg, &ty) in args.iter_mut().zip(&types) {
                if ty == elem {
                    *arg = format!("(fill {n} {arg})");
                }
            }
        }
        if callback.is_none() {
            for (i, &ty) in types.iter().enumerate() {
                if !ty
                    .strip_prefix('T')
                    .is_some_and(|p| p.bytes().all(|c| c.is_ascii_digit()))
                {
                    continue;
                }
                let indices = op.contains("swizzle") && i + 1 == types.len();
                if let Some((binder, uses_operand)) = operand_class(op, ty, s, n, d, indices) {
                    generic |= uses_operand;
                    if !head.contains(&binder) {
                        write!(head, " {binder}")?;
                    }
                }
            }
        }
    }
    op = match op {
        "and" => "bitand",
        "or" => "bitor",
        "xor" => "bitxor",
        _ => op,
    };
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let c = Call {
        op,
        scalar: s,
        n,
        x: arg(0),
        y: arg(1),
        z: arg(2),
        view: &v,
        native: d,
        constant: constant.as_deref(),
        generic,
        sig,
        types: &types,
        out,
    };
    let scalar_shift =
        is_shift(op) && (types.last() == Some(&"Std.U32") || is_op && trait_arg == Some("Std.U32"));
    let mut val = if scalar_shift {
        let expr = shift_expr(s, op, &format!("{}.val", c.y));
        format!(
            "(do let r ← checked {n} (List.map (fun (a : {elem}) => ⟨{expr}⟩) ({v}.read {}).val); ok ({v}.make r))",
            c.x
        )
    } else if let Some(body) = model(&c, callback.as_deref()) {
        body
    } else if let Some(body) = conversions::body(&c) {
        // Retain the canonical separator even when the optional binder is empty.
        head.push(' ');
        head.push_str(&conversions::binders(&c));
        body
    } else {
        floats::body(&c).with_context(|| format!("no lane semantics for {decl}"))?
    };
    // Modulo arithmetic in shift_expr is valid only for admitted counts.
    // Overshifts differ across production backends; do not model an answer.
    if is_shift(op) {
        let size = bits(s);
        let guard = if scalar_shift {
            format!("{}.val < {size}", c.y)
        } else {
            format!(
                "({v}.read {}).val.all (fun b => decide (b.bv.toNat < {size}))",
                c.y
            )
        };
        val = format!("if {guard} then {val} else fail Error.panic");
    }
    if op == "from" && out.contains("mask") {
        val = "ok x0".into();
    }
    if is_op {
        let binders = if args.len() == 2 { "x y" } else { "x" };
        val = format!("⟨fun {binders} => {val}⟩");
    }
    let mut result = format!("def {head} : {out} := {val}");
    if op == "from" && head.contains("CoreConvertFrom") {
        let owner = head
            .split_whitespace()
            .next()
            .and_then(|v| v.strip_suffix(".from"))
            .context("invalid From signature")?;
        let dst = out
            .strip_prefix("RustM ")
            .context("expected converted RustM type")?;
        let src = types.first().context("missing From argument")?;
        write!(
            result,
            "\ndef {owner} {{S : Type}} (d : Simd S) : CoreModels.core.convert.From {dst} ({src}) := ⟨{owner}.from d⟩"
        )?;
    }
    Ok(result)
}

fn is_shift(op: &str) -> bool {
    op.starts_with("shl") || op.starts_with("shr")
}

pub(crate) fn fixed(decl: &str) -> Result<String> {
    let name = decl
        .split_whitespace()
        .nth(1)
        .context("missing function name")?
        .trim_start_matches("fearless_simd.");
    let op = name.rsplit('.').next().context("missing method name")?;
    let Some(c) = SHAPE.captures(name).or_else(|| SHAPE.captures(decl)) else {
        ensure!(
            name.contains("SimdFrom.Blanket"),
            "unsupported fixed SIMD import {name}"
        );
        let body = decl
            .strip_prefix("axiom ")
            .context("missing axiom prefix")?
            .trim();
        return Ok(format!("def {body} := fun x _ => ok x"));
    };
    define(decl, &c[1], &format!("{}#usize", &c[2]), op, None)
}

pub(crate) fn native(decl: &str, tag: &str, field: &str, exact: bool) -> Result<String> {
    let s = tag
        .strip_prefix("Ops")
        .and_then(|t| t.strip_suffix('s'))
        .context("bad native operation owner")?;
    ensure!(
        NATIVE.is_match(&format!("{s}s")) && !s.starts_with("Arr"),
        "invalid native scalar: {s}"
    );
    let d = if exact { "d" } else { "d.token" };
    define(decl, s, &width(s, d), field, Some(d))
}

pub(crate) fn token(decl: &str, name: &str) -> Result<String> {
    let (op, ty) = name.rsplit_once('_').context("missing SIMD shape")?;
    let c = SHAPE
        .captures(ty)
        .filter(|c| &c[0] == ty)
        .context("invalid SIMD shape")?;
    define(decl, &c[1], &format!("{}#usize", &c[2]), op, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_preserve_callback_types_and_multiline_results() {
        let args = split_outer("S → (U32 → RustM U64) → RustM (foo S)", '→').unwrap();
        assert_eq!(args, ["S", "(U32 → RustM U64)", "RustM (foo S)"]);
        let s = token("axiom Simd.reverse_u32x4 {S : Type} (d : Simd S) : S → fearless_simd.u32x4 S → RustM\n    (fearless_simd.u32x4 S)", "reverse_u32x4").unwrap();
        assert!(s.contains("checked 4#usize"));
        assert!(s.contains(".val.reverse"));
    }

    #[test]
    fn shifts_have_portable_domains() {
        let scalar = token("axiom Simd.shl_u32x4 {S : Type} (d : Simd S) : S → fearless_simd.u32x4 S → Std.U32 → RustM (fearless_simd.u32x4 S)", "shl_u32x4").unwrap();
        assert!(scalar.contains("if x2.val < 32 then"));
        assert!(scalar.ends_with("else fail Error.panic"));
        let lanes = native(
            "axiom Simd.shrv {S : Type} (d : Simd S) : d.u32s → d.u32s → RustM d.u32s",
            "Opsu32s",
            "shrv",
            true,
        )
        .unwrap();
        assert!(lanes.contains("(d.vec.read x1).val.all (fun b => decide (b.bv.toNat < 32))"));
        assert!(lanes.ends_with("else fail Error.panic"));
    }

    #[test]
    fn native_width_is_not_fixed_at_four_lanes() {
        assert_eq!(
            native_type("u16s").as_deref(),
            Some("Std.Array Std.U16 (usize (d.width.val * 32 / 16))")
        );
        assert_eq!(
            native_type("mask32s").as_deref(),
            Some("Std.Array Bool d.width")
        );
        assert!(native_type("not_a_vector").is_none());
    }

    #[test]
    fn unsupported_declarations_fail_closed() {
        assert!(fixed("axiom fearless_simd.u32x4.unmodeled : S → RustM Std.U32").is_err());
        assert!(fixed("axiom fearless_simd.u32x4.reverse : S → Std.U32").is_err());
        assert!(token("axiom Simd.bad : S → RustM Std.U32", "bad").is_err());
        assert!(split_outer("S → (U64 → RustM U64", '→').is_err());
    }
}
