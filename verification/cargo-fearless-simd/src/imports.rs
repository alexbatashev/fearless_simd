// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Resolve just the SIMD imports used by this extraction. The scratch Aeneas
//! pass exposes signatures only. Its executable definitions are discarded.
#[path = "lifted.rs"]
mod lifted;
use crate::semantics;
use anyhow::{Context, Result, ensure};
use regex::Regex;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Templates {
    types: String,
    external_types: String,
    functions: String,
}

fn mark_simd(data: &mut Value, name: &str) -> Result<()> {
    ensure!(
        name != "fearless_simd" && data["translated"]["crate_name"] == name,
        "expected a matching downstream LLBC crate"
    );
    for key in [
        "type_decls",
        "trait_decls",
        "trait_impls",
        "fun_decls",
        "global_decls",
    ] {
        for item in data["translated"][key]
            .as_array_mut()
            .context("unexpected Charon schema")?
        {
            if item["item_meta"]["name"][0]["Ident"] == json!(["fearless_simd", 0]) {
                let local = &mut item["item_meta"]["is_local"];
                ensure!(
                    *local == false,
                    "refusing to assume a local SIMD declaration"
                );
                *local = Value::Bool(true);
            }
        }
    }
    Ok(())
}

fn validate_roots(data: &Value, name: &str, items: &[String]) -> Result<()> {
    let functions = data["translated"]["fun_decls"]
        .as_array()
        .context("missing function declarations")?;
    for item in items {
        let path: Vec<_> = std::iter::once(name)
            .chain(item.split("::").skip(1))
            .map(|part| json!({"Ident": [part, 0]}))
            .collect();
        ensure!(
            functions
                .iter()
                .any(|f| f["item_meta"]["name"].as_array() == Some(&path)
                    && f["item_meta"]["is_local"] == true
                    && f["body"]["Structured"].is_object()),
            "no concrete local LLBC function body for {item}"
        );
    }
    for f in functions {
        let path = &f["item_meta"]["name"];
        if path[0]["Ident"] == json!(["fearless_simd", 0]) {
            let last = path
                .as_array()
                .and_then(|p| p.last())
                .and_then(|v| v["Ident"][0].as_str());
            ensure!(
                !matches!(last, Some("unsupported_dispatch" | "new" | "baseline")),
                "runtime dispatch is outside the SIMD model; use --item to select a generic kernel instead"
            );
        }
    }
    Ok(())
}

fn declarations(root: &Path, name: &str, items: &[String]) -> Result<Templates> {
    let source = root.join("llbc").join(format!("{name}.llbc"));
    let mut data: Value =
        serde_json::from_slice(&fs::read(&source).with_context(|| source.display().to_string())?)?;
    validate_roots(&data, name, items)?;
    mark_simd(&mut data, name)?;
    let dir = tempfile::tempdir()?;
    let scratch = dir.path().join(format!("{name}.llbc"));
    serde_json::to_writer(std::io::BufWriter::new(fs::File::create(&scratch)?), &data)?;
    let cache = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".cache"));
    let exe = env::var_os("AENEAS")
        .map(PathBuf::from)
        .unwrap_or_else(|| cache.join("hax/tools/aeneas/build-cfd79c8/aeneas"));
    let output = Command::new(&exe)
        .args(["-backend", "lean", "-dest"])
        .arg(dir.path())
        .args(["-split-files", "-no-progress-bar"])
        .arg(scratch)
        .output()
        .with_context(|| exe.display().to_string())?;
    ensure!(
        output.status.success(),
        "Aeneas signature discovery failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let read = |file: &str| {
        let path = dir.path().join(file);
        if path.try_exists()? {
            fs::read_to_string(path)
        } else {
            Ok(String::new())
        }
    };
    Ok(Templates {
        types: read("Types.lean")?,
        external_types: read("TypesExternal_Template.lean")?,
        functions: read("FunsExternal_Template.lean")?,
    })
}

