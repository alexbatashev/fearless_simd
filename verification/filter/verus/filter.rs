// Copyright 2026 the Fearless_SIMD Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

pub open spec fn first_or_zero(xs: Seq<u32>) -> u32 {
    if xs.len() == 0 { 0 } else { xs[0] }
}

pub open spec fn above(t: u32) -> spec_fn(u32) -> bool {
    |v: u32| v > t
}

proof fn block(x: [u32; 4], m: [bool; 4], t: u32)
    requires forall|k: int| 0 <= k < 4 ==> #[trigger] m[k] == (x[k] > t)
    ensures
        selected(x, m) == x@.filter(above(t)),
        selected(x, m).len() == m[0] as int + m[1] as int + m[2] as int + m[3] as int,
{
    let s = Seq::<u32>::empty();
    let p = above(t);
    assert(s.filter(p) == s);
    s.lemma_filter_push(x[0], p);
    s.push(x[0]).lemma_filter_push(x[1], p);
    s.push(x[0]).push(x[1]).lemma_filter_push(x[2], p);
    s.push(x[0]).push(x[1]).push(x[2]).lemma_filter_push(x[3], p);
    assert(x@ =~= s.push(x[0]).push(x[1]).push(x[2]).push(x[3]));
}

proof fn compact_filter(xs: Seq<u32>, bits: Seq<bool>, t: u32)
    requires
        bits.len() == xs.len(),
        forall|i: int| 0 <= i < xs.len() ==> #[trigger] bits[i] == (xs[i] > t),
    ensures compact(xs, bits) == xs.filter(above(t)),
    decreases xs.len(),
{
    if xs.len() > 0 {
        compact_filter(xs.drop_last(), bits.drop_last(), t);
        xs.drop_last().lemma_filter_push(xs.last(), above(t));
        assert(xs.drop_last().push(xs.last()) =~= xs);
        assert(bits.last() == (xs.last() > t));
    } else {
        assert(xs =~= Seq::<u32>::empty());
    }
}

// @contract pub fn filter<S: Simd>(s: S, input: &[u32], threshold: u32, out: &mut [u32]) -> (count: usize) {
    requires old(out).len() >= input.len()
    ensures
        count <= input.len(),
        count == input@.filter(above(threshold)).len(),
        final(out)@.take(count as int) == input@.filter(above(threshold)),
// @contract while input.len() - i >= 4 {
        invariant
            n <= i <= input.len(),
            out.len() >= input.len(),
            out@.take(n as int) == input@.take(i as int).filter(above(threshold)),
        decreases input.len() - i,
// @after let m = [mask.test(0), mask.test(1), mask.test(2), mask.test(3)];
        let ghost before = out@.take(n as int);
        proof {
            assert(m =~= mask.lanes);
            block(x, m, threshold);
            let prefix = input@.take(i as int);
            assert(input@.take(i + 4) =~= prefix + x@);
            Seq::filter_distributes_over_add(prefix, x@, above(threshold));
        }
// @after out[n + 3] = y[3];
        proof {
            assert(out@.take(n + selected(x, m).len()) =~= before + selected(x, m));
        }
// @contract while i < input.len() {
        invariant
            n <= i <= input.len(),
            out.len() >= input.len(),
            out@.take(n as int) == input@.take(i as int).filter(above(threshold)),
        decreases input.len() - i,
// @before if input[i] > threshold {
        proof {
            let prefix = input@.take(i as int);
            assert(input@.take(i + 1) =~= prefix.push(input[i as int]));
            prefix.lemma_filter_push(input[i as int], above(threshold));
        }
// @after out[n] = input[i];
            proof {
                assert(out@.take(n + 1) =~= out@.take(n as int).push(input[i as int]));
            }
// @before n
    proof {
        assert(input@.take(i as int) =~= input@);
    }
// @contract pub fn first_above<S: Simd>(s: S, x: [u32; 4], threshold: u32) -> (first: u32) {
    ensures first == first_or_zero(x@.filter(above(threshold))),
// @before y[0]
    proof {
        block(x, mask.lanes, threshold);
        let seq = selected(x, mask.lanes);
        assert(seq.len() > 0 ==> y@.take(seq.len() as int)[0] == y[0]);
    }
// @contract pub fn pack_above<S: Simd>(_s: S, x: S::u32s, threshold: u32) -> (result: (S::u32s, S::mask32s)) {
    ensures
        x.values().len() == S::u32s::LEN,
        result.1.bits().len() == x.values().len(),
        forall|i: int| 0 <= i < x.values().len() ==> #[trigger] result.1.bits()[i] == (x.values()[i] > threshold),
        result.0.values().len() == x.values().len(),
        result.0.values().take(x.values().filter(above(threshold)).len() as int) == x.values().filter(above(threshold)),
        forall|i: int| x.values().filter(above(threshold)).len() <= i < x.values().len() ==> #[trigger] result.0.values()[i] == 0,
// @before (x.compress(mask), mask)
    proof {
        compact_filter(x.values(), mask.bits(), threshold);
    }
