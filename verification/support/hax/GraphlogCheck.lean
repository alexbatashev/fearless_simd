import Graphlog.Extraction.Funs
open Aeneas Aeneas.Std RustM fearless_simd Std.Do WP
namespace graphlog.adt.uf

-- Check the transitive call graph, including both helper kernels.
#print axioms vec_find
#print axioms vec_scatter_min
#print axioms vec_union

set_option linter.deprecated.syntax false in
theorem rotation_safe {S : Type} (b : NativeBackend) (s : S)
    (m : (b.dict s).mask32s) (i : Usize)
    (hi : i.val < (usize (b.width.val * 32 / 8)).val) :
    ∃ n next stop,
      (do let bits ← (b.dict s).Opsmask32sInst.to_bitmask m
          CoreModels.core.num.U64.count_ones bits) = ok n ∧
      vec_scatter_min.closure.Insts.CoreOpsFunctionFnMutTupleUsizeU8.call_mut
        (b.dict s) () i = ok (next, ()) ∧
      4#u8 * UScalar.cast .U8 n = ok stop ∧
      n.val ≤ b.width.val ∧ next.val = i.val + 4 ∧ stop.val = 4 * n.val ∧ stop.val ≤ 64 := by
  obtain ⟨n,h,le,inc,mul⟩ := b.scatter_bounds s (identityView U32 _) (identityView Bool _) m i hi
  have := b.byte_width
  refine ⟨n, U8.ofNatCore (i.val+4) (by scalar_tac), U8.ofNatCore (4*n.val) (by scalar_tac),
    ?_, ?_, ?_, le, by simp; omega⟩
  · simp only [Opsmask32s.to_bitmask, Simd.Opsmask32sInst, bind_ok]
    exact h
  · simp only [vec_scatter_min.closure.Insts.CoreOpsFunctionFnMutTupleUsizeU8.call_mut, lift, bind_ok]
    apply RustM.of_wp (fun z => z = _)
    mvcgen
    all_goals simp_all [UScalar.cast_val_eq, show UScalarTy.U8.numBits = 8 by rfl]
    all_goals scalar_tac
  · apply RustM.of_wp (fun z => z = _)
    mvcgen
    all_goals simp_all [UScalar.cast_val_eq, show UScalarTy.U8.numBits = 8 by rfl]
    all_goals scalar_tac

#print axioms rotation_safe
end graphlog.adt.uf
