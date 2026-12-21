use super::*;
#[tokio::test(start_paused = true)]
async fn varied_play_reconnect_and_rapid_loops_exercise_both_transitions() {
    let monitor = Monitor::default();
    let at = Instant::now();
    for user in 1..=500 {
        let mut time = at;
        for step in 0..180 {
            let ms = if step % 13 < 3 {
                2
            } else {
                40 + (user * 17 + step * 71) % 900
            };
            time += Duration::from_millis(ms);
            let action = match step % 5 {
                0 => Intent::HarvestNode(5),
                1 => Intent::MoveTo {
                    x_mm: 2700,
                    z_mm: 5200,
                },
                2 => Intent::Steer { dir_x: 1, dir_z: 1 },
                3 => Intent::StoryStep(4),
                _ => Intent::CombatEndTurn,
            };
            monitor.observe(AccountId(user), &action, time);
        }
    }
    assert_eq!(monitor.audited.load(Ordering::Relaxed), 0);
    assert_eq!(monitor.throttled.load(Ordering::Relaxed), 0);
    let id = AccountId(701);
    for n in 0..45 {
        monitor.observe(
            id,
            &Intent::HarvestNode(4),
            at + Duration::from_millis(n * 7),
        );
        if n == 21 {
            assert_eq!(monitor.audited.load(Ordering::Relaxed), 1);
            assert!(!monitor.muted(id));
        }
    }
    assert!(monitor.muted(id));
    assert_eq!(monitor.throttled.load(Ordering::Relaxed), 1);
    assert!(!monitor.muted(AccountId(1)));
    assert!(!monitor.backoff(id, at));
    assert!(monitor.backoff(id, at + Duration::from_secs(2)));
    assert!(!monitor.backoff(id, at + Duration::from_secs(3)));
    for n in 1..=64 {
        monitor.observe(
            id,
            &Intent::CombatEndTurn,
            at + Duration::from_millis(n * 575),
        );
    }
    assert!(!monitor.muted(id));
    assert_eq!(
        monitor.profiles.lock().unwrap().accounts[&id].tier,
        Tier::Clean
    );
    println!(
        "Calibration: 500 deterministic human traces, 0 audited, 0 throttled. 7 ms loop audited, throttled, recovered."
    );
}

#[tokio::test(start_paused = true)]
async fn isolated_loss_batches_paced_inputs_and_idle_expiry() {
    let monitor = Monitor::default();
    let id = AccountId(9);
    let at = Instant::now();
    for i in 0..150 {
        monitor.observe(
            id,
            &Intent::Steer { dir_x: 0, dir_z: 1 },
            at + Duration::from_millis(i * 60),
        );
    }
    for _ in 0..60 {
        monitor.observe(id, &Intent::HarvestNode(1), at + Duration::from_secs(10));
    }
    assert!(!monitor.muted(id));
    for n in 0..90 {
        monitor.observe(
            id,
            &Intent::HarvestNode(1),
            at + Duration::from_millis(12_000 + n * 5),
        );
    }
    assert!(monitor.muted(id));
    tokio::time::advance(EXPIRE + Duration::from_secs(13)).await;
    assert!(!monitor.muted(id));
    assert_eq!(monitor.highest(), 0);
}

#[test]
fn independent_signals_accumulate_then_age_out_without_any_gameplay_decision() {
    let start = Instant::now();
    let mut b = Behavior::default();
    for n in 0..=16 {
        b.observe(
            &Intent::MoveTo {
                x_mm: i32::MAX,
                z_mm: 4,
            },
            start + Duration::from_millis(n * 3),
        );
        b.rejected("world_out_of_bounds");
        match n {
            8 => assert_eq!(b.score(), 0),
            9 => assert_eq!(b.score(), 40),
            11 => assert_eq!(b.score(), 70),
            _ => {}
        }
    }
    assert_eq!(b.score(), 100);
    for n in 1..=32 {
        b.observe(
            &Intent::Steer { dir_x: 1, dir_z: 0 },
            start + Duration::from_millis(n * 75),
        );
        b.rejected("combat_busy");
    }
    assert_eq!(b.score(), 0);
}

