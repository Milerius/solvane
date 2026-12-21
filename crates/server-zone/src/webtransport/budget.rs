//! Per-connection pre-decode limits. A lost burst of datagrams does not take
//! credit from the ordered stream or from another session behind the same NAT.
use tokio::time::Instant;

struct Credit {
    last: Instant,
    available: u64,
}

impl Default for Credit {
    fn default() -> Self {
        Self {
            last: Instant::now(),
            available: u64::MAX,
        }
    }
}

impl Credit {
    fn take(&mut self, now: Instant, count: u64, rate: u64, burst: u64) -> bool {
        const UNIT: u64 = 1_000_000_000;
        let elapsed =
            u64::try_from(now.saturating_duration_since(self.last).as_nanos()).unwrap_or(u64::MAX);
        self.last = now;
        self.available = self
            .available
            .saturating_add(elapsed.saturating_mul(rate))
            .min(burst * UNIT);
        let Some(left) = self.available.checked_sub(count.saturating_mul(UNIT)) else {
            return false;
        };
        self.available = left;
        true
    }
}

#[derive(Default)]
pub(super) struct Budget {
    frames: Credit,
    bytes: Credit,
    acks: Credit,
}

impl Budget {
    pub fn record(&mut self, len: usize) -> bool {
        let now = Instant::now();
        self.frames.take(now, 1, 40, 60)
            && self.bytes.take(
                now,
                u64::try_from(len).unwrap_or(u64::MAX),
                32 * 1024,
                64 * 1024,
            )
    }

    pub fn ack(&mut self) -> bool {
        self.acks.take(Instant::now(), 1, 12, 12)
    }
}

#[tokio::test(start_paused = true)]
async fn ack_and_record_bursts_have_independent_precise_limits() {
    use std::time::Duration;
    let mut budget = Budget::default();
    assert!((0..12).all(|_| budget.ack()));
    assert!(!budget.ack());
    assert!((0..16).all(|_| budget.record(4096)));
    assert!(!budget.record(1));
    tokio::time::advance(Duration::from_millis(84)).await;
    assert!(budget.ack());
    assert!(!budget.ack());
    assert!(budget.record(2752));
    assert!(!budget.record(1));
    let mut budget = Budget::default();
    assert!((0..60).all(|_| budget.record(1)));
    assert!(!budget.record(1));
    tokio::time::advance(Duration::from_millis(25)).await;
    assert!(budget.record(1));
    assert!(!budget.record(1));
}
