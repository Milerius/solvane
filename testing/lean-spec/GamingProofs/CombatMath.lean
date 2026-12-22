/-! Combat and crafting arithmetic for ADR-0012, over unbounded integers and naturals. -/

namespace GamingProofs

/-- South, east, north, west in the same order as `facing_multiplier_permille`. -/
def facingMultiplierPermille (ax ay tx ty : Int) (facing : Fin 4) : Nat :=
  let dx := ax - tx
  let dy := ay - ty
  let dot := match facing.val with
    | 0 => dy
    | 1 => dx
    | 2 => -dy
    | _ => -dx
  if dot < 0 then 1250
  else if dot = 0 ∧ (dx ≠ 0 ∨ dy ≠ 0) then 1100
  else 1000

theorem facing_multiplier_in_set (ax ay tx ty : Int) (facing : Fin 4) :
    let m := facingMultiplierPermille ax ay tx ty facing
    m = 1000 ∨ m = 1100 ∨ m = 1250 := by
  grind [facingMultiplierPermille]

/-- The unbounded quotient before saturation in `scale_damage_permille`. -/
theorem scale_damage_ge_base (base mult : Nat) (h : 1000 ≤ mult) :
    base ≤ base * mult / 1000 :=
  (Nat.le_div_iff_mul_le (by decide : 0 < 1000)).mpr (Nat.mul_le_mul_left base h)

/-- The Rust bonus calculation uses the same quotient before the u32 cap. -/
theorem scale_damage_saturated_ge_base (base mult : Nat)
    (hb : base ≤ 2^32 - 1) (hm : 1000 ≤ mult) :
    base ≤ min (2^32 - 1) (base + base * (mult - 1000) / 1000) := by
  have product : base * mult = 1000 * base + base * (mult - 1000) := by
    rw [Nat.mul_comm 1000 base, ← Nat.mul_add, Nat.add_sub_of_le hm]
  have quotient : base * mult / 1000 = base + base * (mult - 1000) / 1000 := by
    rw [product, Nat.mul_add_div (by decide : 0 < 1000)]
  rw [← quotient]
  exact Nat.le_min.mpr ⟨hb, scale_damage_ge_base base mult hm⟩

/-- The exact quotient, including the case where the bonus alone saturates. -/
theorem scale_hit_exact (base mult : Nat) (hb : base ≤ 2^32 - 1) :
    (if mult < 1000 then base * mult / 1000
     else min (2^32 - 1) (base + min (2^32 - 1) (base * (mult - 1000) / 1000))) =
      min (2^32 - 1) (base * mult / 1000) := by
  split
  next h =>
    have bound := Nat.mul_le_mul_left base (Nat.le_of_lt h)
    omega
  next h =>
    have product : base * mult = 1000 * base + base * (mult - 1000) := by
      rw [Nat.mul_comm 1000 base, ← Nat.mul_add, Nat.add_sub_of_le (Nat.le_of_not_gt h)]
    rw [product, Nat.mul_add_div (by decide : 0 < 1000)]
    omega

/-- Filling remaining capacity equals saturating the combined balance, even
    when the previous bank exceeds its new cap. -/
theorem bank_room_exact (bank unspent cap : Nat) :
    cap - ((cap - bank) - unspent) = min (bank + unspent) cap := by
  omega

def lockDodgeLoss (dodge lock : Nat) : Nat × Nat :=
  if lock ≤ dodge then (0, 0)
  else
    let diff := lock - dodge
    (min (diff / 35) 4, min (diff / 25 + 1) 3)

theorem lock_dodge_bounded (dodge lock : Nat) :
    let loss := lockDodgeLoss dodge lock
    loss.1 ≤ 4 ∧ loss.2 ≤ 3 ∧ (lock ≤ dodge → loss = (0, 0)) := by
  by_cases h : lock ≤ dodge
  · simp [lockDodgeLoss, h]
  · simp [lockDodgeLoss, h]
    exact ⟨Nat.min_le_right _ _, Nat.min_le_right _ _⟩

theorem craft_spend_conserves_total (balance cost : Nat) (h : cost ≤ balance) :
    let remaining := balance - cost
    remaining + cost = balance :=
  Nat.sub_add_cancel h

end GamingProofs
