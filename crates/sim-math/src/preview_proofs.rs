//! Bounded proofs that the shared preview equals the staged combat rules,
//! compiled only by Kani. Each reference is written out step by step here, so
//! a change to either side breaks the equality. Two divisions in a row are hard
//! for a SAT solver, so the symbolic power stops at 255. The unit test beside
//! the preview enumerates every power up to 4095 with every factor.
use super::*;

/// The longest lane on a 13-tile board.
const LANE: u8 = 12;

// Guard first, then health, for one raw blow. No sum can overflow.
fn absorb(hp: u32, shield: u32, raw: u32) -> Strike {
    let absorbed = raw.min(shield);
    let wound = (raw - absorbed).min(hp);
    Strike {
        amount: absorbed + wound,
        hp_after: hp - wound,
        shield_after: shield - absorbed,
        lethal: hp == wound,
    }
}

// Scale, resist and absorb as three separate stages.
fn staged<const FACING: u16>() {
    let (hp, shield, power, resist): (u16, u16, u8, i16) = kani::any();
    let (hp, shield, power) = (u32::from(hp), u32::from(shield), u32::from(power));
    let faced = power * u32::from(FACING) / 1000;
    let kept = (100 - i32::from(resist.clamp(-50, 75))).unsigned_abs();
    assert_eq!(
        preview_strike(hp, shield, power, FACING, resist),
        absorb(hp, shield, faced * kept / 100)
    );
}

#[kani::proof]
fn preview_strike_from_the_front_equals_the_staged_rule() {
    staged::<1000>();
}

#[kani::proof]
fn preview_strike_from_the_side_equals_the_staged_rule() {
    staged::<1100>();
}

#[kani::proof]
fn preview_strike_from_the_back_equals_the_staged_rule() {
    staged::<1250>();
}

// Any health, guard and blow that a 32-bit counter can hold.
#[kani::proof]
fn preview_strike_absorbs_any_neutral_blow_exactly_once() {
    let (hp, shield, raw): (u32, u32, u32) = kani::any();
    kani::assume(shield.checked_add(hp).is_some());
    assert_eq!(
        preview_strike(hp, shield, raw, 1000, 0),
        absorb(hp, shield, raw)
    );
}

// Reference: the tile-by-tile walk that the room used before the closed form.
#[kani::proof]
#[kani::unwind(14)]
fn preview_push_equals_the_tile_by_tile_walk() {
    let (steps, closed, pits): (u8, u16, u16) = (kani::any(), kani::any(), kani::any());
    kani::assume(steps <= LANE);
    let shove = preview_push(steps, closed, pits);

    let (mut tiles, mut damage) = (0, 0);
    while tiles < steps {
        if closed & (1 << tiles) != 0 {
            damage = if pits & (1 << tiles) == 0 {
                COLLISION
            } else {
                PIT_COLLISION
            };
            break;
        }
        tiles += 1;
    }
    assert_eq!(shove, Shove { tiles, damage });
}

#[kani::proof]
fn preview_aid_fills_up_to_the_cap_and_never_past_it() {
    let (amount, current, cap): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    let gained = preview_aid(amount, current, cap);
    assert!(gained <= amount);
    if current <= cap {
        assert!(current + gained <= cap);
        assert!(gained == amount || current + gained == cap);
    } else {
        assert_eq!(gained, 0);
    }
}

// Negative control: a preview that forgets the guard does lie.
#[kani::proof]
#[kani::should_panic]
fn a_preview_without_guard_would_lie() {
    let (hp, shield, power): (u8, u8, u8) = (kani::any(), kani::any(), kani::any());
    let hit = preview_strike(hp.into(), shield.into(), power.into(), 1000, 0);
    assert_eq!(hit.hp_after, u32::from(hp).saturating_sub(power.into()));
}
