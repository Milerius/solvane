/-! Unbounded continent coordinates, waystone masks and skiff arithmetic for ADR-0004. -/

namespace GamingProofs

def spatialBucket (coord width : Int) : Int :=
  if 0 < width then coord / width else 0

/-- The floor-division contract used at a symbolic bucket boundary in Kani. -/
theorem bucket_boundary (coord width k : Int) (h : 0 < width) :
    k ≤ coord / width ↔ k * width ≤ coord :=
  Int.le_ediv_iff_mul_le h

theorem spatialBucket_mono (x y width : Int) (h : x ≤ y) :
    spatialBucket x width ≤ spatialBucket y width := by
  unfold spatialBucket
  split
  · exact Int.ediv_le_ediv (by assumption) h
  · exact Int.le_refl _

def bucketsWithinRange (x z u v : Int) (radius : Nat) : Prop :=
  (x - u).natAbs ≤ radius ∧ (z - v).natAbs ≤ radius

theorem bucketsWithinRange_refl (x z : Int) (radius : Nat) :
    bucketsWithinRange x z x z radius := by
  simp [bucketsWithinRange]

theorem bucketsWithinRange_symm (x z u v : Int) (radius : Nat) :
    bucketsWithinRange x z u v radius ↔ bucketsWithinRange u v x z radius := by
  unfold bucketsWithinRange
  rw [← Int.neg_sub u x, ← Int.neg_sub v z, Int.natAbs_neg, Int.natAbs_neg]

theorem bucketsWithinRange_mono (x z u v : Int) (r s : Nat)
    (near : bucketsWithinRange x z u v r) (h : r ≤ s) :
    bucketsWithinRange x z u v s :=
  ⟨Nat.le_trans near.1 h, Nat.le_trans near.2 h⟩

def attune (mask region : Nat) : Nat := mask ||| (1 <<< region)

theorem attune_preserves (mask region previous : Nat) (h : mask.testBit previous = true) :
    (attune mask region).testBit previous = true := by
  simp [attune, h]

theorem attune_sets_bit (mask region : Nat) :
    (attune mask region).testBit region = true := by
  simp [attune]

theorem skiff_phase_lt_period (tick period : Nat) (h : 0 < period) :
    tick % period < period :=
  Nat.mod_lt tick h

/-- Rust divides the signed displacement towards zero, including on the return leg. -/
def lerpPermille (a b : Int) (t : Nat) : Int :=
  a + ((b - a) * (min t 1000 : Nat)).tdiv 1000

/-- The widened displacement is already in bounds before Rust narrows to i32. -/
theorem lerpPermille_bounds (a b : Int) (t : Nat) :
    min a b ≤ lerpPermille a b t ∧ lerpPermille a b t ≤ max a b := by
  let u : Int := (min t 1000 : Nat)
  have hu : 0 ≤ u := by omega
  have hv : u ≤ 1000 := by omega
  have pos : (0 : Int) < 1000 := by decide
  have full : ((b - a) * 1000).tdiv 1000 = b - a := Int.mul_tdiv_cancel _ (by decide)
  change min a b ≤ a + ((b - a) * u).tdiv 1000 ∧ a + ((b - a) * u).tdiv 1000 ≤ max a b
  by_cases h : 0 ≤ b - a
  · have lo := Int.tdiv_le_tdiv pos (Int.mul_le_mul_of_nonneg_left hu h)
    have hi := Int.tdiv_le_tdiv pos (Int.mul_le_mul_of_nonneg_left hv h)
    simp only [Int.mul_zero, Int.zero_tdiv] at lo
    omega
  · have hn : b - a ≤ 0 := by omega
    have lo := Int.tdiv_le_tdiv pos (Int.mul_le_mul_of_nonpos_left hn hv)
    have hi := Int.tdiv_le_tdiv pos (Int.mul_le_mul_of_nonpos_left hn hu)
    simp only [Int.mul_zero, Int.zero_tdiv] at hi
    omega

theorem lerpPermille_zero (a b : Int) : lerpPermille a b 0 = a := by
  simp [lerpPermille]

theorem lerpPermille_clamped (a b : Int) (t : Nat) (h : 1000 ≤ t) :
    lerpPermille a b t = b := by
  simp [lerpPermille, Nat.min_eq_right h]
  omega

theorem lerpPermille_full (a b : Int) : lerpPermille a b 1000 = b :=
  lerpPermille_clamped a b 1000 (Nat.le_refl _)

end GamingProofs
