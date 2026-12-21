//! Bounded behavioral evidence per regional account. Only reversible spam
//! controls consult the tier. Movement, combat legality and loot remain native.

use kernel::AccountId;
use proto::WorldClientIntent as Intent;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::time::Instant;

#[derive(Default)]
pub(super) struct Behavior {
    last: Option<Instant>,
    gaps: VecDeque<u64>,
    movement: VecDeque<bool>,
    moving: bool,
    target: Option<(u8, i32, i32)>,
    streak: u8,
    score: u8,
    regular: bool,
    tier: Tier,
    confidence: u8,
    last_harvest: Option<Instant>,
}

fn push<T>(samples: &mut VecDeque<T>, value: T) {
    if samples.len() == 32 {
        samples.pop_front();
    }
    samples.push_back(value);
}

impl Behavior {
    pub(super) fn observe(&mut self, input: &Intent, arrival: Instant) {
        self.moving = false;
        if matches!(input, Intent::Ping { .. } | Intent::Join { .. }) {
            return;
        }
        if self
            .last
            .is_some_and(|last| arrival.saturating_duration_since(last) >= EXPIRE)
        {
            *self = Self::default();
        }
        if let Some(last) = self.last.replace(arrival) {
            let us = arrival
                .saturating_duration_since(last)
                .as_micros()
                .min(1_000_000);
            push(&mut self.gaps, u64::try_from(us).unwrap_or_default());
        }
        if matches!(
            input,
            Intent::MoveTo { .. }
                | Intent::Steer { .. }
                | Intent::WarpWaystone(_)
                | Intent::TravelDawnbreak { .. }
                | Intent::ToggleSkiff
                | Intent::ToggleShrineDoor
        ) {
            push(&mut self.movement, false);
            self.moving = true;
        }
        let target = match *input {
            Intent::MoveTo { x_mm, z_mm } => {
                Some((0, x_mm.div_euclid(1000), z_mm.div_euclid(1000)))
            }
            Intent::CombatCast { gx, gz, .. }
            | Intent::CombatMove { gx, gz }
            | Intent::CombatPlace { gx, gz } => Some((1, i32::from(gx), i32::from(gz))),
            Intent::HarvestNode(node) => Some((2, i32::from(node), 0)),
            Intent::UseWorkshop(station) => Some((3, i32::from(station), 0)),
            Intent::TriggerEmote(kind) => Some((4, kind as i32, 0)),
            // A held direction on a 144 Hz client can be perfectly periodic.
            // Cadence alone may raise diagnostics, never the macro streak.
            _ => None,
        };
        self.streak = if target.is_some() && self.target == target {
            self.streak.saturating_add(1)
        } else {
            u8::from(target.is_some())
        };
        self.target = target;
        self.update_score();
        self.evaluate();
    }

    pub(super) fn rejected(&mut self, reason: &str) {
        if self.moving
            && matches!(
                reason,
                "world_out_of_bounds" | "travel_too_far" | "impossible_speed" | "teleport"
            )
            && let Some(last) = self.movement.back_mut()
        {
            *last = true;
            self.update_score();
        }
    }

    pub(super) fn score(&self) -> u8 {
        self.score
    }

    // The diagnostic remains compatible with 27B. Sustained and independent
    // evidence is required for a throttle, even when the raw score is high.
    fn evaluate(&mut self) {
        let n = self.gaps.len();
        let burst = self.gaps.iter().filter(|&&v| v < 10_000).count();
        let repeated = self.streak >= 12;
        let impossible = self.movement.iter().filter(|&&bad| bad).count() >= 10;
        let regular = self.regular;
        // A single packet burst, retries and routine steer refreshes cannot
        // sanction a player. Only fresh, comparable discretionary loops count.
        let corroborated = n >= 16
            && burst * 10 >= n * 9
            && (impossible || repeated && regular)
            && (impossible || self.gaps.iter().sum::<u64>() >= 250 * n as u64);
        self.confidence = if corroborated {
            self.confidence.saturating_add(5).min(100)
        } else {
            self.confidence.saturating_sub(3)
        };
        self.tier = match (self.tier, self.confidence) {
            (Tier::Clean, 30..) | (Tier::ShadowThrottled, 0..=35) => Tier::Audited,
            (Tier::Audited, 60..) => Tier::ShadowThrottled,
            (Tier::Audited, 0..=10) => Tier::Clean,
            (tier, _) => tier,
        };
    }

