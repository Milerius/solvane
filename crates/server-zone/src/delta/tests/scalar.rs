//! Wire arithmetic checks also run as an isolated mutation target.
use super::super::scalar::{newer, offset, yaw};

#[test]
fn the_entire_signed_yaw_domain_stays_within_half_a_quantization_step() {
    for a in i16::MIN..=i16::MAX {
        let error = (i32::from(yaw(a)) * 6283 - i32::from(a) * 256).rem_euclid(6283 * 256);
        assert!(error.min(6283 * 256 - error) <= 3141);
    }
}

#[test]
fn signed_offsets_reconstruct_or_rebase_at_both_world_extremes() {
    for base in [i32::MIN, -45_672, 0, 100_000, i32::MAX] {
        for delta in i16::MIN..=i16::MAX {
            if let Some(value) = base.checked_add(i32::from(delta)) {
                assert_eq!(offset(value, base), Some(delta));
            }
        }
        for d in [-32769, 32768, i32::MIN, i32::MAX] {
            if let Some(value) = base.checked_add(d) {
                assert_eq!(offset(value, base), None);
            }
        }
    }
    assert_eq!(offset(i32::MAX, i32::MIN), None);
    assert_eq!(offset(i32::MIN, i32::MAX), None);
}

#[test]
fn serial_ties_and_the_ambiguous_half_range_never_advance_the_base() {
    for base in [0_u32, 1, 0x7fff_ffff, 0x8000_0000, u32::MAX] {
        assert!(!newer(base, base));
        assert!(newer(base.wrapping_add(1), base));
        assert!(newer(base.wrapping_add(0x7fff_ffff), base));
        assert!(!newer(base.wrapping_add(0x8000_0000), base));
        assert!(!newer(base.wrapping_sub(1), base));
    }
}
