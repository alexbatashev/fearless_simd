import Mixed.Extraction.Funs
open Aeneas Aeneas.Std RustM fearless_simd
namespace mixed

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

theorem matches_correct (s : S) (x : Std.Array U64 4#usize) (t : U64) :
    «matches» d s x t = ok (maskBits (x.val.map (fun v => decide (v = t)))) := by
  have hl : x.val.length = 4 := by simp
  obtain ⟨a,b,c,e,h⟩ : ∃ a b c e, x.val = [a,b,c,e] := by
    generalize x.val = xs at *
    cases xs with | nil => simp at hl | cons a xs =>
    cases xs with | nil => simp at hl | cons b xs =>
    cases xs with | nil => simp at hl | cons c xs =>
    cases xs with | nil => simp at hl | cons e xs =>
    cases xs <;> simp_all
  simp [«matches», u64x4.from_fn, u64x4.splat, u64x4.simd_eq, identityView,
    makeLanes,
    matches.closure.Insts.CoreOpsFunctionFnMutTupleUsizeU64.call_mut,
    Std.Array.index_usize, Std.Array.getElem?_Usize_eq, h, List.range_succ,
    show (usize 0).val = 0 by simp only [usize, UScalar.val, BitVec.toNat_ofNat]; apply Nat.mod_eq_of_lt; scalar_tac,
    show (usize 1).val = 1 by simp only [usize, UScalar.val, BitVec.toNat_ofNat]; apply Nat.mod_eq_of_lt; scalar_tac,
    show (usize 2).val = 2 by simp only [usize, UScalar.val, BitVec.toNat_ofNat]; apply Nat.mod_eq_of_lt; scalar_tac,
    show (usize 3).val = 3 by simp only [usize, UScalar.val, BitVec.toNat_ofNat]; apply Nat.mod_eq_of_lt; scalar_tac,
    checked, fill, Std.Array.make, Operand.read, mask64x4.to_bitmask]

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
#print axioms matches_correct
#print axioms masked_min_correct
end mixed
