# Using SIMD directly in downstream proofs

Use [one Rust library](../rust-verus/src/lib.rs) for production tests, inline Verus contracts, Kani harnesses and [Lean proofs](../rust-verus/Proofs.lean). With the [tested tools](../filter/README.md#run-the-checks) on your path, run these commands from the checkout root.

```sh
cargo install --locked --path verification/cargo-fearless-simd
cd verification/rust-verus
cargo test --locked
cargo verus verify
cargo kani --harness check_same
cargo fearless-simd hax --check Proofs.lean
```

All four checks use the same Rust function. Comparing a four-lane vector with itself must produce the bitmask `15`. Verus and Lean also prove the masked minimum for generic native widths. [Use the same setup in your crate](#from-your-crate). If you only need Kani or hax, you can use the regular `fearless_simd` dependency directly.

The [coverage table](coverage.tsv) identifies the model for each operation. Inspect the emitted contract for your overload and prove your postcondition. A successful type check alone cannot establish that the semantics are sufficient. In particular, keep the production kernel visible to the proof and do not assume its result.

## From your crate

### Inline contracts

Install the matching Verus release with `cargo-verus` on your path. In the crate containing your proofs, use the [example manifest](../rust-verus/Cargo.toml) with the path adjusted to your checkout.

```toml
[package.metadata.verus]
verify = true

[dependencies]
fearless_simd = { package = "fearless_simd_verus", path = "/path/to/fearless_simd/verification/support/verus", features = ["force_support_fallback"] }
vstd = "=0.0.0-2026-12-13-1030"
```

Write the contract next to the executable Rust body in `src/lib.rs`.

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

Run `cargo test` and `cargo verus verify` in that crate. The adapter re-exports production SIMD for ordinary builds and supplies [trusted contracts](verus/primitives.rs) during verification. The [example tests](../rust-verus/src/lib.rs) enable `force_support_fallback` for a concrete token. Keep the adapter and `vstd` in a separate proof crate if your application must stay free of verification dependencies. See the [model limitations](verus/README.md) before relying on overloads.

### Kani

Write a [harness](../filter/src/proofs.rs) for your result and run `cargo kani`. Instantiate the generic kernel with a concrete supported token. For the [fallback harness](kani/README.md), run `cargo fearless-simd kani --harness check_toggle` with your own harness name to check 128, 256 and 512 bits.
The SSE2 implementation of compression iterates over 16 bytes, so use at least `#[kani::unwind(17)]` and keep unwinding assertions on. Longer loops may need larger bounds.

### hax and Lean

Run `cargo fearless-simd hax` in your library, then write a Lean theorem about the extracted function. Re-run with `--check lean/Proof.lean` to check your theorem after changes. See the [extraction guide](hax/README.md) for proof dependencies and axiom checks.

## Generic Rust calls

Use an ordinary `S: Simd` parameter and pass the backend token in from the caller.
The [downstream kernels](../filter/src/lib.rs) exercise both fixed and native widths.

```rust
use fearless_simd::{prelude::*, u32x4};

pub fn first_above<S: Simd>(s: S, x: [u32; 4], threshold: u32) -> u32 {
    let v = u32x4::simd_from(s, x);
    let mask = v.simd_gt(threshold);
    let y = v.compress(mask).to_array();
    y[0]
}

pub fn pack_above<S: Simd>(_s: S, x: S::u32s, threshold: u32) -> (S::u32s, S::mask32s) {
    let mask = x.simd_gt(threshold);
    (x.compress(mask), mask)
}
```

The fixed-width example uses `u32x4<S>`, `mask32x4<S>` and the operations with reviewed lane semantics.
The native-width example accepts the backend's associated vector type and returns the mask in the original lane order.
Comparison is unsigned and strict. Compression preserves order and fills unused lanes with zeros.
Callers supplying a mask must establish that it is canonical, as produced by a comparison.
Each lane must contain all zero bits for false or all one bits for true.
The Boolean lane model does not cover noncanonical masks.
Runtime feature detection, dispatch and raw architecture-register types remain outside the kernel proof.

## Coverage

[The generated report](coverage.tsv) lists production signatures and the semantics available to each verifier.
The generator inventories the public default-feature API and reads implementation headers to identify overloads.
The 7,608 portable rows are declarations and native projections, so one logical operation can appear many times.

| Surface | Rows | What is counted |
|---|---:|---|
| `token` | 2,216 | Typed methods of `Simd`, including default implementations and mask casts |
| `fixed` | 2,784 | Methods on 42 concrete vector and mask shapes, including trait defaults |
| `operators` | 1,336 | Operator, assignment, indexing, dereferencing and `From` implementations |
| `native` | 900 | Methods on the 14 associated vector and mask families |
| `native_operators` | 370 | Operator bounds on native associated types |
| `blanket` | 2 | Identity `SimdFrom` and blanket `SimdInto` |

An additional 212 `interop/*` rows list the target-specific raw register conversions from the x86, NEON and Wasm modules. They are outside the portable model. The two runtime methods `level` and `vectorize`, formatting, marker traits and backend detection are excluded.

**How to read the report**

- A **lane law** describes output lanes in terms of the inputs. A **lane lemma** is a reusable theorem to invoke in a proof block for a native operator. These contracts are trusted at the library boundary. See [the Verus contracts](verus/primitives.rs).
- A **partial** or **relational** entry has restrictions. For example, oversized shifts and out-of-range relaxed swizzle indices need not have the same result on every backend. An index must be in bounds. Floating results use the stated floating model. Check each method's actual conditions before relying on it.
- An **abstract** result supplies no particular value. In hax, inspect the imported declarations and the axiom report for the actual theorem. Safety and mutation effects matter even if a result is unused.
- `production` means Kani uses ordinary Rust. Kani support for a backend intrinsic still depends on the selected backend and toolchain.
- The reported signature describes the production API. A single generic proof declaration can serve several overloads. Native rows show projected bounds, with `Self` referring to the vector or mask. The `associated_type` column records an operator's `Output` or `Target`.

For native vectors and masks, write Verus statements about `x.lanes_seq()`. A scalar operand is broadcast across lanes. The specialized unsigned comparison can also read a right-hand operand through `CompareArg::lane`. Use the view appearing in the operation contract. Do not silently equate different views unless the contracts or a lemma establish their agreement.

**What the checks establish**

Generation and structural validation cover the declaration inventory. They do not prove that every possible call can be verified.
`--proofs --check` compares the checked-in outputs and report with regeneration and checks method names, owners, operator implementations and native bounds in both generated Rust surfaces.
CI additionally compiles representative downstream code using the [Verus](verus/README.md) and [hax](hax/README.md) integrations.
The [kernel suite](../filter/README.md) checks the generic proofs with reviewed contracts and bounded Kani instantiations.
The report is not a record of 7,608 executed proofs. Unsupported Rust syntax or backend constructs may still fail when a caller is extracted or verified.

## Proving a native-width kernel

Use `S::u32s::LEN` for the lane count and `m.test(i)` to read a mask lane when `i < S::u32s::LEN`. The lane count need not be four.

- **Verus** also exposes `x.values()` and `m.bits()` for native 32-bit unsigned vectors and masks. In a proof block, call `S::mask_width(m);` to establish that `S::u32s::LEN` is positive and equals `m.bits().len()`. The comparison and compression contracts establish the vector length.
- **Lean** receives a SIMD dictionary `d` with `d.width_pos` proving `0 < d.width.val`. Use `d.vec.read x` and `d.mask.read m` for the corresponding arrays of length `d.width`. Each view has a round-trip law for reading constructed values.

These views belong in proof statements. The Rust kernel keeps its original `S: Simd` bound.

## Trust and regeneration

Verus and Lean trust the mapping from individual public SIMD methods to the reviewed lane semantics.
Production calls use library traits. The proof bindings expose the supported methods directly on modeled types.
Keep calls unambiguous and avoid shadowing those methods with local traits. Check the same source with native Rust and Kani.
Kani checks concrete Rust executions within its bounds and does not establish a formal link between proof systems.

Use the `.in` templates for the reviewed lane models and the tool-specific renderers in `fearless_simd_gen/src` for generated declarations. From the fork root, run the following commands.

```sh
cargo run --locked -p fearless_simd_gen -- --proofs
cargo run --locked -p fearless_simd_gen -- --proofs --check
```

The normal generator run also updates the bindings. If a reviewed model changes, check its contracts before updating the matching [audit digest](../filter/audit.py).
