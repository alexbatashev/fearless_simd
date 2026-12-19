import Pilot.Extraction.Funs
open Aeneas Aeneas.Std RustM ControlFlow CoreModels
namespace pilot
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

private theorem add_ok (x y : Usize) (h : x.val + y.val ≤ Usize.max) :
    x + y = ok (Usize.ofNatCore (x.val + y.val) (by scalar_tac)) := by
  have hb : UScalar.check_bounds .Usize (x.val + y.val) = true := by
    rw [UScalar.check_bounds_eq_inBounds]; unfold UScalar.inBounds; scalar_tac
  change UScalar.tryMk _ _ = _
  simp only [UScalar.tryMk, UScalar.tryMkOpt, dite_eq_left hb]
  rfl


private theorem sub_ok (x y : Usize) (h : y.val ≤ x.val) :
    x - y = ok (Usize.ofNatCore (x.val - y.val) (by scalar_tac)) := by
  simp [HSub.hSub, UScalar.sub, Nat.not_lt_of_ge h]
  apply UScalar.eq_of_val_eq
  rw [Usize.ofNatCore_val_eq]
  exact Nat.mod_eq_of_lt (by scalar_tac : x.val - y.val < 2 ^ UScalarTy.Usize.numBits)

private theorem update_ok (s : Slice U32) (i : Usize) (x : U32) (h : i.val < s.val.length) :
    s.update i x = ok (s.set i x) := by
  simp [Slice.update, List.getElem?_eq_getElem h]
  rfl

private theorem index_ok (s : Slice U32) (i : Usize) (h : i.val < s.val.length) :
    s.index_usize i = ok s.val[i.val] := by
  simp [Slice.index_usize, List.getElem?_eq_getElem h]

private theorem put (xs : List U32) (n : Nat) (x : U32) (h : n < xs.length) :
    (xs.set n x).take (n+1) = xs.take n ++ [x] := by
  rw [List.take_succ_eq_append_getElem (by simpa using h),
      List.take_set_of_le (by omega), List.getElem_set_self]

def keep (t : U32) (x : U32) := decide (x > t)
private def Inv (input : Slice U32) (t : U32) (out : Slice U32) (i n : Usize) :=
  i.val ≤ input.val.length ∧ n.val ≤ i.val ∧ input.val.length ≤ out.val.length ∧
  out.val.take n.val = (input.val.take i.val).filter (keep t)

private theorem tail_correct (a : Slice U32) (t : U32) (s : Slice U32) (i n : Usize)
    (inv : Inv a t s i n) :
    ∃ k r, filter_loop1 a t s i n = ok (k,r) ∧ k.val = (a.val.filter (keep t)).length ∧
      r.val.take k.val = a.val.filter (keep t) := by
  obtain ⟨hi, hn, ho, hp⟩ := inv
  have hb := a.length_ineq
  unfold filter_loop1
  rw [loop.eq_1]
  by_cases h : i.val < a.val.length
  · let i' := Usize.ofNatCore (i.val+1) (by scalar_tac)
    have hinc : i + 1#usize = ok i' := add_ok _ _ (by simp; omega)
    have hival : i'.val = i.val+1 := by simp [i']
    by_cases test : t.val < a.val[i.val].val
    · let n' := Usize.ofNatCore (n.val+1) (by scalar_tac)
      have hninc : n + 1#usize = ok n' := add_ok _ _ (by simp; omega)
      have nv : n'.val = n.val+1 := by simp [n']
      have next : Inv a t (s.set n a.val[i.val]) i' n' := by
        simp only [Inv, nv, hival, Slice.set_val_eq, List.length_set]
        refine ⟨by omega, by omega, by omega, ?_⟩
        rw [put _ _ _ (by omega), hp, List.take_succ_eq_append_getElem h]
        rw [List.filter_append]; simp [keep, test]
      have ih := tail_correct a t _ i' n' next
      unfold filter_loop1 at ih
      simpa [filter_loop1.body, core.slice.Slice.len, rust_primitives.slice.slice_length,
        h, test, index_ok a i h, update_ok s n _ (by omega), hinc, hninc] using ih
    · have next : Inv a t s i' n := by
        refine ⟨by omega, by omega, ho, ?_⟩
        rw [hival, hp, List.take_succ_eq_append_getElem h]
        rw [List.filter_append]; simp [keep, test]
      have ih := tail_correct a t _ i' n next
      unfold filter_loop1 at ih
      simpa [filter_loop1.body, core.slice.Slice.len, rust_primitives.slice.slice_length,
        h, test, index_ok a i h, hinc] using ih
  · have he : i.val = a.val.length := by omega
    simp [filter_loop1.body, core.slice.Slice.len, rust_primitives.slice.slice_length, he] at hp ⊢
    rw [← hp, List.length_take, Nat.min_eq_left (by omega)]
    exact ⟨rfl, rfl⟩