fn signatures<'a>(client: &str, types: &'a str, out: &mut String) -> Result<Vec<&'a str>> {
    let mut structs = HashMap::new();
    let binder = Regex::new(r"\((\w+)\s*:")?;
    let fields = Regex::new(r"(?m)^  (\w+)\s*:\s*(.+(?:\n    .+)*)")?;
    for block in types.split("\n\n") {
        let Some((_, tail)) = block.split_once("structure fearless_simd.") else {
            continue;
        };
        let Some((header, body)) = tail.split_once("where\n") else {
            continue;
        };
        let tag = header
            .split_whitespace()
            .next()
            .context("empty trait name")?;
        let params: Vec<_> = binder
            .captures_iter(header)
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        let methods: Vec<_> = fields
            .captures_iter(body)
            .map(|c| (c.get(1).unwrap().as_str(), c.get(2).unwrap().as_str()))
            .collect();
        structs.insert(tag, (params, methods));
    }
    let Some((params, simd)) = structs.get("Simd") else {
        return Ok(Vec::new());
    };
    let mut vars = HashMap::from([("Self", String::from("S"))]);
    let mut lifted_fields = Vec::new();
    for &param in params.iter().skip(1) {
        let field = param
            .strip_prefix("Self_")
            .context("unknown lifted Simd parameter")?;
        ensure!(
            !lifted_fields.contains(&field),
            "duplicate lifted type {field}"
        );
        lifted_fields.push(field);
    }
    let associated = params
        .iter()
        .skip(1)
        .copied()
        .zip(lifted_fields.iter().copied())
        .chain(
            simd.iter()
                .filter(|(_, ty)| *ty == "Type")
                .map(|&(name, _)| (name, name)),
        );
    for (param, name) in associated {
        vars.insert(param, format!("d.{name}"));
        if !matches!(name, "u32s" | "mask32s" | "Arru32s") {
            let value = semantics::native_type(name)
                .with_context(|| format!("unrecognized associated type {name}"))?;
            writeln!(
                out,
                "abbrev Simd.{name} {{S : Type}} (d : Simd S) := {value}"
            )?;
        }
    }
    let word = Regex::new(r"\b\w+\b")?;
    let subst = |s: &str, m: &HashMap<&str, String>| {
        word.replace_all(s, |c: &regex::Captures| {
            m.get(&c[0]).cloned().unwrap_or_else(|| c[0].to_owned())
        })
        .into_owned()
    };
    for &(name, ty) in simd {
        if ty == "Type" || !client.contains(&format!(".{name}")) {
            continue;
        }
        if !name.starts_with("Ops") {
            if ty.contains("RustM") {
                let decl = format!(
                    "axiom Simd.{name} {{S : Type}} (d : Simd S) : {}",
                    subst(ty, &vars)
                );
                writeln!(out, "{}", semantics::token(&decl, name)?)?;
            }
            continue;
        }
        let mut args = ty.trim_start_matches("fearless_simd.").split_whitespace();
        let tag = args.next().context("missing SIMD projection")?;
        let (params, methods) = structs
            .get(tag)
            .with_context(|| format!("unknown projection {tag}"))?;
        let exact = tag == "Opsu32s";
        if exact {
            writeln!(
                out,
                "abbrev Simd.{name} {{S : Type}} (d : Simd S) := d.NativeInst"
            )?;
        } else {
            writeln!(
                out,
                "structure {tag} (S : Type) where\n  token : Simd S\nabbrev Simd.{name} {{S : Type}} (d : Simd S) : {tag} S := ⟨d⟩"
            )?;
            if tag == "Opsmask32s" {
                writeln!(
                    out,
                    "abbrev Opsmask32s.test {{S}} (d : Opsmask32s S) := d.token.test\nabbrev Opsmask32s.LEN {{S}} (d : Opsmask32s S) := d.token.LEN"
                )?;
            }
        }
        ensure!(
            args.clone().count() == params.len(),
            "unexpected type argument count for {tag}"
        );
        let mut replacements = HashMap::new();
        for (&p, a) in params.iter().zip(args) {
            let t = vars
                .get(a)
                .with_context(|| format!("unknown SIMD argument {a}"))?;
            replacements.insert(
                p,
                if exact {
                    t.clone()
                } else {
                    t.replace("d.", "d.token.")
                },
            );
        }
        for &(field, sig) in methods {
            if !client.contains(&format!(".{name}.{field}"))
                || tag == "Opsmask32s" && matches!(field, "test" | "LEN")
                || exact && matches!(field, "Input32Inst" | "LEN" | "simd_gt" | "compress")
            {
                continue;
            }
            let owner = if exact { "Simd" } else { tag };
            let signature = subst(sig, &replacements).replace("core.ops.", "CoreModels.core.ops.");
            let decl = format!("axiom {owner}.{field} {{S : Type}} (d : {owner} S) : {signature}");
            writeln!(out, "{}", semantics::native(&decl, tag, field, exact)?)?;
        }
    }
    Ok(lifted_fields)
}

const OPEN: &str = "open CoreModels Aeneas\nopen Aeneas.Std hiding namespace core alloc\nopen RustM\nset_option linter.unusedVariables false";

