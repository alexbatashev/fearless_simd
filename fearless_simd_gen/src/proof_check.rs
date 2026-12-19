// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Match the independently inventoried production API against the emitted
//! declaration trees. Verus uses extended syntax so inspect tokens, not a Rust AST.
//! This is a structural check. Representative call sites exercise type checking.

use crate::proof_api::Api;
use anyhow::{Result, ensure};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Declarations {
    methods: BTreeMap<String, BTreeSet<String>>,
    bounds: BTreeMap<String, String>,
}

fn compact(s: &str) -> String {
    s.split_whitespace().collect()
}

impl Declarations {
    fn scan(&mut self, stream: TokenStream) {
        let tokens: Vec<_> = stream.into_iter().collect();
        let mut start = None;
        for (i, t) in tokens.iter().enumerate() {
            match t {
                TokenTree::Ident(id) if id == "impl" || id == "trait" => start = Some(i),
                TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => {
                    let Some(j) = start.take() else {
                        self.scan(g.stream());
                        continue;
                    };
                    let header = compact(
                        &tokens[j..i]
                            .iter()
                            .cloned()
                            .collect::<TokenStream>()
                            .to_string(),
                    );
                    let key = if tokens[j].to_string() == "trait" {
                        let name = tokens[j + 1].to_string();
                        self.bounds.insert(name.clone(), header);
                        name
                    } else {
                        header.replace("impl<S:Copy>", "impl<S:Simd>")
                    };
                    let methods = self.methods.entry(key).or_default();
                    let body: Vec<_> = g.stream().into_iter().collect();
                    for pair in body.windows(2) {
                        if matches!(&pair[0], TokenTree::Ident(id) if id=="fn") {
                            methods.insert(pair[1].to_string());
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn has(&self, owner: &str, name: &str) -> bool {
        self.methods
            .get(owner)
            .is_some_and(|set| set.contains(name))
    }
}

pub(crate) fn validate(api: &Api, file: &str, source: &str) -> Result<()> {
    let mut decl = Declarations::default();
    decl.scan(source.parse().map_err(|e| anyhow::anyhow!("{file}: {e}"))?);
    let mut missing = Vec::new();
    for (group, methods) in [
        ("token", &api.token),
        ("fixed", &api.fixed),
        ("native", &api.native),
        ("operators", &api.operators),
        ("blanket", &api.blanket),
    ] {
        for m in methods {
            let v = m.ty.rust_name();
            let native = m.ty.scalar.native_width_name(m.ty.scalar_bits).to_string();
            let name = m.name.as_str();
            let ok = match group {
                "token" => decl.has("Simd", name),
                "blanket" => decl.has(
                    if name == "simd_from" {
                        "SimdFrom"
                    } else {
                        "SimdInto"
                    },
                    name,
                ),
                "operators" => decl.has(&compact(&m.owner), name),
                // Resolve both overloads through the trait, not an inherent
                // method that would make prelude glob imports ambiguous.
                "native" if name == "simd_from" => {
                    let (owner, array) = if file == "hax/model.rs" {
                        (format!("Ops{native}"), "A")
                    } else {
                        (format!("Ops_{native}"), "Self::Array")
                    };
                    let input = if m.sig.contains("Self::Array") {
                        array.to_string()
                    } else {
                        m.ty.scalar_rust().to_string()
                    };
                    let required = format!("SimdFrom<{input},S>");
                    decl.has("SimdFrom", name)
                        && decl
                            .bounds
                            .get(&owner)
                            .is_some_and(|b| b.split('+').any(|bound| bound == required))
                }
                "native" => {
                    decl.has(&format!("Ops_{native}"), name)
                        || decl.has(&format!("Ops{native}"), name)
                        || (native == "u32s" && decl.has("NativeVector", name))
                        || (native == "mask32s" && decl.has("NativeMask", name))
                }
                _ => decl.has(&format!("impl<S:Simd>{v}<S>"), name),
            };
            if !ok {
                missing.push(format!("{group}: {} {}", m.owner, m.sig));
            }
        }
    }
    for m in api.operators.iter().filter(|m| m.ty.n_bits() == 128) {
        let Some((op, ty)) = m.owner.split_once(" for ") else {
            continue;
        };
        if !op.contains("core::ops::") || ty != format!("{}<S>", m.ty.rust_name()) {
            continue;
        }
        let native = m.ty.scalar.native_width_name(m.ty.scalar_bits).to_string();
        let op = op.rsplit("::").next().unwrap();
        // Check the rhs too: Add<Self> must not hide a missing Add<u32>,
        // and AddAssign does not provide Add.
        let (op, rhs) = op.split_once('<').map_or((op, "Self"), |(name, rhs)| {
            (name, rhs.trim_end_matches('>'))
        });
        let found = [format!("Ops_{native}"), format!("Ops{native}")]
            .iter()
            .any(|t| {
                decl.bounds.get(t).is_some_and(|b| {
                    b.split('+').any(|bound| {
                        let Some(bound) = bound
                            .strip_prefix("core::ops::")
                            .or_else(|| bound.strip_prefix("Law"))
                        else {
                            return false;
                        };
                        let (name, args) = bound.split_once('<').unwrap_or((bound, ""));
                        let arg = args.split([',', '>']).next().unwrap();
                        let operand = if arg.is_empty() || arg.contains('=') {
                            "Self"
                        } else {
                            arg
                        };
                        let inherited = t == &format!("Ops{native}")
                            && matches!((name, op), ("IndexMut", "Index") | ("DerefMut", "Deref"))
                            && args.contains(if op == "Index" { "Output=" } else { "Target=" });
                        (name == op || inherited) && operand == rhs
                    })
                })
            });
        if !found {
            missing.push(format!("{native} {op}<{rhs}>"));
        }
    }
    ensure!(
        missing.is_empty(),
        "{file}: {} missing API declarations including {:?}",
        missing.len(),
        &missing[..missing.len().min(12)]
    );
    Ok(())
}
