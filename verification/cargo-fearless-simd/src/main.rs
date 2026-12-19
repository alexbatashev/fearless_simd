// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Cargo entry point for direct downstream SIMD verification.
mod conversions;
mod floats;
mod imports;
mod semantics;

use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, Subcommand};
use std::{
    env,
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Parser)]
#[command(name = "cargo", bin_name = "cargo")]
enum Cargo {
    /// Verify downstream SIMD kernels using the library proof models.
    FearlessSimd {
        #[command(subcommand)]
        command: Tool,
    },
}
#[derive(Subcommand)]
enum Tool {
    /// Extract the production library source with hax and install the Lean definitions.
    Hax {
        /// Manifest of a downstream library package.
        #[arg(long, default_value = "Cargo.toml")]
        manifest_path: PathBuf,
        /// Separate manifest with the same library path for complex dependency sets.
        #[arg(long)]
        proof_manifest_path: Option<PathBuf>,
        /// Extract this crate-relative function and its dependencies. Repeat for more roots.
        #[arg(long, value_name = "crate::path::function")]
        item: Vec<String>,
        /// Typecheck this Lean file in the extracted project. Repeat in dependency order.
        #[arg(long, value_name = "FILE")]
        check: Vec<PathBuf>,
    },
    /// Run the same Kani harnesses at each modeled native width.
    #[command(disable_help_flag = true)]
    Kani {
        /// Arguments passed to cargo kani.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
}

fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd
        .status()
        .with_context(|| format!("starting {:?}", cmd.get_program()))?;
    ensure!(
        status.success(),
        "{:?} failed ({status})",
        cmd.get_program()
    );
    Ok(())
}

fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn main() -> Result<()> {
    let Cargo::FearlessSimd { command } = Cargo::parse();
    match command {
        Tool::Hax {
            manifest_path,
            proof_manifest_path,
            check,
            item,
        } => hax(
            &manifest_path,
            proof_manifest_path.as_deref(),
            &check,
            &item,
        ),
        Tool::Kani { args } => {
            for bits in [128, 256, 512] {
                eprintln!("Kani scalar fallback proof backend ({bits} bits)");
                let mut flags = env::var("RUSTFLAGS").unwrap_or_default();
                ensure!(
                    !flags.contains("fearless_simd_kani_")
                        && !flags.contains("fearless_simd_expected_bits")
                        && env::var_os("CARGO_ENCODED_RUSTFLAGS").is_none(),
                    "remove conflicting width or encoded Rust flags"
                );
                if bits != 128 {
                    flags.push_str(&format!(" --cfg fearless_simd_kani_{bits}"));
                }
                flags.push_str(&format!(" --cfg fearless_simd_expected_bits=\"{bits}\""));
                run(cargo()
                    .arg("kani")
                    .args(&args)
                    .env("RUSTFLAGS", flags.trim()))?;
            }
            Ok(())
        }
    }
}

fn string(path: &Path) -> Result<toml::Value> {
    Ok(toml::Value::String(
        path.to_str().context("non-UTF8 path")?.to_owned(),
    ))
}

fn metadata(manifest: &Path) -> Result<(serde_json::Value, serde_json::Value)> {
    let output = cargo()
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()?;
    ensure!(
        output.status.success(),
        "cargo metadata: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let meta: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let package = meta["packages"]
        .as_array()
        .context("expected packages")?
        .iter()
        .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(manifest))
        .context("specify a library package, not the workspace root")?;
    Ok((package.clone(), meta))
}

fn read_manifest(path: &Path) -> Result<toml::Table> {
    let doc = fs::read_to_string(path)?.parse::<toml::Table>()?;
    for field in ["patch", "replace"] {
        ensure!(
            !doc.contains_key(field),
            "cannot preserve [{field}] from {} during extraction",
            path.display()
        );
    }
    Ok(doc)
}

fn dependencies(
    package: &serde_json::Value,
) -> Result<std::collections::BTreeMap<(String, Option<String>), serde_json::Value>> {
    let mut result = std::collections::BTreeMap::new();
    for dep in package["dependencies"]
        .as_array()
        .context("missing dependencies")?
    {
        if !dep["kind"].is_null() {
            continue;
        }
        let name = dep["rename"]
            .as_str()
            .or_else(|| dep["name"].as_str())
            .context("missing dependency name")?;
        if name == "fearless_simd" {
            ensure!(
                dep["target"].is_null(),
                "cannot substitute a target-specific fearless_simd dependency"
            );
        } else {
            let key = (name.to_owned(), dep["target"].as_str().map(str::to_owned));
            ensure!(
                result.insert(key, dep.clone()).is_none(),
                "duplicate dependency {name} for the same target"
            );
        }
    }
    Ok(result)
}

