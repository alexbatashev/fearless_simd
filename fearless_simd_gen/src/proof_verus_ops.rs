// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use crate::{
    proof_api::{Api, Method},
    types::{ScalarType, VecType},
};
use std::{collections::BTreeSet, fmt::Write as _};
pub(crate) fn operator(m: &Method, out: &mut String) -> anyhow::Result<()> {
    let name = &m.name;
    writeln!(out, "{} {{", m.owner.replace("S: Simd", "S: Copy"))?;
    if let Some(output) = &m.output {
        let target = if name == "deref" { "Target" } else { "Output" };
        writeln!(out, "    type {target} = {output};")?;
    }
    let sig = match name.as_str() {
        "from" => {
            let sig=m.sig.replace("-> Self","-> (r: Self)");
            if m.owner.contains(" for [") {
                if m.ty.scalar == ScalarType::Mask {
                    format!("{sig} ensures forall|i:int| 0 <= i < {} ==> #[trigger] r[i] == if value.lanes[i] {{ -1 }} else {{ 0 }}",m.ty.len)
                } else { format!("{sig} ensures r == value.lanes") }
            } else { format!("{sig} ensures r.lanes == value.lanes") }
        },
        "index" => "fn index(&self, i: usize) -> (r: &Self::Output) ensures *r == self.lanes[i as int]".to_string(),
        "index_mut" => "fn index_mut(&mut self, i: usize) -> (r: &mut Self::Output) ensures *r == old(self).lanes[i as int], final(self).lanes@ == old(self).lanes@.update(i as int, *final(r))".to_string(),
        "deref" => "fn deref(&self) -> (r: &Self::Target) ensures *r == self.lanes".to_string(),
        "deref_mut" => "fn deref_mut(&mut self) -> (r: &mut Self::Target) ensures *r == old(self).lanes, final(self).lanes == *final(r)".to_string(),
        _ => m.sig.clone(),
    };
    writeln!(
        out,
        "    #[verifier::external_body]\n    {} {{ unimplemented!() }}\n}}",
        sig
    )?;
    if name == "index" {
        let v = m.ty.rust_name();
        let size = m.ty.len;
        writeln!(
            out,
            "impl<S:Copy> vstd::std_specs::core::IndexSpecImpl<usize> for {v}<S> {{
    open spec fn index_req(&self, index: &usize) -> bool {{ *index < {size} }}
}}
impl<S:Copy> VectorIndex for {v}<S> {{
    const LEN: usize = {size};
    proof fn valid_index(x: &Self, i: usize) {{}}
}}"
        )?;
    }
    if matches!(
        name.as_str(),
        "deref" | "deref_mut" | "from" | "index" | "index_mut"
    ) {
        return Ok(());
    }
    let op = m
        .owner
        .split("::ops::")
        .nth(1)
        .unwrap()
        .split(['<', ' '])
        .next()
        .unwrap();
    let owner = m.owner.replace("S: Simd", "S: Copy").replace(
        &format!("core::ops::{op}"),
        &format!("vstd::std_specs::ops::{op}SpecImpl"),
    );
    let args = m
        .sig
        .split_once('(')
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0
        .replace("&mut self", "&self");
    let ret = if name.ends_with("_assign") {
        "&Self"
    } else {
        m.output.as_deref().unwrap()
    };
    let body = {
        let v = m.ty.rust_name();
        let scalar_first = !m.owner.ends_with(&format!("for {v}<S>"));
        let token = if scalar_first {
            "rhs.token"
        } else {
            "self.token"
        };
        let lanes = (0..m.ty.len)
            .map(|i| {
                let a = if scalar_first {
                    "self".into()
                } else {
                    format!("self.lanes[{i}]")
                };
                let b = if scalar_first || m.sig.contains("rhs: Self") {
                    format!("rhs.lanes[{i}]")
                } else {
                    "rhs".into()
                };
                let expr = lane(m, &a, &b);
                if is_shift(m) {
                    let left = name.starts_with("shl");
                    let x = if name.ends_with("_assign") {"*self"} else {"self"};
                    let bits = m.ty.scalar_bits;
                    format!("if 0 <= ({b} as int) < {bits} {{ {expr} }} else {{ unspecified_shift({x}, rhs, {left}, {i}) }}")
                } else {
                    expr
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let borrow = if name.ends_with("_assign") { "&" } else { "" };
        format!("{borrow}{v} {{ token:{token}, lanes:[{lanes}] }}")
    };
    writeln!(
        out,
        "{owner} {{\n    open spec fn obeys_{name}_spec() -> bool {{ true }}\n    open spec fn {name}_req({args}) -> bool {{ true }}\n    open spec fn {name}_spec({args}) -> {ret} {{ {body} }}\n}}"
    )?;
    Ok(())
}

// Verus gives standard operators an abstract precondition. Generate
// type-specific implementations and prove that the precondition holds
// for every supported native vector. Result lemmas below connect each operation to the mathematical lanes.
pub(crate) fn native_ops(
    v: &VecType,
    api: &Api,
    out: &mut String,
    defined: &mut BTreeSet<String>,
) -> String {
    let mut bounds = String::new();
    let ty = v.rust_name();
    for m in api
        .operators
        .iter()
        .filter(|m| m.ty == *v && m.owner.ends_with(&format!(" for {ty}<S>")))
    {
        let Some(op) = m
            .owner
            .split("::ops::")
            .nth(1)
            .map(|p| p.split(['<', ' ']).next().unwrap())
        else {
            continue;
        };
        if op.starts_with("Deref") || op.starts_with("Index") {
            let item = match op {
                "Deref" => "<Target=Self::Array>".to_string(),
                "DerefMut" => String::new(),
                "Index" => format!("<usize,Output={}>", v.scalar_rust()),
                _ => "<usize>".into(),
            };
            write!(bounds, " + core::ops::{op}{item}").unwrap();
            continue;
        }
        let name = &m.name;
        let unary = matches!(op, "Not" | "Neg");
        let assign = op.ends_with("Assign");
        let rhs = m
            .sig
            .split("rhs: ")
            .nth(1)
            .map(|s| s.split(')').next().unwrap())
            .unwrap_or("");
        let rhs_bound = if unary {
            String::new()
        } else {
            format!("<{rhs}>")
        };
        let suffix = if unary {
            String::new()
        } else {
            format!("<{}>", rhs.replace("Self", &format!("{ty}<Sse2>")))
        };
        let x = if assign { "&Self" } else { "Self" };
        let arg = if unary { "" } else { ", y: R" };
        let val = if unary { "" } else { "y" };
        let decl = if unary { "" } else { "<R: Copy>" };
        let param = if unary { "" } else { "R," };
        let call = if unary { "" } else { "<R>" };
        let param_decl = if unary { "" } else { ", R: Copy" };
        let ret = if assign {
            "<R>".to_owned()
        } else {
            format!("<{param} Output=Self>")
        };
        let args = format!("x:{x}{arg}");
        write!(bounds, " + Law{op}{rhs_bound}").unwrap();
        writeln!(
            out,
            "impl Law{op}{suffix} for {ty}<Sse2> {{ proof fn valid_{name}({}) {{}} }}",
            args.replace(" R", &format!(" {rhs}"))
        )
        .unwrap();
        if defined.insert(name.clone()) {
            let targs = args.replace("Self", "T");
            writeln!(
                out,
                "pub trait Law{op}{decl}: Copy + core::ops::{op}{ret} {{
    proof fn valid_{name}({args}) ensures x.{name}_req({val});
}}
pub broadcast proof fn allow_{name}<T: Law{op}{call}{param_decl}>({targs})
    ensures #[trigger] x.{name}_req({val})
{{ T::valid_{name}(x, {val}); }}"
            )
            .unwrap();
        }
    }
    bounds
}

