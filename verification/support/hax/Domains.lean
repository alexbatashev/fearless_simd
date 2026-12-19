import Mixed.Extraction.Funs
open Aeneas Aeneas.Std RustM fearless_simd
namespace mixed

-- A failure here means no portable success theorem is available. It makes
-- no prediction about how a specific machine handles the rejected input.
example {S : Type} (d : Simd S) (x : u32x4 S) (k : U32) (h : 32 ≤ k.val) :
    shift_domain d x k = fail Error.panic := by
  simp [shift_domain, u32x4.Insts.CoreOpsBitShlU32u32x4.shl, Nat.not_lt_of_ge h]

example {S : Type} (d : Simd S) (s : S) :
    mask_domain d s (Std.Array.make 4#usize [1#i32, 0#i32, 0#i32, 0#i32]) =
      fail Error.panic := by
  simp [mask_domain, mask32x4.simd_from, MaskArg.read, canonicalMask, Std.Array.make]

end mixed