fn resolve(
    deps: &mut toml::Table,
    base: &Path,
    workspace_root: &Path,
    workspace: &toml::Table,
) -> Result<()> {
    for (dep, val) in deps {
        let mut relative_to = base;
        if val.get("workspace").and_then(toml::Value::as_bool) == Some(true) {
            let inherited = workspace
                .get("workspace")
                .and_then(|v| v.get("dependencies"))
                .and_then(|v| v.get(dep))
                .with_context(|| format!("missing workspace dependency {dep}"))?;
            let mut merged = if let Some(version) = inherited.as_str() {
                let mut t = toml::Table::new();
                t.insert("version".into(), version.into());
                t
            } else {
                inherited
                    .as_table()
                    .context("invalid workspace dependency")?
                    .clone()
            };
            for (key, value) in val.as_table().unwrap() {
                match key.as_str() {
                    "workspace" => (),
                    "features" => merged
                        .entry(key.clone())
                        .or_insert_with(|| toml::Value::Array(Vec::new()))
                        .as_array_mut()
                        .context("invalid workspace features")?
                        .extend(
                            value
                                .as_array()
                                .context("invalid dependency features")?
                                .iter()
                                .cloned(),
                        ),
                    _ => {
                        merged.insert(key.clone(), value.clone());
                    }
                }
            }
            *val = merged.into();
            relative_to = workspace_root;
        }
        if let Some(table) = val.as_table_mut()
            && let Some(path) = table.get("path").and_then(toml::Value::as_str)
        {
            table.insert(
                "path".into(),
                string(&relative_to.join(path).canonicalize()?)?,
            );
        }
    }
    Ok(())
}

