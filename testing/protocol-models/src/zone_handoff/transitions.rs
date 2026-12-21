//! Handoff transitions and the properties checked on the reachable states.

use super::Action::{
    Advance, Challenge, Craft, Credit, Disconnect, Join, Ready, Reconnect, Respawn, Timeout,
    Victory,
};
use super::{
    Action, AliveFree, CRAFTS, DefeatedCooldown, Disconnected, Fault, FreeWorld, Handoff, InBattle,
    InPlacement, Reserved, State,
};
use stateright::{Model, Property};

impl Handoff {
    // Check both possible outcomes of every grace period, even if a broken
    // transition silently rejects a reconnect or forgets to schedule expiry.
    fn recovery(&self, s: &State) -> bool {
        for (p, player) in s.players.iter().enumerate() {
            if let InPlacement(m) | InBattle(m) = *player {
                let mut offline = *s;
                offline.players[p] = Disconnected(m);
                if self.next_state(s, Disconnect(p)) != Some(offline) {
                    return false;
                }
            }
            let Disconnected(mob) = *player else { continue };
            let Reserved(id) = s.mobs[mob] else {
                return false;
            };
            let Some(b) = s.battles[id] else { return false };
            let mut scheduled = Vec::new();
            self.actions(s, &mut scheduled);
            if !scheduled.contains(&Reconnect(p)) || !scheduled.contains(&Timeout(id)) {
                return false;
            }
            let mut restored = *s;
            restored.players[p] = b.connected();
            if self.next_state(s, Reconnect(p)) != Some(restored) {
                return false;
            }
            let Some(expired) = self.next_state(s, Timeout(id)) else {
                return false;
            };
            if expired.mobs[mob] != AliveFree
                || expired.battles[id].is_some()
                || expired.ledgers != s.ledgers
                || (0..2).any(|i| b.units[i] != 0 && expired.players[i] != FreeWorld)
            {
                return false;
            }
        }
        true
    }
}

impl Model for Handoff {
    type State = State;
    type Action = Action;

    fn init_states(&self) -> Vec<State> {
        vec![State::initial()]
    }

    fn actions(&self, s: &State, out: &mut Vec<Action>) {
        // Invalid mutant states are terminal, so retries cannot overflow counters.
        if self.0 != Fault::None && (!s.exclusive() || !s.conserved()) {
            return;
        }
        for (p, player) in s.players.iter().enumerate() {
            for mob in 0..2 {
                out.extend([Challenge(p, mob), Join(p, mob)]);
            }
            match player {
                FreeWorld => {}
                Disconnected(_) => out.push(Reconnect(p)),
                _ => out.push(Disconnect(p)),
            }
            for lease in 0..s.next_lease {
                out.push(Credit(p, lease));
            }
            for tx_id in 0..2 {
                for recipe in 0..CRAFTS.len() {
                    out.push(Craft {
                        player: p,
                        tx_id,
                        recipe,
                    });
                }
            }
        }
        for (mob, status) in s.mobs.iter().enumerate() {
            match *status {
                AliveFree => {}
                DefeatedCooldown => out.push(Respawn(mob)),
                Reserved(id) if s.players.contains(&Disconnected(mob)) => out.push(Timeout(id)),
                Reserved(id) => out.extend([Ready(id), Advance(id), Victory(id)]),
            }
        }
    }

    fn next_state(&self, state: &State, action: Action) -> Option<State> {
        let mut s = *state;
        match action {
            Challenge(p, m) => s.reserve(p, m, self.0)?,
            Join(p, mob) => {
                let Reserved(id) = s.mobs[mob] else {
                    return None;
                };
                let b = s.battles[id].as_mut()?;
                if b.turn != 0
                    || s.players[p] != FreeWorld
                    || s.players.contains(&Disconnected(mob))
                {
                    return None;
                }
                b.units[p] += 1;
                s.players[p] = InPlacement(mob);
            }
            Ready(id) => {
                let b = s.battles[id].as_mut()?;
                if b.turn != 0 {
                    return None;
                }
                b.turn = 1;
                for (p, &count) in b.units.iter().enumerate() {
                    if count > 0 {
                        s.players[p] = InBattle(b.mob);
                    }
                }
            }
            Advance(id) => {
                let b = s.battles[id].as_mut()?;
                if b.turn != 1 {
                    return None;
                }
                b.turn += 1;
            }
            Disconnect(p) => {
                let (InPlacement(m) | InBattle(m)) = s.players[p] else {
                    return None;
                };
                s.players[p] = Disconnected(m);
            }
            Reconnect(p) => {
                let Disconnected(m) = s.players[p] else {
                    return None;
                };
                let Reserved(id) = s.mobs[m] else { return None };
                let b = s.battles[id].as_mut()?;
                if self.0 == Fault::DuplicateUnit {
                    b.units[p] += 1;
                }
                s.players[p] = b.connected();
            }
            Timeout(id) => s.release(id, false),
            Victory(id) => {
                if s.battles[id]?.turn == 0 {
                    return None;
                }
                s.release(id, true);
            }
            Respawn(m) => s.mobs[m] = AliveFree,
            Credit(p, id) => s.ledgers[p].credit(id, self.0)?,
            Craft {
                player,
                tx_id,
                recipe,
            } => s.ledgers[player].craft(tx_id, recipe, self.0)?,
        }
        Some(s)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("exclusive_lease_and_units", |_, s: &State| s.exclusive()),
            Property::always("restore_or_release", |model: &Self, s| model.recovery(s)),
            Property::always("escrow_conserved", |_, s: &State| s.conserved()),
            Property::sometimes("co_op_resume_point", |_, s: &State| {
                s.battles.iter().flatten().any(|b| {
                    b.turn == 2 && b.units == [1, 1] && s.players.contains(&Disconnected(b.mob))
                })
            }),
            Property::sometimes("two_active_leases", |_, s: &State| {
                s.battles.iter().flatten().filter(|b| b.turn > 0).count() == 2
            }),
            Property::sometimes("both_crafts", |_, s: &State| {
                s.ledgers.iter().any(|l| l.seals_spent == 3)
            }),
        ]
    }
}
