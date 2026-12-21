//! Proposal host. No authority over simulation, persistence or random draws.
//!
//! Three phases have separate budgets, because only one of them runs a hook:
//!
//! | Phase | Budget | On a miss |
//! |---|---|---|
//! | Worker launch | 2 s | Native behavior, no worker |
//! | Compile, then try all inputs in batches, off-tick | `LOAD` per step, three attempts | Reload refused, prior snapshot stays |
//! | One live hook | `HOOK`, and 2 ms or fuel inside the VM | That proposal is dropped, Rust default |
//!
//! A late worker keeps its job. One that stays silent for 3 s more is frozen, so
//! it is killed and Rust runs alone. Compilation never happens on the hook path. The worker keeps artifacts by
//! digest, and a hook names the digest pinned by its content snapshot.
mod process;
mod proposal;
mod sources;
mod vm;
pub(crate) use process::child;
pub(crate) use proposal::{Input, Proposal, Script};
pub(crate) use sources::{ABI, LEGACY_ABI, Scripts, Sources};

use process::{BATCH, Process, Response, Task};
use std::{
    collections::VecDeque,
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
use tokio::sync::oneshot;

/// Dispatch to answer for one live hook, enforced outside the worker.
const HOOK: Duration = Duration::from_millis(5);
/// One off-tick step: compiling a script or trying a batch of its inputs.
/// Generous, because a busy host must never look like a broken script.
const LOAD: Duration = Duration::from_millis(500);
const ATTEMPTS: u8 = 3;

type Digest = [u8; 32];

/// Why a script did not load.
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    Script(String),
    /// The host stalled for every attempt. The same bytes may pass later.
    Busy,
    /// The worker is gone or cannot be trusted. Rust runs alone from here.
    Lost,
}

enum Work {
    Check(Script, oneshot::Sender<Result<Digest, Refusal>>),
    Hook(Input, Digest, oneshot::Sender<Proposal>),
}

struct Job {
    start: Instant,
    source: Arc<str>,
    work: Work,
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
    fn success(&self, calls: u64, elapsed: u64) {
        self.last_us.store(elapsed, Ordering::Relaxed);
        if let Ok(mut recent) = self.recent_us.lock() {
            if recent.len() >= 128 {
                recent.pop_front();
            }
            recent.push_back(elapsed);
        }
        self.calls.fetch_add(calls, Ordering::Relaxed);
    }

    /// Log the first fault and then each doubling, never one line per tick.
    fn fault(&self, reason: &str, queued: Duration) {
        let count = self.faults.fetch_add(1, Ordering::Relaxed) + 1;
        if count.is_power_of_two() {
            let queued = micros(queued);
            eprintln!("Luau fault {count}: {reason}, queued {queued} us, using native behavior");
        }
    }

    /// Fresh VM, hook and decoding. Excludes queueing, IPC and compilation.
    pub fn median_us(&self) -> Option<u64> {
        let mut samples: Vec<_> = self.recent_us.lock().ok()?.iter().copied().collect();
        if samples.is_empty() {
            return None;
        }
        samples.sort_unstable();
        Some(samples[samples.len() / 2])
    }
}

fn micros(elapsed: Duration) -> u64 {
    u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX)
}

struct Supervisor {
    process: Process,
    metrics: Arc<Metrics>,
}

impl Supervisor {
    fn start(spawn: fn() -> io::Result<Process>, metrics: Arc<Metrics>) -> Option<Self> {
        let launched = Instant::now();
        let process = spawn().ok()?;
        let boot = micros(launched.elapsed());
        let mut supervisor = Self { process, metrics };
        let start = Instant::now();
        if !matches!(supervisor.step(|| Task::Probe), Ok(Response::Guarded)) {
            return None;
        }
        let watchdog = micros(start.elapsed());
        let metrics = &supervisor.metrics;
        metrics.watchdog_us.store(watchdog, Ordering::Relaxed);
        eprintln!("Luau worker ready in {boot} us, guards proven in {watchdog} us");
        Some(supervisor)
    }

    /// One off-tick step. A stall says nothing about a script, so the same step
    /// runs again before the reload is refused. Only silence loses the worker.
    fn step(&mut self, task: impl Fn() -> Task) -> Result<Response, Refusal> {
        for _ in 0..ATTEMPTS {
            match self.process.call(task(), LOAD) {
                Some(Response::Late) => {}
                Some(Response::Rejected(reason)) => return Err(Refusal::Script(reason)),
                Some(answer) => return Ok(answer),
                None if self.process.settle() => {}
                None => return Err(Refusal::Lost),
            }
        }
        Err(Refusal::Busy)
    }

    fn load(&mut self, script: Script, source: &str) -> Result<Digest, Refusal> {
        let start = Instant::now();
        let Response::Loaded(digest, domain, compile) =
            self.step(|| Task::Load(script, source.to_owned()))?
        else {
            return Err(Refusal::Lost);
        };
        let (mut answered, mut median, mut slowest) = (0, 0, 0);
        for from in (0..domain).step_by(BATCH as usize) {
            let began = Instant::now();
            let Response::Rehearsed(count, hook) =
                self.step(|| Task::Rehearse(script, digest, from))?
            else {
                return Err(Refusal::Lost);
            };
            slowest = slowest.max(micros(began.elapsed()));
            if count > 0 {
                self.metrics.success(count.into(), hook);
                (answered, median) = (answered + count, median.max(hook));
            }
        }
        let (file, total) = (script.names().0, micros(start.elapsed()));
        eprintln!(
            "Luau {file}: compiled in {compile} us, {answered} inputs in {total} us, \
             slowest step {slowest} us, hook median {median} us"
        );
        Ok(digest)
    }