fn hax(
    manifest: &Path,
    proof_manifest: Option<&Path>,
    checks: &[PathBuf],
    items: &[String],
) -> Result<()> {
    // Limit this interface to literal Rust paths; never pass user-provided flags.
    let path = regex::Regex::new(r"^crate(::[A-Za-z_]\w*)+$")?;
    for item in items {
        ensure!(
            path.is_match(item),
            "expected crate::path::function, got {item}"
        );
    }
    let manifest = manifest.canonicalize()?;
    let (package, meta) = metadata(&manifest)?;
    let workspace_root = Path::new(
        meta["workspace_root"]
            .as_str()
            .context("missing workspace root")?,
    );
    let production = read_manifest(&manifest)?;
    let workspace = if workspace_root.join("Cargo.toml") == manifest {
        production
    } else {
        let doc = fs::read_to_string(workspace_root.join("Cargo.toml"))?.parse::<toml::Table>()?;
        ensure!(
            !doc.contains_key("patch") && !doc.contains_key("replace"),
            "cannot preserve workspace [patch] or [replace] during extraction"
        );
        doc
    };
    ensure!(
        !package["targets"]
            .as_array()
            .context("missing targets")?
            .iter()
            .any(|t| t["kind"][0] == "custom-build"),
        "cannot preserve build.rs or custom build script configuration during extraction"
    );
    let target = package["targets"]
        .as_array()
        .context("expected targets")?
        .iter()
        .find(|t| t["kind"][0] == "lib")
        .context("expected a Rust library")?;
    let name = target["name"].as_str().context("missing crate name")?;
    ensure!(name != "fearless_simd", "expected a downstream crate");
    let source =
        Path::new(target["src_path"].as_str().context("missing source")?).canonicalize()?;
    let parent = Path::new(
        meta["target_directory"]
            .as_str()
            .context("missing target directory")?,
    )
    .join("fearless-simd")
    .join(name);
    fs::create_dir_all(&parent)?;
    // Unique output prevents stale Lean files or concurrent jobs affecting a proof.
    let tmp = tempfile::Builder::new()
        .prefix("run-")
        .tempdir_in(&parent)?;
    let work = tmp.path().join("extraction");
    fs::create_dir(&work)?;
    let model = tmp.path().join("simd-model");
    fs::create_dir(&model)?;
    fs::write(
        model.join("Cargo.toml"),
        include_str!("../../support/hax/Cargo.toml"),
    )?;
    fs::write(
        model.join("model.rs"),
        include_str!("../../support/hax/model.rs"),
    )?;
    let input = proof_manifest.unwrap_or(&manifest).canonicalize()?;
    let base = input.parent().unwrap();
    let original = read_manifest(&input)?;
    if proof_manifest.is_some() {
        ensure!(
            original
                .get("package")
                .and_then(|v| v.get("build"))
                .is_none_or(|v| v.as_bool() == Some(false))
                && !base.join("build.rs").exists(),
            "cannot use custom build scripts in the proof manifest"
        );
    }
    let mut pkg = toml::Table::new();
    pkg.insert("name".into(), name.into());
    pkg.insert(
        "edition".into(),
        target["edition"]
            .as_str()
            .context("missing edition")?
            .into(),
    );
    pkg.insert(
        "version".into(),
        package["version"]
            .as_str()
            .context("missing version")?
            .into(),
    );
    let mut lib = toml::Table::new();
    lib.insert("path".into(), string(&source)?);
    let mut proof = toml::Table::new();
    proof.insert("package".into(), pkg.into());
    proof.insert("lib".into(), lib.into());
    proof.insert("workspace".into(), toml::Table::new().into());
    if let Some(features) = original.get("features") {
        proof.insert("features".into(), features.clone());
    }
    let mut deps = original
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .context("expected [dependencies]")?
        .clone();
    ensure!(
        deps.contains_key("fearless_simd"),
        "expected a direct dependency named fearless_simd"
    );
    let actual = package["dependencies"]
        .as_array()
        .context("missing dependencies")?
        .iter()
        .find(|dep| {
            dep["kind"].is_null()
                && dep["target"].is_null()
                && dep["rename"].as_str().or_else(|| dep["name"].as_str()) == Some("fearless_simd")
        })
        .context("missing production dependency named fearless_simd")?;
    ensure!(
        !actual["optional"].as_bool().unwrap_or(false),
        "optional fearless_simd dependency requires explicit feature selection"
    );
    let mut simd = toml::Table::new();
    simd.insert("path".into(), string(&model)?);
    deps.insert("fearless_simd".into(), simd.into());
    resolve(&mut deps, base, workspace_root, &workspace)?;
    if let Some(targets) = original.get("target") {
        let mut targets = targets
            .as_table()
            .context("expected [target] table")?
            .clone();
        for (predicate, section) in &mut targets {
            let section = section.as_table_mut().context("invalid target table")?;
            for (kind, table) in section {
                ensure!(
                    matches!(
                        kind.as_str(),
                        "dependencies" | "dev-dependencies" | "build-dependencies"
                    ),
                    "unsupported [target.{predicate}.{kind}]"
                );
                let table = table
                    .as_table_mut()
                    .context("expected target dependency table")?;
                ensure!(
                    !table.contains_key("fearless_simd"),
                    "cannot substitute a target-specific fearless_simd dependency"
                );
                resolve(table, base, workspace_root, &workspace)?;
            }
        }
        proof.insert("target".into(), targets.into());
    }
    proof.insert("dependencies".into(), deps.into());
    fs::write(work.join("Cargo.toml"), toml::to_string(&proof)?)?;
    let (projected, _) = metadata(&work.join("Cargo.toml"))?;
    ensure!(
        package["features"] == projected["features"],
        "proof manifest changes the production Cargo feature graph (including default or transitive enables)"
    );
    ensure!(
        dependencies(&package)? == dependencies(&projected)?,
        "proof manifest changes production library dependencies or their features"
    );
    // Check the production compiler before substituting the signature model.
    run(cargo()
        .args(["check", "--lib", "--manifest-path"])
        .arg(&manifest))?;
    let mut flags = env::var("RUSTFLAGS").unwrap_or_default();
    ensure!(
        !flags.contains("fearless_simd_hax") && env::var_os("CARGO_ENCODED_RUSTFLAGS").is_none(),
        "remove conflicting SIMD hax or encoded Rust flags"
    );
    flags.push_str(" --cfg fearless_simd_hax");
    if !items.is_empty() {
        // Keep associated types as parameters during focused extraction.
        flags.push_str(" --cfg fearless_simd_hax_lift");
    }
    let mut command = cargo();
    command
        .current_dir(&work)
        .env("RUSTFLAGS", flags.trim())
        .args(["hax", "into", "lean"]);
    if !items.is_empty() {
        let roots = items
            .iter()
            .map(|item| format!("--start-from={item}"))
            .collect::<Vec<_>>()
            .join(" ");
        command.arg(format!("--charon-args={roots}"));
    }
    run(&mut command)?;
    let lean = work.join("proofs/lean");
    let module = fs::read_dir(&lean)?
        .collect::<std::io::Result<Vec<_>>>()?
        .into_iter()
        .find(|f| f.path().join("Extraction/Funs.lean").is_file())
        .context("hax produced no functions")?
        .file_name()
        .into_string()
        .map_err(|_| anyhow::anyhow!("invalid module name"))?;
    if !items.is_empty() {
        let functions = fs::read_to_string(lean.join(&module).join("Extraction/Funs.lean"))?;
        for item in items {
            let full = format!("{name}{}", &item[5..]);
            ensure!(
                functions.contains(&format!("/-- [{full}]:")),
                "no extracted body for {item}"
            );
        }
    }
    imports::generate(&lean, &module, name, items)?;
    let _ = tmp.keep();
    eprintln!("Lean project: {}", lean.display());
    if !checks.is_empty() {
        check_proofs(&lean, &module, checks)?;
    }
    Ok(())
}

