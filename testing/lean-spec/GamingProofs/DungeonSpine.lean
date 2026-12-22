/-! The two gallery flights, dais and seals in sim-math/src/spine.rs.
    World Z decreases on ascent. Height is sampled at metre cell centres. -/
namespace GamingProofs.Dungeon

def height (z : Int) : Int :=
  if -6 ≤ z then 0
  else if -11 ≤ z then 100 + 200 * (-7 - z)
  else if -26 ≤ z then 1000
  else if -31 ≤ z then 1140 + 280 * (-27 - z)
  else if -43 ≤ z then 2400
  else if z = -44 then 2600
  else if z = -45 then 2800
  else 3000

def seals (x z : Int) : Nat :=
  if -6 ≤ z then 0
  else if -26 ≤ z then 1
  else if x = 0 ∧ z = -48 then 3
  else 2

/-- A cardinal step can never skip a full flight. East and west keep Z fixed. -/
theorem one_stride (z : Int) :
    0 ≤ height z ∧ height z ≤ height (z - 1) ∧
    height (z - 1) ≤ height z + 280 ∧ height (z - 1) ≤ 3000 := by
  grind [height]

/-- At each end of a flight the tread is half a riser from its landing. -/
theorem landings :
    [height (-6), height (-7), height (-11), height (-12),
     height (-26), height (-27), height (-31), height (-32),
     height (-43), height (-44), height (-45), height (-46), height (-48)] =
    [0, 100, 900, 1000, 1000, 1140, 2260, 2400, 2400, 2600, 2800, 3000, 3000] := by
  decide

/-- A party cannot enter from another lane. The final seal covers only the sill.
    Geometry and membership are additional server checks. -/
theorem all_lanes (x z : Int) :
    (seals x z ≥ 1 ↔ z < -6) ∧
    (seals x z ≥ 2 ↔ z < -26) ∧
    (seals x z = 3 ↔ x = 0 ∧ z = -48) ∧ seals x z ≤ 3 := by
  grind [seals]

end GamingProofs.Dungeon