termination_by a.val.length - i.val
decreasing_by all_goals simp; omega

private theorem put4 (xs : List U32) (n : Nat) (a b c d : U32) (h : n+4 ≤ xs.length) :
    ((((xs.set n a).set (n+1) b).set (n+2) c).set (n+3) d).take (n+4) =
    xs.take n ++ [a,b,c,d] := by
  rw [put _ (n+3) _ (by simp; omega), put _ (n+2) _ (by simp; omega),
      put _ (n+1) _ (by simp; omega), put _ n _ (by omega)]
  simp

private theorem get4 {α : Type} (xs : List α) (i : Nat) (h : i+4 ≤ xs.length) :
    xs.take (i+4) = xs.take i ++ [xs[i],xs[i+1],xs[i+2],xs[i+3]] := by
  rw [List.take_succ_eq_append_getElem (i := i+3) (by omega),
      List.take_succ_eq_append_getElem (i := i+2) (by omega),
      List.take_succ_eq_append_getElem (i := i+1) (by omega),
      List.take_succ_eq_append_getElem (i := i) (by omega)]
  simp only [List.append_assoc, List.cons_append, List.nil_append]

private theorem arr_ok {α : Type} (x : Std.Array α 4#usize) (i : Usize)
    (h : i.val < 4) :
    x.index_usize i = ok (x.val[i.val]'(by simpa using h)) := by
  have hh : i.val < x.val.length := by simpa using h
  simp only [Std.Array.index_usize, Std.Array.getElem?_Usize_eq, List.getElem?_eq_getElem hh]

private theorem packed_filter (xs : List U32) (t : U32) :
    fearless_simd.packed xs (xs.map (keep t)) = xs.filter (keep t) := by
  unfold fearless_simd.packed
  induction xs with
  | nil => rfl
  | cons x xs ih => cases h : keep t x <;> simp [h, ih]

private theorem four {α : Type} (x : Std.Array α 4#usize) :
    x.val = [x.val[0],x.val[1],x.val[2],x.val[3]] := by
  have h : x.val.length = 4 := by simp
  simpa [List.take_of_length_le (show x.val.length ≤ 4 by omega)] using get4 (i := 0) x.val (by omega)

private theorem mask_count (a b c d : U32) (t : U32) :
    (keep t a).toNat + (keep t b).toNat + (keep t c).toNat + (keep t d).toNat =
      ([a,b,c,d].filter (keep t)).length := by
  cases h₁ : keep t a <;> cases h₂ : keep t b <;> cases h₃ : keep t c <;>
    cases h₄ : keep t d <;> simp [h₁,h₂,h₃,h₄]

variable {S : Type}

private theorem scalarGT_apply {n : Usize} {V : Type} (v : fearless_simd.View V U32 n)
    (x : Std.Array U32 n) (t : U32) :
    fearless_simd.Greater.apply v x t = fearless_simd.compare x t := rfl

private theorem array_read {n : Usize} (x : Std.Array U32 n) :
    (fearless_simd.Lanes.read x : Std.Array U32 n) = x := rfl

private theorem simd (d : fearless_simd.Simd S) (x : Std.Array U32 4#usize) (t : U32) :
    ∃ (m : Std.Array Bool 4#usize) (y : Std.Array U32 4#usize),
      fearless_simd.u32x4.simd_gt d fearless_simd.U32.Insts.Fearless_simdInput32 x t = ok m ∧ fearless_simd.u32x4.compress d x m = ok y ∧
      m.val[0].toNat + m.val[1].toNat + m.val[2].toNat + m.val[3].toNat =
        (x.val.filter (keep t)).length ∧
      y.val.take (x.val.filter (keep t)).length = x.val.filter (keep t) := by
  refine ⟨_,_,rfl,rfl,?_,?_⟩
  · simp only [scalarGT_apply, fearless_simd.compare, Std.Array.make, Std.Array.from_val]
    simp only [List.getElem_map]
    conv_rhs => rw [four x]
    exact mask_count _ _ _ _ _
  · simp only [scalarGT_apply, fearless_simd.compare, fearless_simd.compact, Std.Array.make, Std.Array.from_val]
    erw [packed_filter x.val t]
    simp

private theorem iteration (d : fearless_simd.Simd S) (tok : S) (a : Slice U32) (t : U32) (s : Slice U32) (i n : Usize)
    (inv : Inv a t s i n) (h : i.val + 4 ≤ a.val.length) :
    ∃ r j k, filter_loop0.body d tok a t s i n = ok (cont (r,j,k)) ∧
      Inv a t r j k ∧ j.val = i.val+4 := by
  obtain ⟨hi, hn, ho, hp⟩ := inv
  have hb := a.length_ineq
  have b : i.val ≤ a.len.val := by simpa using hi
  have cond : 4 ≤ a.val.length - i.val := by omega
  unfold filter_loop0.body
  simp only [core.slice.Slice.len, rust_primitives.slice.slice_length]
  erw [bind_ok, sub_ok _ _ b, bind_ok, ite_eq_left (by simpa using cond)]
  erw [index_ok a i (by omega), bind_ok, add_ok i _ (by simp; omega), bind_ok,
    index_ok _ _ (by simp; omega), bind_ok, add_ok i _ (by simp; omega), bind_ok,
    index_ok _ _ (by simp; omega), bind_ok, add_ok i _ (by simp; omega), bind_ok,
    index_ok _ _ (by simp; omega), bind_ok]
  let x := Std.Array.make 4#usize [a.val[i.val],a.val[i.val+1],a.val[i.val+2],a.val[i.val+3]]
  obtain ⟨m,y,hm,hy,hc,yp⟩ := simd d x t
  simp only [fearless_simd.u32x4.simd_from, array_read, fearless_simd.mask32x4.test,
    fearless_simd.u32x4.to_array, bind_ok]
  erw [hm, bind_ok]
  iterate 4
    erw [arr_ok m _ (by simp), bind_ok]
  erw [hy, bind_ok]
  have restore : Std.Array.make 4#usize [m.val[0],m.val[1],m.val[2],m.val[3]] = m := by
    apply Std.Array.ext; exact (four m).symm
  erw [restore]
  have b0 := Bool.toNat_le m.val[0]
  have b1 := Bool.toNat_le m.val[1]
  have b2 := Bool.toNat_le m.val[2]
  have b3 := Bool.toNat_le m.val[3]
  erw [arr_ok y _ (by simp), bind_ok, update_ok _ _ _ (by omega), bind_ok]
  iterate 3
    erw [arr_ok y _ (by simp), bind_ok, add_ok n _ (by simp; omega), bind_ok,
      update_ok _ _ _ (by simp; omega), bind_ok]
  simp only [lift, bind_ok]
  erw [arr_ok m _ (by simp), bind_ok]
  iterate 3
    erw [arr_ok m _ (by simp), bind_ok, add_ok _ _ (by simp; omega), bind_ok]
  erw [add_ok n _ (by simp; omega), bind_ok, add_ok i _ (by simp; omega), bind_ok]
  refine ⟨_,_,_,rfl,?_,by simp⟩
  simp only [Inv, Usize.ofNatCore_val_eq, UScalar.cast_fromBool_val_eq,
    Slice.set_val_eq, List.length_set]
  refine ⟨?_,?_,ho,?_⟩
  · simpa using h
  · simp; omega
  · simp only [show (1#usize).val = 1 by simp, show (2#usize).val = 2 by simp,
      show (3#usize).val = 3 by simp, show (4#usize).val = 4 by simp,
      show (0#usize).val = 0 by simp]
    rw [hc, get4 a.val i.val h, List.filter_append]
    have bound : (x.val.filter (keep t)).length ≤ 4 := by omega
    rw [← Nat.min_eq_left (Nat.add_le_add_left bound n.val), ← List.take_take,
        put4 _ _ _ _ _ _ (by omega), hp]
    have hlen : ((a.val.take i.val).filter (keep t)).length = n.val := by
      rw [← hp, List.length_take, Nat.min_eq_left (by omega)]
    rw [← four y, ← hlen, List.take_length_add_append, yp]
    rfl

private theorem blocks (d : fearless_simd.Simd S) (tok : S) (a : Slice U32) (t : U32) (s : Slice U32) (i n : Usize)
    (inv : Inv a t s i n) :
    ∃ r j k, filter_loop0 d tok a t s i n = ok (r,j,k) ∧ Inv a t r j k := by
  unfold filter_loop0
  rw [loop.eq_1]
  by_cases h : i.val + 4 ≤ a.val.length
  · obtain ⟨r,j,k,body,next,hj⟩ := iteration d tok a t s i n inv h
    have ih := blocks d tok a t r j k next
    unfold filter_loop0 at ih
    simpa only [body, bind_ok, bind_tc_ok] using ih
  · have cond : ¬ 4 ≤ a.val.length - i.val := by omega
    have b : i.val ≤ a.len.val := by simpa using inv.1
    simp [filter_loop0.body, core.slice.Slice.len, rust_primitives.slice.slice_length,
      sub_ok a.len i b, cond]
    exact inv
termination_by a.val.length - i.val
decreasing_by omega

theorem filter_correct (d : fearless_simd.Simd S) (tok : S) (a : Slice U32) (t : U32) (s : Slice U32)
    (capacity : a.val.length ≤ s.val.length) :
    ∃ k r, filter d tok a t s = ok (k,r) ∧ k.val = (a.val.filter (keep t)).length ∧
      r.val.take k.val = a.val.filter (keep t) := by
  obtain ⟨r,j,k,h,inv⟩ := blocks d tok a t s 0#usize 0#usize (by simp [Inv, capacity])
  simpa [filter, h] using tail_correct a t r j k inv

theorem first_above_correct (d : fearless_simd.Simd S) (tok : S) (x : Std.Array U32 4#usize) (t : U32) :
    first_above d tok x t = ok ((x.val.filter (keep t)).headD 0#u32) := by
  simp only [first_above,
    fearless_simd.u32x4.simd_from, array_read, fearless_simd.u32x4.simd_gt,
    fearless_simd.u32x4.compress, fearless_simd.u32x4.to_array,
    scalarGT_apply, fearless_simd.compare, fearless_simd.compact, bind_ok, Std.Array.index_usize, Std.Array.getElem?_Usize_eq,
    Std.Array.make, Std.Array.from_val]
  erw [packed_filter x.val t]
  cases x.val.filter (keep t) <;> rfl

theorem pack_above_correct (d : fearless_simd.Simd S) (tok : S) (x : d.u32s) (t : U32) :
    ∃ y m, pack_above d tok x t = ok (y, m) ∧
      (d.mask.read m).val = (d.vec.read x).val.map (keep t) ∧
      (d.vec.read y).val = (d.vec.read x).val.filter (keep t) ++
        List.replicate (d.width.val - ((d.vec.read x).val.filter (keep t)).length) 0#u32 := by
  have unfold_pack : pack_above d tok x t = (do
      let m ← d.simd_gt fearless_simd.U32.Insts.Fearless_simdInput32 x t
      let y ← d.compress x m
      ok (y, m)) := rfl
  simp only [unfold_pack, fearless_simd.Simd.simd_gt,
    fearless_simd.Simd.compress, fearless_simd.View.roundtrip, bind_ok]
  refine ⟨_, _, rfl, ?_, ?_⟩
  · simp only [fearless_simd.View.roundtrip, scalarGT_apply, fearless_simd.compare, Std.Array.make, Std.Array.from_val]
    congr 1
  simp only [fearless_simd.View.roundtrip, fearless_simd.compact, scalarGT_apply, fearless_simd.compare,
    Std.Array.make, Std.Array.from_val]
  erw [packed_filter (d.vec.read x).val t]

end pilot