fn check_proofs(root: &Path, module: &str, checks: &[PathBuf]) -> Result<()> {
    let cached = env::var_os("PILOT_LEAN_PACKAGES").map(PathBuf::from);
    let mut paths = vec![root.to_path_buf()];
    if let Some(pkgs) = &cached {
        let pkgs = pkgs.canonicalize()?;
        paths.push(pkgs.join("aeneas/backends/lean/.lake/build/lib/lean"));
        for entry in fs::read_dir(pkgs)? {
            paths.push(entry?.path().join(".lake/build/lib/lean"));
        }
    } else {
        run(Command::new("lake").current_dir(root).arg("update"))?;
        run(Command::new("lake")
            .current_dir(root)
            .args(["build", &format!("{module}.Extraction.Funs")]))?;
    }
    let lean_path = env::join_paths(paths)?;
    let compile = |src: &Path| -> Result<()> {
        let mut cmd = if cached.is_some() {
            Command::new("lean")
        } else {
            let mut cmd = Command::new("lake");
            cmd.args(["env", "lean"]);
            cmd
        };
        let output = cmd
            .current_dir(root)
            .env("LEAN_PATH", &lean_path)
            .arg("-o")
            .arg(src.with_extension("olean"))
            .arg(src)
            .output()?;
        let log = String::from_utf8_lossy(&output.stdout);
        print!("{log}");
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        ensure!(output.status.success(), "Lean rejected {}", src.display());
        check_axioms(&log)
    };
    if cached.is_some() {
        for file in [
            "Assumptions/TypesExternal",
            "Extraction/TypesExternal",
            "Extraction/Types",
            "Assumptions/FunsExternal",
            "Extraction/FunsExternal",
            "Extraction/Funs",
        ] {
            let src = root.join(module).join(file).with_extension("lean");
            if src.is_file() {
                compile(&src)?;
            }
        }
    }
    let holes = regex::Regex::new(r"\b(sorry|sorryAx|admit|axiom)\b")?;
    for file in checks {
        ensure!(
            file.extension() == Some(OsStr::new("lean")),
            "expected Lean input"
        );
        let target = root.join(file.file_name().unwrap());
        ensure!(
            !target.exists(),
            "refusing duplicate or generated filename: {}",
            target.display()
        );
        let src = fs::read_to_string(file)?;
        if let Some(line) = src.lines().find(|s| holes.is_match(s)) {
            bail!("unexpected proof hole or assumption: {line}");
        }
        fs::write(&target, src)?;
        compile(&target)?;
    }
    Ok(())
}

// Audit every theorem reported with Lean's #print axioms, including dependencies
// introduced indirectly by imported modules. One report may span multiple lines.
fn check_axioms(log: &str) -> Result<()> {
    for entry in log.split("depends on axioms:").skip(1) {
        let list = entry
            .trim_start()
            .strip_prefix('[')
            .and_then(|v| v.split_once(']'))
            .context("malformed Lean axiom report")?
            .0;
        for axiom in list.split(',').map(str::trim) {
            ensure!(
                matches!(axiom, "propext" | "Classical.choice" | "Quot.sound"),
                "unapproved Lean axiom: {axiom}"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_all_reported_dependencies() {
        let good = "'sample' depends on axioms: [propext, Classical.choice, Quot.sound]";
        assert!(check_axioms(good).is_ok());
        assert!(
            check_axioms(&format!(
                "{good}\n'bad' depends on axioms: [propext,\nsorryAx]"
            ))
            .is_err()
        );
    }
}
