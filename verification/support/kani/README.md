# Kani scalar fallback proof backend

Use the same generic `S: Simd` kernel you ship. In your proof crate, enable
`force_support_fallback` on this checkout of `fearless_simd`. For an existing
dependency you can enable the feature just in dev-dependencies.
Pass `Fallback::new()` directly to your kernel in a `#[cfg(kani)]`
`#[kani::proof]` harness. Derive array lengths from the native vector's
`LEN`. See [the standalone client](client/src/lib.rs) for an example.

Install Kani 0.68.0 with `cargo install --locked kani-verifier --version 0.68.0`
and `cargo kani setup`. Run `cargo kani --harness my_proof` in your crate for
the default width. To check all three widths, [install the Cargo command](../README.md)
and run

```sh
cargo fearless-simd kani --harness my_proof
```

The runner forwards arguments to three invocations of `cargo kani`.
Plain Kani uses 128 bits. The other runs add `--cfg fearless_simd_kani_256`
and `--cfg fearless_simd_kani_512` respectively. Leave these flags unset
in your environment. The client can independently check the requested width
with `cfg!(fearless_simd_expected_bits = "512")` as in the example.

Only the native associated types change under Kani with the feature enabled.
All fixed-width operations, conversions, operators and memory effects execute
the library's Rust code, including recursive splitting of wider vectors.
There are no operation stubs. Runtime dispatch is unchanged and can pick
a different backend. A successful proof covers the selected fallback behavior
on the verification target. It does not establish hardware equivalence,
including target-specific floating-point behavior. Kani must support every
reachable construct. Supply the kernel's actual input preconditions and an
unwind bound sufficient for the widest run. Keep unwinding checks enabled.

Run `verification/support/kani/check.sh` from the repository root to verify
generation, release aliases, default Kani and all three widths, and to check
that changing the comparison to include equality breaks the lane assertion.
