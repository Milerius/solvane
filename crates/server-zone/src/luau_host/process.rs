//! The supervisor owns the child handle. Even blocked pipe IO lives on a
//! separate thread so the supervisor can always kill and reap a wedged VM.
use super::{Input, LOAD, Proposal, Script, vm};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::{Duration, Instant},
};

/// Process launch, dynamic linking and the first compiler use.
const BOOT: Duration = Duration::from_secs(2);
/// Silence after a missed deadline that means frozen and not just late. Steps
/// took up to 1.1 s with several times more busy threads than cores. Only
/// the supervisor and a reload request wait here. The room never does.
const GRACE: Duration = Duration::from_secs(3);
/// Compiled generations kept by the worker: the live one and pinned encounters.
const CACHE: usize = 32;
/// Inputs per rehearsal step. A few milliseconds of work against a budget of
/// hundreds, so contention has to slow a step a hundredfold to matter.
pub(super) const BATCH: u32 = 512;

#[derive(Serialize, Deserialize)]
pub(super) enum Task {
    Probe,
    /// Off-tick: check, compile and keep the artifact.
    Load(Script, String),
    /// Off-tick: try the `BATCH` inputs that start at this index.
    Rehearse(Script, [u8; 32], u32),
    /// Run a kept artifact. Nothing is compiled on this path.
    Run(Input, [u8; 32]),
}

#[derive(Serialize, Deserialize, Debug)]
pub(super) enum Response {
    Ready,
    Guarded,
    /// Digest, size of the input domain and microseconds spent compiling.
    Loaded([u8; 32], u32, u64),
    /// Inputs answered and the median microseconds of a fresh hook.
    Rehearsed(u32, u64),
    Rejected(String),
    /// A batch ran out of time. No verdict on the script.
    Late,
    /// Proposal, VM bytes and microseconds spent on the hook alone.
    Success(Proposal, u32, u64),
    /// No artifact with this digest. Load its source first.
    Unknown,
    /// This module leaves the hook to Rust.
    Absent,
    Fault,
}

fn transmit(output: &mut impl Write, body: &impl Serialize) -> io::Result<()> {
    let data = postcard::to_allocvec(body).map_err(io::Error::other)?;
    let len = u32::try_from(data.len()).map_err(io::Error::other)?;
    output.write_all(&len.to_le_bytes())?;
    output.write_all(&data)?;
    output.flush()
}

fn receive<T: DeserializeOwned>(input: &mut impl Read, limit: u32) -> io::Result<T> {
    let mut prefix = [0; 4];
    input.read_exact(&mut prefix)?;
    let len = u32::from_le_bytes(prefix);
    if len == 0 || len > limit {
        return Err(io::Error::other("invalid IPC size"));
    }
    let mut data = vec![0; len as usize];
    input.read_exact(&mut data)?;
    let (result, tail) = postcard::take_from_bytes(&data).map_err(io::Error::other)?;
    if !tail.is_empty() {
        return Err(io::Error::other("trailing IPC data"));
    }
    Ok(result)
}

type Artifacts = BTreeMap<[u8; 32], Vec<u8>>;

fn load(script: Script, source: &str, kept: &mut Artifacts) -> Result<Response, vm::Fault> {
    let start = Instant::now();
    let contexts = script.contexts();
    let code = vm::compile(source, script, &contexts)?;
    let digest = auth::crypto::sha256(&code);
    // ponytail: forget everything when full, the supervisor reloads on demand.
    if kept.len() >= CACHE {
        kept.clear();
    }
    kept.insert(digest, code);
    let domain = u32::try_from(contexts.len()).unwrap_or(u32::MAX);
    let elapsed = super::micros(start.elapsed());
    Ok(Response::Loaded(digest, domain, elapsed))
}

fn rehearse(script: Script, code: &[u8], from: u32) -> Result<Response, vm::Fault> {
    let contexts = script.contexts();
    let rest = contexts.get(from as usize..).unwrap_or_default();
    let batch = &rest[..rest.len().min(BATCH as usize)];
    // Leave the supervisor a margin, so a slow host is reported and not killed.
    let (answered, hook) = vm::rehearse(code, batch, LOAD * 4 / 5)?;
    Ok(Response::Rehearsed(answered, super::micros(hook)))
}

fn verdict(result: Result<Response, vm::Fault>) -> Response {
    match result {
        Ok(response) => response,
        Err(vm::Fault::Deadline) => Response::Late,
        Err(fault) => Response::Rejected(fault.to_string().chars().take(240).collect()),
    }
}

