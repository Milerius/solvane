//! Cosmetic proposal host. No authority over simulation, persistence or random draws.
mod process;
mod sources;
mod vm;
pub(crate) use process::child;
pub(crate) use sources::{ABI, Scripts, Sources};

use process::{Process, Response, Task};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
use tokio::sync::oneshot;

const DEADLINE: Duration = Duration::from_millis(5);

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) enum Input {
    Ambient { cycle: u8, crowd: u8 },
    Belfry { from: u8, to: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Proposal {
    Bark(u8),
    Bellkeeper,
    Archon,
}

impl Proposal {
    fn matches(self, input: Input) -> bool {
        matches!(
            (self, input),
            (
                Self::Bark(0..=2),
                Input::Ambient {
                    cycle: 0..=2,
                    crowd: 0..=2
                }
            ) | (
                Self::Bellkeeper | Self::Archon,
                Input::Belfry { from: 1, to: 2 | 3 } | Input::Belfry { from: 2, to: 3 }
            )
        )
    }

    pub fn packet(self) -> Vec<u8> {
        match self {
            Self::Bark(index) => vec![0xb3, 0, index],
            Self::Bellkeeper => vec![0xb3, 1, 0],
            Self::Archon => vec![0xb3, 1, 1],
        }
    }
}

enum Completion {
    Check(oneshot::Sender<[u8; 32]>),
    Deliver(oneshot::Sender<Proposal>, [u8; 32]),
}

impl Completion {
    fn closed(&self) -> bool {
        match self {
            Self::Check(tx) => tx.is_closed(),
            Self::Deliver(tx, _) => tx.is_closed(),
        }
    }

    fn send(self, proposal: Proposal, digest: [u8; 32]) -> bool {
        match self {
            Self::Check(tx) => tx.send(digest).is_ok(),
            Self::Deliver(tx, expected) => digest == expected && tx.send(proposal).is_ok(),
        }
    }
}

struct Job {
    start: Instant,
    input: Input,
    source: Arc<str>,
    reply: Completion,
}

#[derive(Default)]
pub(crate) struct Metrics {
    pub enabled: AtomicBool,
    pub watchdog_us: AtomicU64,
    pub calls: AtomicU64,
    pub last_us: AtomicU64,
    pub faults: AtomicU64,
    recent_us: Mutex<VecDeque<u64>>,
}

impl Metrics {
    fn success(&self, elapsed: u64) {
        self.last_us.store(elapsed, Ordering::Relaxed);
        if let Ok(mut recent) = self.recent_us.lock() {
            if recent.len() >= 128 {
                recent.pop_front();
            }
            recent.push_back(elapsed);
        }
        self.calls.fetch_add(1, Ordering::Relaxed);
    }

    /// End-to-end, including work queue, child IPC and compilation.
    pub fn median_us(&self) -> Option<u64> {
        let mut samples: Vec<_> = self.recent_us.lock().ok()?.iter().copied().collect();
        if samples.is_empty() {
            return None;
        }
        samples.sort_unstable();
        Some(samples[samples.len() / 2])
    }
}

struct Runtime {
    jobs: Option<SyncSender<Job>>,
    supervisor: thread::JoinHandle<()>,
}

#[derive(Default)]
pub(crate) struct Host {
    worker: Mutex<Option<Runtime>>,
    pub metrics: Arc<Metrics>,
}

fn micros(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX)
}

fn supervise(jobs: &mpsc::Receiver<Job>, metrics: &Metrics, ready: &mpsc::Sender<()>) {
    let Ok(mut process) = Process::spawn() else {
        return;
    };
    let start = Instant::now();
    if !matches!(process.run(Task::Probe, start), Some(Response::Interrupted)) {
        return;
    }
    metrics.watchdog_us.store(micros(start), Ordering::Relaxed);
    metrics.enabled.store(true, Ordering::Release);
    if ready.send(()).is_err() {
        return;
    }
    while let Ok(job) = jobs.recv() {
        if job.start.elapsed() >= DEADLINE || job.reply.closed() {
            metrics.faults.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        let call = Task::Run(job.input, job.source.to_string());
        match process.run(call, job.start) {
            Some(Response::Success(proposal, bytes, digest))
                if bytes as usize <= vm::MEMORY && proposal.matches(job.input) =>
            {
                let elapsed = micros(job.start);
                if job.reply.send(proposal, digest) {
                    metrics.success(elapsed);
                } else {
                    metrics.faults.fetch_add(1, Ordering::Relaxed);
                }
            }
            Some(Response::Fault) => {
                metrics.faults.fetch_add(1, Ordering::Relaxed);
            }
            _ => {
                // Lost deadline or malformed reply. Drop kills and reaps this
                // process before any more work could be accepted.
                metrics.faults.fetch_add(1, Ordering::Relaxed);
                break;
            }
        }
    }
    metrics.enabled.store(false, Ordering::Release);
}

impl Host {
    pub fn start() -> Self {
        let host = Self::default();
        let metrics = host.metrics.clone();
        let (tx, rx) = mpsc::sync_channel(128);
        let (ready, wait) = mpsc::channel();
        if let Ok(supervisor) = thread::Builder::new()
            .name("luau-supervisor".into())
            .spawn(move || supervise(&rx, &metrics, &ready))
        {
            if wait.recv_timeout(Duration::from_secs(3)).is_ok() {
                if let Ok(mut worker) = host.worker.lock() {
                    *worker = Some(Runtime {
                        jobs: Some(tx),
                        supervisor,
                    });
                }
            } else {
                drop(tx);
                let _ = supervisor.join();
            }
        }
        if !host.metrics.enabled.load(Ordering::Acquire) {
            eprintln!("Luau watchdog self-test failed, using native behavior");
        }
        host
    }

    // Only this nonblocking path is called by the room.
    pub fn submit(&self, scripts: &Scripts, input: Input) -> Option<oneshot::Receiver<Proposal>> {
        let (source, expected) = scripts.get(input)?;
        let (reply, rx) = oneshot::channel();
        let job = Job {
            start: Instant::now(),
            input,
            source,
            reply: Completion::Deliver(reply, expected),
        };
        self.worker
            .try_lock()
            .ok()?
            .as_ref()?
            .jobs
            .as_ref()?
            .try_send(job)
            .ok()?;
        Some(rx)
    }

    pub(super) fn validate(&self, source: Arc<str>, input: Input) -> Option<[u8; 32]> {
        let (reply, rx) = oneshot::channel();
        let job = Job {
            start: Instant::now(),
            input,
            source,
            reply: Completion::Check(reply),
        };
        self.worker
            .lock()
            .ok()
            .and_then(|w| w.as_ref()?.jobs.as_ref()?.try_send(job).ok())?;
        rx.blocking_recv().ok()
    }

    pub fn shutdown(&self) {
        if let Ok(mut worker) = self.worker.lock()
            && let Some(mut runtime) = worker.take()
        {
            runtime.jobs.take();
            let _ = runtime.supervisor.join();
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_mismatched_compiler_artifact_cannot_publish_a_valid_looking_cue() {
        let (tx, mut rx) = oneshot::channel();
        let sent = Completion::Deliver(tx, [1; 32]).send(Proposal::Archon, [2; 32]);
        assert!(!sent);
        assert!(rx.try_recv().is_err());
    }
}
