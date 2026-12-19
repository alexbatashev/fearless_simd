# Extracting a downstream crate with hax

[Install the Cargo command](../README.md) and the [pinned hax and Lean tools](../../filter/README.md#run-the-checks).
In your Rust library with a direct `fearless_simd` dependency (ordinary or [Verus-enabled](../README.md#from-your-crate)), run

```sh
cargo test
cargo fearless-simd hax
```

For a library named `my_client`, inspect `MyClient/Extraction/Funs.lean` in the
Lean project printed by the command under `target/fearless-simd/my_client/`. Keep your own proof outside
the generated directory. In `lean/Proof.lean`, import `MyClient.Extraction.Funs`,
prove a successful result for the extracted function and add
`#print axioms my_client.my_theorem`. Re-extract and check with

```sh
cargo fearless-simd hax --manifest-path Cargo.toml --check lean/Proof.lean
```

Pass multiple `--check` files in dependency order. For example, from
`verification/filter` run `cargo fearless-simd hax --check lean/Filter.lean --check lean/Check.lean`.
Compare the printed dependencies with the [expected axioms](../../filter/hax.sh).
Extraction alone does not check your theorem.

For a workspace member, pass its package manifest to `--manifest-path`.
The command reads Cargo features and dependencies, including inherited
workspace dependencies. It requires a direct, nonoptional dependency named
`fearless_simd`. For a separate manifest, use `--proof-manifest-path proof/Cargo.toml`.
Match the production feature graph and other library dependencies, including
their features. Resolve relative paths from the manifest declaring them.
The command keeps the production library source and substitutes an embedded
[signature crate](Cargo.toml) for `fearless_simd` during extraction.

Target-specific library dependencies retain their Cargo conditions, including
workspace-inherited optional dependencies. The SIMD dependency itself must be
unconditional. Custom build scripts and Cargo `[patch]` or `[replace]` overrides
are rejected.
Lean supplies the trusted SIMD semantics in [Primitives.lean](Primitives.lean).

## Selecting a kernel in Graphlog

Install the current binary from this fork, then run the following from the
Graphlog workspace root. Set `fork` to the absolute path of this checkout.

```sh
fork="$HOME/Projects/fearless_simd"
cargo install --locked --force --path "$fork/verification/cargo-fearless-simd"
cargo fearless-simd hax --manifest-path crates/graphlog/Cargo.toml \
    --item crate::adt::uf::vec_union \
    --check "$fork/verification/support/hax/GraphlogCheck.lean"
```

The command typechecks the library and selects the production `vec_union`
call graph, including `vec_find` and `vec_scatter_min`. [The check](GraphlogCheck.lean)
inspects the three extracted functions and proves the byte-index arithmetic
used by the rotation closure for the [supported backend widths](Width.lean).
Correctness of the union-find algorithm remains a separate proof obligation.
Graphlog's production dependency and the embedded primitive model must agree
on the operations being used.

Repeat `--item` for additional free functions. A selected path that reaches
runtime dispatch is rejected. Select a generic kernel taking its SIMD token
as an argument. The selector does not support inherent methods. Even a direct
Charon selection of `Layout::accept_mask` currently fails in the pinned
Aeneas translation of the fold and its captured closure.

Selected extraction lets Charon lift associated types into separate type
parameters so Aeneas can translate loops. The [importer](../../cargo-fearless-simd/src/lifted.rs)
checks their order and specializes the declaration binders and type references
back to the corresponding generic dictionary projections. This step is trusted.
It preserves the extracted function bodies and does not choose a concrete CPU.

## Generic kernels

Keep the original `S: Simd` bound and `use fearless_simd::prelude::*`.
The extracted code receives a dictionary `d : fearless_simd.Simd S`.
The native vector and mask types are fields `d.u32s` and `d.mask32s`
of this dictionary. They remain arbitrary. Earlier pilot proofs used
`Simd S V M` with separate explicit type parameters. In proofs use
`d.width.val` for `S::u32s::LEN`, `(d.vec.read x).val` for the vector lanes
and `(d.mask.read m).val` for the canonical mask bits. These views always
have the same positive length. The only representation law is that reading
a freshly constructed value returns its lanes. Native `simd_gt`,
`compress`, `mask.test` and `LEN` use those views. The fixed four-lane
operations work for the same generic token. See `pack_above_correct` in
[the downstream proof](../../filter/lean/Filter.lean) for a theorem that
quantifies over the dictionary instead of choosing a backend.


## Trust boundary

The generator emits [Rust signatures](model.rs) and [reviewed Lean
definitions](Primitives.lean). The exact four-lane `u32x4` comparison and
construction calls use `Input32` evidence to distinguish operands. The
comparison has separate scalar and vector interpretations, with a matching
overload for native unsigned lanes. The fixed constructor accepts a
four-element array or a scalar. Canonical mask representations and a
valid backend token remain caller obligations.

[The Rust importer](../../cargo-fearless-simd/src/imports.rs) derives Lean definitions on demand. A second
Aeneas pass on a disposable LLBC copy exposes external signatures.
Only the SIMD dependency is marked local in that copy. The primary
extraction supplies the unmodified client bodies. Set `AENEAS` to the
executable if using a custom cache instead of the default `build-cfd79c8`
installation.

[The Rust model generator](../../cargo-fearless-simd/src/semantics.rs) instantiates typed operation families from
those signatures. Each vector has an exact number of lanes. Fixed-width
and most native types use arrays. The native unsigned 32-bit type and
mask use the backend views above. Integer arithmetic wraps at lane width
unless a saturating or widening operation is requested. Mask bit zero is
lane zero. Packing, expansion, shuffles and selection use ordered lists.
The `from_fn` model threads the callback state through each lane in
order and propagates failure. A well-formed slice write replaces the
entire destination. Backend tokens are zero-sized, with the backend's
representative in `d.token`.

**Prove successful execution.** A theorem of the form
`kernel ... = ok expected` includes the domain obligations. The Lean
model is deterministic. Where the library permits multiple results
it restricts success to an agreed result instead of silently choosing one.
A model failure is not evidence that production Rust panics. Never rely
on failure as a prediction of runtime behavior. This matters for
noncanonical masks, over-wide shifts, relaxed conversions and swizzles,
and platform-dependent floating-point operations. Inspect
[Float.lean.in](Float.lean.in) and [Conversions.lean.in](Conversions.lean.in)
for these guards and the target byte-order parameter. Floating-point
lanes use raw IEEE bits and trust Lean's floating-point operations on
the admitted domain. Raw register conversions remain outside this model.

The signature dependency simplifies conversion bounds and trait resolution.
Always compile with the real library first. Use explicit literal suffixes for
overloads and check inferred operand types in the extraction before
relying on a proof. Unsupported translations and unrecognized imported
SIMD signatures stop extraction. Check `#print axioms` on your theorem.

[Proofs.lean](Proofs.lean) checks self-comparison, callback construction
followed by equality and bitmask conversion, and native masked minimum.
[Domains.lean](Domains.lean) checks rejection of unsupported inputs.
The repository regression suite compiles the [mixed client](client.rs) and
one Rust caller per portable typed backend method, typechecks their Lean
extraction, and replays the proof checks. This tests each token signature.
It does not prove SIMD implementations against the mathematical models
or exercise every overload of each method.
