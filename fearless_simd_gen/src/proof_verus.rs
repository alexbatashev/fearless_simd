// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Generate shared trusted lane contracts for fixed vectors, native projections and token calls.

#[path = "proof_verus_advanced.rs"]
mod advanced;
use crate::proof_verus_ops::{native_ops, operator};
use crate::{
    proof_api::{Api, Method},
    types::{SIMD_TYPES, ScalarType, VecType},
};
use std::{collections::BTreeSet, fmt::Write as _};

fn elem(v: &VecType) -> String {
    if v.scalar == ScalarType::Mask {
        "bool".into()
    } else {
        v.scalar_rust().to_string()
    }
}

fn native(ty: &VecType) -> String {
    ty.scalar.native_width_name(ty.scalar_bits).to_string()
}

fn method_sig(m: &Method, is_native: bool) -> String {
    let mut sig = m
        .sig
        .replace("mut f:", "f:")
        .replace("impl FnMut(", "impl Fn(");
    // SimdInto accepts either a vector or a scalar. The application must
    // also typecheck against the real Rust crate.
    while let Some(i) = sig.find("impl SimdInto<") {
        let j = sig[i..].find(", S>").unwrap() + i + 4;
        let ty = if sig[..i].ends_with("indices: ") {
            "u8".into()
        } else {
            elem(&m.ty)
        };
        sig.replace_range(i..j, &format!("impl Operand<{ty}>"));
    }
    if m.name == "select" {
        sig = "fn select<T: LaneView>(self, if_true: T, if_false: T) -> T".into();
    }
    if m.name == "simd_from" {
        sig = format!(
            "fn simd_from<T: Operand<{}>>(s: S,x:T) -> Self",
            elem(&m.ty)
        );
    }
    if m.name == "bitcast" {
        sig = "fn bitcast<U: VectorResult<Elem: LaneBits>>(self) -> U".into();
    }
    sig = sig
        .replace("T: SimdCvtFloat<Self>", "T: VectorResult<Elem: LaneBits>")
        .replace("T: SimdCvtTruncate<Self>", "T: VectorResult<Elem: IntCast>");
    if m.name == "float_from" {
        sig = "fn float_from(x: impl LaneView<Elem: IntCast>) -> Self".into();
    }
    if is_native {
        for t in SIMD_TYPES.iter().filter(|v| v.n_bits() == 128) {
            let name = native(t);
            sig = sig.replace(&format!("S::{name}"), &format!("Self::V{name}"));
        }
    }
    sig
}

fn operation(m: &Method, token: bool) -> &str {
    if token {
        m.name
            .strip_suffix(&format!("_{}", m.ty.rust_name()))
            .unwrap_or(&m.name)
    } else {
        &m.name
    }
}