#[test]
fn held_direction_at_144_or_240_hz_is_not_a_macro() {
    for us in [6944, 4167] {
        let at = Instant::now();
        let m = Monitor::default();
        for i in 0..250 {
            m.observe(
                AccountId(1),
                &Intent::Steer { dir_x: 1, dir_z: 0 },
                at + Duration::from_micros(i * us),
            );
        }
        assert_eq!(m.audited.load(Ordering::Relaxed), 0);
        assert!(!m.muted(AccountId(1)));
    }
}

#[test]
fn irregular_bursts_pings_and_legitimate_ticks_do_not_score() {
    let mut at = Instant::now();
    let mut b = Behavior::default();
    for i in 0..100 {
        b.observe(&Intent::Ping { client_ms: i }, at);
        b.observe(&Intent::CombatEndTurn, at);
        b.rejected("duplicate_seq");
        at += Duration::from_millis(if i % 2 == 0 { 1 } else { 9 });
    }
    assert_eq!(b.score(), 0);
    for _ in 0..64 {
        at += Duration::from_millis(10);
        b.observe(&Intent::CombatEndTurn, at);
    }
    assert_eq!(b.score(), 0);
}

#[test]
fn proximity_denials_do_not_reclassify_an_earlier_accepted_move_as_a_teleport() {
    let mut b = Behavior::default();
    let mut at = Instant::now();
    for i in 0..32 {
        at += Duration::from_millis(220);
        b.observe(
            &Intent::MoveTo {
                x_mm: i * 1600,
                z_mm: 4,
            },
            at,
        );
        at += Duration::from_millis(80);
        b.observe(&Intent::StoryStep(1), at);
        b.rejected("travel_too_far");
        assert_eq!(b.score(), 0);
    }
    for i in 0..16 {
        at += Duration::from_millis(110);
        b.observe(&Intent::Steer { dir_x: 1, dir_z: 1 }, at);
        b.rejected(if i % 2 == 0 {
            "impossible_speed"
        } else {
            "teleport"
        });
        assert_eq!(b.score(), if i < 15 { 0 } else { 40 });
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// Sum of twelve uniforms: mean `at`, standard deviation `spread`, in microseconds.
    fn near(&mut self, at: u64, spread: u64) -> u64 {
        let noise: u64 = (0..12).map(|_| self.below(spread + 1)).sum();
        (at + noise).saturating_sub(6 * spread)
    }
}

/// The least favourable people we can defend: they mash one key at an even
/// tempo with 3 percent error, better than trained tapping, and a slow display
/// or radio releases their frames only on a fixed grid.
#[test]
fn ten_thousand_even_tempered_people_on_quantized_links_are_never_audited() {
    let monitor = Monitor::default();
    let start = Instant::now();
    let mut rng = Rng(0x501f_a11e);
    for person in 1..=10_000_u64 {
        let tempo = 150_000 + rng.below(1_850_000);
        let grid = [1, 6944, 16_667, 33_333, 50_000][usize::try_from(person % 5).unwrap()];
        let mut hand = 0;
        for _ in 0..200 {
            hand += rng.near(tempo, (tempo * 3 / 100).max(8_000));
            let seen = hand.div_ceil(grid) * grid;
            monitor.observe(
                AccountId(person),
                &Intent::HarvestNode(5),
                start + Duration::from_micros(seen),
            );
        }
        assert!(!monitor.muted(AccountId(person)));
        monitor.profiles.lock().unwrap().accounts.clear();
    }
    assert_eq!(monitor.audited.load(Ordering::Relaxed), 0);
    assert_eq!(monitor.throttled.load(Ordering::Relaxed), 0);
}

fn farm(b: &mut Behavior, at: &mut Instant, rng: &mut Rng, noise: u64, laps: u32) {
    const ROUTE: [(u8, u64); 3] = [(1, 2_500_000), (2, 41_000_000), (3, 700_000)];
    for _ in 0..laps {
        for (node, rest) in ROUTE {
            // Walking inputs between two gathers must not hide the loop.
            b.observe(&Intent::Steer { dir_x: 1, dir_z: 0 }, *at);
            *at += Duration::from_micros(rng.near(rest, noise));
            b.observe(&Intent::HarvestNode(node), *at);
        }
    }
}

#[test]
fn a_scripted_farming_route_is_audited_then_throttled_and_forgiven_after_real_play() {
    let mut rng = Rng(7);
    let mut at = Instant::now();
    let mut b = Behavior::default();
    farm(&mut b, &mut at, &mut rng, 100, 22);
    assert_eq!((b.score(), b.tier), (0, Tier::Clean));
    farm(&mut b, &mut at, &mut rng, 100, 13);
    assert_eq!((b.score(), b.tier), (30, Tier::Audited));
    farm(&mut b, &mut at, &mut rng, 100, 10);
    assert_eq!(b.tier, Tier::ShadowThrottled);
    // The same route walked by a person stops the evidence and heals the tier.
    farm(&mut b, &mut at, &mut rng, 90_000, 20);
    assert_eq!((b.score(), b.tier), (0, Tier::Clean));

    let mut person = Behavior::default();
    farm(&mut person, &mut at, &mut rng, 30_000, 400);
    assert_eq!((person.confidence, person.tier), (0, Tier::Clean));
}

#[test]
fn sixteen_unbroken_hours_ask_for_review_but_never_throttle_and_one_pause_resets_them() {
    let mut rng = Rng(11);
    let mut at = Instant::now();
    let mut b = Behavior::default();
    let hours = |b: &mut Behavior, at: &mut Instant, rng: &mut Rng, n: u64| {
        let end = *at + Duration::from_hours(n);
        while *at < end {
            *at += Duration::from_millis(3_000 + rng.below(80_000));
            b.observe(
                &Intent::HarvestNode(u8::try_from(rng.below(12)).unwrap()),
                *at,
            );
        }
    };
    hours(&mut b, &mut at, &mut rng, 15);
    assert_eq!(b.tier, Tier::Clean);
    hours(&mut b, &mut at, &mut rng, 30);
    assert_eq!(b.tier, Tier::Audited);
    // Steering keeps the profile alive, but two minutes without a choice is a rest.
    for _ in 0..13 {
        at += Duration::from_secs(10);
        b.observe(&Intent::Steer { dir_x: 1, dir_z: 0 }, at);
    }
    hours(&mut b, &mut at, &mut rng, 15);
    assert_eq!(b.tier, Tier::Clean);
}

#[tokio::test(start_paused = true)]
async fn craft_macros_over_http_share_the_evidence_and_throttled_grants_are_not_evenly_spaced() {
    let monitor = Monitor::default();
    let id = AccountId(3);
    for n in 0..140 {
        monitor.crafted(id, 7);
        assert!(n >= 124 || !monitor.muted(id));
        tokio::time::advance(Duration::from_millis(250)).await;
    }
    assert!(monitor.muted(id));
    let mut waits = std::collections::BTreeSet::new();
    let mut grants = Vec::new();
    for step in 0.. {
        if step % 25 == 0 {
            monitor.crafted(id, 7);
        }
        let now = Instant::now();
        if !monitor.backoff(id, now) {
            grants.push(now);
        }
        if grants.len() == 40 {
            break;
        }
        tokio::time::advance(Duration::from_millis(10)).await;
    }
    for pair in grants.windows(2) {
        let wait = pair[1] - pair[0];
        assert!(wait > Duration::from_secs(2) && wait <= Duration::from_millis(3010));
        waits.insert(wait);
    }
    assert!(waits.len() >= 8, "predictable gate {waits:?}");
}

#[test]
fn rolling_sums_equal_a_full_rescan_after_every_replacement() {
    let mut rng = Rng(99);
    let mut gaps = Gaps::default();
    let mut naive = std::collections::VecDeque::new();
    for n in 0..5_000 {
        let limit = [12_000, 1_000_001, 9_000, 200][n / 1250];
        let us = u32::try_from(rng.below(limit)).unwrap();
        gaps.push(us);
        naive.push_back(u64::from(us));
        if naive.len() > 32 {
            naive.pop_front();
        }
        let len = naive.len() as u64;
        let sum: u64 = naive.iter().sum();
        let squares: u64 = naive.iter().map(|v| v * v).sum();
        let short = naive.iter().filter(|&&v| v < 10_000).count() as u64;
        assert_eq!(
            gaps.regular(),
            len >= 16 && sum < 10_000 * len && len * squares - sum * sum < 1_000_000 * len * len
        );
        assert_eq!(gaps.rapid(), len >= 16 && short * 10 >= len * 9);
        assert_eq!(gaps.spread(), sum >= 250 * len);
    }
}
