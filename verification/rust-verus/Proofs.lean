import VerifiedKernel.Extraction.Funs
open Aeneas Aeneas.Std RustM fearless_simd
namespace verified_kernel

set_option maxRecDepth 8192
set_option maxHeartbeats 1500000
variable {S : Type} (d : Simd S)

theorem same_correct (x : Std.Array U64 4#usize) : same d x = ok 15#u64 := by
  have eq : List.zipWith (fun a b : U64 => decide (a = b)) x.val x.val =
      List.replicate x.val.length true := by
    generalize x.val = xs
    induction xs <;> simp_all [List.replicate_succ]
  simp only [same, u64x4.simd_eq, identityView, Operand.read, id_eq, eq]
  simp only [show x.val.length = 4 by simp]
  simp [checked, mask64x4.to_bitmask, identityView, Std.Array.make]
  rfl

private theorem mask_min (xs ys : List U32) (bs : List Bool) :
    List.zipWith (fun b p => if b = true then p.1 else p.2) bs
      ((List.zipWith (fun a b => if a.val ≤ b.val then a else b) xs ys).zip xs) =
    List.zipWith (fun b p => if b = true ∧ p.2.val < p.1.val then p.2 else p.1) bs (xs.zip ys) := by
  induction xs generalizing ys bs with
  | nil => simp
  | cons a xs ih =>
    cases ys with
    | nil => simp
    | cons b ys =>
      cases bs with
      | nil => simp
      | cons c bs =>
        cases c <;> simp [ih]
        split <;> split <;> simp_all
        omega

theorem masked_min_correct (x y : d.u32s) (m : d.mask32s) :
    ∃ r, masked_min d x y m = ok r ∧
      (d.vec.read r).val = List.zipWith (fun b (p : U32 × U32) =>
        if b && decide (p.2.val < p.1.val) then p.2 else p.1)
        (d.mask.read m).val ((d.vec.read x).val.zip (d.vec.read y).val) := by
  simp only [masked_min, Simd.min, Operand.read, Opsmask32s.select,
    Selectable.select, fearless_simd.choose, checked, masked]
  simp [View.roundtrip]
  exact mask_min _ _ _

#print axioms same_correct
#print axioms masked_min_correct
end verified_kernel