fn lane(m: &Method, a: &str, b: &str) -> String {
    if m.ty.scalar == ScalarType::Float {
        return match m.name.trim_end_matches("_assign") {
            "add" => format!("({a} + {b})"),
            "sub" => format!("({a} - {b})"),
            "mul" => format!("({a} * {b})"),
            "div" => format!("({a} / {b})"),
            "neg" => format!("(-{a})"),
            _ => unreachable!("{}", m.name),
        };
    }
    match m.name.trim_end_matches("_assign") {
        "bitand" if m.ty.scalar == ScalarType::Mask => format!("({a} && {b})"),
        "bitor" if m.ty.scalar == ScalarType::Mask => format!("({a} || {b})"),
        "bitxor" if m.ty.scalar == ScalarType::Mask => format!("({a} != {b})"),
        "bitand" => format!("({a} & {b})"),
        "bitor" => format!("({a} | {b})"),
        "bitxor" => format!("({a} ^ {b})"),
        "not" => format!("(!{a})"),
        "neg" => format!("(0{}).wrapping_sub({a})", m.ty.scalar_rust()),
        "add" | "sub" | "mul" => {
            format!("{a}.wrapping_{}({b})", m.name.trim_end_matches("_assign"))
        }
        "shl" | "shr" => {
            let symbol = if m.name.starts_with("shl") {
                "<<"
            } else {
                ">>"
            };
            format!("({a} {symbol} ({b} as u32))")
        }
        _ => unreachable!("{}", m.name),
    }
}
fn is_shift(m: &Method) -> bool {
    matches!(m.name.trim_end_matches("_assign"), "shl" | "shr")
}
pub(crate) fn status(group: &str, m: &Method) -> &'static str {
    if is_shift(m) {
        return "partial: in-range shifts";
    }
    if m.ty.scalar == ScalarType::Float
        && !matches!(
            m.name.as_str(),
            "deref" | "index" | "from" | "index_mut" | "deref_mut"
        )
    {
        return "partial: scalar floating arithmetic";
    }
    if group == "native_operators" && m.name.starts_with("index") {
        return "partial: @index directive";
    }
    if group == "native_operators" && m.name.starts_with("deref") {
        return "partial: @deref directive";
    }
    if group == "native_operators" {
        return "lane lemma";
    }
    "lane law"
}

