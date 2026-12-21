//! A reliable FIFO and one replaceable pose. The actor never waits for a reader.

use proto::WorldServerEnvelope as Reply;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    sync::{mpsc, watch},
    time::Instant,
};

pub(super) const STALL: Duration = Duration::from_secs(2);
type Pressure = Arc<Mutex<Option<Instant>>>;

#[derive(Clone)]
pub(super) struct Outbox {
    reliable: mpsc::Sender<Reply>,
    pub steering: Option<crate::webtransport::Steering>,
    pub cues: Option<mpsc::Sender<crate::luau_host::Proposal>>,
    latest: watch::Sender<Option<Reply>>,
    close: watch::Sender<bool>,
    full_since: Pressure,
}

pub(super) struct Inbox {
    reliable: mpsc::Receiver<Reply>,
    latest: watch::Receiver<Option<Reply>>,
    pub close: watch::Receiver<bool>,
    full_since: Pressure,
}

pub(super) fn channel(limit: usize) -> (Outbox, Inbox) {
    let (tx, rx) = mpsc::channel(limit);
    let (pose, latest) = watch::channel(None);
    let (stop, close) = watch::channel(false);
    let full_since = Pressure::default();
    (
        Outbox {
            reliable: tx,
            steering: None,
            cues: None,
            latest: pose,
            close: stop,
            full_since: full_since.clone(),
        },
        Inbox {
            reliable: rx,
            latest,
            close,
            full_since,
        },
    )
}

impl Outbox {
    pub fn close(&self) {
        self.close.send_replace(true);
    }

    pub fn reply_credit(&self) -> bool {
        !self.reliable.is_closed() && self.reliable.capacity() != 0
    }

    pub fn stalled(&self) -> bool {
        self.reliable.is_closed()
            || *self.close.borrow()
            || self
                .full_since
                .lock()
                .is_ok_and(|since| since.is_some_and(|at| at.elapsed() > STALL))
    }

    pub fn try_send(&self, frame: Reply) -> Result<(), ()> {
        self.replace(frame).map(drop)
    }

    // The displaced pose has no readers after send_replace returns. The actor
    // can refill its owned vectors while the current pose stays available.
    pub fn replace(&self, frame: Reply) -> Result<Option<Reply>, ()> {
        if self.stalled() {
            return Err(());
        }
        if matches!(frame, Reply::Snapshot { .. }) {
            return Ok(self.latest.send_replace(Some(frame)));
        }
        let mut since = self.full_since.lock().map_err(|_| ())?;
        if self.reliable.try_send(frame).is_err() {
            // A reliable result can never be silently discarded. Reconnect to
            // recover authoritative state if even the reserved FIFO overflowed.
            self.close();
            return Err(());
        }
        if self.reliable.capacity() == 0 {
            since.get_or_insert_with(Instant::now);
        }
        Ok(None)
    }
}

impl Inbox {
    fn progressed(&self) -> Result<(), ()> {
        // A producer can have refilled the last slot after recv returned.
        // Start a new stall interval in that case, without hiding the pressure.
        let mut since = self.full_since.lock().map_err(|_| ())?;
        *since = (self.reliable.capacity() == 0).then(Instant::now);
        Ok(())
    }

    pub fn poses(&self) -> watch::Receiver<Option<Reply>> {
        self.latest.clone()
    }

    pub async fn reliable(&mut self) -> Option<Reply> {
        let frame = self.reliable.recv().await?;
        self.progressed().ok()?;
        Some(frame)
    }

    #[cfg(test)]
    pub async fn recv(&mut self) -> Option<Reply> {
        self.recv_with(Clone::clone).await
    }

    // Consume a borrowed pose synchronously. Release the watch read guard
    // before waiting for socket capacity, leaving replacement independent of IO.
    pub async fn recv_with<T>(&mut self, map: impl FnOnce(&Reply) -> T) -> Option<T> {
        tokio::select! {
            biased;
            frame = self.reliable.recv() => {
                self.progressed().ok()?;
                frame.as_ref().map(map)
            },
            result = self.latest.changed() => {
                result.ok()?;
                self.latest.borrow_and_update().as_ref().map(map)
            }
        }
    }

    #[cfg(test)]
    pub fn try_recv(&mut self) -> Result<Reply, mpsc::error::TryRecvError> {
        match self.reliable.try_recv() {
            Ok(frame) => {
                self.progressed().unwrap();
                Ok(frame)
            }
            Err(err) if matches!(self.latest.has_changed(), Ok(true)) => {
                self.latest.borrow_and_update().clone().ok_or(err)
            }
            Err(err) => Err(err),
        }
    }

    #[cfg(test)]
    pub fn is_closed(&self) -> bool {
        self.reliable.is_closed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_room::rejected;

    #[tokio::test(start_paused = true)]
    async fn capacity_timeout_is_strict_and_real_drain_resets_the_clock() {
        let (out, mut inbox) = channel(1);
        assert!(out.try_send(rejected(1, "test")).is_ok());
        tokio::time::advance(STALL).await;
        assert!(!out.stalled());
        assert_eq!(inbox.recv().await, Some(rejected(1, "test")));
        assert!(out.try_send(rejected(2, "test")).is_ok());
        tokio::time::advance(Duration::from_millis(2001)).await;
        assert!(out.stalled());
        assert!(out.try_send(rejected(3, "test")).is_err());
    }

    #[tokio::test]
    async fn reliable_overflow_closes_instead_of_skipping_a_receipt() {
        let (out, inbox) = channel(1);
        assert!(out.try_send(Reply::BattleUpdate(None)).is_ok());
        assert!(out.try_send(Reply::Dungeon(None)).is_err());
        assert!(*inbox.close.borrow());
        assert!(out.stalled());
    }
}
