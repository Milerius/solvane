import GamingProofs.ContinentMath

/-! Arithmetic equivalence of the surviving sim-math mutations. -/
namespace GamingProofs

/-- An inclusive test at a saturating cap returns that same cap on equality.
    Covers bank_ap_reserve, both lock_dodge_loss components, capped_damage and
    ride_speed. -/
theorem cap_equality_mutant (n limit : Nat) :
    (if n > limit then limit else n) = (if n ≥ limit then limit else n) := by
  split <;> split <;> omega

/-- The extra discount branch at exactly 1000 permille returns the original hit.
    Its product is widened to u64 before division. -/
theorem neutral_multiplier_mutant (base : Nat) (fits : base ≤ 2^32 - 1) :
    base * 1000 < 2^64 ∧
    base * 1000 / 1000 =
      min (2^32 - 1) (base + min (2^32 - 1) (base * (1000 - 1000) / 1000)) := by
  omega

/-- All four variants of the two final clamp comparisons give the same result.
    The existing signed truncation theorem establishes the needed premise. -/
theorem interpolation_mutants (a b : Int) (t : Nat) :
    let p := lerpPermille a b t
    let lo := min a b
    let hi := max a b
    (if p < lo then lo else if p > hi then hi else p) = p ∧
    (if p ≤ lo then lo else if p > hi then hi else p) = p ∧
    (if p = lo then lo else if p > hi then hi else p) = p ∧
    (if p < lo then lo else if p ≥ hi then hi else p) = p ∧
    (if p < lo then lo else if p = hi then hi else p) = p := by
  have bounds := lerpPermille_bounds a b t
  dsimp only
  grind

end GamingProofs
