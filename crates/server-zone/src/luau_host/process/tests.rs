//! Workers that are slow, dead or lying. The pipes and the supervisor are real.
use super::*;
use crate::luau_host::{Host, Refusal, Scripts};
use std::sync::atomic::Ordering;

const INPUT: Input = Input::Ambient { cycle: 0, crowd: 0 };

/// Answer everything a worker must, and let `run` decide the hooks. The first
/// two loads stall, and an empty source never finishes loading.
fn imitate(
    mut input: impl Read,
    mut output: impl Write,
    run: impl Fn(u32) -> Option<Proposal>,
) -> io::Result<()> {
    let (mut runs, mut loads) = (0, 0);
    transmit(&mut output, &Response::Ready)?;
    while let Ok(task) = receive::<Task>(&mut input, 65568) {
        let reply = match task {
            Task::Probe => Response::Guarded,
            Task::Load(_, source) => {
                loads += 1;
                if loads < 3 || source.is_empty() {
                    Response::Late
                } else {
                    Response::Loaded([7; 32], 0, 1)
                }
            }
            Task::Rehearse(..) => Response::Late,
            Task::Run(..) => {
                runs += 1;
                let Some(proposal) = run(runs) else {
                    break;
                };
                Response::Success(proposal, 1, 1)
            }
        };
        transmit(&mut output, &reply)?;
    }
    Ok(())
}

fn connect(run: fn(u32) -> Option<Proposal>) -> io::Result<Process> {
    let (input, writer) = io::pipe()?;
    let (reader, output) = io::pipe()?;
    thread::spawn(move || imitate(input, output, run));
    Process::connect(None, Some(reader), Some(writer))
}

fn ask(host: &Host) -> Option<Proposal> {
    let scripts = Scripts::fixture([7; 32]);
    host.submit(&scripts, INPUT)?.blocking_recv().ok()
}

#[test]
fn a_late_hook_loses_its_answer_but_not_the_worker() {
    let host = Host::launch(|| {
        connect(|n| {
            if n == 1 {
                // Four times the hook budget, without touching the test clock.
                let (_open, never) = mpsc::channel::<()>();
                let _ = never.recv_timeout(Duration::from_millis(20));
            }
            Some(Proposal::Bark(u8::from(n > 1)))
        })
    });
    assert_eq!(ask(&host), None);
    assert_eq!(host.metrics.faults.load(Ordering::Relaxed), 1);
    // Neither the overdue answer nor a restart leaks into the next event. The
    // imitation is instant, so only a stalled host can miss again.
    let next = (0..20).find_map(|_| ask(&host));
    assert_eq!(next, Some(Proposal::Bark(1)));
    assert!(host.metrics.enabled.load(Ordering::Acquire));
}

#[test]
fn a_stalled_load_is_tried_again_and_never_blamed_on_the_script() {
    let host = Host::launch(|| connect(|_| None));
    let load = |source: &str| host.validate(Script::Ambient, source.into());
    assert_eq!(load("valid"), Ok([7; 32]));
    assert_eq!(load(""), Err(Refusal::Busy));
    assert_eq!(load("valid"), Ok([7; 32]));
    assert!(host.metrics.enabled.load(Ordering::Acquire));
    assert_eq!(host.metrics.faults.load(Ordering::Relaxed), 0);
}

#[test]
fn a_dead_or_dishonest_worker_is_dropped_and_rust_takes_over() {
    let workers: [fn() -> io::Result<Process>; 3] = [
        || connect(|_| None),
        // Well-formed frames that this hook has no authority to send.
        || connect(|_| Some(Proposal::Archon)),
        || connect(|_| Some(Proposal::Bark(3))),
    ];
    for worker in workers {
        let host = Host::launch(worker);
        assert!(host.metrics.enabled.load(Ordering::Acquire));
        // A stalled host may drop an answer first. No answer is ever accepted.
        let mut asked = 0;
        while host.metrics.enabled.load(Ordering::Acquire) {
            assert_eq!(ask(&host), None);
            asked += 1;
            assert!(asked < 1000, "worker was never dropped");
        }
        assert_eq!(ask(&host), None);
        assert!(host.metrics.faults.load(Ordering::Relaxed) > 0);
    }
    let absent = Host::launch(|| Err(io::Error::other("no executable")));
    assert!(!absent.metrics.enabled.load(Ordering::Acquire));
    assert_eq!(ask(&absent), None);
}

#[test]
fn frames_are_bounded_and_complete() {
    let mut frame = Vec::new();
    transmit(&mut frame, &Response::Ready).unwrap();
    assert!(receive::<Response>(&mut &frame[..], 16).is_ok());
    assert!(receive::<Response>(&mut &frame[..4], 16).is_err());
    for prefix in [0_u32, 17] {
        let mut bad = prefix.to_le_bytes().to_vec();
        bad.extend([0; 17]);
        assert!(receive::<Response>(&mut &bad[..], 16).is_err());
    }
    let trailing = [2, 0, 0, 0, frame[4], 0];
    assert!(receive::<Response>(&mut &trailing[..], 16).is_err());
}
