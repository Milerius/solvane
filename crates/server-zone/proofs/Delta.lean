import Std

/- Standalone specification for crates/server-zone/src/delta/scalar.rs.
   Kani checks the same predicates against the compiled Rust functions.
   All variables are mathematical integers. Division is Euclidean, every
   divisor is positive, and the widening in Rust is checked separately. -/
namespace Solvane.Delta

def offset (value base : Int) : Option Int :=
  if -32768 ≤ value - base ∧ value - base ≤ 32767 then
    some (value - base)
  else
    none

theorem reconstruct_or_rebase (value base : Int) :
    (∀ d, offset value base = some d → base + d = value ∧ -32768 ≤ d ∧ d ≤ 32767)
    ∧ (offset value base = none ↔ value - base < -32768 ∨ 32767 < value - base) := by
  unfold offset
  split <;> simp <;> omega

def newer (tick previous : Int) : Prop :=
  0 < (tick - previous) % 4294967296 ∧ (tick - previous) % 4294967296 ≤ 2147483647

theorem serial_asymmetry (tick previous : Int) :
    newer tick previous → ¬ newer previous tick := by
  unfold newer
  omega

theorem serial_ties (previous : Int) :
    ¬ newer previous previous ∧ ¬ newer (previous + 2147483648) previous := by
  unfold newer
  omega

def yaw (angle : Int) : Int :=
  ((angle % 6283 * 256 + 3141) / 6283) % 256

theorem yaw_byte (angle : Int) : 0 ≤ yaw angle ∧ yaw angle < 256 := by
  unfold yaw
  omega

theorem yaw_half_step (angle : Int) :
    let error := (yaw angle * 6283 - angle * 256) % (6283 * 256)
    min error (6283 * 256 - error) ≤ 3141 := by
  let rounded := (angle % 6283 * 256 + 3141) / 6283
  let turns := rounded / 256 + angle / 6283 + (yaw angle * 6283 - angle * 256) / 1608448
  have cases : turns < 0 ∨ turns = 0 ∨ 0 < turns := by omega
  dsimp [turns, rounded, yaw] at cases ⊢
  rcases cases with h | h | h <;> omega

/- Each changed slot takes a slot index, a field mask, three signed offsets
   and two bytes for yaw and gait, as emitted by delta.rs Pose.append.
   Bound the motion plus the two explicit allowances in ADR-0029. -/
theorem plaza_budget (remote dynamics : Nat) (p : remote ≤ 48) (m : dynamics ≤ 16) :
    let bytes := 20 + (1 + remote + dynamics) * (2 + 3 * 2 + 1 + 1)
    bytes ≤ 670 ∧ bytes * 10 + 4000 + 3500 < 15000 := by
  dsimp
  omega

end Solvane.Delta
