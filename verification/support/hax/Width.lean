import Mixed.Extraction.Funs
open Aeneas Aeneas.Std RustM fearless_simd Std.Do WP
namespace mixed

-- A four-lane specialization would make this check fail.
example : NativeBackend.Avx512.width.val ≠ 4 := by simp [NativeBackend.width]

set_option linter.deprecated.syntax false in
theorem rotation_bytes_correct {S V M : Type} (b : NativeBackend) (s : S)
    (v : View V U32 b.width) (mask : View M Bool b.width) (m : M) (i : Usize)
    (hi : i.val < (usize (b.width.val * 32 / 8)).val) :
    ∃ n p, CoreModels.core.num.U64.count_ones (maskBits (mask.read m).val) = ok n ∧
      rotation_bytes (b.withViews s v mask) m i = ok p ∧
      p.1.val = i.val + 4 ∧ p.2.val = 4 * n.val ∧ p.2.val ≤ 64 := by
  obtain ⟨n,h,le,inc,mul⟩ := b.scatter_bounds s v mask m i hi
  have := b.byte_width
  refine ⟨n,(U8.ofNatCore (i.val+4) (by scalar_tac), U8.ofNatCore (4*n.val) (by scalar_tac)),h,?_⟩
  simp only [rotation_bytes, Simd.Opsmask32smask32sSelfmask16si32smask64sInst,
    Opsmask32s.to_bitmask, NativeBackend.withViews, bind_ok, h, lift]
  refine ⟨?_, by simp; omega⟩
  apply RustM.of_wp (fun z => z = _)
  mvcgen
  all_goals simp_all [UScalar.cast_val_eq, show UScalarTy.U8.numBits = 8 by rfl]
  all_goals scalar_tac

#print axioms rotation_bytes_correct
end mixed
