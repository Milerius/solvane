//! The supervisor owns the child handle. Even blocked pipe IO lives on a
//! separate thread so the supervisor can always kill and reap a wedged VM.
use super::{DEADLINE, Input, Proposal, vm};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize)]
pub(super) enum Task {
    Probe,
    Run(Input, String),
}

#[derive(Serialize, Deserialize, Debug)]
pub(super) enum Response {
    Ready,
    Interrupted,
    Success(Proposal, u32, [u8; 32]),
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

fn perform(task: Task, probe: &[u8]) -> Response {
    match task {
        Task::Probe if vm::probe(probe) => Response::Interrupted,
        Task::Probe => Response::Fault,
        Task::Run(input, source) => {
            let Ok(code) = vm::compile(&source, input) else {
                return Response::Fault;
            };
            match vm::execute(&code, input) {
                Ok((proposal, bytes)) if bytes <= vm::MEMORY && proposal.matches(input) => {
                    Response::Success(
                        proposal,
                        u32::try_from(bytes).unwrap_or(u32::MAX),
                        auth::crypto::sha256(&code),
                    )
                }
                _ => Response::Fault,
            }
        }
    }
}

// This branch runs before Tokio, credentials, the database or any listener.
pub(crate) fn child() -> io::Result<()> {
    let (mut input, mut output) = (io::stdin().lock(), io::stdout().lock());
    // Resolve the compiler and prepare the fixed probe before declaring IPC
    // ready. All VM work, including creation, stays inside the supervisor clock.
    let probe = vm::probe_code().map_err(|_| io::Error::other("invalid watchdog probe"))?;
    transmit(&mut output, &Response::Ready)?;
    while let Ok(task) = receive::<Task>(&mut input, 65568) {
        transmit(&mut output, &perform(task, &probe))?;
    }
    Ok(())
}

pub(super) struct Process {
    child: Child,
    control: SyncSender<Task>,
    results: Receiver<Response>,
    pump: Option<thread::JoinHandle<()>>,
}

impl Process {
    pub fn spawn() -> io::Result<Self> {
        let child = Command::new(std::env::current_exe()?)
            .arg("--luau-worker")
            .env_clear()
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let (control, commands) = mpsc::sync_channel(1);
        let (output, results) = mpsc::sync_channel(1);
        let mut p = Self {
            child,
            control,
            results,
            pump: None,
        };
        let mut writer = p
            .child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("no child input"))?;
        let mut reader = p
            .child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("no child output"))?;
        p.pump = Some(
            thread::Builder::new()
                .name("luau-ipc".into())
                .spawn(move || {
                    while let Ok(value) = receive(&mut reader, 128) {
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
        if !matches!(
            p.results.recv_timeout(Duration::from_secs(2)),
            Ok(Response::Ready)
        ) {
            return Err(io::Error::other("Luau startup failed"));
        }
        Ok(p)
    }

    pub fn run(&mut self, task: Task, start: Instant) -> Option<Response> {
        let remaining = DEADLINE.checked_sub(start.elapsed())?;
        self.control.try_send(task).ok()?;
        let reply = self.results.recv_timeout(remaining).ok()?;
        (start.elapsed() <= DEADLINE).then_some(reply)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // Kill before joining IO. Dropping the command endpoint also releases
        // a pump that is idle at a request boundary.
        let _ = self.child.kill();
        let _ = self.child.wait();
        let (disconnected, _) = mpsc::sync_channel(0);
        self.control = disconnected;
        if let Some(thread) = self.pump.take() {
            let _ = thread.join();
        }
    }
}