fn law(m: &Method, token: bool, len: &str, sig: &str) -> Option<String> {
    let name = operation(m, token);
    let mask = m.ty.scalar == ScalarType::Mask;
    let float = m.ty.scalar == ScalarType::Float;
    let e = elem(&m.ty);
    let a = if token {
        if name.starts_with("compress") || name.starts_with("expand") {
            "values"
        } else {
            "a"
        }
    } else {
        "self"
    };
    let x = format!("{a}.lanes_seq()");
    let l = format!("({len} as int)");
    let a_i = format!("{x}[i]");
    let b = if token {
        "b.lanes_seq()[i]"
    } else {
        "rhs.operand(i)"
    };
    let out = "r.lanes_seq()";
    let lanes = |val: String| {
        format!("{out}.len() == {l}, forall|i:int| 0 <= i < {l} ==> #[trigger] {out}[i] == ({val})")
    };
    let cmp = |op: &str| lanes(format!("{a_i} {op} {b}"));
    let law = match name {
        "token" if len.contains("::") => "r == self.simd_token()".into(),
        "token" => "r == self.token".into(),
        "splat"=>lanes("val".into()),
        "simd_from"=>lanes("x.operand(i)".into()),
        "from_fn"=>format!("{out}.len() == {l}, forall|i:usize| i < {len} ==> f.ensures((i,), #[trigger] {out}[i as int])"),
        "load_array"|"load_array_ref"=>format!("{out} == val.lanes_seq()"),
        "from_slice" if mask=>lanes("slice[i] != 0".into()),
        "store_slice" if mask=>format!("final(slice).len() == {l}, forall|i:int| 0<=i<{l} ==> #[trigger] final(slice)[i] == (if {a_i} {{-1}} else {{0}})"),
        "as_mut_slice"=>"r@ == old(self).lanes_seq(), final(self).lanes_seq() == final(r)@".into(),
        "as_mut_array"=>"r.lanes_seq() == old(self).lanes_seq(), final(self).lanes_seq() == final(r).lanes_seq()".into(),
        "from_slice" if !mask=>format!("{out} == slice@"),
        "store_slice" if !mask=>format!("final(slice)@ == {x}"),
        "store_array"=>format!("final(dest).lanes_seq() == {x}"),
        "as_slice"=>format!("r@ == {x}"),
        "as_array"|"to_array"=>format!("r.lanes_seq() == {x}"),
        "block_splat"=>lanes(format!("block.lanes_seq()[i % {}]",128/m.ty.scalar_bits)),
        "reverse"=>lanes(format!("{x}[{l}-1-i]")),
        "rotate_elements_left"=>lanes(format!("{x}[(i+OFFSET) % {l}]")),
        "rotate_elements_right"=>lanes(format!("{x}[(i-OFFSET) % {l}]")),
        "shift_elements_left"=>lanes(format!("if i+OFFSET < {l} {{ {x}[i+OFFSET] }} else {{ padding }}")),
        "shift_elements_right"=>lanes(format!("if i >= OFFSET {{ {x}[i-OFFSET] }} else {{ padding }}")),
        "simd_eq" if !float=>cmp("=="),
        "simd_ne" if !float=>cmp("!="),
        "simd_gt" if !float=>cmp(">"),
        "simd_lt" if !float=>cmp("<"),
        "simd_le" if !float=>cmp("<="),
        "simd_ge" if !float=>cmp(">="),
        "min"|"min_precise" if !float=>lanes(format!("if {a_i} < {b} {{ {a_i} }} else {{ {b} }}")),
        "max"|"max_precise" if !float=>lanes(format!("if {a_i} > {b} {{ {a_i} }} else {{ {b} }}")),
        "select"=> {
            let (yes,no)=if token {("b","c")}else{("if_true","if_false")};
            format!("{yes}.lanes_seq().len() == {l}, {no}.lanes_seq().len() == {l}, {x}.len() == {l}, {}",lanes(format!("if {a_i} {{ {yes}.lanes_seq()[i] }} else {{ {no}.lanes_seq()[i] }}")))
        }
        "from_bitmask"=>lanes("((bits >> (i as u32)) & 1u64) == 1u64".into()),
        "to_bitmask" if !len.contains("::") && m.ty.len<=16=>{
            let terms=(0..m.ty.len).map(|k|format!("(if {x}[{k}] {{ {}int }} else {{ 0int }})",1_u64 << k)).collect::<Vec<_>>().join(" + ");
            format!("r as int == {terms}, forall|j:u32| j < 64 ==> (((#[trigger] (r >> j)) & 1u64) == 1u64) == (j < {len} && {x}[j as int])")
        }
        "to_bitmask"=>format!("r == mask_word({x}), forall|j:u32| j < 64 ==> (((#[trigger] (r >> j)) & 1u64) == 1u64) == (j < {len} && {x}[j as int])"),
        "any_true"=>format!("r == (exists|i:int| 0 <= i < {l} && {a_i})"),
        "any_false"=>format!("r == (exists|i:int| 0 <= i < {l} && !{a_i})"),
        "all_true"=>format!("r == (forall|i:int| 0 <= i < {l} ==> {a_i})"),
        "all_false"=>format!("r == (forall|i:int| 0 <= i < {l} ==> !{a_i})"),
        "test"=>format!("r == {x}[index as int]"),
        "set"=>format!("final({a}).lanes_seq() == old({a}).lanes_seq().update(index as int,value)"),
        "from_vector"=>lanes("vector.lanes_seq()[i] != 0".into()),
        "to_vector"=>lanes("if ".to_owned()+&a_i+" { -1 } else { 0 }"),
        "compress"|"compress_merge"|"expand"|"expand_merge" if !float||name.ends_with("merge")=>{
            let default=if name.ends_with("merge") {"merge.operand(i)"}else{"0"};
            if name.starts_with("compress"){
                let p=format!("packed({x},mask.lanes_seq())");
                lanes(format!("if i < {p}.len() {{ {p}[i] }} else {{ {default} }}"))
            }else{
                lanes(format!("if mask.lanes_seq()[i] {{ {x}[rank(mask.lanes_seq(),i)] }} else {{ {default} }}"))
            }
        }
        "and"|"or"|"xor" if mask=>cmp(match name {"and"=>"&&","or"=>"||",_=>"!="}),
        "not" if mask=>lanes(format!("!{a_i}")),
        "and"|"or"|"xor" if !float=>cmp(match name {"and"=>"&","or"=>"|",_=>"^"}),
        "not" if !float=>lanes(format!("!{a_i}")),
        "add"|"sub"|"mul" if !float=>{
            let op=match name{"add"=>"+","sub"=>"-",_=>"*"};
            lanes(format!("(({a_i} as int {op} {b} as int) as {e})"))
        }
        "neg" if !float=>lanes(format!("(-({a_i} as int)) as {e}")),
        "abs" if !float=>lanes(format!("if ({a_i} as int) < 0 {{ (-({a_i} as int)) as {e} }} else {{ {a_i} }}")),
        "saturating_add"|"saturating_sub"|"saturating_abs"|"saturating_neg"=>{
            let z=match name{
                "saturating_abs"=>format!("if ({a_i} as int)<0 {{-({a_i} as int)}} else {{ {a_i} as int }}"),
                "saturating_neg"=>format!("-({a_i} as int)"),
                _=>format!("{a_i} as int {} {b} as int",if name.ends_with("add"){"+"}else{"-"}),
            };
            lanes(format!("{{ let z = {z}; if z < {e}::MIN {{ {e}::MIN }} else if z > {e}::MAX {{ {e}::MAX }} else {{ z as {e} }} }}"))
        }
        "slide"|"slide_within_blocks"=>{
            let block=if name=="slide" {l.clone()}else{(128/m.ty.scalar_bits).to_string()};
            let right=if token {"b.lanes_seq()[i+SHIFT-BLOCK]"} else {"rhs.operand(i+SHIFT-BLOCK)"};
            lanes(format!("if i % {block} + SHIFT < {block} {{ {x}[i + SHIFT] }} else {{ {right} }}").replace("BLOCK",&block))
        }
        "zip_low"|"zip_high"|"unzip_low"|"unzip_high"|"interleave"|"deinterleave"=>{
            let zip=name.starts_with("zip")||name=="interleave";
            let formula=|high:bool|{
                let j=if zip {
                    if high {format!("i/2 + {l}/2")} else {"i/2".to_string()}
                } else {format!("2*i + {}",usize::from(high))};
                let index=if zip {j.clone()}else{format!("{j}-{l}")};
                let right=if token {format!("b.lanes_seq()[{index}]")} else {format!("rhs.operand({index})")};
                let cond=if zip {"i%2 == 0".into()}else{format!("i<{l}/2")};
                lanes(format!("if {cond} {{ {x}[{j}] }} else {{ {right} }}"))
            };
            if name.ends_with("interleave"){
                format!("{}, {}", formula(false).replace("r.lanes_seq","r.0.lanes_seq"),formula(true).replace("r.lanes_seq","r.1.lanes_seq"))
            }else{formula(name.ends_with("high"))}
        }
        "split"=>format!("r.0.lanes_seq() == {x}.take({l}/2), r.1.lanes_seq() == {x}.skip({l}/2)"),
        "combine"=>{
            let right=if token {format!("b.lanes_seq()[i-{l}]")}else{format!("rhs.operand(i-{l})")};
            format!("{out}.len() == 2*{l}, forall|i:int| 0<=i<2*{l} ==> #[trigger] {out}[i] == (if i < {l} {{ {a_i} }} else {{ {right} }})")
        }
        "load_four_interleaved"=>format!("forall|k:int,i:int| 0<=k<4 && 0<=i<{l} ==> #[trigger] r[k].lanes_seq()[i] == src[4*i+k]"),
        "store_four_interleaved"=>format!("forall|i:int| 0<=i<4*{l} ==> #[trigger] final(dest)[i] == vectors[i%4].lanes_seq()[i/4]"),
        "reduce_max"|"reduce_min"|"reduce_max_precise"|"reduce_min_precise" if !float=>{
            let op=if name.contains("max"){">="}else{"<="};
            format!("{x}.contains(r), forall|i:int| 0<=i<{l} ==> r {op} #[trigger] {a_i}")
        }
        "reduce_sum"|"reduce_product" if !float=>{
            let op=if name=="reduce_sum"{"+"}else{"*"};
            let init=if name=="reduce_sum"{"0"}else{"1"};
            format!("r == {x}.fold_left({init}{e}, |a:{e},b:{e}| (a as int {op} b as int) as {e})")
        }
        "shl"|"shr"|"shlv"|"shrv"=> {
            let count=if name.ends_with('v'){b}else{"shift"};
            let op=if name.starts_with("shl"){"<<"}else{">>"};
            let bits=m.ty.scalar_bits;
            format!("{out}.len() == {l}, forall|i:int| 0<=i<{l} && 0 <= {count} < {bits} ==> #[trigger] {out}[i] == ({a_i} {op} ({count} as u32))")
        }
        "count_ones"|"count_zeros"=>{
            let bits=m.ty.scalar_bits;
            let p=if name=="count_ones"{""}else{"!"};
            lanes(format!("(bit_count(({p}{a_i}) as u64, {bits}) as {e})"))
        }
        "swap_bytes"|"reverse_bits"=>{
            let bits=m.ty.scalar_bits;
            let j=if name=="reverse_bits"{format!("{bits}-1-j")}else{format!("{bits}-8-8*(j/8)+j%8")};
            format!("{out}.len() == {l}, forall|i:int,j:int| #![trigger ({out}[i] >> (j as u32))] 0 <= i < {l} && 0<=j<{bits} ==> (({out}[i] >> (j as u32)) & 1{e}) == (({a_i} >> (({j}) as u32)) & 1{e})")
        }
        _=>return advanced::law(m,name,token,len,sig),
    };

    Some(law)
}

