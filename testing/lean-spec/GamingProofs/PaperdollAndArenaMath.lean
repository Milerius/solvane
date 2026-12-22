/-! Each scale rounds down separately, then saturates to an unsigned 32-bit hit. -/
namespace GamingProofs

def scaleHit (n factor divisor : Nat) : Nat :=
  min (2^32 - 1) (n * factor / divisor)

theorem scaleHit_mono {a b k l d : Nat} (h : a ≤ b) (g : k ≤ l) :
    scaleHit a k d ≤ scaleHit b l d := by
  have prod := Nat.mul_le_mul h g
  have quot : a * k / d ≤ b * l / d := Nat.div_le_div_right prod
  unfold scaleHit
  omega

theorem directional_order (n : Nat) :
    scaleHit n 1000 1000 ≤ scaleHit n 1100 1000 ∧
    scaleHit n 1100 1000 ≤ scaleHit n 1250 1000 :=
  ⟨scaleHit_mono (Nat.le_refl n) (by decide), scaleHit_mono (Nat.le_refl n) (by decide)⟩

def resistFactor (r : Int) : Nat := (100 - max (-50) (min 75 r)).toNat

theorem resistance_clamp (r : Int) :
    25 ≤ resistFactor r ∧ resistFactor r ≤ 150 := by
  unfold resistFactor
  omega

def strike (n m face : Nat) (r : Int) : Nat :=
  let power := scaleHit n (1000 + 10 * min m 150) 1000
  scaleHit (scaleHit power face 1000) (resistFactor r) 100

theorem strike_mono {a b m f g : Nat} (r : Int) (h : a ≤ b) (dir : f ≤ g) :
    strike a m f r ≤ strike b m g r :=
  scaleHit_mono (scaleHit_mono (scaleHit_mono h (Nat.le_refl _)) dir) (Nat.le_refl _)

theorem strike_bounded (n m f : Nat) (r : Int) : strike n m f r ≤ 2^32 - 1 :=
  Nat.min_le_left _ _

/-- Kani's single-step decomposition, with no restriction on the base. -/
theorem scale_successor (b k d : Nat) (hd : 0 < d) :
    (b + 1) * k / d = b * k / d + (b * k % d + k) / d := by
  have num : (b + 1) * k = d * (b * k / d) + (b * k % d + k) := by
    rw [Nat.add_mul, Nat.one_mul]
    have := Nat.mod_add_div (b * k) d
    omega
  rw [num, Nat.mul_add_div hd]

/-- Counts on the final candidate after replacement and two-hand displacement. -/
structure Loadout where
  relics : Nat
  epics : Nat
  heavy : Bool
  offhand : Bool

def equipCandidate (g : Loadout) : Option Loadout :=
  if g.relics > 1 ∨ g.epics > 1 then none
  else some { g with offhand := g.offhand && !g.heavy }

theorem rarity_caps {g final : Loadout} (ok : equipCandidate g = some final) :
    final.relics ≤ 1 ∧ final.epics ≤ 1 := by
  unfold equipCandidate at ok
  split at ok
  · contradiction
  · cases ok
    simp
    omega

theorem hands_exclusive {g final : Loadout} (ok : equipCandidate g = some final) :
    final.heavy = true → final.offhand = false := by
  unfold equipCandidate at ok
  split at ok
  · contradiction
  · cases ok
    simp
    grind

/-- Ground speed with a bonus in thousandths, before the u16 storage limit. -/
def rideSpeed (base bonus : Nat) : Nat := base * (1000 + bonus) / 1000

/-- A saddle never slows its rider, and a larger bonus never loses to a smaller. -/
theorem ride_speed_order (base : Nat) {low high : Nat} (h : low ≤ high) :
    base ≤ rideSpeed base low ∧ rideSpeed base low ≤ rideSpeed base high := by
  unfold rideSpeed
  constructor
  · rw [Nat.le_div_iff_mul_le (by decide)]
    exact Nat.mul_le_mul_left base (by omega)
  · exact Nat.div_le_div_right (Nat.mul_le_mul_left base (by omega))

/-- The three stalls at a run (4400 mm/s) and at a walk (2600 mm/s). -/
theorem stable_speeds :
    [400, 450, 550].map (rideSpeed 4400) = [6160, 6380, 6820] ∧
    [400, 450, 550].map (rideSpeed 2600) = [3640, 3770, 4030] := by decide

def itemBudget (level factor weight : Nat) :=
  (7 + (level - 1) / 3) * factor * weight / 10000

theorem active_budget (level factor weight : Nat)
    (levelOK : 1 ≤ level ∧ level ≤ 45) (grade : 100 ≤ factor ∧ factor ≤ 170)
    (slot : 60 ≤ weight ∧ weight ≤ 180) :
    0 < itemBudget level factor weight ∧ itemBudget level factor weight ≤ 64 := by
  have base : 7 ≤ 7 + (level - 1) / 3 ∧ 7 + (level - 1) / 3 ≤ 21 := by omega
  have lo := Nat.mul_le_mul (Nat.mul_le_mul base.1 grade.1) slot.1
  have hi := Nat.mul_le_mul (Nat.mul_le_mul base.2 grade.2) slot.2
  unfold itemBudget
  omega

structure Wallet where
  coins : Nat
  materials : Nat
  output : Nat

def craft (s : Wallet) (cost qty : Nat) (duplicate abort : Bool) : Wallet :=
  if !duplicate && !abort && cost ≤ s.coins && qty ≤ s.materials then
    ⟨s.coins - cost, s.materials - qty, s.output + 1⟩
  else s

theorem craft_balance (s : Wallet) (price qty : Nat) (retry abort : Bool) :
    let t := craft s price qty retry abort
    t.coins + price * t.output = s.coins + price * s.output ∧
    t.materials + qty * t.output = s.materials + qty * s.output := by
  simp only [craft]
  split
  · rename_i h
    simp at h
    simp only [Nat.mul_add, Nat.mul_one]
    omega
  · simp

theorem rollback_or_retry (s : Wallet) (price qty : Nat) (retry abort : Bool)
    (fail : retry = true ∨ abort = true ∨ s.coins < price ∨ s.materials < qty) :
    craft s price qty retry abort = s := by
  unfold craft
  split
  · rename_i h
    simp at h
    grind
  · rfl

end GamingProofs
