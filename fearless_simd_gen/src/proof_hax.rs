// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Rust signature dependency for Charon. Only method *types* are used here.
//! The extraction helper supplies reviewed Lean definitions and reconstructs
//! imported opaque signatures, never code for a downstream algorithm.
use crate::{
    proof_api::{Api, Method},
    types::{SIMD_TYPES, ScalarType, VecType},
};
use std::{collections::BTreeSet, fmt::Write as _};

fn native(t: VecType) -> String {
    t.scalar.native_width_name(t.scalar_bits).to_string()
}

pub(crate) fn status(group: &str, m: &Method) -> &'static str {
    let name = m.name.as_str();
    if group == "blanket" {
        return "conversion law: library operands";
    }
    if name.starts_with("shl") || name.starts_with("shr") {
        return "partial: in-range shifts";
    }
    if name.contains("swizzle_dyn") && !name.contains("precise") {
        return "partial: in-range byte indices";
    }
    if name.starts_with("relaxed_narrow") || name.starts_with("clamp") {
        return "partial: valid range";
    }
    if m.ty.scalar == ScalarType::Float || name.contains("cvt_") || name == "float_from" {
        return "partial: deterministic floating-point domain";
    }
    match name {
        "from_fn" => "ordered callback law",
        "from_slice" | "store_slice" | "index" | "index_mut" | "set" | "test" => {
            "partial: length or bounds"
        }
        "simd_from" | "from_vector" if m.ty.scalar == ScalarType::Mask => "partial: canonical mask",
        "token" => "backend token",
        _ => "lane law",
    }
}

fn signature(m: &Method, native: bool) -> String {
    if m.ty.rust_name() == "u32x4" {
        if m.name == "simd_from" {
            return "fn simd_from<T: Input32>(simd: S, x: T) -> Self".into();
        }
        if m.name == "simd_gt" {
            return if native {
                "fn simd_gt(self, rhs: impl Input32) -> S::mask32s"
            } else {
                "fn simd_gt(self, rhs: impl Input32) -> mask32x4<S>"
            }
            .into();
        }
    }

    // Abstract conversions have overloaded argument types. Charon retains
    // each inferred argument type, without importing the conversion graph.
    let mut sig = match m.name.as_str() {
        "simd_from" => "fn simd_from<T>(simd: S, x: T) -> Self".into(),
        "select" => "fn select<T>(self, if_true: T, if_false: T) -> T".into(),
        "float_from" => "fn float_from<T>(x: T) -> Self".into(),
        "bitcast" => "fn bitcast<U>(self) -> U".into(),
        "to_int" | "to_int_precise" | "to_float" => format!("fn {}<T>(self) -> T", m.name),
        _ => m.sig.clone(),
    };
    while let Some(i) = sig.find("impl SimdInto<") {
        let end = i + sig[i..].find(", S>").unwrap() + 4;
        sig.replace_range(i..end, "impl Sized");
    }
    sig
}

