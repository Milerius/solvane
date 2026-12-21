//! The real supervisor, protocol, VM and deadlines, with the worker on a thread.
use super::*;
use std::thread::JoinHandle;

pub(super) const fn source(script: Script) -> &'static str {
    macro_rules! installed {
        ($name:literal) => {
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../data/scripts/",
                $name
            ))
        };
    }
    match script {
        Script::Quests => installed!("act1_quests_and_npcs.luau"),
        Script::Boss => installed!("belfry_boss_cues.luau"),
        Script::Ambient => installed!("dawnbreak_ambient.luau"),
        Script::Flavor => installed!("flavor_and_challenges.luau"),
    }
}

/// More runnable threads than cores, for as long as this value lives.
struct Contention(Arc<AtomicBool>, Vec<JoinHandle<()>>);

impl Contention {
    fn start() -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let cores = thread::available_parallelism().map_or(4, usize::from);
        let spin = |_| {
            let stop = stop.clone();
            thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    std::hint::spin_loop();
                }
            })
        };
        let threads = (0..cores + cores / 2).map(spin).collect();
        Self(stop, threads)
    }
}

impl Drop for Contention {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
        for thread in self.1.drain(..) {
            let _ = thread.join();
        }
    }
}

fn bundle(host: &Host) -> Scripts {
    let artifacts = Script::ALL.map(|script| {
        let digest = host.validate(script, source(script).into()).unwrap();
        (script.names().0.to_owned(), digest)
    });
    let mut scripts = Scripts::fixture([0; 32]);
    scripts.artifacts = artifacts.into();
    scripts
}

#[test]
fn contention_never_fails_a_valid_startup_or_reload_and_loops_are_still_caught() {
    thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(start_and_reload_under_live_hooks);
        }
    });
}

#[test]
#[ignore = "saturates every core and starves its neighbors, run it alone"]
fn a_saturated_host_never_fails_a_valid_startup_or_reload() {
    let _busy = Contention::start();
    start_and_reload_under_live_hooks();
}

fn start_and_reload_under_live_hooks() {
    const ROUNDS: usize = 12;
    for boot in 0..8 {
        let host = Host::launch(Process::threaded);
        assert!(host.metrics.enabled.load(Ordering::Acquire), "boot {boot}");
        assert!(host.metrics.watchdog_us.load(Ordering::Relaxed) >= 2000);
    }
    let host = Host::launch(Process::threaded);
    let first = bundle(&host);
    let done = AtomicBool::new(false);
    let (answered, dropped) = thread::scope(|scope| {
        // Three rooms keep asking while the bundle is reloaded over and over.
        let rooms: Vec<_> = (0..3)
            .map(|room| {
                let (host, scripts, done) = (&host, &first, &done);
                scope.spawn(move || {
                    let mut inputs: Vec<_> =
                        Script::ALL.iter().flat_map(|s| s.contexts()).collect();
                    inputs.rotate_left(room * 997);
                    let (mut answered, mut dropped) = (0, 0);
                    for &input in inputs.iter().cycle().step_by(101) {
                        if done.load(Ordering::Acquire) {
                            break;
                        }
                        let reply = host.submit(scripts, input);
                        match reply.and_then(|r| r.blocking_recv().ok()) {
                            Some(proposal) => {
                                assert!(proposal.matches(input));
                                answered += 1;
                            }
                            None => dropped += 1,
                        }
                    }
                    (answered, dropped)
                })
            })
            .collect();
        for round in 0..ROUNDS {
            assert_eq!(bundle(&host).artifacts, first.artifacts, "round {round}");
            let endless = "--!strict\nreturn function(ctx) while true do end end\n";
            for script in Script::ALL {
                let verdict = host.validate(script, endless.into());
                assert!(matches!(verdict, Err(Refusal::Script(r)) if r.contains("`while`")));
            }
        }
        // The VM guard gives the same verdict when the grammar is bypassed.
        let endless = vm::probe_code().unwrap();
        for _ in 0..100 {
            let input = Input::Ambient { cycle: 0, crowd: 0 };
            let verdict = vm::execute(&endless, input, Duration::from_secs(10));
            assert_eq!(verdict, Err(vm::Fault::Interrupted));
        }
        done.store(true, Ordering::Release);
        rooms.into_iter().fold((0, 0), |sum, room| {
            let (answered, dropped) = room.join().unwrap();
            (sum.0 + answered, sum.1 + dropped)
        })
    });
    println!(
        "Luau contention: 9 startups, {} script loads and {} loop refusals, 0 spurious. {answered} live hooks answered, {dropped} dropped to Rust",
        (ROUNDS + 1) * 4,
        ROUNDS * 4
    );
    assert!(answered > 0);
    assert!(host.metrics.enabled.load(Ordering::Acquire));
}

#[test]
fn a_mismatched_artifact_cannot_answer_and_a_pinned_one_is_recompiled_on_demand() {
    let input = Input::Belfry { from: 2, to: 3 };
    let ask = |host: &Host, scripts: &Scripts| {
        host.submit(scripts, input)
            .and_then(|reply| reply.blocking_recv().ok())
    };
    let host = Host::launch(Process::threaded);
    assert_eq!(ask(&host, &Scripts::fixture([2; 32])), None);
    assert!(host.metrics.enabled.load(Ordering::Acquire));
    let pinned = bundle(&host);
    // A restarted server knows the archived source and digest, not the bytecode.
    let restarted = Host::launch(Process::threaded);
    let answer = (0..20).find_map(|_| ask(&restarted, &pinned));
    assert_eq!(answer, Some(Proposal::Archon));
}

#[test]
fn a_full_queue_or_a_departed_room_never_blocks_the_tick() {
    let host = Host::launch(Process::threaded);
    let scripts = bundle(&host);
    let input = Input::Ambient { cycle: 1, crowd: 0 };
    let before = host.metrics.calls.load(Ordering::Relaxed);
    for _ in 0..400 {
        drop(host.submit(&scripts, input));
    }
    host.shutdown();
    assert!(host.submit(&scripts, input).is_none());
    assert!(host.validate(Script::Ambient, "".into()).is_err());
    let ran = host.metrics.calls.load(Ordering::Relaxed) - before;
    assert!(ran + host.metrics.faults.load(Ordering::Relaxed) <= 400);
}
