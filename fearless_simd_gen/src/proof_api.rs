// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Read the actual Rust API, including default methods, operator overloads
//! and conversions not present in the backend operation table.

use crate::types::{SIMD_TYPES, ScalarType, VecType};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};
use syn::{ImplItem, Item, TraitItem, spanned::Spanned};

#[derive(Clone, Debug)]
pub(crate) struct Method {
    pub ty: VecType,
    pub name: String,
    pub sig: String,
    pub owner: String,
    pub output: Option<String>,
}

#[derive(Default)]
pub(crate) struct Api {
    pub token: Vec<Method>,
    pub fixed: Vec<Method>,
    pub native: Vec<Method>,
    pub operators: Vec<Method>,
    pub blanket: Vec<Method>,
}

fn text(source: &str, item: &impl Spanned) -> String {
    source[item.span().byte_range()]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("( ", "(")
        .replace(", )", ")")
        .replace("mut f: impl", "f: impl")
}

fn vector(name: &str) -> Option<VecType> {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .find_map(|part| SIMD_TYPES.iter().copied().find(|ty| part == ty.rust_name()))
}

pub(crate) fn inventory() -> Result<Api> {
    let mut api = Api::default();
    let mut defaults = BTreeMap::<String, Vec<(String, String)>>::new();
    let mut aliases = BTreeMap::<String, BTreeMap<String, String>>::new();
    for file in [
        "generated/simd_trait.rs",
        "traits.rs",
        "generated/simd_types.rs",
        "generated/ops.rs",
    ] {
        let src = fs::read_to_string(format!("fearless_simd/src/{file}"))?;
        for item in syn::parse_file(&src)?.items {
            match item {
                Item::Trait(t) => {
                    let owner = t.ident.to_string();
                    for entry in t.items {
                        if let TraitItem::Fn(f) = entry {
                            let name = f.sig.ident.to_string();
                            let sig = text(&src, &f.sig);
                            if owner == "Simd" {
                                if matches!(name.as_str(), "vectorize" | "level") {
                                    continue;
                                }
                                let ty = vector(&name).with_context(|| name.clone())?;
                                api.token.push(Method {
                                    owner: owner.clone(),
                                    ty,
                                    name,
                                    sig,
                                    output: None,
                                });
                            } else if f.default.is_some() {
                                defaults.entry(owner.clone()).or_default().push((name, sig));
                            }
                        }
                    }
                }
                Item::Impl(i) if file == "traits.rs" => {
                    let Some((_, path, _)) = &i.trait_ else {
                        continue;
                    };
                    if !matches!(
                        path.segments.last().unwrap().ident.to_string().as_str(),
                        "SimdFrom" | "SimdInto"
                    ) {
                        continue;
                    }
                    for entry in &i.items {
                        if let ImplItem::Fn(f) = entry {
                            api.blanket.push(Method {
                                owner: format!(
                                    "impl{} {} for {}",
                                    text(&src, &i.generics),
                                    text(&src, path),
                                    text(&src, i.self_ty.as_ref())
                                ),
                                ty: SIMD_TYPES[0], // Blanket impls have no single vector type.
                                name: f.sig.ident.to_string(),
                                sig: text(&src, &f.sig),
                                output: None,
                            });
                        }
                    }
                }
                Item::Impl(i) if file.starts_with("generated/") => {
                    let Some((_, path, _)) = &i.trait_ else {
                        continue;
                    };
                    let trait_name = path.segments.last().unwrap().ident.to_string();
                    if matches!(trait_name.as_str(), "Debug" | "Seal") {
                        continue;
                    }
                    let owner = format!(
                        "impl<S: Simd> {} for {}",
                        text(&src, path).trim_start_matches("crate::"),
                        text(&src, i.self_ty.as_ref())
                    );
                    let ty = vector(&text(&src, i.self_ty.as_ref()))
                        .or_else(|| vector(&owner))
                        .with_context(|| owner.clone())?;
                    let op = owner.contains("core::ops::") || trait_name == "From";
                    let mut methods = BTreeMap::new();
                    let mut output = None;
                    for item in &i.items {
                        match item {
                            ImplItem::Type(a) if op => output = Some(text(&src, &a.ty)),
                            ImplItem::Type(a) => {
                                aliases
                                    .entry(ty.rust_name())
                                    .or_default()
                                    .insert(format!("Self::{}", a.ident), text(&src, &a.ty));
                            }
                            ImplItem::Fn(f) => {
                                methods.insert(f.sig.ident.to_string(), text(&src, &f.sig));
                            }
                            _ => {}
                        }
                    }
                    if let Some(extra) = defaults.get(&trait_name) {
                        for (name, sig) in extra {
                            methods.entry(name.clone()).or_insert_with(|| sig.clone());
                        }
                    }
                    let target = if op {
                        &mut api.operators
                    } else {
                        &mut api.fixed
                    };
                    for (name, sig) in methods {
                        target.push(Method {
                            owner: owner.clone(),
                            ty,
                            name,
                            sig,
                            output: output.clone(),
                        });
                    }
                }
                _ => {}
            }
        }
    }
    // Every backend op must have a public token method. The reverse
    // implication does not hold (e.g. casts and default methods).
    let tokens: BTreeSet<_> = api.token.iter().map(|m| m.name.as_str()).collect();
    for ty in SIMD_TYPES {
        for op in crate::ops::ops_for_type(ty) {
            let name = crate::generic::generic_op_name(op.method, ty).to_string();
            ensure!(
                tokens.contains(name.as_str()),
                "Simd missing token method {name}"
            );
        }
    }
    // Specialize associated types from the concrete impls. For native
    // widths, project the shape of the 128-bit implementation onto S's
    // associated types. Block remains a fixed-width vector by definition.
    for method in &mut api.fixed {
        let mut native = method.clone();
        let ty = method.ty;
        let map = &aliases[&ty.rust_name()];
        for (k, v) in map.iter().rev() {
            method.sig = method.sig.replace(k, v);
            if k != "Self::Array" && k != "Self::Block" {
                native.sig = native.sig.replace(k, v);
            }
        }
        ensure!(
            !method.sig.contains("Self::"),
            "unresolved signature {}",
            method.sig
        );
        if ty.n_bits() != 128
            || matches!(
                method.name.as_str(),
                "combine" | "split" | "load_four_interleaved" | "store_four_interleaved"
            )
            || (method.name == "simd_from" && ty.scalar == ScalarType::Mask)
        {
            continue;
        }
        if method.name == "simd_from" && method.sig.contains('[') {
            native.sig = native.sig.replace(&ty.array_name(), "Self::Array");
        }
        for other in SIMD_TYPES.iter().filter(|v| v.n_bits() == 128) {
            native.sig = native.sig.replace(
                &format!("{}<S>", other.rust_name()),
                &format!("S::{}", other.scalar.native_width_name(other.scalar_bits)),
            );
        }
        native.sig = native
            .sig
            .replace("Self::Block", &format!("{}<S>", ty.rust_name()));
        api.native.push(native);
    }
    // A changed denominator requires review of both proof backends.
    ensure!(
        [
            api.token.len(),
            api.fixed.len(),
            api.native.len(),
            api.operators.len(),
            api.blanket.len()
        ] == [2216, 2784, 900, 1336, 2],
        "SIMD API inventory changed: review generated coverage and update counts"
    );
    Ok(api)
}