fn contract(m: &Method, vis: &str, sig: &str, len: &str) -> String {
    let mut req = String::new();
    let method = m.name.as_str();
    if method == "from_fn" {
        // FnMut need not retain the same state between calls. A reusable
        // contract must cover each incoming state, not just the first one.
        let e = elem(&m.ty);
        let shared = sig
            .replacen("fn from_fn(", "fn from_fn_shared(", 1)
            .replace("-> Self", "-> (r: Self)");
        let post = law(m, false, len, sig).expect("from_fn law");
        return format!(
            "    #[verifier::external_body]
    {vis}fn from_fn<F: FnMut(usize) -> {e}>(simd: S, f: F) -> (r: Self)
        requires forall|g:F,i:usize| i < {len} ==> #[trigger] g.requires((i,)),
        ensures r.lanes_seq().len() == {len},
            forall|i:usize| #![trigger r.lanes_seq()[i as int]] i < {len} ==>
                exists|g:F| #[trigger] g.ensures((i,),r.lanes_seq()[i as int]),
    {{ unimplemented!() }}
    #[verifier::external_body]
    {vis}{shared}
        requires forall|i:usize| i < {len} ==> #[trigger] f.requires((i,)),
        ensures {post}
    {{ unimplemented!() }}\n"
        );
    }
    if method.starts_with("slide") {
        let max = if method.starts_with("slide_within_blocks") {
            (128 / m.ty.scalar_bits).to_string()
        } else {
            len.into()
        };
        req = format!("SHIFT <= {max}");
    } else if method == "from_slice" {
        req = format!("slice.len() == {len}");
    } else if method == "store_slice" {
        req = format!("old(slice).len() == {len}");
    } else if method == "test" || method == "set" || method.starts_with("set_mask") {
        req = format!("index < {len}");
    } else if method == "load_four_interleaved" {
        req = format!("src.len() == {}", m.ty.len * 4);
    } else if method == "store_four_interleaved" {
        req = format!("old(dest).len() == {}", m.ty.len * 4);
    } else if method.starts_with("clamp") || method.starts_with("relaxed_narrow") {
        req = advanced::domain(m, m.owner == "Simd", len);
    }
    if matches!(method, "simd_eq" | "simd_ne") && m.ty.scalar == ScalarType::Mask {
        req = "rhs.canonical()".into();
    }
    if method == "simd_from" {
        req = "x.canonical()".into();
    }
    if method == "from_slice" && m.ty.scalar == ScalarType::Mask {
        req.push_str(&format!(
            ", forall|i:int| 0<=i<{len} ==> (#[trigger] slice[i] == 0 || slice[i] == -1)"
        ));
    }
    if operation(m, m.owner == "Simd") == "from_vector" {
        req = format!(
            "forall|i:int| 0<=i<{len} ==> (#[trigger] vector.lanes_seq()[i] == 0 || vector.lanes_seq()[i] == -1)"
        );
    }
    if !req.is_empty() {
        req.insert_str(0, " requires ");
    }
    let token = m.owner == "Simd";
    if let Some(post) = law(m, token, len, sig) {
        let sig = if let Some((head, ret)) = sig.rsplit_once(" -> ") {
            format!("{head} -> (r: {ret})")
        } else {
            sig.into()
        };
        return format!(
            "    #[verifier::external_body]\n    {vis}{sig}{req} ensures {post} {{ unimplemented!() }}\n"
        );
    }
    format!("    #[verifier::external_body]\n    {vis}{sig}{req} {{ unimplemented!() }}\n")
}

