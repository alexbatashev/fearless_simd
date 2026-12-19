module
public import Aeneas
public import CoreModels
@[expose] public section
open Aeneas Aeneas.Std RustM

abbrev Aeneas.Std.F32 := UInt32
abbrev Aeneas.Std.F64 := UInt64

namespace fearless_simd

-- Register representation is abstract. Reading a constructed vector must
-- return exactly its lanes, including every zero in the padded suffix.
structure View (R α : Type) (n : Usize) where
  read : R → Std.Array α n
  make : Std.Array α n → R
  roundtrip : ∀ a, read (make a) = a

structure Simd (S : Type) where
  token : S
  u32s : Type
  mask32s : Type
  width : Usize
  width_pos : 0 < width.val
  vec : View u32s U32 width
  mask : View mask32s Bool width

variable {S : Type} {n : Usize}

def packed (x : List U32) (mask : List Bool) : List U32 :=
  ((x.zip mask).filter Prod.snd).map Prod.fst

def compare (x : Std.Array U32 n) (t : U32) : Std.Array Bool n :=
  Std.Array.make n (x.val.map (fun v => decide (v > t))) (by simp)

def compact (x : Std.Array U32 n) (m : Std.Array Bool n) : Std.Array U32 n :=
  let ys := packed x.val m.val
  Std.Array.make n (ys ++ List.replicate (n.val - ys.length) 0#u32) (by
    have h : ys.length ≤ n.val := by
      unfold ys packed
      rw [List.length_map]
      exact List.length_filter_le _ _ |>.trans (by simp)
    simp; omega)

structure SimdFrom (Vec T S : Type) where
  simd_from : S → T → RustM Vec

-- Overloaded scalar and vector operands have distinct lane semantics.
class Lanes (T : Type) (n : Usize) where
  read : T → Std.Array U32 n

instance arrayLanes : Lanes (Std.Array U32 n) n := ⟨id⟩
instance scalarLanes : Lanes U32 n :=
  ⟨fun x => Std.Array.make n (List.replicate n.val x) (by simp)⟩

class Greater (T V : Type) (n : Usize) where
  apply : View V U32 n → Std.Array U32 n → T → Std.Array Bool n

instance scalarGT {V : Type} : Greater U32 V n := ⟨fun _ => compare⟩
def compareLanes (x y : Std.Array U32 n) : Std.Array Bool n :=
  Std.Array.make n (List.zipWith (fun a b => decide (a > b)) x.val y.val) (by simp)

instance arrayGT {V : Type} : Greater (Std.Array U32 n) V n :=
  ⟨fun _ => compareLanes⟩

instance (priority := low) vectorGT {V : Type} : Greater V V n :=
  ⟨fun view x y => compareLanes x (view.read y)⟩

-- Names and projections follow Charon's trait dictionaries.
abbrev Simd.NativeInst (d : Simd S) := d
def Simd.MaskInst (d : Simd S) := d
def Simd.LEN (d : Simd S) : RustM Usize := ok d.width
def Simd.test (d : Simd S) (m : d.mask32s) (i : Usize) : RustM Bool :=
  (d.mask.read m).index_usize i

abbrev Input32 (_ : Type) := Unit
abbrev Simd.Arru32s (d : Simd S) := Std.Array U32 d.width
def Simd.Input32Arru32sInst (_ : Simd S) : Unit := ()
def Simd.Input32Inst (_ : Simd S) : Unit := ()
def Simd.simd_gt (d : Simd S) {T : Type} (_ : Input32 T) [Greater T d.u32s d.width] (x : d.u32s) (t : T) : RustM d.mask32s :=
  ok (d.mask.make (Greater.apply d.vec (d.vec.read x) t))

def Simd.compress (d : Simd S) (x : d.u32s) (m : d.mask32s) : RustM d.u32s :=
  ok (d.vec.make (compact (d.vec.read x) (d.mask.read m)))