impl Api {
    /// Each row represents one production declaration or native projection.
    /// Keep overloads distinct even when a proof frontend shares a generic method.
    pub(crate) fn report(&self) -> Result<String> {
        use std::fmt::Write as _;
        let mut report = String::from(
            "surface\tvector\ttrait_or_impl\tsignature\tassociated_type\tverus\thax\tkani\n",
        );
        let mut seen = BTreeSet::new();
        for (group, methods) in [
            ("token", &self.token),
            ("fixed", &self.fixed),
            ("operators", &self.operators),
            ("native", &self.native),
            ("native_operators", &self.operators),
            ("blanket", &self.blanket),
        ] {
            for m in methods {
                let v = m.ty.rust_name();
                if group == "native_operators"
                    && (m.ty.n_bits() != 128
                        || !m.owner.contains("core::ops::")
                        || !m.owner.ends_with(&format!(" for {v}<S>")))
                {
                    continue;
                }
                let native = group.starts_with("native");
                let (vector, owner) = if group == "blanket" {
                    ("*".to_string(), m.owner.clone())
                } else if native {
                    let name = format!("S::{}", m.ty.scalar.native_width_name(m.ty.scalar_bits));
                    let mut owner = m.owner.clone();
                    for t in SIMD_TYPES.iter().filter(|v| v.n_bits() == 128) {
                        owner = owner.replace(
                            &format!("{}<S>", t.rust_name()),
                            &format!("S::{}", t.scalar.native_width_name(t.scalar_bits)),
                        );
                    }
                    if m.name == "simd_from" && m.sig.contains("Self::Array") {
                        owner = owner.replace(&m.ty.array_name(), "Self::Array");
                    }
                    (name, owner)
                } else {
                    (v, m.owner.clone())
                };
                let verus = crate::proof_verus::status(group, m);
                let hax = crate::proof_hax::status(group, m);
                let sig = &m.sig;
                let output = if native && m.name == "deref" {
                    "Self::Array"
                } else {
                    m.output.as_deref().unwrap_or("")
                };
                ensure!(
                    seen.insert((group, owner.clone(), sig)),
                    "duplicate production signature {owner} {sig}"
                );
                writeln!(
                    report,
                    "{group}\t{vector}\t{owner}\t{sig}\t{output}\t{verus}\t{hax}\tproduction"
                )?;
            }
        }
        // Raw target registers have no portable Rust or verifier type. Inventory
        // their platform-specific conversions separately from generic bindings.
        for backend in [
            "fallback", "sse2", "sse4_2", "avx2", "avx512", "neon", "wasm",
        ] {
            let path = format!("fearless_simd/src/generated/{backend}.rs");
            let src = fs::read_to_string(path)?;
            let Some(start) = src.find("impl<S: Simd> ") else {
                continue;
            };
            let src = &src[start..];
            for item in syn::parse_file(src)?.items {
                let Item::Impl(i) = item else { continue };
                let Some((_, path, _)) = i.trait_ else {
                    continue;
                };
                let owner = format!(
                    "impl<S: Simd> {} for {}",
                    text(src, &path),
                    text(src, i.self_ty.as_ref())
                );
                ensure!(
                    matches!(
                        path.segments.last().unwrap().ident.to_string().as_str(),
                        "From" | "SimdFrom"
                    ),
                    "unexpected backend impl {owner}"
                );
                let vector = vector(&owner).with_context(|| owner.clone())?.rust_name();
                for entry in i.items {
                    if let ImplItem::Fn(f) = entry {
                        let sig = text(src, &f.sig);
                        writeln!(
                            report,
                            "interop/{backend}\t{vector}\t{owner}\t{sig}\t\toutside model\toutside model\ttarget-specific"
                        )?;
                    }
                }
            }
        }
        Ok(report)
    }
}