    /// `Ok(None)` leaves this event to Rust and keeps the worker.
    fn hook(
        &mut self,
        (input, digest): (Input, Digest),
        source: &str,
        queued: Duration,
    ) -> Result<Option<Proposal>, Refusal> {
        let mut answer = self.process.call(Task::Run(input, digest), HOOK);
        if matches!(answer, Some(Response::Unknown)) {
            // An encounter pinned before this worker started. Compile it now,
            // on the load budget, and accept only the artifact it was pinned to.
            match self.load(input.hook().0, source) {
                Ok(loaded) if loaded == digest => {}
                Err(Refusal::Lost) => return Err(Refusal::Lost),
                _ => {
                    self.metrics.fault("pinned script unavailable", queued);
                    return Ok(None);
                }
            }
            answer = self.process.call(Task::Run(input, digest), HOOK);
        }
        match answer {
            Some(Response::Success(proposal, bytes, elapsed))
                if bytes as usize <= vm::MEMORY && proposal.matches(input) =>
            {
                self.metrics.success(1, elapsed);
                Ok(Some(proposal))
            }
            Some(Response::Absent) => Ok(None),
            Some(Response::Fault) => {
                self.metrics.fault("hook stopped in the VM", queued);
                Ok(None)
            }
            None => {
                self.metrics.fault("hook missed 5 ms", queued);
                if self.process.settle() {
                    Ok(None)
                } else {
                    Err(Refusal::Lost)
                }
            }
            Some(_) => Err(Refusal::Lost),
        }
    }

    fn run(mut self, jobs: &mpsc::Receiver<Job>) {
        while let Ok(job) = jobs.recv() {
            let queued = job.start.elapsed();
            match job.work {
                Work::Check(script, reply) => {
                    let verdict = self.load(script, &job.source);
                    if verdict == Err(Refusal::Lost) {
                        return self.retire(queued);
                    }
                    let _ = reply.send(verdict);
                }
                // The room stops listening at its due tick.
                Work::Hook(_, _, reply) if reply.is_closed() => {
                    self.metrics.fault("hook expired in the queue", queued);
                }
                Work::Hook(input, digest, reply) => {
                    match self.hook((input, digest), &job.source, queued) {
                        Ok(Some(proposal)) => {
                            let _ = reply.send(proposal);
                        }
                        Ok(None) => {}
                        Err(_) => return self.retire(queued),
                    }
                }
            }
        }
        self.metrics.enabled.store(false, Ordering::Release);
    }

    /// Wedged or dishonest. Dropping the process kills and reaps it. The waiting
    /// caller hears about it only after the switch to native behavior.
    fn retire(self, queued: Duration) {
        self.metrics.fault("worker lost", queued);
        self.metrics.enabled.store(false, Ordering::Release);
    }
}

struct Runtime {
    jobs: SyncSender<Job>,
    supervisor: thread::JoinHandle<()>,
}

#[derive(Default)]
pub(crate) struct Host {
    worker: Mutex<Option<Runtime>>,
    pub metrics: Arc<Metrics>,
}

impl Host {
    pub fn start() -> Self {
        Self::launch(Process::spawn)
    }

    /// Returns after the worker is proven or abandoned. Both waits inside are
    /// bounded, so this needs no third timeout of its own.
    fn launch(spawn: fn() -> io::Result<Process>) -> Self {
        let host = Self::default();
        let metrics = host.metrics.clone();
        let (jobs, queue) = mpsc::sync_channel(128);
        let (ready, wait) = mpsc::channel();
        let thread = thread::Builder::new().name("luau-supervisor".into());
        let started = thread.spawn(move || {
            if let Some(supervisor) = Supervisor::start(spawn, metrics) {
                supervisor.metrics.enabled.store(true, Ordering::Release);
                if ready.send(()).is_ok() {
                    supervisor.run(&queue);
                }
            }
        });
        if let Ok(supervisor) = started
            && wait.recv().is_ok()
            && let Ok(mut worker) = host.worker.lock()
        {
            *worker = Some(Runtime { jobs, supervisor });
        } else {
            eprintln!("Luau worker unavailable, using native behavior");
        }
        host
    }

    // Only this nonblocking path is called by the room.
    pub fn submit(&self, scripts: &Scripts, input: Input) -> Option<oneshot::Receiver<Proposal>> {
        let (source, digest) = scripts.get(input)?;
        let (reply, rx) = oneshot::channel();
        let job = Job {
            start: Instant::now(),
            source,
            work: Work::Hook(input, digest, reply),
        };
        let worker = self.worker.try_lock().ok()?;
        worker.as_ref()?.jobs.try_send(job).ok()?;
        Some(rx)
    }

    /// Off-tick only. Waits for a queue slot, which hooks never do.
    fn validate(&self, script: Script, source: Arc<str>) -> Result<Digest, Refusal> {
        let (reply, rx) = oneshot::channel();
        let job = Job {
            start: Instant::now(),
            source,
            work: Work::Check(script, reply),
        };
        let jobs = self
            .worker
            .lock()
            .ok()
            .and_then(|worker| Some(worker.as_ref()?.jobs.clone()))
            .ok_or(Refusal::Lost)?;
        jobs.send(job).map_err(|_| Refusal::Lost)?;
        rx.blocking_recv().map_err(|_| Refusal::Lost)?
    }

    pub fn shutdown(&self) {
        if let Ok(mut worker) = self.worker.lock()
            && let Some(Runtime { jobs, supervisor }) = worker.take()
        {
            drop(jobs);
            let _ = supervisor.join();
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests;