// Verus resolves native vectors via abstract associated types. Give each
// overload a lemma users can invoke without naming a concrete backend.
pub(crate) fn lane_rules(v: &VecType, api: &Api) -> (String, String) {
    let mut rules = String::new();
    let mut proofs = String::new();
    let ty = v.rust_name();
    for m in api
        .operators
        .iter()
        .filter(|m| m.ty == *v && m.owner.ends_with(&format!("for {ty}<S>")))
    {
        let Some(op) = m
            .owner
            .split("::ops::")
            .nth(1)
            .map(|s| s.split(['<', ' ']).next().unwrap())
        else {
            continue;
        };
        if op.starts_with("Index") || op.starts_with("Deref") {
            continue;
        }
        let name = &m.name;
        let scalar = m.sig.contains("rhs: ") && !m.sig.contains("rhs: Self");
        let rhs = m
            .sig
            .split("rhs: ")
            .nth(1)
            .map(|s| s.split(')').next().unwrap())
            .unwrap_or("");
        let n = if scalar {
            format!("{name}_scalar")
        } else {
            name.clone()
        };
        let arg = if rhs.is_empty() {
            String::new()
        } else {
            format!(", y:{rhs}")
        };
        let suffix = if rhs.is_empty() {
            String::new()
        } else {
            format!("<{rhs}>")
        };
        let value = if rhs.is_empty() { "" } else { "y" };
        let x = if name.ends_with("_assign") {
            "&Self"
        } else {
            "Self"
        };
        let expr = lane(
            m,
            "x.lanes_seq()[i]",
            if scalar { "y" } else { "y.lanes_seq()[i]" },
        );
        let guard = if is_shift(m) {
            let amount = if scalar { "y" } else { "y.lanes_seq()[i]" };
            format!(" && 0 <= ({amount} as int) < {}", v.scalar_bits)
        } else {
            String::new()
        };
        let sig = format!("proof fn lanes_{n}(x:{x}{arg})");
        writeln!(rules,"    {sig}
        ensures
            <Self as {op}Spec{suffix}>::obeys_{name}_spec(),
            x.{name}_spec({value}).lanes_seq().len() == x.lanes_seq().len(),
            forall|i:int| 0 <= i < x.lanes_seq().len(){guard} ==> #[trigger] x.{name}_spec({value}).lanes_seq()[i] == {expr};").unwrap();
        writeln!(proofs, "    #[verifier::external_body] {sig} {{}}").unwrap();
    }
    (rules, proofs)
}
