// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use regex::Regex;
use std::{fmt::Write as _, fs, path::Path, process::Command};

#[test]
#[ignore = "requires cargo hax, Aeneas and Lean"]
fn downstream() {
    let dir = tempfile::tempdir().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut client = include_str!("../../support/hax/client.rs").to_owned();
    client.push_str("\nuse fearless_simd::*;\n");
    let sig = Regex::new(r"^fn (\w+)(<const \w+: usize>)?\(self, (.*?)\)(.*)$").unwrap();
    let args = Regex::new(r"(?:^|, )(\w+):").unwrap();
    let mut probes = 0;
    for row in include_str!("../../support/coverage.tsv")
        .lines()
        .filter(|l| l.starts_with("token\t"))
    {
        let s = row.split('\t').nth(3).unwrap().replace("Self", "S");
        let matches = sig.captures(&s).unwrap();
        let name = &matches[1];
        let params = &matches[3];
        let ret = &matches[4];
        let values = args
            .captures_iter(params)
            .map(|cap| cap[1].to_owned())
            .collect::<Vec<_>>()
            .join(", ");
        let suffix = if matches.get(2).is_some() {
            "::<0>"
        } else {
            ""
        };
        writeln!(
            client,
            "pub fn probe_{name}<S: Simd>(s: S, {params}){ret} {{ s.{name}{suffix}({values}) }}"
        )
        .unwrap();
        probes += 1;
    }
    assert_eq!(probes, 2216);
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/lib.rs"), client).unwrap();
    let library = root.parent().unwrap().join("fearless_simd");
    fs::write(dir.path().join("Cargo.toml"),format!("[package]\nname='mixed'\nversion='0.1.0'\nedition='2024'\n[workspace]\n[dependencies]\nfearless_simd={{ path={library:?} }}\n")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_cargo-fearless-simd"));
    command
        .env_remove("CARGO_TARGET_DIR")
        .current_dir(dir.path())
        .args(["fearless-simd", "hax"]);
    for file in ["Proofs.lean", "Domains.lean", "Width.lean"] {
        command
            .arg("--check")
            .arg(root.join("support/hax").join(file));
    }
    let output = command.output().unwrap();
    let logs = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{logs}");
    for theorem in [
        "same_correct",
        "matches_correct",
        "masked_min_correct",
        "rotation_bytes_correct",
    ] {
        let line =
            format!("'mixed.{theorem}' depends on axioms: [propext, Classical.choice, Quot.sound]");
        assert!(logs.lines().any(|l| l == line), "{logs}");
        println!("{line}");
    }
    let lean = logs
        .lines()
        .find_map(|s| s.strip_prefix("Lean project: "))
        .unwrap();
    let project = Path::new(lean).join("Mixed");
    let extracted = fs::read_to_string(project.join("Extraction/Funs.lean")).unwrap();
    assert_eq!(extracted.matches("\ndef probe_").count(), probes);
    let types = fs::read_to_string(project.join("Assumptions/TypesExternal.lean")).unwrap();
    assert!(types.contains("def Simd.add_u32x4"));
    let functions = fs::read_to_string(project.join("Assumptions/FunsExternal.lean")).unwrap();
    assert!(functions.contains("def fearless_simd.i16x8.store_slice"));
    assert!(
        !Regex::new(r"\b(axiom|admit|sorry|sorryAx)\b")
            .unwrap()
            .is_match(&extracted)
    );
}

#[test]
fn rejects_divergent_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let member = root.join("member");
    fs::create_dir_all(member.join("src")).unwrap();
    fs::write(member.join("src/lib.rs"), "").unwrap();
    let workspace = format!(
        "[workspace]\nmembers=['member']\nresolver='3'\n[workspace.dependencies]\nfearless_simd={{ path={:?} }}\n",
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("fearless_simd")
    );
    let package = "[package]\nname='fixture'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nfearless_simd.workspace=true\n[features]\ndefault=['first']\nfirst=['second']\nsecond=[]\n";
    fs::write(root.join("Cargo.toml"), &workspace).unwrap();
    fs::write(member.join("Cargo.toml"), package).unwrap();
    let reject = |proof: Option<String>, expected: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cargo-fearless-simd"));
        cmd.current_dir(&member)
            .env("CARGO_NET_OFFLINE", "true")
            .args(["fearless-simd", "hax"]);
        if let Some(text) = proof {
            fs::write(root.join("proof.toml"), text).unwrap();
            cmd.arg("--proof-manifest-path")
                .arg(root.join("proof.toml"));
        }
        let output = cmd.output().unwrap();
        let err = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success() && err.contains(expected), "{err}");
    };
    reject(
        Some(package.replace("first=['second']", "first=[]")),
        "feature graph",
    );
    reject(
        Some(package.replace("default=['first']", "default=[]")),
        "feature graph",
    );
    reject(Some(format!("{package}[patch.crates-io]\n")), "[patch]");
    let trace = root.join("trace");
    fs::create_dir_all(trace.join("src")).unwrap();
    fs::write(
        trace.join("Cargo.toml"),
        "[package]\nname='trace-lib'\nversion='1.0.0'\nedition='2024'\n[features]\nextra=[]\n",
    )
    .unwrap();
    fs::write(trace.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        format!("{workspace}trace={{package='trace-lib',path='trace'}}\n"),
    )
    .unwrap();
    let targeted = format!(
        "{package}enable-trace=['dep:trace']\n[target.'cfg(unix)'.dependencies]\ntrace={{workspace=true,optional=true,features=['extra']}}\n[target.'cfg(windows)'.dependencies]\ntrace={{workspace=true,optional=true}}\n"
    );
    fs::write(member.join("Cargo.toml"), &targeted).unwrap();
    reject(
        Some(targeted.replace("cfg(unix)", "cfg(target_os = \"linux\")")),
        "changes production library dependencies",
    );
    reject(
        Some(targeted.replace(",features=['extra']", "")),
        "changes production library dependencies",
    );
    reject(
        Some(targeted.replace("cfg(windows)", "cfg(target_os = \"windows\")")),
        "changes production library dependencies",
    );
    fs::write(member.join("Cargo.toml"), package).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        format!("{workspace}[patch.crates-io]\n"),
    )
    .unwrap();
    reject(None, "workspace [patch]");
    fs::write(root.join("Cargo.toml"), workspace).unwrap();
    fs::write(
        member.join("build.rs"),
        "compile_error!(\"must not execute\");",
    )
    .unwrap();
    reject(None, "build.rs");
}

