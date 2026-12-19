// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

// Check the public contract independently at a caller. The predicate is
// deliberately inline so changing the proof helper cannot change the goal.
fn check_client<S: Simd>(s: S, xs: &[u32], t: u32, dst: &mut [u32]) -> (n: usize)
    requires old(dst).len() >= xs.len()
    ensures
        n == xs@.filter(|v: u32| v > t).len(),
        final(dst)@.take(n as int) == xs@.filter(|v: u32| v > t),
{
    filter(s, xs, t, dst)
}

fn check_first<S: Simd>(s: S, xs: [u32; 4], t: u32) -> (v: u32)
    ensures v == (if xs[0] > t { xs[0] }
        else if xs[1] > t { xs[1] }
        else if xs[2] > t { xs[2] }
        else if xs[3] > t { xs[3] }
        else { 0 }),
{
    let ghost mask = [xs[0] > t, xs[1] > t, xs[2] > t, xs[3] > t];
    proof {
        block(xs, mask, t);
    }
    first_above(s, xs, t)
}

fn check_pack<S: Simd>(s: S, x: S::u32s, t: u32) -> (r: (S::u32s, S::mask32s))
    ensures
        x.values().len() == S::u32s::LEN,
        r.1.bits().len() == x.values().len(),
        r.0.values().len() == x.values().len(),
        forall|i: int| 0 <= i < x.values().len() ==> #[trigger] r.1.bits()[i] == (x.values()[i] > t),
        forall|i: int| 0 <= i < x.values().len() ==> #[trigger] r.0.values()[i] == {
            let seq = x.values().filter(|v: u32| v > t);
            if i < seq.len() { seq[i] } else { 0 }
        },
{
    let r = pack_above(s, x, t);
    let ghost seq = x.values().filter(|v: u32| v > t);
    assert forall|i: int| 0 <= i < seq.len() implies #[trigger] r.0.values()[i] == seq[i] by {
        assert(r.0.values().take(seq.len() as int)[i] == r.0.values()[i]);
    }
    r
}
