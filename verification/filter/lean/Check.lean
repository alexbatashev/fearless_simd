import Filter
open Aeneas Aeneas.Std RustM

variable {S : Type} (d : fearless_simd.Simd S) (tok : S)

example (input : Slice U32) (threshold : U32) (out : Slice U32)
    (capacity : input.val.length ≤ out.val.length) :
    ∃ k result, pilot.filter d tok input threshold out = ok (k, result) ∧
      k.val = (input.val.filter (fun x => decide (x > threshold))).length ∧
      result.val.take k.val = input.val.filter (fun x => decide (x > threshold)) :=
  pilot.filter_correct d tok input threshold out capacity

#print axioms pilot.filter_correct

example (x : Std.Array U32 4#usize) (threshold : U32) :
    pilot.first_above d tok x threshold =
      ok ((x.val.filter (fun v => decide (v > threshold))).headD 0#u32) :=
  pilot.first_above_correct d tok x threshold

#print axioms pilot.first_above_correct

-- hax retains explicit SIMD type parameters in function signatures.
example (x : fearless_simd.u32x4 S)
    (m : fearless_simd.mask32x4 S) : RustM (Std.Array U32 4#usize) := do
  let y ← fearless_simd.u32x4.compress d x m
  fearless_simd.u32x4.to_array d y

example (x : d.u32s) (t : U32) :
    ∃ y m, pilot.pack_above d tok x t = ok (y, m) ∧
      (d.mask.read m).val = (d.vec.read x).val.map (fun v => decide (v > t)) ∧
      (d.vec.read y).val = (d.vec.read x).val.filter (fun v => decide (v > t)) ++
        List.replicate (d.width.val - ((d.vec.read x).val.filter (fun v => decide (v > t))).length) 0#u32 :=
  pilot.pack_above_correct d tok x t

#print axioms pilot.pack_above_correct