#[test]
#[ignore = "requires cargo hax, Charon and Aeneas"]
fn targeted_workspace_and_private_roots() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let library = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fearless_simd");
    fs::write(root.join("Cargo.toml"),format!("[workspace]\nresolver='3'\nmembers=['member','trace']\n[workspace.dependencies]\nfearless_simd={{path={library:?}}}\ntrace={{path='trace'}}\n")).unwrap();
    fs::create_dir_all(root.join("trace/src")).unwrap();
    fs::write(
        root.join("trace/Cargo.toml"),
        "[package]\nname='trace'\nversion='0.1.0'\nedition='2024'\n",
    )
    .unwrap();
    fs::write(root.join("trace/src/lib.rs"), "").unwrap();
    let member = root.join("member");
    fs::create_dir_all(member.join("src")).unwrap();
    fs::write(member.join("Cargo.toml"),"[package]\nname='fixture'\nversion='0.1.0'\nedition='2024'\n[features]\ntrace=['dep:trace']\n[dependencies]\nfearless_simd.workspace=true\n[target.'cfg(unix)'.dependencies]\ntrace={workspace=true,optional=true}\n").unwrap();
    fs::write(
        member.join("src/lib.rs"),
        r#"mod inner {
    use fearless_simd::{Level, dispatch, prelude::*, u32x4};
    fn a<S: Simd>(x: u32x4<S>) -> u64 { x.simd_gt(3u32).to_bitmask() }
    fn b(x: u32) -> u32 { x }
    fn unrelated() -> u64 { dispatch!(Level::new(), s => a(u32x4::splat(s, 1))) }
}"#,
    )
    .unwrap();
    fs::write(member.join("Check.lean"), "import Fixture.Extraction.Funs\nopen Aeneas Aeneas.Std RustM\nexample (x : U32) : fixture.inner.b x = ok x := by rfl\n").unwrap();
    let run = |names: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cargo-fearless-simd"));
        cmd.current_dir(&member)
            .env_remove("CARGO_TARGET_DIR")
            .args([
                "fearless-simd",
                "hax",
                "--proof-manifest-path",
                "Cargo.toml",
                "--check",
                "Check.lean",
            ]);
        for name in names {
            cmd.args(["--item", name]);
        }
        cmd.output().unwrap()
    };
    let output = run(&["crate::inner::a", "crate::inner::b"]);
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{log}\n{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let project = log
        .lines()
        .find_map(|s| s.strip_prefix("Lean project: "))
        .unwrap();
    let functions =
        fs::read_to_string(Path::new(project).join("Fixture/Extraction/Funs.lean")).unwrap();
    assert!(functions.contains("[fixture::inner::a]") && functions.contains("[fixture::inner::b]"));
    assert!(!functions.contains("unrelated"));
    let dispatch = run(&["crate::inner::b", "crate::inner::unrelated"]);
    let err = String::from_utf8_lossy(&dispatch.stderr);
    assert!(
        !dispatch.status.success() && err.contains("runtime dispatch"),
        "{err}"
    );
    assert!(
        !run(&["crate::inner::a", "crate::inner::typo"])
            .status
            .success()
    );
}