    // Recompute just the changed account.
    fn update_score(&mut self) {
        // Population variance below (1 ms)^2 with a sub-10 ms mean. The
        // samples and sum of squares are bounded before multiplication.
        let n = self.gaps.len() as u64;
        let sum: u64 = self.gaps.iter().sum();
        let squares: u64 = self.gaps.iter().map(|&v| v * v).sum();
        let cadence = n >= 16 && sum < 10_000 * n && n * squares - sum * sum < 1_000_000 * n * n;
        self.regular = cadence;
        let impossible = self.movement.len() >= 10
            && self.movement.iter().filter(|&&rejected| rejected).count() * 2
                >= self.movement.len();
        self.score =
            30 * u8::from(cadence) + 40 * u8::from(impossible) + 30 * u8::from(self.streak >= 12);
    }
}

const EXPIRE: Duration = Duration::from_secs(120);

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum Tier {
    #[default]
    Clean,
    Audited,
    ShadowThrottled,
}

#[derive(Default)]
struct Profiles {
    accounts: BTreeMap<AccountId, Behavior>,
    last_sweep: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Monitor {
    profiles: Mutex<Profiles>,
    pub audited: AtomicU64,
    pub throttled: AtomicU64,
}

impl Monitor {
    pub fn observe(&self, owner: AccountId, intent: &Intent, at: Instant) {
        if matches!(intent, Intent::Join { .. } | Intent::Ping { .. }) {
            return;
        }
        let Ok(mut profiles) = self.profiles.lock() else {
            return;
        };
        if profiles
            .last_sweep
            .is_none_or(|t| at.saturating_duration_since(t) >= EXPIRE)
        {
            profiles.accounts.retain(|_, b| {
                b.last
                    .is_some_and(|t| at.saturating_duration_since(t) < EXPIRE)
            });
            profiles.last_sweep = Some(at);
        }
        if profiles.accounts.len() >= 8192 && !profiles.accounts.contains_key(&owner) {
            return;
        }
        let b = profiles.accounts.entry(owner).or_default();
        let prior = b.tier;
        b.observe(intent, at);
        match (prior, b.tier) {
            (Tier::Clean, Tier::Audited) => {
                self.audited.fetch_add(1, Ordering::Relaxed);
            }
            (Tier::Audited, Tier::ShadowThrottled) => {
                self.throttled.fetch_add(1, Ordering::Relaxed);
            }
            _ => {}
        }
    }

    pub fn rejected(&self, owner: AccountId, reason: &str) {
        if let Ok(mut profiles) = self.profiles.lock()
            && let Some(b) = profiles.accounts.get_mut(&owner)
        {
            b.rejected(reason);
        }
    }

    pub fn highest(&self) -> u8 {
        self.profiles
            .lock()
            .ok()
            .and_then(|p| {
                p.accounts
                    .values()
                    .filter(|b| b.last.is_some_and(|t| t.elapsed() < EXPIRE))
                    .map(Behavior::score)
                    .max()
            })
            .unwrap_or_default()
    }

    pub fn muted(&self, owner: AccountId) -> bool {
        self.profiles.lock().is_ok_and(|p| {
            p.accounts.get(&owner).is_some_and(|b| {
                b.tier == Tier::ShadowThrottled && b.last.is_some_and(|t| t.elapsed() < EXPIRE)
            })
        })
    }

    pub fn backoff(&self, owner: AccountId, now: Instant) -> bool {
        let Ok(mut p) = self.profiles.lock() else {
            return false;
        };
        let Some(b) = p.accounts.get_mut(&owner) else {
            return false;
        };
        if b.tier != Tier::ShadowThrottled
            || b.last
                .is_none_or(|t| now.saturating_duration_since(t) >= EXPIRE)
        {
            return false;
        }
        if b.last_harvest
            .is_some_and(|t| now.saturating_duration_since(t) < Duration::from_secs(3))
        {
            return true;
        }
        b.last_harvest = Some(now);
        false
    }
}

#[cfg(test)]
mod tests {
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
}
