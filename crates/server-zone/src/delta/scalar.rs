//! Quantization and serial arithmetic shared by the wire codec and Kani.
pub(crate) fn yaw(angle: i16) -> u8 {
    let n = i32::from(angle).rem_euclid(6283);
    ((n * 256 + 3141) / 6283).to_le_bytes()[0]
}

pub(crate) fn newer(tick: u32, previous: u32) -> bool {
    (1..=0x7fff_ffff).contains(&tick.wrapping_sub(previous))
}

pub(crate) fn offset(value: i32, base: i32) -> Option<i16> {
    i16::try_from(i64::from(value) - i64::from(base)).ok()
}

#[cfg(kani)]
mod proofs {
    //! Arithmetic properties for the exact encoder helpers.
    use super::{newer, offset, yaw};

    #[kani::proof]
    fn positions_reconstruct_or_rebase() {
        let a: i32 = kani::any();
        let b: i32 = kani::any();
        let diff = i64::from(a) - i64::from(b);
        if let Some(delta) = offset(a, b) {
            assert_eq!(b.checked_add(i32::from(delta)), Some(a));
        } else {
            assert!(!(-32768..=32767).contains(&diff));
        }
    }

    #[kani::proof]
    fn serial_and_angle_bounds() {
        let a: i16 = kani::any();
        let t: u32 = kani::any();
        let earlier: u32 = kani::any();
        assert!(!newer(t, earlier) || !newer(earlier, t));
        let error = (i32::from(yaw(a)) * 6283 - i32::from(a) * 256).rem_euclid(6283 * 256);
        assert!(error.min(6283 * 256 - error) <= 3141);
    }
}
