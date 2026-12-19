// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Aeneas lifts associated types to independent parameters to translate loops.
//! Instantiate them with the same projections as the unlifted model. Closure
//! types keep their explicit parameters. Only function signatures change.
use anyhow::{Context, Result, ensure};
use regex::Regex;

pub(super) fn specialize(client: &str, fields: &[&str]) -> Result<String> {
    let mut pattern = String::new();
    for field in fields {
        pattern.push_str(&format!(r"\{{Clause0_{field}\s*:\s*Type\s+_\}}\s*"));
    }
    pattern.push_str(r"\(((?:fearless_simd)?SimdInst)\s*:\s*fearless_simd\.Simd\s+S");
    for field in fields {
        pattern.push_str(&format!(r"\s+Clause0_{field}"));
    }
    pattern.push_str(r"\)");
    let binders = Regex::new(&pattern)?;
    let variable = Regex::new(r"\bClause0_(\w+)\b")?;
    let dictionary = Regex::new(r"\bfearless_simd\.Simd\b")?;
    let definitions = Regex::new(r"(?m)^def\s")?;
    let mut result = String::new();
    let mut cursor = 0;
    for start in definitions.find_iter(client) {
        let rest = &client[start.end()..];
        let (header, _) = rest.split_once(":=").context("missing definition body")?;
        if !dictionary.is_match(header) {
            ensure!(
                !variable.is_match(header),
                "lifted types without a Simd dictionary"
            );
            continue;
        }
        let captures = binders
            .captures(header)
            .context("lifted Simd binders or arguments disagree with trait")?;
        let block = captures.get(0).unwrap();
        let dict = &captures[1];
        let prefix = &header[..block.start()];
        let suffix = &header[block.end()..];
        ensure!(
            !variable.is_match(prefix)
                && !dictionary.is_match(suffix)
                && !dictionary.is_match(prefix),
            "unexpected lifted dictionary"
        );
        for cap in variable.captures_iter(suffix) {
            ensure!(fields.contains(&&cap[1]), "unknown lifted type {}", &cap[0]);
        }
        result.push_str(&client[cursor..start.end()]);
        result.push_str(prefix);
        result.push_str(&format!("({dict} : fearless_simd.Simd S)"));
        result.push_str(&variable.replace_all(suffix, format!("{dict}.$1")));
        cursor = start.end() + header.len();
    }

    result.push_str(&client[cursor..]);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_order_and_preserves_body() {
        let src = "def f {S : Type _} {Clause0_u32s : Type _} {Clause0_i32s : Type _}
 (fearless_simdSimdInst : fearless_simd.Simd S Clause0_u32s Clause0_i32s)
 (x : Clause0_u32s) : RustM Clause0_u32s := do\n  ok x\n";
        let fields = ["u32s", "i32s"];
        let out = specialize(src, &fields).unwrap();
        assert_eq!(
            out,
            "def f {S : Type _} (fearless_simdSimdInst : fearless_simd.Simd S)\n (x : fearless_simdSimdInst.u32s) : RustM fearless_simdSimdInst.u32s := do\n  ok x\n"
        );
        for bad in [
            src.replace("fearless_simd.Simd", "wrong.Simd"),
            src.replace("S Clause0_u32s", "S Clause0_i32s"),
            src.replace("{Clause0_i32s", "{Clause0_u32s"),
            src.replace("x : Clause0_u32s", "x : Clause0_other"),
        ] {
            assert!(specialize(&bad, &fields).is_err());
        }
    }
}
