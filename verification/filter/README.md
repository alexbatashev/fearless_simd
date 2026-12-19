# Proving a downstream SIMD filter

This standalone crate uses the local `fearless_simd` with generic `S: Simd` kernels.
[The kernel](src/lib.rs) accepts any input length and requires an output slice at least as long as the input.
Only the returned prefix is meaningful. A full SIMD block can overwrite up to four slots before the next block writes over its padding.

```rust
fn example<S: fearless_simd::Simd>(s: S) {
    let mut out = [0; 6];
    let n = pilot::filter(s, &[7, 3, 10, 5, 5, 8], 5, &mut out);
    assert_eq!(&out[..n], &[7, 10, 8]);
}
```

The loop invariant is that after consuming `i` values, `out[..n]` holds exactly the values above the threshold in `input[..i]`, in order.
Since `n <= i`, whenever four inputs remain there is room for a full store.
The kernel counts selected lanes itself and handles the last zero to three elements individually.

The second caller, `first_above`, returns the first matching lane or zero when no lanes match.
The native-width kernel, `pack_above`, consumes `S::u32s` and returns the matching values packed in order with zero padding, plus the original `S::mask32s` comparison mask.
All three functions call the public SIMD API directly. See [shared proof support](../support/README.md) for using it from a different project.

## Run the checks

Install the Cargo command with `cargo install --locked --path verification/cargo-fearless-simd` from the repository root.
Reinstall with `--force` when the embedded models change.
From `verification/filter`, run `./check.sh` for the repository suite, including negative checks.
To run individual checks use the following commands.

```sh
cargo test --release --locked -- --nocapture
cargo kani --output-format terse -j 2
./verus.sh
cargo fearless-simd hax --check lean/Filter.lean --check lean/Check.lean
```

[The CI wrapper](hax.sh) also checks each printed axiom list against
`[propext, Classical.choice, Quot.sound]`. The original Verus pilot and audit
use Bash and Python 3. For inline contracts in your own Rust crate, follow
[the Cargo guide](../support/README.md#from-your-crate).

Use Rust 1.100.1, Kani 0.68.0, Verus 0.2026.12.13.c2ee748, hax 0.5.1 and Lean 4.36.0 via elan.
Put `cargo-verus` and `verus` on `PATH`. The legacy pilot also accepts `VERUS` for the verifier executable.
hax uses Rust nightly-2026-11-25 with rustc-dev, llvm-tools and rust-src.
Lake needs network access or `PILOT_LEAN_PACKAGES` pointing at a matching populated `.lake/packages` directory.

## Proof scope

- **Native tests** run each kernel against every supported local level and the fallback. They cover every native mask pattern for widths 4, 8 and 16 when those widths are available.
- **Kani** checks [five harnesses](src/proofs.rs) on x86-64 with unwinding assertions enabled. It instantiates the same generic kernels with SSE2 and fallback tokens, both with four native lanes. It checks filter lengths 0 through 8 with equally sized output slices and arbitrary blocks for `first_above` and `pack_above`. A separate SSE2 check covers arbitrary masks and thresholds for the fixed-width primitives.
- **Verus** inserts [proofs and invariants](verus/filter.rs) into the production source. [Independent callers](verus/client.rs) check the public results and the exact capacity precondition.
- **hax/Lean** extracts the generic functions and checks [their proofs](lean/Filter.lean) against [independent statements](lean/Check.lean).

Verus and Lean cover generic backends and arbitrary valid input lengths under the shared primitive semantics. Neither tool assumes a kernel result.
[The audit](audit.py) pins reviewed proof inputs and bindings. Review any changes to their semantics and input domains before updating the corresponding SHA-256 digests with `sha256sum`, then rerun `./check.sh`.
