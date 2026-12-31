module
public import Aeneas.Std.Scalar.Core
public section

namespace Aeneas.Std

inductive Mutability where
| Mut | Const

/-- Shared pointers designate a location, even at the end of an empty
    slice. No value of the pointee type need exist there. The immutable
    byte snapshot is interpreted by the read operation. Provenance and
    the base address are independent of the byte offset into that snapshot. -/
structure ReadAddress where
  provenance : Nat
  base : Nat
  bytes : List U8
  offset : Nat
  metadata : Option Nat

structure RawPtr (T : Type u) (M : Mutability) where
  v : match M with
    | .Mut => T
    | .Const => ULift.{u} ReadAddress

abbrev MutRawPtr (T : Type _) := RawPtr T .Mut
abbrev ConstRawPtr (T : Type _) := RawPtr T .Const

@[expose] def ConstRawPtr.address {T : Type u} (p : ConstRawPtr T) : ReadAddress :=
  p.v.down

/-- A thin shared pointer cast is not a load. Alignment, validity, lifetime,
    bounds and decoding are obligations of subsequent operations. -/
@[expose] def RawPtr.cast_shared {T : Type u} (U : Type v) (p : ConstRawPtr T) :
    Result (ConstRawPtr U) :=
  .ok ⟨⟨p.address⟩⟩

@[simp] theorem RawPtr.cast_shared_eq {T : Type u} (U : Type v) (p : ConstRawPtr T) :
    RawPtr.cast_shared U p = .ok ⟨⟨p.address⟩⟩ := rfl

theorem RawPtr.cast_shared_round_trip {T : Type u} (U : Type u) (p : ConstRawPtr T) :
    (do let q ← RawPtr.cast_shared U p
        RawPtr.cast_shared T q) = .ok p := by
  simp [ConstRawPtr.address]

inductive ScalarKind where
| Signed (ty : IScalarTy)
| Unsigned (ty : UScalarTy)

class IsScalar (T : Type) where
  isScalar : (∃ ty, T = UScalar ty) ∨ (∃ ty, T = IScalar ty)

instance {ty} : IsScalar (UScalar ty) where
  isScalar := by simp

instance {ty} : IsScalar (IScalar ty) where
  isScalar := by simp

-- TODO: we can properly define this once we have separation logic
def RawPtr.cast_scalar {T} {M} (T' : Type) (M' : Mutability) [IsScalar T] [IsScalar T'] (_ : RawPtr T M) :
  Result (RawPtr T' M') :=
  .fail .undef

end Aeneas.Std
