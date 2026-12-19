# cargo-fearless-simd

Install this Cargo subcommand from the fork root. The binary embeds the
SIMD signatures and Lean model, so downstream projects need no checkout of
the verification scripts. Reinstall after changing the bindings.

```console
cargo install --locked --path verification/cargo-fearless-simd
```

## From a downstream Rust library

Use a dependency named `fearless_simd` from this fork, or the
[Verus package](../support/verus/README.md) under that same dependency
name. Keep the kernel generic over `S: Simd`. Use the normal Rust tests
and write the caller's own theorems or harnesses. The subcommand does not
invent specifications for your algorithm.

```console
cargo fearless-simd hax --check Proofs.lean
cargo fearless-simd kani --harness check_toggle
```

For Kani 0.68.0, enable `force_support_fallback`, call the generic
kernel with `Fallback::new()`, and derive dimensions from the associated
vector type. The command forwards arguments to `cargo kani` at 128, 256
and 512 bits. See the [symbolic harness](../support/kani/client/src/lib.rs)
for width checks and the [Kani guide](../support/kani/README.md) for proof
scope. These runs cover scalar fallback semantics.

For hax 0.5.1, install Charon and Aeneas with `cargo hax tools install`,
the Rust nightly specified by Charon, and Lean 4.36.0 via elan.
Use `--manifest-path path/to/Cargo.toml` for a workspace member. The
subcommand first runs `cargo check --lib` on the real dependency graph.
It creates a separate extraction project in the package target directory,
using the original library source and a signature-only SIMD dependency.
The command prints the fresh Lean project directory. Keep your handwritten
proofs outside that generated directory.

Use `--item crate::path::function` to select a free function, including a
private one, and its reachable dependencies. Repeat the flag to select
multiple roots. For example, from a workspace root:

```console
cargo fearless-simd hax --manifest-path crates/graphlog/Cargo.toml --item crate::adt::uf::vec_union
```

Here `vec_union` reaches both `vec_find` and `vec_scatter_min`. Choose a focused
root for Graphlog because whole-crate extraction includes runtime dispatch.
This still compiles the entire library against its production dependencies.
The extraction request passes these exact paths to Charon and checks the
selected local function bodies in LLBC and Lean. In this mode Charon lifts
SIMD associated types into separate parameters so Aeneas can translate
loops. The importer checks their names and order and maps them back onto
the generic backend dictionary in Lean declaration headers. It leaves
caller expressions unchanged. This translation and the SIMD lane models
are trusted. Unsupported binder shapes fail extraction. Only literal
crate-relative free-function paths are accepted, without wildcards, trait
methods, or impl selectors. Missing or opaque functions and
reachable runtime dispatch fail extraction. Choose generic kernels that
receive a SIMD token from the caller. The default without `--item` continues
to select the entire crate.

Without `--check`, the command only extracts and installs the definitions.
With `--check`, it builds the generated code and checks the supplied
Lean files. Pass the flag repeatedly in dependency order. Each file uses
its basename as the module name. For example, from [the filter
crate](../filter/README.md), run

```console
cargo fearless-simd hax --check lean/Filter.lean --check lean/Check.lean
```

Use `#print axioms` on each required theorem. The runner rejects reported
axioms outside `propext`, `Classical.choice`, and `Quot.sound`. It also
rejects proof holes and local assumptions in the input files. This is a
review aid. The semantic correspondence between the production library
and [its Lean definitions](../support/hax/README.md) remains trusted.
A successful compile of an empty or weak proof is not evidence that
the algorithm's intended specification holds.

The extraction manifest always points at the production library source.
It preserves the library name, edition, version and package feature graph.
Normal dependencies and target-specific dependencies retain their Cargo
conditions, features, optionality and renames. Workspace dependencies,
including path dependencies, are resolved against the original workspace.
A `--proof-manifest-path` may supply explicit dependency, target and
feature tables. The command compares Cargo's
effective feature graph and non-SIMD library dependency declarations,
including dependency features, before extracting. A changed default
feature or a changed transitive feature declaration fails the check.
Only the SIMD dependency is replaced with the embedded model.

The runner rejects custom builds (`build.rs`), target-specific or optional
SIMD dependencies and package or workspace dependency patches.
Use a package without those configurations for now. Check inferred types,
Cargo settings, dependency resolution and target-specific assumptions.
This comparison does not certify dependency internals, build profiles or
a complete equivalence between the proof and production environments.

The default Lean build uses Lake. For offline replay set
`PILOT_LEAN_PACKAGES` to an absolute path to the matching populated
`.lake/packages` directory. Override `AENEAS` only with the matching
Aeneas binary. No Bash or Python runtime is required by this subcommand.

## Regression tests

```console
cargo test --locked
cargo test --locked --test downstream -- --ignored --nocapture
```

The second command requires the hax toolchain. It compiles an external
Rust consumer with one call per typed token operation, extracts it,
checks the [behavioral theorems](../support/hax/Proofs.lean), and checks
the [domain guards](../support/hax/Domains.lean).