pub(crate) fn render(api: &Api, mut out: String) -> anyhow::Result<String> {
    let widths: Vec<_> = SIMD_TYPES
        .iter()
        .copied()
        .filter(|v| v.n_bits() == 128)
        .collect();
    let mut prelude = String::from("Simd,SimdInto,SimdFrom");
    let mut simd = String::new();
    let mut sse2 = String::new();
    for &ty in SIMD_TYPES {
        let v = ty.rust_name();
        let elem = ty.scalar_rust().to_string();
        let n = ty.len;
        writeln!(
            out,
            "#[derive(Copy, Clone)] pub struct {v}<S = Sse2>([{};{n}],S);",
            if ty.scalar == ScalarType::Mask {
                "bool"
            } else {
                &elem
            }
        )?;
        writeln!(out, "impl<S: Simd> {v}<S> {{ pub const LEN: usize={n};")?;
        let mut seen = BTreeSet::new();
        for m in api.fixed.iter().filter(|m| m.ty == ty) {
            if seen.insert(&m.name) {
                writeln!(out, "pub {} {{ unimplemented!() }}", signature(m, false))?;
            }
        }
        writeln!(out, "}}")?;
        let mut bounds = String::new();
        if v == "u32x4" {
            bounds.push_str(" + Input32");
        }
        for m in api.operators.iter().filter(|m| m.ty == ty) {
            let assoc = m
                .output
                .as_ref()
                .map(|t| {
                    format!(
                        "type {}={t};",
                        if m.name == "deref" {
                            "Target"
                        } else {
                            "Output"
                        }
                    )
                })
                .unwrap_or_default();
            writeln!(
                out,
                "{} {{ {assoc} {} {{unimplemented!()}} }}",
                m.owner, m.sig
            )?;
            if let Some((op, target)) = m.owner.split_once(" for ")
                && target == format!("{v}<S>")
                && op.contains("core::ops::")
            {
                let mut op = op
                    .trim_start_matches("impl<S: Simd> ")
                    .replace(&format!("{v}<S>"), "Self");
                if let Some(t) = &m.output {
                    if op.ends_with('>') {
                        op.pop();
                        op.push(',');
                    } else {
                        op.push('<');
                    }
                    if m.name == "deref" {
                        op.push_str("Target=A>");
                    } else {
                        write!(op, "Output={t}>")?;
                    }
                }
                // Repeating the immutable supertrait splits its associated
                // type into two unrelated projections during Charon lowering.
                match m.name.as_str() {
                    "index" | "deref" => continue,
                    "index_mut" => op = format!("core::ops::IndexMut<usize,Output={elem}>"),
                    "deref_mut" => op.push_str("<Target=A>"),
                    _ => {}
                }
                write!(bounds, " + {op}")?;
            }
        }
        if ty.n_bits() != 128 {
            continue;
        }
        let name = native(ty);
        let tag = format!("Ops{name}");
        write!(prelude, ", {tag}")?;
        let mut methods = String::new();
        seen.clear();
        for m in api.native.iter().filter(|m| m.ty == ty) {
            if m.name == "simd_from" {
                let t = if m.sig.contains("Self::Array") {
                    "A"
                } else {
                    &elem
                };
                write!(bounds, " + SimdFrom<{t}, S>")?;
                let src = if t == "A" {
                    format!("[{elem}; {n}]")
                } else {
                    elem.clone()
                };
                writeln!(
                    out,
                    "impl<S: Simd> SimdFrom<{src}, S> for {v}<S> {{fn simd_from(_:S,_:{src})->Self {{unimplemented!()}} }}"
                )?;
                continue;
            }
            if seen.insert(&m.name) {
                writeln!(methods, "{} {{unimplemented!()}}", signature(m, true))?;
            }
        }
        let mut params = String::from("S");
        let mut args = String::from("Self");
        let mut inst = String::from("S");
        for t in &widths {
            let assoc = native(*t);
            let path = format!("S::{assoc}");
            if methods.contains(&path) {
                methods = methods.replace(&path, &format!("V{assoc}"));
                write!(params, ", V{assoc}")?;
                write!(args, ", Self::{assoc}")?;
                write!(inst, ", {}<S>", t.rust_name())?;
            }
        }
        if methods.contains("Self::Array") || bounds.contains("Target=A") {
            methods = methods.replace("Self::Array", "A");
            params.push_str(", A");
            write!(args, ", Self::Arr{name}")?;
            write!(inst, ", [{elem}; {n}]")?;
            let input = if name == "u32s" { " + Input32" } else { "" };
            writeln!(simd, "type Arr{name}: Copy + AsRef<[{elem}]>{input};")?;
            writeln!(sse2, "type Arr{name}=[{elem}; {n}];")?;
        }
        writeln!(
            out,
            "pub trait {tag}<{params}>: Copy {bounds} {{ const LEN: usize; {methods} }}"
        )?;
        writeln!(
            out,
            "impl<S:Simd> {tag}<{inst}> for {v}<S> {{ const LEN:usize={n}; }}"
        )?;
        writeln!(simd, "type {name}: {tag}<{args}>;")?;
        writeln!(sse2, "type {name}={v}<Self>;")?;
    }
    for m in &api.token {
        writeln!(simd, "{} {{unimplemented!()}}", m.sig)?;
    }
    writeln!(
        out,
        "pub trait Simd: Copy + Backend<Self> {{ {simd} }}
impl Simd for Sse2 {{ {sse2} }}
pub mod prelude {{pub use super::{{{prelude}}};}}"
    )?;
    Ok(out)
}