fn perform(task: Task, probe: &[u8], kept: &mut Artifacts) -> Response {
    match task {
        Task::Probe if vm::probe(probe, LOAD / 2) => Response::Guarded,
        // A stall can also fail the fuel check, so let the supervisor ask again.
        Task::Probe => Response::Late,
        Task::Load(script, source) => verdict(load(script, &source, kept)),
        Task::Rehearse(script, digest, from) => match kept.get(&digest) {
            Some(code) => verdict(rehearse(script, code, from)),
            None => Response::Unknown,
        },
        Task::Run(input, digest) => {
            let Some(code) = kept.get(&digest) else {
                return Response::Unknown;
            };
            let start = Instant::now();
            match vm::execute(code, input, vm::INTERRUPT) {
                Ok((proposal, bytes)) if bytes <= vm::MEMORY => Response::Success(
                    proposal,
                    u32::try_from(bytes).unwrap_or(u32::MAX),
                    super::micros(start.elapsed()),
                ),
                Err(vm::Fault::Absent) => Response::Absent,
                _ => Response::Fault,
            }
        }
    }
}

fn serve(mut input: impl Read, mut output: impl Write) -> io::Result<()> {
    // Resolve the compiler and prepare the fixed probe before declaring IPC
    // ready. All VM work, including creation, stays inside the supervisor clock.
    let probe = vm::probe_code().map_err(|_| io::Error::other("invalid watchdog probe"))?;
    let mut kept = Artifacts::new();
    transmit(&mut output, &Response::Ready)?;
    while let Ok(task) = receive::<Task>(&mut input, 65568) {
        transmit(&mut output, &perform(task, &probe, &mut kept))?;
    }
    Ok(())
}

// This branch runs before Tokio, credentials, the database or any listener.
pub(crate) fn child() -> io::Result<()> {
    serve(io::stdin().lock(), io::stdout().lock())
}

pub(super) struct Process {
    /// Absent only for the in-process worker used by unit tests.
    child: Option<Child>,
    control: SyncSender<Task>,
    results: Receiver<Response>,
    /// The last task has no answer yet, or its pipe is closed.
    owed: bool,
    pump: Option<thread::JoinHandle<()>>,
}

impl Process {
    pub fn spawn() -> io::Result<Self> {
        let mut child = Command::new(std::env::current_exe()?)
            .arg("--luau-worker")
            .env_clear()
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let pipes = (child.stdout.take(), child.stdin.take());
        Self::connect(Some(child), pipes.0, pipes.1)
    }

    /// The same protocol, guards and deadlines without a second executable.
    #[cfg(test)]
    pub fn threaded() -> io::Result<Self> {
        let (input, writer) = io::pipe()?;
        let (reader, output) = io::pipe()?;
        thread::spawn(move || serve(input, output));
        Self::connect(None, Some(reader), Some(writer))
    }

    fn connect(
        child: Option<Child>,
        reader: Option<impl Read + Send + 'static>,
        writer: Option<impl Write + Send + 'static>,
    ) -> io::Result<Self> {
        let (control, commands) = mpsc::sync_channel(1);
        let (output, results) = mpsc::sync_channel(1);
        // Own the child first, so every early return below still reaps it.
        let mut p = Self {
            child,
            control,
            results,
            owed: false,
            pump: None,
        };
        let (mut reader, mut writer) = reader
            .zip(writer)
            .ok_or_else(|| io::Error::other("no child pipes"))?;
        p.pump = Some(
            thread::Builder::new()
                .name("luau-ipc".into())
                .spawn(move || {
                    while let Ok(value) = receive(&mut reader, 1024) {
                        if output.send(value).is_err() {
                            break;
                        }
                        let Ok(task) = commands.recv() else {
                            break;
                        };
                        if transmit(&mut writer, &task).is_err() {
                            break;
                        }
                    }
                })?,
        );
        if !matches!(p.results.recv_timeout(BOOT), Ok(Response::Ready)) {
            return Err(io::Error::other("Luau startup failed"));
        }
        Ok(p)
    }

    /// `None` when no answer arrived within the budget of this phase.
    pub fn call(&mut self, task: Task, budget: Duration) -> Option<Response> {
        let start = Instant::now();
        self.owed = true;
        self.control.try_send(task).ok()?;
        let reply = self.results.recv_timeout(budget).ok()?;
        self.owed = false;
        (start.elapsed() <= budget).then_some(reply)
    }

    /// After a missed deadline, discard the overdue answer before reusing the
    /// worker. A worker that stays silent is wedged and must be dropped.
    pub fn settle(&mut self) -> bool {
        !std::mem::take(&mut self.owed) || self.results.recv_timeout(GRACE).is_ok()
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // Kill before joining IO. Dropping the command endpoint also releases
        // a pump that is idle at a request boundary.
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        let (disconnected, _) = mpsc::sync_channel(0);
        self.control = disconnected;
        if let Some(thread) = self.pump.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests;
