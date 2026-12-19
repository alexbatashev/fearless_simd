"""Attach Verus contracts and proof blocks to an unmodified Rust source file."""
from pathlib import Path
import re
import sys

source, annotations, client = map(Path, sys.argv[1:])
lines = source.read_text().splitlines()
# Keep crate docs before the proof imports and the Verus macro.
while lines and (not lines[0].strip() or lines[0].startswith("//")):
    print(lines.pop(0))
header, *sections = re.split(r"^// @", annotations.read_text(), flags=re.M)
for section in sections:
    directive, code = section.split("\n", 1)
    position, anchor = directive.split(" ", 1)
    # Drop only the Verus result binder before matching the exact Rust
    # signature, keeping its entire type (including generic and array syntax).
    original = anchor
    if position == "contract":
        original = re.sub(r"-> \([A-Za-z_]\w*: ([\w:, ()<>\[\];]+)\) \{$", r"-> \1 {", anchor)
    [index] = [i for i, line in enumerate(lines) if line.strip() == original]
    line = lines[index]
    # Restrict insertions to proof-only forms. Keep this grammar deliberately
    # small: no nested braces, comments, macros, or free executable statements.
    if re.search(r'//|/\*|["\x27]|!\s*[({\[]', code):
        raise ValueError(f"unexpected annotation syntax: {directive}")
    if position == "deref":
        if code.strip() or "__fs_array_rhs" in anchor:
            raise ValueError("unexpected dereference directive")
        indent = line[:len(line) - len(anchor)]
        get = re.fullmatch(r"(let (?:mut )?\w+ = |return )?\*(\w+)(;?)", anchor)
        put = re.fullmatch(r"\*(\w+) = (\*?)(\w+);", anchor)
        if get:
            prefix, v, suffix = get.groups()
            lines[index] = indent + (prefix or "") + f"fearless_simd::read_array(&{v})" + suffix
        elif put:
            v, star, value = put.groups()
            if star:
                value = f"fearless_simd::read_array(&{value})"
            lines[index] = indent + ("{ let __fs_array_rhs = " + value +
                f"; fearless_simd::write_array(&mut {v}, __fs_array_rhs); }}")
        else:
            raise ValueError(f"unsupported dereference form: {anchor}")
        continue
    if position == "index":
        # vstd specifies Index's bounds but not its result. Only recognize
        # whole statements with plain identifiers, preserving RHS-first
        # evaluation on updates. VectorIndex restricts this to SIMD values.
        if code.strip():
            raise ValueError("index directives cannot supply replacement code")
        atom = r"(?:[a-zA-Z_]\w*|[0-9]+(?:usize)?)"
        read = rf"([a-zA-Z_]\w*)\[({atom})\]"
        indent = line[:len(line) - len(anchor)]
        get = re.fullmatch(rf"(let (?:mut )?\w+ = |return )?{read}(;?)", anchor)
        put = re.fullmatch(rf"{read} = ({read}|{atom});", anchor)
        if get:
            prefix, v, i, suffix = get.groups()
            lines[index] = indent + (prefix or "") + f"fearless_simd::VectorIndex::read_lane(&{v}, {i})" + suffix
        elif put:
            v, i, value, src, j = put.groups()
            if src:
                value = f"fearless_simd::VectorIndex::read_lane(&{src}, {j})"
            if "__fs_lane_rhs" in anchor:
                raise ValueError("reserved index temporary")
            lines[index] = indent + ("{ let __fs_lane_rhs = " + value +
                f"; fearless_simd::VectorIndex::write_lane(&mut {v}, {i}, __fs_lane_rhs); }}")
        else:
            raise ValueError(f"unsupported index form: {anchor}")
        continue
    if position == "closure":
        # Attach only a Verus binder and contract to a single-expression
        # from_fn closure. Retain the original argument and expression.
        match = re.fullmatch(r"(.+::from_fn\(.+, \|\w+\|) ([^;{}]+)(\);)", line)
        if not match or not re.fullmatch(r"\s*-> \(\w+: \w+\)\s+(?:requires|ensures)\b[^;{}]+", code):
            raise ValueError(f"expected a from_fn expression and closure contract: {directive}")
        # Select the specialized shared-callback contract. The Fn bound
        # is checked by Rust and the expression itself cannot be replaced.
        prefix, suffix = match[1].rsplit("::from_fn(", 1)
        lines[index] = prefix + "::from_fn_shared(" + suffix + " " + code + " { " + match[2] + " }" + match[3]
        continue
    if position == "contract":
        if not code.strip().startswith(("requires ", "ensures", "invariant")) or re.search(r"[;{}]", code):
            raise ValueError(f"expected function or loop contract: {directive}")
    elif not re.fullmatch(r"\s*(?:let ghost [^;{}]+;\s*)?proof\s*\{[^{}]*\}\s*", code):
        raise ValueError(f"expected proof block: {directive}")
    if position == "before":
        lines[index] = code + line
    elif position == "after":
        lines[index] = line + "\n" + code.rstrip()
    elif position == "contract" and line.endswith(" {"):
        lines[index] = line.replace(original, anchor)[:-2] + "\n" + code + line[:len(line) - len(original)] + "{"
    else:
        raise ValueError(f"invalid proof directive: {directive}")

print(Path(__file__).with_name("primitives.rs").read_text())
print("use fearless_simd::{compact, selected};")
print("verus! { broadcast use fearless_simd::simd_ops; }")
print("use vstd::prelude::*;\nverus! {")
print("\n".join(lines))
print(header)
print(client.read_text())
print("}")