pub fn generate(root: &Path, module: &str, name: &str, items: &[String]) -> Result<()> {
    let path = root.join(module);
    let client = fs::read_to_string(path.join("Extraction/Funs.lean"))?;
    ensure!(
        client
            .lines()
            .any(|l| l == format!("-- [{name}]: function definitions")),
        "incorrect extraction header for {name}"
    );
    ensure!(
        !Regex::new(r"\b(sorry|sorryAx|admit|axiom)\b")?.is_match(&client),
        "unresolved proof hole in extracted caller"
    );
    let templates = declarations(root, name, items)?;
    let mut types = include_str!("../../support/hax/Primitives.lean").replace(
        "end fearless_simd",
        concat!(
            include_str!("../../support/hax/Float.lean.in"),
            "\n",
            include_str!("../../support/hax/Conversions.lean.in"),
            "\nend fearless_simd"
        ),
    );
    writeln!(types, "\nnamespace fearless_simd\n{OPEN}")?;
    for cap in Regex::new(r"(?m)^axiom fearless_simd\.(([a-z0-9]+)x(\d+)) ")?
        .captures_iter(&templates.external_types)
    {
        if !matches!(&cap[1], "u32x4" | "mask32x4") {
            writeln!(
                types,
                "abbrev {} (_ : Type) := Std.Array {} {}#usize",
                &cap[1],
                semantics::element(&cap[2]),
                &cap[3]
            )?;
        }
    }
    let fields = signatures(&client, &templates.types, &mut types)?;
    writeln!(types, "end fearless_simd")?;
    let mut funs = format!(
        "module\npublic import {module}.Extraction.Types\npublic import {module}.Assumptions.TypesExternal\n@[expose] public section\nopen fearless_simd\n{OPEN}\n"
    );
    // Aeneas erases shared references. Copying an Option<&T> therefore
    // returns the same value, without invoking Clone or executing a callback.
    if client.contains("core.option.OptionShared0T.copied") {
        ensure!(
            templates.functions.split("\n\n").filter_map(|block| block.split_once("\naxiom ")).any(|(_, decl)| {
                decl.split_whitespace().eq("core.option.OptionShared0T.copied {T : Type _} (markerCopyInst : core.marker.Copy T) : Option T → RustM (Option T)".split_whitespace())
            }),
            "unexpected Option::copied signature"
        );
        writeln!(
            funs,
            "def CoreModels.core.option.OptionShared0T.copied {{T : Type}} (_ : core.marker.Copy T) (x : core.option.Option T) : RustM (core.option.Option T) := ok x"
        )?;
    }
    for block in templates.functions.split("\n\n") {
        if !block.starts_with("/-- [fearless_simd::") {
            continue;
        }
        let Some((_, decl)) = block.split_once("\naxiom ") else {
            continue;
        };
        let decl = decl.trim_start_matches("fearless_simd.");
        let symbol = decl
            .split_whitespace()
            .next()
            .context("empty declaration")?;
        if symbol.ends_with(".default") || types.contains(&format!("def {symbol} ")) {
            continue;
        }
        ensure!(
            decl.contains("RustM"),
            "unrecognized SIMD signature {symbol}"
        );
        writeln!(
            funs,
            "{}",
            semantics::fixed(&format!("axiom fearless_simd.{decl}"))?
        )?;
    }
    if !fields.is_empty() {
        funs = lifted::specialize(&funs, &fields)?;
    }
    let holes = Regex::new(r"\b(sorry|sorryAx|admit|axiom)\b")?;
    for (name, src) in [("TypesExternal", types), ("FunsExternal", funs)] {
        if let Some(line) = src.lines().find(|line| holes.is_match(line)) {
            anyhow::bail!("unresolved {name} signature: {line}");
        }
        fs::write(path.join(format!("Assumptions/{name}.lean")), src)?;
    }
    if !fields.is_empty() {
        let src = lifted::specialize(&client, &fields)?;
        fs::write(path.join("Extraction/Funs.lean"), src)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_missing_or_opaque_roots_and_dispatch() {
        let mut data = json!({"translated":{"fun_decls":[{"item_meta":{"name":[{"Ident":["app",0]},{"Ident":["foo",0]}],"is_local":true},"body":{"Structured":{}}}]}});
        let roots = ["crate::foo".to_string()];
        validate_roots(&data, "app", &roots).unwrap();
        assert!(validate_roots(&data, "app", &["crate::other".into()]).is_err());
        data["translated"]["fun_decls"][0]["body"] = json!("Opaque");
        assert!(validate_roots(&data, "app", &roots).is_err());
        data["translated"]["fun_decls"][0]["item_meta"]["name"] =
            json!([{"Ident":["fearless_simd",0]},{"Ident":["unsupported_dispatch",0]}]);
        assert!(validate_roots(&data, "app", &[]).is_err());
    }

    #[test]
    fn refuses_local_simd_replacement() {
        let mut data = json!({"translated":{"crate_name":"app","type_decls":[{"item_meta":{"is_local":true,"name":[{"Ident":["fearless_simd",0]}]}}],"trait_decls":[],"trait_impls":[],"fun_decls":[],"global_decls":[]}});
        assert!(mark_simd(&mut data, "app").is_err());
        assert!(mark_simd(&mut data, "other").is_err());
    }
}
