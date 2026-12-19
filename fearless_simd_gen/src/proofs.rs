// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Bind reviewed, language-specific SIMD semantics to the public API inventory.

use std::{fs, path::Path};

use anyhow::{Context, Result, ensure};

use crate::{
    ops::{OpKind, OpSig, ops_for_type},
    types::{SIMD_TYPES, ScalarType, VecType},
};

// Use the very same backend instances and fallback selectors as make_simd_impl.
fn native_widths() -> String {
    use std::fmt::Write as _;
    let mut cases = String::new();
    let mut widths = String::new();
    let mut add = |name: &str, bits: usize| {
        writeln!(cases, "  | {name}").unwrap();
        writeln!(widths, "  | .{name} => {}#usize", bits / 32).unwrap();
    };
    for backend in crate::MODULES.iter().filter_map(|m| m.level()) {
        add(backend.name(), backend.native_width());
    }
    for bits in crate::level::KANI_FALLBACK_WIDTHS {
        add(&format!("KaniFallback{bits}"), bits);
    }
    format!(
        "inductive NativeBackend where\n{cases}\ndef NativeBackend.width : NativeBackend → Usize\n{widths}"
    )
}

pub(crate) fn generate(check: bool) -> Result<()> {
    // The fixed-width bindings use u32x4. Associated vectors can use any u32 width.
    let ty = VecType::new(ScalarType::Unsigned, 32, 4);
    ensure!(SIMD_TYPES.contains(&ty), "missing u32x4 vector");
    let vectors: Vec<_> = SIMD_TYPES
        .iter()
        .filter(|v| v.scalar == ty.scalar && v.scalar_bits == ty.scalar_bits)
        .map(|v| (v, ops_for_type(v)))
        .collect();
    let method = |name: &'static str, signature: fn(OpSig) -> bool| -> Result<_> {
        for (vector, ops) in &vectors {
            ensure!(
                ops.iter().any(|op| op.method == name
                    && op.kind == OpKind::BaseTraitMethod
                    && signature(op.sig)),
                "missing or changed {} method {name}",
                vector.rust_name()
            );
        }
        Ok(name)
    };
    let compare = method("simd_gt", |sig| matches!(sig, OpSig::Compare))?;
    let compress = method("compress", |sig| {
        matches!(sig, OpSig::Compress { merge: false })
    })?;

    let api = crate::proof_api::inventory()?;
    let root = Path::new("verification/support");
    for relative in ["verus/primitives.rs", "hax/model.rs", "hax/Primitives.lean"] {
        let path = root.join(relative);
        let template = root.join(format!("{relative}.in"));
        let source = fs::read_to_string(&template)
            .with_context(|| format!("reading {}", template.display()))?;
        let generated = source
            .replace("{{native_widths}}", &native_widths())
            .replace("{{vector}}", &ty.rust_name())
            .replace("{{mask}}", &ty.mask_ty().rust_name())
            .replace("{{scalar}}", &ty.scalar_rust().to_string())
            .replace("{{lanes}}", &ty.len.to_string())
            .replace("{{compare}}", compare)
            .replace("{{compress}}", compress);
        ensure!(
            !generated.contains("{{"),
            "unknown binding in {}",
            template.display()
        );
        let generated = match relative {
            "hax/model.rs" => crate::proof_hax::render(&api, generated)?,
            "verus/primitives.rs" => crate::proof_verus::render(&api, generated)?,
            _ => generated,
        };
        if check && relative.ends_with(".rs") {
            crate::proof_check::validate(&api, relative, &generated)?;
        }
        emit(&path, &generated, check)?;
    }
    emit(&root.join("coverage.tsv"), &api.report()?, check)
}

fn emit(path: &Path, generated: &str, check: bool) -> Result<()> {
    if check {
        ensure!(
            fs::read_to_string(path)? == generated,
            "{} is stale. Run cargo run -p fearless_simd_gen -- --proofs",
            path.display()
        );
    } else {
        fs::write(path, generated)?;
    }
    Ok(())
}
