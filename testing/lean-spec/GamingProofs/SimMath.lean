/-!
# GamingProofs.SimMath

Unbounded mathematical specification and proofs mirroring `crates/sim-math/src/lib.rs`.
Proves damage absorption bounds, AP reserve capping, and exact currency conservation
across all natural numbers (complementing `cargo-kani` and `cargo-anneal`).
-/

namespace GamingProofs

structure DamageOutcome where
  hpAfter : Nat
  shieldAfter : Nat
  hpLost : Nat
  deriving Repr, DecidableEq

def applyDamage (hp shield rawDamage : Nat) : DamageOutcome :=
  let absorbed := min shield rawDamage
  let shieldAfter := shield - absorbed
  let remaining := rawDamage - absorbed
  let hpLost := min hp remaining
  let hpAfter := hp - hpLost
  { hpAfter, shieldAfter, hpLost }

theorem applyDamage_hp_nonincreasing (hp shield rawDamage : Nat) :
    (applyDamage hp shield rawDamage).hpAfter ≤ hp := by
  simp [applyDamage]

theorem applyDamage_shield_nonincreasing (hp shield rawDamage : Nat) :
    (applyDamage hp shield rawDamage).shieldAfter ≤ shield := by
  simp [applyDamage]

theorem applyDamage_hp_balance (hp shield rawDamage : Nat) :
    (applyDamage hp shield rawDamage).hpAfter + (applyDamage hp shield rawDamage).hpLost = hp := by
  simp [applyDamage]
  omega

def bankApReserve (reserve unspent maxReserve : Nat) : Nat :=
  min (reserve + unspent) maxReserve

theorem bankApReserve_bounded (reserve unspent maxReserve : Nat) :
    bankApReserve reserve unspent maxReserve ≤ maxReserve := by
  simp [bankApReserve]
  omega

def transferKamas (fromBal toBal amount : Nat) : Option (Nat × Nat) :=
  if amount ≤ fromBal then
    some (fromBal - amount, toBal + amount)
  else
    none

theorem transferKamas_exact_conservation
    (fromBal toBal amount newFrom newTo : Nat)
    (h : transferKamas fromBal toBal amount = some (newFrom, newTo)) :
    newFrom + newTo = fromBal + toBal := by
  unfold transferKamas at h
  split at h
  · cases h
    omega
  · contradiction

end GamingProofs
