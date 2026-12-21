//! One integer token bucket for every lane, account and address. Credit counts
//! nanoseconds of refill, so there is no timer, no float and no rounding drift.
use tokio::time::Instant;

const SECOND: u64 = 1_000_000_000;

/// `tokens` accrue per `period`. At most `burst` can be spent at once.
#[derive(Clone, Copy)]
pub(super) struct Rate {
    tokens: u64,
    period: u64,
    burst: u64,
}

impl Rate {
    pub const fn every(ms: u64, burst: u64) -> Self {
        Self {
            tokens: 1,
            period: ms * 1_000_000,
            burst,
        }
    }

    pub const fn per_second(tokens: u64, burst: u64) -> Self {
        Self {
            tokens,
            period: SECOND,
            burst,
        }
    }

    /// The same policy shared by `n` principals behind one address.
    pub const fn times(self, n: u64) -> Self {
        Self {
            tokens: self.tokens * n,
            burst: self.burst * n,
            ..self
        }
    }
}

pub(super) struct Bucket {
    credit: u64,
    updated: Instant,
}

impl Bucket {
    pub fn full(now: Instant) -> Self {
        Self {
            credit: u64::MAX,
            updated: now,
        }
    }

    fn balance(&self, now: Instant, rate: Rate) -> u64 {
        let idle = now.saturating_duration_since(self.updated).as_nanos();
        self.credit
            .saturating_add(
                u64::try_from(idle)
                    .unwrap_or(u64::MAX)
                    .saturating_mul(rate.tokens),
            )
            .min(rate.period * rate.burst)
    }

    /// Spend `count` tokens, or report the whole seconds until that can succeed.
    pub fn take(&mut self, now: Instant, rate: Rate, count: u64) -> Result<(), u64> {
        let price = rate.period.saturating_mul(count);
        self.credit = self.balance(now, rate);
        self.updated = self.updated.max(now);
        match self.credit.checked_sub(price) {
            Some(left) => {
                self.credit = left;
                Ok(())
            }
            None => Err((price - self.credit).div_ceil(SECOND * rate.tokens)),
        }
    }

    /// Only a refilled bucket may be forgotten. Dropping one any earlier would
    /// hand a patient client a fresh burst.
    pub fn refilled(&self, now: Instant, rate: Rate) -> bool {
        self.balance(now, rate) == rate.period * rate.burst
    }
}

/// Pre-decode ceiling for one lane. A display refreshes at most 360 times a
/// second and a client sends at most one steer per refresh, so no player can
/// reach it. Slower per-intent quotas answer politely. This one disconnects.
pub(super) struct Flood {
    frames: Bucket,
    bytes: Bucket,
}

impl Default for Flood {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            frames: Bucket::full(now),
            bytes: Bucket::full(now),
        }
    }
}

impl Flood {
    const FRAMES: Rate = Rate::per_second(480, 960);
    const BYTES: Rate = Rate::per_second(64 * 1024, 256 * 1024);

    pub fn admit(&mut self, len: usize) -> bool {
        let now = Instant::now();
        self.frames.take(now, Self::FRAMES, 1).is_ok()
            && self.bytes.take(now, Self::BYTES, len as u64).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn credit_refills_exactly_and_reports_whole_seconds() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let rate = Rate::every(1500, 2);
        let mut bucket = Bucket::full(start);
        assert_eq!(bucket.take(start, rate, 2), Ok(()));
        assert_eq!(bucket.take(start, rate, 1), Err(2));
        assert_eq!(bucket.take(at(501), rate, 1), Err(1));
        assert_eq!(bucket.take(at(1499), rate, 1), Err(1));
        assert_eq!(bucket.take(at(1500), rate, 1), Ok(()));
        assert_eq!(bucket.take(at(1500), rate, 1), Err(2));
        // A clock that stands still or runs backwards never mints credit.
        assert_eq!(bucket.take(start, rate, 1), Err(2));
        assert_eq!(bucket.take(at(1500), rate, 1), Err(2));
    }

    #[test]
    fn a_shared_address_scales_both_refill_and_burst() {
        let now = Instant::now();
        let rate = Rate::every(1000, 3).times(2);
        let mut bucket = Bucket::full(now);
        assert!((0..6).all(|_| bucket.take(now, rate, 1).is_ok()));
        assert!(bucket.take(now, rate, 1).is_err());
        let later = now + Duration::from_millis(500);
        assert!(bucket.take(later, rate, 1).is_ok());
        assert!(bucket.take(later, rate, 1).is_err());
    }

    #[test]
    fn a_bucket_is_forgotten_only_after_its_whole_burst_has_returned() {
        let start = Instant::now();
        let rate = Rate::every(20_000, 32);
        let mut bucket = Bucket::full(start);
        assert!(bucket.refilled(start, rate));
        assert_eq!(bucket.take(start, rate, 32), Ok(()));
        assert!(!bucket.refilled(start + Duration::from_secs(639), rate));
        assert!(bucket.refilled(start + Duration::from_secs(640), rate));
    }

    #[tokio::test(start_paused = true)]
    async fn a_360_hz_display_never_floods_but_a_tight_loop_and_bulk_bytes_do() {
        let mut lane = Flood::default();
        for _ in 0..360 * 20 {
            assert!(lane.admit(24));
            tokio::time::advance(Duration::from_micros(2777)).await;
        }
        let mut lane = Flood::default();
        assert_eq!((0..2000).take_while(|_| lane.admit(9)).count(), 960);
        let mut lane = Flood::default();
        assert_eq!((0..2000).take_while(|_| lane.admit(4096)).count(), 64);
    }
}