abbrev u32x4 (_ : Type) := Std.Array U32 4#usize
abbrev mask32x4 (_ : Type) := Std.Array Bool 4#usize

def U32.Insts.Fearless_simdInput32 : Input32 Std.U32 := ()
def ArrayU324.Insts.Fearless_simdInput32 : Input32 (Std.Array Std.U32 4#usize) := ()
def u32x4.Insts.Fearless_simdInput32 (S : Type) : Input32 (u32x4 S) := ()

def u32x4.simd_from (_ : Simd S) {T : Type} (_ : Input32 T) (_ : S) [Lanes T 4#usize] (x : T) : RustM (u32x4 S) := ok (Lanes.read x)
def u32x4.to_array (_ : Simd S) (x : u32x4 S) : RustM (u32x4 S) := ok x
def mask32x4.test (_ : Simd S) (m : mask32x4 S) (i : Usize) : RustM Bool := m.index_usize i
def u32x4.simd_gt (_ : Simd S) {T : Type} (_ : Input32 T) [Greater T (u32x4 S) 4#usize]
    (x : u32x4 S) (t : T) : RustM (mask32x4 S) :=
  ok (Greater.apply ⟨id, id, fun _ => rfl⟩ x t)
def u32x4.compress (_ : Simd S) (x : u32x4 S) (m : mask32x4 S) : RustM (u32x4 S) :=
  ok (compact x m)

abbrev Sse2 := Unit
def Sse2.assume_supported : RustM Sse2 := ok ()
def Sse2.Insts.Fearless_simdSimd : Simd Sse2 where
  token := ()
  u32s := u32x4 Sse2
  mask32s := mask32x4 Sse2
  width := 4#usize
  width_pos := by simp
  vec := ⟨id, id, fun _ => rfl⟩
  mask := ⟨id, id, fun _ => rfl⟩


-- Shared semantics for vectors and scalar broadcasts. Width is always in lanes.
def usize (x : Nat) : Usize := ⟨BitVec.ofNat _ x⟩

def identityView (α : Type) (n : Usize) : View (Std.Array α n) α n :=
  ⟨id, id, fun _ => rfl⟩

def fill {α : Type} (n : Usize) (x : α) : Std.Array α n :=
  Std.Array.make n (List.replicate n.val x) (by simp)

def checked {α : Type} (n : Usize) (xs : List α) : RustM (Std.Array α n) :=
  if h : xs.length = n.val then ok (Std.Array.make n xs h) else fail Error.panic

def makeLanes {A F : Type} (n : Usize)
    (f : CoreModels.core.ops.function.FnMut F Usize A) (env : F) :
    RustM (Std.Array A n) := do
  let (xs, _) ← (List.range n.val).foldlM (fun (acc, state) i => do
    let (a, state') ← f.call_mut state (usize i)
    ok (a :: acc, state')) (([] : List A), env)
  checked n xs.reverse

def maskBits (xs : List Bool) : U64 :=
  ⟨BitVec.ofNat _ (xs.foldr (fun b value => b.toNat + 2 * value) 0)⟩

def maskFromBits (n : Usize) (x : U64) : Std.Array Bool n :=
  Std.Array.make n ((List.range n.val).map x.val.testBit) (by simp)

def masked {α : Type} (bits : List Bool) (x y : List α) : List α :=
  List.zipWith (fun b p => if b then p.1 else p.2) bits (x.zip y)

def compressMerge {α : Type} (values : List α) (bits : List Bool) (merge : List α) : List α :=
  let result := ((values.zip bits).filter Prod.snd).map Prod.fst
  result ++ merge.drop result.length

def expandMerge {α : Type} (values : List α) (bits : List Bool) (merge : List α) : List α :=
  (bits.zip merge).mapIdx fun i p =>
    if p.1 then values[(bits.take i).count true]?.getD p.2 else p.2

-- The second operand can be a vector, its lane array, or a scalar.
class Operand (T V α : Type) (n : Usize) where
  read : View V α n → T → Std.Array α n

instance scalarOperand {V α : Type} : Operand α V α n := ⟨fun _ => fill n⟩
instance arrayOperand {V α : Type} : Operand (Std.Array α n) V α n := ⟨fun _ => id⟩
instance (priority := low) vectorOperand {V α : Type} : Operand V V α n :=
  ⟨fun v => v.read⟩

class Selectable (T : Type) (n : Usize) {S : Type} (d : Simd S) where
  select : Std.Array Bool n → T → T → RustM T

instance arraySelect {α : Type} (d : Simd S) : Selectable (Std.Array α n) n d where
  select m x y := checked n (masked m.val x.val y.val)

def choose {V α : Type} (v : View V α n) (m : Std.Array Bool n) (x y : V) : RustM V := do
  let z ← checked n (masked m.val (v.read x).val (v.read y).val)
  ok (v.make z)

instance nativeSelect (d : Simd S) : Selectable d.u32s d.width d where
  select := choose d.vec
instance nativeMaskSelect (d : Simd S) : Selectable d.mask32s d.width d where
  select := choose d.mask

def indexWrite {V α : Type} (v : View V α n) (x : V) (i : Usize) :
    RustM (α × (α → V)) := do
  let a := v.read x
  let e ← a.index_usize i
  ok (e, fun y => v.make (a.set i y))

def indexOps {V α : Type} (v : View V α n) :
    CoreModels.core.ops.index.IndexMut V Usize α :=
  ⟨⟨fun x => (v.read x).index_usize⟩, indexWrite v⟩


def reverseBytes (bytes value : Nat) : Nat :=
  (List.range bytes).foldl (fun acc i => 256 * acc + (value / 256^i % 256)) 0

def slide {α : Type} (block shift : Nat) (xs ys : List α) : List α :=
  (List.range (xs.length / block)).flatMap fun b =>
    ((xs.drop (b*block)).take block).drop shift ++ (ys.drop (b*block)).take shift

def pairs {V α : Type} (v : View V α n) (zip : Bool) (xs ys : List α) : RustM (V × V) := do
  let seq := if zip then (xs.zip ys).flatMap (fun p => [p.1,p.2]) else
    [0,1].flatMap fun j => ((xs ++ ys).zipIdx.filter (fun p => p.2 % 2 == j)).map Prod.fst
  let lo ← checked n (seq.take n.val)
  let hi ← checked n (seq.drop n.val)
  ok (v.make lo, v.make hi)

def fourLoad {α : Type} (n : Usize) (xs : List α) : RustM (Std.Array (Std.Array α n) 4#usize) := do
  let vs ← (List.range 4).mapM fun j =>
    checked n ((xs.zipIdx.filter (fun p => p.2 % 4 == j)).map Prod.fst)
  checked 4#usize vs

def fourStore {α : Type} {size : Usize} (vs : Std.Array (Std.Array α n) 4#usize)
    (_dest : Std.Array α size) : RustM (Std.Array α size) :=
  checked size ((List.range n.val).flatMap fun i =>
    vs.val.filterMap fun v => v.val[i]?)

def fourStoreSlice {α : Type} (vs : Std.Array (Std.Array α n) 4#usize)
    (dest : Slice α) : RustM (Slice α) := do
  let a ← checked (usize (4*n.val)) dest.val
  let b ← fourStore vs a
  ok b.to_slice

class IntoValue (T U : Type) {S : Type} (d : Simd S) where
  run : U → RustM T

instance (priority := low) intoSelf {T : Type} (d : Simd S) : IntoValue T T d :=
  ⟨ok⟩
instance intoArray {α : Type} (d : Simd S) : IntoValue (Std.Array α n) α d :=
  ⟨fun a => ok (fill n a)⟩
instance intoRegister (d : Simd S) : IntoValue d.u32s U32 d :=
  ⟨fun a => ok (d.vec.make (fill d.width a))⟩
instance intoRegisterArray (d : Simd S) : IntoValue d.u32s d.Arru32s d :=
  ⟨fun a => ok (d.vec.make a)⟩

def SimdInto.Blanket.simd_into (T : Type) {S U : Type} (d : Simd S)
    [IntoValue T U d] (u : U) (_ : S) : RustM T :=
  IntoValue.run (d := d) u

def canonicalMask {ty : IScalarTy} (n : Usize) (xs : List (IScalar ty)) :
    RustM (Std.Array Bool n) :=
  if xs.all (fun a => a.val == 0 || a.val == -1)
  then checked n (xs.map (fun a => a.val == -1))
  else fail Error.panic

class MaskArg (T : Type) (n : Usize) where
  read : T → RustM (Std.Array Bool n)

instance maskBool : MaskArg Bool n := ⟨fun b => ok (fill n b)⟩
instance maskSame : MaskArg (Std.Array Bool n) n := ⟨ok⟩
instance maskInts {ty : IScalarTy} : MaskArg (Std.Array (IScalar ty) n) n :=
  ⟨fun x => canonicalMask n x.val⟩

def writeMask {ty : IScalarTy} (m : Std.Array Bool n) (dest : Slice (IScalar ty)) :
    RustM (Slice (IScalar ty)) := do
  if dest.val.length != n.val then fail Error.panic else
  let a ← checked n (m.val.map (fun b => (⟨BitVec.ofInt _ (if b then -1 else 0)⟩ : IScalar ty)))
  ok a.to_slice

def mutableSlice {α V : Type} (v : View V α n) (x : V) :
    RustM (Slice α × (Slice α → V)) :=
  ok ((v.read x).to_slice, fun a =>
    if h : a.val.length = n.val then v.make (Std.Array.make n a.val h) else x)

class FloatFrom (T R : Type) where
  run : T → RustM R

instance floatFromU32 : FloatFrom (Std.Array U32 n) (Std.Array Std.F32 n) :=
  ⟨fun x => checked n (x.val.map (fun v => (UInt32.ofBitVec v.bv).toFloat32.toBits))⟩
instance floatFromI32 : FloatFrom (Std.Array I32 n) (Std.Array Std.F32 n) :=
  ⟨fun x => checked n (x.val.map (fun v => (Int32.ofBitVec v.bv).toFloat32.toBits))⟩
instance floatFromU64 : FloatFrom (Std.Array U64 n) (Std.Array Std.F64 n) :=
  ⟨fun x => checked n (x.val.map (fun v => (UInt64.ofBitVec v.bv).toFloat.toBits))⟩
instance floatFromI64 : FloatFrom (Std.Array I64 n) (Std.Array Std.F64 n) :=
  ⟨fun x => checked n (x.val.map (fun v => (Int64.ofBitVec v.bv).toFloat.toBits))⟩

class NativeFloatFrom {S : Type} (d : Simd S) (T : Type) where
  run : T → RustM (Std.Array Std.F32 d.width)

instance (d : Simd S) : NativeFloatFrom d d.u32s :=
  ⟨fun x => FloatFrom.run (d.vec.read x)⟩
instance (d : Simd S) : NativeFloatFrom d (Std.Array I32 d.width) :=
  ⟨fun x => FloatFrom.run x⟩

-- Generated from the token implementations of the sealed Simd trait.
inductive NativeBackend where
  | Neon
  | Fallback
  | WasmSimd128
  | Sse2
  | Sse4_2
  | Avx2
  | Avx512
  | KaniFallback256
  | KaniFallback512

def NativeBackend.width : NativeBackend → Usize
  | .Neon => 4#usize
  | .Fallback => 4#usize
  | .WasmSimd128 => 4#usize
  | .Sse2 => 4#usize
  | .Sse4_2 => 4#usize
  | .Avx2 => 8#usize
  | .Avx512 => 16#usize
  | .KaniFallback256 => 8#usize
  | .KaniFallback512 => 16#usize

theorem NativeBackend.width_cases (b : NativeBackend) :
    b.width.val = 4 ∨ b.width.val = 8 ∨ b.width.val = 16 := by
  cases b <;> simp [NativeBackend.width]

-- The original Simd dictionary still permits arbitrary widths for width-agnostic proofs.
def NativeBackend.withViews (b : NativeBackend) (s : S) {V M : Type}
    (vec : View V U32 b.width) (mask : View M Bool b.width) : Simd S where
  token := s
  u32s := V
  mask32s := M
  width := b.width
  width_pos := by have := b.width_cases; omega
  vec := vec
  mask := mask

def NativeBackend.dict (b : NativeBackend) (s : S) : Simd S :=
  b.withViews s (identityView U32 b.width) (identityView Bool b.width)

section NativeBounds
open ControlFlow Std.Do WP
set_option maxHeartbeats 1500000

set_option linter.deprecated.syntax false in
private theorem next_ok (i : U32) (h : i.val < 64) :
    CoreModels.core.IteratorRange.next CoreModels.core.U32.Insts.CoreIterRangeStep ⟨i, 64#u32⟩ =
      ok (some i, ⟨U32.ofNatCore (i.val+1) (by scalar_tac), 64#u32⟩) := by
  apply RustM.of_wp (fun z => z = _)
  mvcgen [CoreModels.core.U32.Insts.CoreIterRangeStep.next_spec]
  all_goals simp_all
  all_goals scalar_tac

set_option linter.deprecated.syntax false in
private theorem next_done :
    CoreModels.core.IteratorRange.next CoreModels.core.U32.Insts.CoreIterRangeStep ⟨64#u32, 64#u32⟩ =
      ok (none, ⟨64#u32, 64#u32⟩) := by
  apply RustM.of_wp (fun z => z = _)
  mvcgen [CoreModels.core.U32.Insts.CoreIterRangeStep.next_spec]

private theorem shift_ok (x : U64) (i : U32) (h : i.val < 64) :
    x >>> i = ok (⟨x.bv >>> i.val⟩ : U64) := by
  change UScalar.shiftRight x i.val = _
  rw [UScalar.shiftRight, ite_eq_left (show i.val < UScalarTy.U64.numBits from h)]
  rfl

set_option linter.deprecated.syntax false in
private theorem add_ok (x : U32) (h : x.val < 64) :
    x + 1#u32 = ok (U32.ofNatCore (x.val + 1) (by scalar_tac)) := by
  apply RustM.of_wp (fun z => z = _)
  mvcgen
  all_goals simp_all
  all_goals scalar_tac

private theorem count_step (k : Nat) (x : U64) (hx : x.val < 2 ^ k) (i acc : U32)
    (hi : i.val < 64) (ha : acc.val ≤ i.val) :
    ∃ j b, CoreModels.core.num.U64.count_ones_loop.body x ⟨i, 64#u32⟩ acc =
      ok (cont (⟨j, 64#u32⟩, b)) ∧ j.val = i.val + 1 ∧ b.val ≤ j.val ∧
        b.val + (k - j.val) ≤ acc.val + (k - i.val) := by
  simp [CoreModels.core.num.U64.count_ones_loop.body,
    CoreModels.core.ops.range.Range.Insts.CoreIterTraitsIteratorIterator.next, next_ok i hi,
    shift_ok x i hi, add_ok acc (by omega), lift]
  split
  · rename_i h
    have low : i.val < k := by
      by_contra! hge
      have zero : (⟨x.bv >>> i.val⟩ : U64) = 0#u64 := by
        apply UScalar.eq_of_val_eq
        change x.bv.toNat >>> i.val = 0
        rw [Nat.shiftRight_eq_div_pow]
        exact Nat.div_eq_of_lt (hx.trans_le (Nat.pow_le_pow_right (by decide) hge))
      rw [zero] at h
      contradiction
    simp; omega
  · simp; omega

private theorem count_loop (k : Nat) (x : U64) (hx : x.val < 2 ^ k) (i acc : U32)
    (hi : i.val ≤ 64) (ha : acc.val ≤ i.val) :
    ∃ r, CoreModels.core.num.U64.count_ones_loop ⟨i, 64#u32⟩ x acc = ok r ∧
      r.val ≤ acc.val + (k - i.val) := by
  unfold CoreModels.core.num.U64.count_ones_loop
  rw [loop.eq_1]
  by_cases h : i.val < 64
  · obtain ⟨j,b,body,hj,hb,le⟩ := count_step k x hx i acc h ha
    obtain ⟨r,finish,hr⟩ := count_loop k x hx j b (by omega) hb
    refine ⟨r, ?_, hr.trans le⟩
    unfold CoreModels.core.num.U64.count_ones_loop at finish
    simpa only [body, bind_ok] using finish
  · have eq : i = 64#u32 := by apply UScalar.eq_of_val_eq; simp; omega
    subst i
    simp [CoreModels.core.num.U64.count_ones_loop.body, CoreModels.core.ops.range.Range.Insts.CoreIterTraitsIteratorIterator.next, next_done]
termination_by 64 - i.val
decreasing_by omega

private theorem mask_small (xs : List Bool) :
    (maskBits xs).val < 2 ^ xs.length := by
  let code := fun ys : List Bool => ys.foldr (fun b value => b.toNat + 2 * value) 0
  have bound : code xs < 2 ^ xs.length := by
    induction xs with
    | nil => simp [code]
    | cons b bs ih =>
      change b.toNat + 2 * code bs < 2 ^ (bs.length + 1)
      rw [pow_succ]
      have := Bool.toNat_le b
      omega
  exact lt_of_le_of_lt (Nat.mod_le (code xs) _) bound

theorem Simd.mask_count (d : Simd S) (m : d.mask32s) :
    ∃ r, CoreModels.core.num.U64.count_ones (maskBits (d.mask.read m).val) = ok r ∧ r.val ≤ d.width.val := by
  simpa [CoreModels.core.num.U64.count_ones] using
    count_loop _ _ (mask_small (d.mask.read m).val) 0#u32 0#u32 (by simp) (by simp)

theorem NativeBackend.byte_width (b : NativeBackend) :
    (usize (b.width.val * 32 / 8)).val = 4 * b.width.val ∧ 4 * b.width.val ≤ 64 := by
  have := b.width_cases
  change (b.width.val * 32 / 8) % 2 ^ UScalarTy.Usize.numBits = _ ∧ _
  rw [Nat.mod_eq_of_lt (by scalar_tac : b.width.val * 32 / 8 < 2 ^ UScalarTy.Usize.numBits)]
  omega

theorem NativeBackend.scatter_bounds (b : NativeBackend) (s : S)
    {V M : Type} (vec : View V U32 b.width) (mask : View M Bool b.width) (m : M) (i : Usize)
    (hi : i.val < (usize (b.width.val * 32 / 8)).val) :
    ∃ n, CoreModels.core.num.U64.count_ones (maskBits (mask.read m).val) = ok n ∧
      n.val ≤ b.width.val ∧ (UScalar.cast .U8 i).val + 4 ≤ 255 ∧
      4 * (UScalar.cast .U8 n).val ≤ 255 := by
  obtain ⟨n,h,le⟩ := (b.withViews s vec mask).mask_count m
  change n.val ≤ b.width.val at le
  refine ⟨n,h,le,?_⟩
  have := b.byte_width
  simp only [UScalar.cast_val_eq, show UScalarTy.U8.numBits = 8 by rfl]
  omega

end NativeBounds

end fearless_simd
