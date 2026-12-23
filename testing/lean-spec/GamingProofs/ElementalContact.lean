import Std.Tactic.BVDecide

/-! The two words written by Burst in client-web. The shaders and the mixer
    recover each field after packing, independent of neighbouring bits. -/

namespace GamingProofs

/-- Contact and projectile tags submitted by FrameView::contacts.
    Bits 0 to 11 come from Burst::signature, reduced motion occupies bit 12. -/
theorem spell_tag_roundtrip (kind tint heavy guard reaction calm : BitVec 16)
    (k : kind ≤ 14) (t : tint ≤ 4) (h : heavy ≤ 1) (g : guard ≤ 1)
    (r : reaction ≤ 7) (m : calm ≤ 1) :
    let a := tint <<< 4
    let b := heavy <<< 7
    let c := guard <<< 8
    let d := reaction <<< 9
    let tag := kind ||| a ||| b ||| c ||| d ||| (calm <<< 12)
    tag < 8192 ∧ tag &&& 15 = kind ∧ (tag >>> 4) &&& 7 = tint ∧
    (tag >>> 7) &&& 1 = heavy ∧ (tag >>> 8) &&& 1 = guard ∧
    (tag >>> 9) &&& 7 = reaction ∧ tag >>> 12 = calm ∧
    (kind ^^^ a) = (kind ||| a) ∧ (a ^^^ b) = (a ||| b) ∧
    (b ^^^ c) = (b ||| c) ∧ (c ^^^ d) = (c ||| d) := by
  bv_decide

/-- Burst::chord after its silent departure return. An absorbed hit can add
    Shield, even when the kind already names Shield. XOR binds more tightly
    than OR in Rust, so the three single-operator mutants combine neighbours. -/
theorem spell_chord_roundtrip (kind tint heavy guard : BitVec 32)
    (k : kind ≤ 13) (t : tint ≤ 4) (h : heavy ≤ 1) (g : guard ≤ 1) :
    let a := (1 : BitVec 32) <<< kind
    let b := (1 : BitVec 32) <<< (14 + tint)
    let c := heavy <<< 19
    let d := guard <<< 3
    let chord := a ||| b ||| c ||| d
    chord &&& 16383 = (a ||| d) ∧ (chord >>> 14) &&& 31 = ((1 : BitVec 32) <<< tint) ∧
    chord >>> 19 = heavy ∧ (a ^^^ b) = (a ||| b) ∧
    (b ^^^ c) = (b ||| c) ∧ (c ^^^ d) = (c ||| d) := by
  bv_decide

end GamingProofs
