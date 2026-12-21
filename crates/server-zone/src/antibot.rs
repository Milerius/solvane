//! Bounded behavioral evidence per regional account. Only reversible spam
//! controls consult the tier. Movement, combat legality and loot remain native.
//!
//! Nothing here may accuse a person. Evidence needs a pattern no hand produces,
//! fades as soon as it stops, and never bans. The player is not told, and
//! neither is an unauthenticated reader of `/health` in production.
#[path = "antibot/signals.rs"]
mod signals;

use crate::aoi::hash::Index;
use kernel::AccountId;
use proto::WorldClientIntent as Intent;
pub(crate) use signals::Act;
use signals::{Gaps, Moves, Routine};
use std::{
    hash::{BuildHasher, RandomState},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::time::Instant;

const EXPIRE: Duration = Duration::from_secs(120);
/// Deliberate input with no two-minute pause for this long is a shift, not a sitting.
const VIGIL: Duration = Duration::from_hours(16);

#[derive(Default)]
pub(super) struct Behavior {
    last: Option<Instant>,
    gaps: Gaps,
    moves: Moves,
    moving: bool,
    target: Option<Act>,
    streak: u8,
    routine: Routine,
    acted: Option<Instant>,
    awake: Option<Instant>,
    tier: Tier,
    confidence: u8,
    last_harvest: Option<Instant>,
}

fn micros(from: Instant, to: Instant, limit: Duration) -> u32 {
    let gap = to.saturating_duration_since(from).min(limit);
    u32::try_from(gap.as_micros()).unwrap_or(u32::MAX)
}

impl Behavior {
    pub(super) fn observe(&mut self, input: &Intent, arrival: Instant) {
        self.moving = false;
        if matches!(input, Intent::Ping { .. } | Intent::Join { .. }) {
            return;
        }
        self.expire(arrival);
        if matches!(
            input,
            Intent::MoveTo { .. }
                | Intent::Steer { .. }
                | Intent::WarpWaystone(_)
                | Intent::TravelDawnbreak { .. }
                | Intent::ToggleSkiff
                | Intent::ToggleShrineDoor
        ) {
            self.moves.push();
            self.moving = true;
        }
        self.record(Act::of(input), arrival);
    }

    fn expire(&mut self, arrival: Instant) {
        if self
            .last
            .is_some_and(|last| arrival.saturating_duration_since(last) >= EXPIRE)
        {
            *self = Self::default();
        }
    }

    fn record(&mut self, act: Option<Act>, arrival: Instant) {
        if let Some(last) = self.last.replace(arrival) {
            self.gaps
                .push(micros(last, arrival, Duration::from_secs(1)));
        }
        let target = act.filter(|a| a.aimed());
        self.streak = if target.is_some() && self.target == target {
            self.streak.saturating_add(1)
        } else {
            u8::from(target.is_some())
        };
        self.target = target;
        let deliberate = act.filter(|a| a.deliberate());
        if let Some(act) = deliberate {
            match self.acted.replace(arrival) {
                Some(at) if arrival.saturating_duration_since(at) < EXPIRE => {
                    self.routine.push(micros(at, arrival, EXPIRE), act);
                }
                _ => self.awake = Some(arrival),
            }
        }
        self.evaluate(deliberate.is_some(), arrival);
    }

    pub(super) fn rejected(&mut self, reason: &str) {
        if self.moving
            && matches!(
                reason,
                "world_out_of_bounds" | "travel_too_far" | "impossible_speed" | "teleport"
            )
        {
            self.moves.deny();
        }
    }

    fn repeated(&self) -> bool {
        self.streak >= 12
    }

    pub(super) fn score(&self) -> u8 {
        30 * u8::from(self.gaps.regular() || self.routine.scripted())
            + 40 * u8::from(self.moves.mostly_denied())
            + 30 * u8::from(self.repeated())
    }

    // The diagnostic remains compatible with 27B. Sustained and independent
    // evidence is required for a throttle, even when the raw score is high.
    fn evaluate(&mut self, deliberate: bool, arrival: Instant) {
        let impossible = self.moves.impossible();
        // A single packet burst, retries and routine steer refreshes cannot
        // sanction a player. Only fresh, comparable discretionary loops count.
        let corroborated = self.gaps.rapid()
            && (impossible || self.repeated() && self.gaps.regular() && self.gaps.spread());
        let vigil = self
            .awake
            .is_some_and(|at| arrival.saturating_duration_since(at) >= VIGIL);
        self.confidence = if corroborated {
            self.confidence.saturating_add(5).min(100)
        } else if self.routine.scripted() {
            // Walking between two scripted steps neither adds nor forgives.
            self.confidence
                .saturating_add(u8::from(deliberate))
                .min(100)
        } else if vigil && self.confidence < 35 {
            // Endurance alone asks for a human reviewer. It cannot throttle.
            self.confidence + u8::from(deliberate)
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
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum Tier {
    #[default]
    Clean,
    Audited,
    ShadowThrottled,
}

#[derive(Default)]
struct Profiles {
    accounts: Index<AccountId, Behavior>,
    last_sweep: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Monitor {
    profiles: Mutex<Profiles>,
    pub audited: AtomicU64,
    pub throttled: AtomicU64,
    salt: RandomState,
}

impl Monitor {
    pub fn observe(&self, owner: AccountId, intent: &Intent, at: Instant) {
        if !matches!(intent, Intent::Join { .. } | Intent::Ping { .. }) {
            self.update(owner, at, |b| b.observe(intent, at));
        }
    }

    /// Orders placed over HTTP or an RPC stream never pass the intent path.
    pub fn crafted(&self, owner: AccountId, station: u8) {
        let at = Instant::now();
        self.update(owner, at, |b| {
            b.moving = false;
            b.expire(at);
            b.record(Some(Act::Craft(station)), at);
        });
    }

    fn update(&self, owner: AccountId, at: Instant, record: impl FnOnce(&mut Behavior)) {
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
        record(b);
        let (counter, verdict) = match (prior, b.tier) {
            (Tier::Clean, Tier::Audited) => (&self.audited, "audited"),
            (Tier::Audited, Tier::ShadowThrottled) => (&self.throttled, "throttled"),
            _ => return,
        };
        counter.fetch_add(1, Ordering::Relaxed);
        let score = b.score();
        // Never hold the shared monitor while the operator log blocks.
        drop(profiles);
        eprintln!("antibot: account {} {verdict}, score {score}", owner.0);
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
        // A fixed gate is a fingerprint: grants spaced exactly three seconds
        // apart announce the throttle. Draw each wait once from a process key.
        let wait = 2001 + self.salt.hash_one((owner, b.last_harvest)) % 1000;
        if b.last_harvest
            .is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(wait))
        {
            return true;
        }
        b.last_harvest = Some(now);
        false
    }
}

#[cfg(test)]
#[path = "antibot/tests.rs"]
mod tests;
