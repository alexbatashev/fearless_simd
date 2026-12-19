# Inline Verus proofs in a Rust crate

Use the [Cargo example](../../rust-verus/src/lib.rs) as a starting point.
Set the path to this directory in your downstream manifest and install the
matching Verus release `0.2026.12.13.c2ee748` and Rust `1.100.1`.
Put the release directory containing `cargo-verus` and `verus` on `PATH`.

```toml
[package.metadata.verus]
verify = true

[dependencies]
fearless_simd = { package = "fearless_simd_verus", path = "../fearless_simd/verification/support/verus" }
vstd = "=0.0.0-2026-12-13-1030"
```

Write the algorithm and its contract together in the same Rust module.

```rust
use fearless_simd::{prelude::*, u64x4};
use vstd::prelude::*;

verus! {
pub fn same<S: Simd>(x: u64x4<S>) -> (bits: u64)
    ensures bits == 15,
{
    x.simd_eq(x).to_bitmask()
}
}
```

Run `cargo test --release` and `cargo verus verify` in your crate. Ordinary
Rust builds erase the proof syntax and [re-export the production library](lib.rs),
including its `std`, `libm` and `force_support_fallback` features. During Verus
verification, `verus_keep_ghost` selects the [generated contracts](primitives.rs).
Use the same direct SIMD imports in both builds. Keep the toolchain's ghost
configuration under Verus control. Never set it on production builds.

The [complete example](../../rust-verus/Cargo.toml) also proves a native-width
masked minimum and runs a Kani harness on the same Rust source. It enables
`force_support_fallback` for the harness. From that directory, run
`cargo kani --output-format terse` or use the [three-width runner](../kani/README.md).
With the fork's Cargo subcommand installed, run
`cargo fearless-simd hax --check Proofs.lean` for the [Lean proofs](../../rust-verus/Proofs.lean).

## Trust and scope

Always build the same application against the actual library. The bindings
model the public method call syntax on vectors and native associated types.
They use inherent methods, helper traits, and broader argument bounds for some
overloads. They do not enforce the original Rust trait coherence, availability
by target feature, or the full generic bounds. Use the public prelude, library
conversions and canonical comparison masks. Arbitrary custom trait
implementations, shadowed methods, alternate UFCS paths and noncanonical
masks are outside this model.

Some abstract overloads accept `impl Copy` where production Rust uses
`impl SimdInto<…>`. This can change numeric inference, including the default
type of an unsuffixed literal. Use explicit suffixes such as `1u16` or
`2.0f32`, or bind an operand to a typed local before the call. Check the
same typed expression in both builds, especially when it contains arithmetic
that could overflow at the production lane width.

## Lane contracts

Vector and mask methods expose `v.lanes_seq()` as a Verus sequence. Mask
lanes are Boolean. Raw signed mask inputs require 0 or -1 in every lane.
For native widths use `S::u32s::LEN` and the corresponding family. The
`Operand` trait reads vector and array operands by lane and broadcasts
scalar operands. The [coverage table](../coverage.tsv) distinguishes lane
laws, conditional results and operators requiring proof lemmas. Check the
generated signatures when an operation admits multiple outcomes.

For example, the following caller has a verified `bits == 15` postcondition
in [test_api.sh](test_api.sh).

```rust
pub fn same<S: Simd>(x: u64x4<S>) -> u64 {
    x.simd_eq(x).to_bitmask()
}
```

The smoke test also proves the exact four-bit result of gathering an array
with a closure, equality with a splat and mask conversion, and the result of
a native-width masked minimum. These results hold for every generic token.
The status of each function depends on the library implementing the declared
contracts. Backend and compiler correctness remain trusted.

### Separate proof files

The original [pilot](../../filter/README.md) keeps the proof outside the kernel
using the [legacy annotator](annotate.py). The `@closure`, `@index`, `@deref`
and other line-based directives below belong to that workflow. Inline Verus
code needs no line anchors. For operator proofs, put
`broadcast use fearless_simd::simd_ops;` in the `verus!` block and invoke the
corresponding lemma in a `proof` block.

### Closures

For a single-expression immutable `from_fn` closure, give the whole source
line as the unique anchor, then the callback result binder and contract.

```rust
// @closure let v = u64x4::from_fn(s, |i| x[i]);
    -> (a: u64) requires i < 4, ensures a == x[i as int],
```

The annotator retains the callback argument and expression and selects
`from_fn_shared`, whose `Fn` bound requires a shared callback. Verus must
prove the closure contract. The constructor requires that every lane meets
the callback precondition, and returns a vector satisfying its postcondition
at every lane. For stateful generic `FnMut`, plain `from_fn` accepts a
safety proof for every possible invocation state and models each lane with
a potentially different incoming state. It makes no claim that the callback
is constant across invocations. Verus currently rejects Rust closures capturing
mutable references. These closures cannot be verified through this frontend.

### Defined inputs

Slice and interleaving calls require their exact lengths. A slide offset
must fit the specified vector or 128-bit block. Integer clamp and relaxed
narrowing require ordered bounds and representability respectively. The
rules do not constrain implementation-defined overshifts or out-of-range
relaxed byte swizzles. Floating-point rules describe relations over the
trusted bit representation. They are intentionally weaker than deterministic
results for operations permitting rounding or backend variation.

## Operators

Use the [executable examples](test_operators.sh) for fixed and native
arithmetic, logical masks and lane access. Run `bash test_operators.sh` here.
Fixed vectors expose the operator result directly. For a native projection
the Rust operator trait has no lane law of its own. Instantiate the matching
generated lemma in a proof block before the expression.

```rust
// @before x + y
    proof { S::u32s::lanes_add(x, y); }
```

The suffix is the Rust operator method name. Append `_scalar` for scalar
right operands. For assignment operators pass a shared reference to the old
left operand. The lane view is `x.lanes_seq()`. Integer arithmetic wraps
and shift results are specified only for counts in the lane bit width. Mask lanes are
Boolean. Floating operators use the corresponding Verus scalar expressions.
Do not infer cross-platform bit identity or NaN payload guarantees from these
expressions. The primitive contracts and native operator laws are trusted.

Verus's standard generic indexing contract checks bounds but gives no result
law. In the proof file, `// @index x[i]` on a line by itself matches the exact
Rust line `x[i]`. Similarly, `// @index x[0] = x[1];` selects that exact
assignment. The annotator translates only this operation in the Verus input
to a qualified SIMD lane read or update, preserving right-hand-side-first
evaluation. Verus requires the SIMD `VectorIndex` bound and proves the lane
indices in range. The production source is unchanged. The translation and
lane specifications are part of the proof boundary.

These directives accept standalone identifier-based reads (including let
bindings and returns) and assignments, with identifier or integer-literal
indices and a simple value or indexed read on the right. More complex
expressions require separate locals. Use `// @deref *x` or `// @deref *x = *y;` for whole native arrays. A directive cannot supply a replacement
expression.
