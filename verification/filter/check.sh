#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
# This gate audits and executes the same in-tree proof support.
unset FEARLESS_SIMD_SUPPORT

(cd ../.. && cargo run --locked -p fearless_simd_gen -- --proofs --check)
python3 audit.py
cargo test --release --locked
cargo kani --output-format terse -j 2
./verus.sh
./hax.sh

# Negative controls. Require the intended diagnostic, not just a failed command.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/cargo-fearless-simd" "$tmp/filter" "$tmp/support/hax" "$tmp/support/verus"
cp -R src lean verus audit.py verus.sh "$tmp/filter/"
cp -R ../cargo-fearless-simd/{src,tests} "$tmp/cargo-fearless-simd/"
cp ../support/hax/{Cargo.toml,model.rs,client.rs,*.lean,*.lean.in} "$tmp/support/hax/"
cp ../support/verus/{Cargo.toml,lib.rs,annotate.py,primitives.rs} "$tmp/support/verus/"
pilot=$PWD
cd "$tmp/filter"
expect_failure() {
    local diagnostic=$1
    shift
    if "$@" >check.log 2>&1 || ! grep -Fq "$diagnostic" check.log; then
        cat check.log
        echo "Expected $* to report: $diagnostic" >&2
        exit 1
    fi
}

# Verify an incorrect inline result in an isolated copy of the Cargo client.
(
    client="$pilot/../rust-verus"
    mkdir "$tmp/incorrect"
    cd "$tmp/incorrect"
    cp -R "$client"/{src,Cargo.lock} .
    sed "s|../support/verus|$pilot/../support/verus|" "$client/Cargo.toml" > Cargo.toml
    sed -i 's/ensures bits == 15/ensures bits == 14/' src/lib.rs
    expect_failure 'postcondition not satisfied' cargo verus verify
    grep -Fq 'ensures bits == 14' check.log
)

# A changed Cargo model must trigger review before verification.
echo '// changed model' >> ../cargo-fearless-simd/src/semantics.rs
expect_failure 'changed proof boundary in ../cargo-fearless-simd/src/semantics.rs' python3 audit.py
cp "$pilot/../cargo-fearless-simd/src/semantics.rs" ../cargo-fearless-simd/src/

for path in ../cargo-fearless-simd/src/lifted.rs ../support/hax/{Width,GraphlogCheck}.lean; do
    echo 'changed proof boundary' >> "$path"
    expect_failure "changed proof boundary in $path" python3 audit.py
    cp "$pilot/$path" "$path"
done

sed -i 's/out\[n\] = y\[0\];/out[n] = y[1];/' src/lib.rs
expect_failure 'assertion failed' ./verus.sh
cp "$pilot/src/lib.rs" src/
sed -i '/^pub fn first_above/,/^}/ s/simd_gt(threshold)/simd_gt(0)/' src/lib.rs
expect_failure 'precondition not satisfied' ./verus.sh
cp "$pilot/src/lib.rs" src/
sed -i '/^pub fn pack_above/,$ s/simd_gt(threshold)/simd_gt(0)/' src/lib.rs
expect_failure 'precondition not satisfied' ./verus.sh
cp "$pilot/src/lib.rs" src/
sed -i 's/old(out).len() >=/old(out).len() ==/' verus/filter.rs
expect_failure 'precondition not satisfied' ./verus.sh
cp "$pilot/verus/filter.rs" verus/
echo 'proof fn extra() { assume(false); }' >> verus/filter.rs
expect_failure 'unapproved trust marker' python3 audit.py
cp "$pilot/verus/filter.rs" verus/
sed -i 's/let len: usize = kani::any();/let len: usize = 0;/' src/proofs.rs
expect_failure 'changed proof boundary in src/proofs.rs' python3 audit.py
cp "$pilot/src/proofs.rs" src/
sed -i 's/ensures forall/ensures false, forall/' ../support/verus/primitives.rs
expect_failure 'changed proof boundary in ../support/verus/primitives.rs' python3 audit.py
echo "Rejected corrupted lane, wrong threshold, narrower inputs, extra assumption and false contract"