fn native_trait(
    v: &VecType,
    api: &Api,
    out: &mut String,
    defined: &mut BTreeSet<String>,
) -> (String, String) {
    let mut ops = native_ops(v, api, out, defined);
    // Keep overload selection on SimdFrom. A second native method of the
    // same name would make S::u32s::simd_from ambiguous under glob imports.
    if v.scalar != ScalarType::Mask {
        write!(
            ops,
            " + SimdFrom<{}, S> + SimdFrom<Self::Array, S>",
            v.scalar_rust()
        )
        .unwrap();
    }
    let name = native(v);
    let id = format!("Ops_{name}");
    let mut methods = String::new();
    let mut seen = BTreeSet::new();
    for m in api.native.iter().filter(|m| m.ty == *v) {
        if m.name == "simd_from"
            || !seen.insert(m.name.as_str())
            || matches!(
                (name.as_str(), m.name.as_str()),
                ("u32s", "simd_gt" | "compress") | ("mask32s", "test")
            )
        {
            continue;
        }
        let sig = method_sig(m, true);
        methods.push_str(&contract(m, "", &sig, "Self::LEN"));
    }
    let mut decl = String::new();
    let mut defs = String::new();
    decl.push_str("    spec fn simd_token(self) -> S;\n");
    defs.push_str("    open spec fn simd_token(self) -> Sse2 { self.token }\n");
    let (rules, proofs) = crate::proof_verus_ops::lane_rules(v, api);
    decl.push_str(&rules);
    defs.push_str(&proofs);
    let mut bounds = String::new();
    for t in SIMD_TYPES.iter().filter(|v| v.n_bits() == 128) {
        let n = native(t);
        if methods.contains(&format!("Self::V{n}")) {
            writeln!(decl, "    type V{n}: LaneView<Elem= {}>;", elem(t)).unwrap();
            writeln!(defs, "    type V{n} = {}<Sse2>;", t.rust_name()).unwrap();
            write!(bounds, ", V{n} = Self::{n}").unwrap();
        }
    }
    if methods.contains("Self::Array") {
        // Native unsigned comparisons also accept an associated lane array.
        let array_bound = if name == "u32s" { "CompareArg" } else { "Copy" };
        writeln!(
            decl,
            "    type Array: {array_bound} + LaneView<Elem={}>;",
            elem(v)
        )
        .unwrap();
        writeln!(defs, "    type Array = {};", v.array_name()).unwrap();
    }
    if v.scalar == ScalarType::Mask {
        decl.push_str("    const LEN: usize;\n");
        writeln!(defs, "    const LEN: usize = {};", v.len).unwrap();
    }
    let element = elem(v);
    let base = if name == "u32s" {
        "NativeVector"
    } else if v.scalar == ScalarType::Mask {
        "Copy"
    } else {
        "VectorIndex"
    };
    writeln!(out,"pub trait {id}<S: Copy>: {base} + VectorResult + LaneView<Elem={element}>{ops} {{\n{decl}{methods}}}\nimpl {id}<Sse2> for {}<Sse2> {{\n{defs}}}",v.rust_name()).unwrap();
    (id.clone(), format!("{id}<Self{bounds}>"))
}

