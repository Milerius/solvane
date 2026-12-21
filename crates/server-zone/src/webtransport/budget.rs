//! Per-connection pre-decode limits. A lost burst of datagrams does not take
//! credit from the ordered stream or from another session behind the same NAT.
use crate::quota::{Bucket, Rate};
use tokio::time::Instant;

pub(super) struct Budget {
    frames: Bucket,
    bytes: Bucket,
    acks: Bucket,
}

impl Default for Budget {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            frames: Bucket::full(now),
            bytes: Bucket::full(now),
            acks: Bucket::full(now),
        }
    }
}

impl Budget {
    const FRAMES: Rate = Rate::per_second(40, 60);
    const BYTES: Rate = Rate::per_second(32 * 1024, 64 * 1024);
    const ACKS: Rate = Rate::per_second(12, 12);

    pub fn record(&mut self, len: usize) -> bool {
        let now = Instant::now();
        self.frames.take(now, Self::FRAMES, 1).is_ok()
            && self.bytes.take(now, Self::BYTES, len as u64).is_ok()
    }

    pub fn ack(&mut self) -> bool {
        self.acks.take(Instant::now(), Self::ACKS, 1).is_ok()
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