pub(crate) fn render(api: &Api, mut template: String) -> anyhow::Result<String> {
    let mut out = String::from("use vstd::std_specs::ops::*;\n");
    out.push_str(&advanced::helpers());
    let mut defined = BTreeSet::new();
    let mut extra = String::new();
    let mut defs = String::new();
    let mut imports = String::from(", LaneView, Operand, SimdInto, SimdFrom, VectorIndex");
    for e in [
        "bool", "i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "f32", "f64",
    ] {
        writeln!(
            out,
            "impl Operand<{e}> for {e} {{ open spec fn operand(self, i:int) -> {e} {{ self }} }}"
        )?;
    }
    for e in ["i8", "i16", "i32", "i64"] {
        writeln!(out,"impl<const N: usize> Operand<bool> for [{e}; N] {{
            open spec fn operand(self,i:int) -> bool {{ self[i] != 0 }}
            open spec fn canonical(self) -> bool {{ forall|i:int| 0<=i<N ==> (#[trigger] self[i] == 0 || self[i] == -1) }}
        }}")?;
    }
    for v in SIMD_TYPES {
        let name = v.rust_name();
        let size = v.len;
        if name != "u32x4" && name != "mask32x4" {
            let scalar = if v.scalar == ScalarType::Mask {
                "bool".to_string()
            } else {
                v.scalar_rust().to_string()
            };
            writeln!(
                out,
                "#[derive(Clone,Copy)]\npub struct {name}<S> {{ pub token: S, pub lanes: [{scalar}; {size}] }}"
            )?;
        }
        let e = elem(v);
        writeln!(
            out,
            "impl<S: Copy> LaneView for {name}<S> {{ type Elem={e}; open spec fn lanes_seq(self) -> Seq<{e}> {{ self.lanes@ }} }}"
        )?;
        writeln!(out, "impl<S: Copy> VectorResult for {name}<S> {{}}")?;
        writeln!(
            out,
            "impl<S: Simd> {name}<S> {{\n    pub const LEN: usize = {size};"
        )?;
        let mut seen = BTreeSet::new();
        for m in api.fixed.iter().filter(|m| m.ty == *v) {
            if !seen.insert(m.name.as_str())
                || matches!(
                    (name.as_str(), m.name.as_str()),
                    ("u32x4", "simd_from" | "simd_gt" | "compress" | "to_array")
                        | ("mask32x4", "test")
                )
            {
                continue;
            }
            out.push_str(&contract(
                m,
                "pub ",
                &method_sig(m, false),
                &size.to_string(),
            ));
        }
        out.push_str("}\n");
        if v.n_bits() == 128 {
            let n = native(v);
            let (id, bound) = native_trait(v, api, &mut out, &mut defined);
            write!(imports, ", {id}")?;
            if n == "u32s" || n == "mask32s" {
                template =
                    template.replace(&format!("type {n}: "), &format!("type {n}: {bound} + "));
            } else {
                writeln!(extra, "    type {n}: {bound};")?;
                writeln!(defs, "    type {n} = {name}<Self>;")?;
            }
        }
    }
    for m in api.fixed.iter().filter(|m| m.name == "simd_from") {
        writeln!(out, "{} {{}}", m.owner.replace("S: Simd", "S: Copy"))?;
    }
    for m in &api.token {
        extra.push_str(&contract(m, "", &m.sig, &m.ty.len.to_string()));
    }
    for m in &api.operators {
        operator(m, &mut out)?;
    }
    writeln!(
        out,
        "pub broadcast group simd_ops {{ allow_index, {} }}",
        defined
            .iter()
            .map(|n| format!("allow_{n}"))
            .collect::<Vec<_>>()
            .join(",")
    )?;
    Ok(template
        .replace(
            "pub mod fearless_simd {",
            "#[allow(non_camel_case_types, unused_imports)]\npub mod fearless_simd {",
        )
        .replace(
            "pub trait Simd: Copy {",
            &format!("pub trait Simd: Copy {{\n{extra}"),
        )
        .replace(
            "impl Simd for Sse2 {",
            &format!("impl Simd for Sse2 {{\n{defs}"),
        )
        .replace(
            "pub mod prelude",
            &format!("verus! {{\n{out}}}\npub mod prelude"),
        )
        .replace(
            "NativeVector, NativeMask}",
            &format!("NativeVector, NativeMask{imports}}}"),
        ))
}

pub(crate) fn status(group: &str, m: &Method) -> &'static str {
    if matches!(group, "operators" | "native_operators") {
        return crate::proof_verus_ops::status(group, m);
    }
    let token = group == "token";
    let name = operation(m, token);
    if group == "blanket" || (group == "native" && name == "simd_from") {
        return "lane law: SIMD element conversion";
    }
    if group == "native" && m.ty.rust_name() == "u32x4" && m.name == "simd_gt" {
        return "partial: scalar rhs exact, vector and array rhs via CompareArg::lane";
    }
    let len = if group == "native" {
        "Self::LEN".into()
    } else {
        m.ty.len.to_string()
    };
    if law(m, token, &len, &m.sig).is_none() {
        return "abstract";
    }
    if name == "from_fn" {
        return "callback law: FnMut invocation states or shared Fn";
    }
    if (name.starts_with("swizzle_dyn") || name.starts_with("concat_swizzle_dyn"))
        && !name.ends_with("precise")
    {
        return "partial: in-range indices";
    }
    if matches!(name, "shl" | "shr" | "shlv" | "shrv") {
        return "partial: in-range shifts";
    }
    if name == "clamp" || (name == "relaxed_narrow" && m.ty.scalar != ScalarType::Float) {
        return "lane law: requires valid range";
    }
    if m.ty.scalar == ScalarType::Float
        || name.contains("float")
        || name.contains("cvt_")
        || name.starts_with("truncate_from")
    {
        return "relational: floating point";
    }
    "lane law"
}
