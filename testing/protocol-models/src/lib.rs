//! Exhaustive `stateright` distributed protocol models for authoritative combat and Free-World sessions.

use stateright::{Model, Property};
mod auth_revocation_and_hotreload;
mod chart;
mod combat_lifecycle_v2;
mod dungeon_walkable_rooms;
mod paperdoll_craft_economy;
pub use chart::{Report, verify};

/// Networked combat turn state with packet retry, disconnect, and reconnect.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CombatTurnState {
    /// Current turn owner (`0` = hero, `1` = enemy).
    pub active_side: u8,
    /// Hero's remaining AP (`0..=6`).
    pub hero_ap: u8,
    /// Last accepted client command sequence ID on server (idempotency guard).
    pub server_last_seq: u8,
    /// Next sequence ID the client will mint.
    pub client_next_seq: u8,
    /// Total spells applied on the server (used to detect duplicate execution).
    pub casts_applied: u8,
    /// Distinct cast intents originated by client.
    pub casts_requested: u8,
    /// Whether client socket is currently disconnected.
    pub disconnected: bool,
    /// Pending network packet `(seq, is_end_turn)`, modeling at-least-once retry.
    pub in_flight: Option<(u8, bool)>,
}

/// Actions in the distributed combat turn model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CombatTurnAction {
    /// Client sends a 2-AP cast intent.
    ClientSendCast,
    /// Client sends an `EndTurn` intent.
    ClientSendEndTurn,
    /// Network duplicates/redelivers the in-flight packet.
    DeliverPacket,
    /// Network drops the in-flight packet and disconnects client.
    DropAndDisconnect,
    /// Client reconnects and syncs authoritative server state.
    ReconnectSync,
    /// Server runs deterministic enemy turn and hands turn back to hero.
    EnemyTurnComplete,
}

/// Exhaustive Stateright model checking idempotent combat intent delivery.
#[derive(Debug, Clone)]
pub struct CombatTurnModel {
    /// Whether the server enforces `seq > server_last_seq` (disable to verify break-the-fix!).
    pub enforce_idempotency: bool,
    /// Small finite sequence bound to keep BFS instant and exhaustive.
    pub max_seq: u8,
}

impl Default for CombatTurnModel {
    fn default() -> Self {
        Self {
            enforce_idempotency: true,
            max_seq: 3,
        }
    }
}

impl Model for CombatTurnModel {
    type State = CombatTurnState;
    type Action = CombatTurnAction;

    fn init_states(&self) -> Vec<Self::State> {
        vec![CombatTurnState {
            active_side: 0,
            hero_ap: 6,
            server_last_seq: 0,
            client_next_seq: 1,
            casts_applied: 0,
            casts_requested: 0,
            disconnected: false,
            in_flight: None,
        }]
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        if state.disconnected {
            actions.push(CombatTurnAction::ReconnectSync);
            return;
        }
        if state.in_flight.is_some() {
            actions.push(CombatTurnAction::DeliverPacket);
            actions.push(CombatTurnAction::DropAndDisconnect);
        }
        if state.active_side == 0
            && state.in_flight.is_none()
            && state.client_next_seq <= self.max_seq
        {
            if state.hero_ap >= 2 {
                actions.push(CombatTurnAction::ClientSendCast);
            }
            actions.push(CombatTurnAction::ClientSendEndTurn);
        }
        if state.active_side == 1 && state.in_flight.is_none() {
            actions.push(CombatTurnAction::EnemyTurnComplete);
        }
    }

    fn next_state(&self, last: &Self::State, action: Self::Action) -> Option<Self::State> {
        let mut s = last.clone();
        match action {
            CombatTurnAction::ClientSendCast => {
                let seq = s.client_next_seq;
                s.client_next_seq += 1;
                s.casts_requested += 1;
                s.in_flight = Some((seq, false));
            }
            CombatTurnAction::ClientSendEndTurn => {
                let seq = s.client_next_seq;
                s.client_next_seq += 1;
                s.in_flight = Some((seq, true));
            }
            CombatTurnAction::DeliverPacket => {
                let (seq, is_end) = s.in_flight?;
                let duplicate = self.enforce_idempotency && seq <= s.server_last_seq;
                if !duplicate && s.active_side == 0 {
                    s.server_last_seq = seq;
                    if is_end {
                        s.active_side = 1;
                        s.in_flight = None;
                    } else if s.hero_ap >= 2 {
                        s.hero_ap -= 2;
                        s.casts_applied += 1;
                        // Keep packet in flight once to test duplicate retry delivery
                    }
                } else {
                    s.in_flight = None;
                }
            }
            CombatTurnAction::DropAndDisconnect => {
                s.disconnected = true;
            }
            CombatTurnAction::ReconnectSync => {
                s.disconnected = false;
                // The next socket has its own sequence watermark. The old
                // transport's pending packet is discarded on resync.
                s.server_last_seq = 0;
                s.in_flight = None;
            }
            CombatTurnAction::EnemyTurnComplete => {
                s.active_side = 0;
                s.hero_ap = 6;
            }
        }
        Some(s)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("no_double_cast_on_retry", |_, s: &CombatTurnState| {
                s.casts_applied <= s.casts_requested
            }),
            Property::always("ap_within_bounds", |_, s: &CombatTurnState| s.hero_ap <= 6),
        ]
    }
}

/// Operator-readable coarse state label for Mermaid statechart rendering.
pub fn operator_state_label(s: &CombatTurnState) -> &'static str {
    if s.disconnected {
        "Client disconnected"
    } else if s.active_side == 1 {
        "Enemy turn resolving"
    } else if s.in_flight.is_some() {
        "Hero intent in flight"
    } else {
        "Hero turn ready"
    }
}

/// Generates a coarse, operator-readable Mermaid statechart and report by exploring `model`.
pub fn build_statechart_report(model: &CombatTurnModel) -> (String, String) {
    let report = chart::check(model);
    (report.chart, report.summary)
}

fn node_id(label: &str) -> &'static str {
    match label {
        "Client disconnected" => "Disconnected",
        "Enemy turn resolving" => "EnemyTurn",
        "Hero intent in flight" => "IntentInFlight",
        _ => "HeroReady",
    }
}

fn action_label(act: CombatTurnAction) -> &'static str {
    match act {
        CombatTurnAction::ClientSendCast => "send cast intent",
        CombatTurnAction::ClientSendEndTurn => "send end turn",
        CombatTurnAction::DeliverPacket => "server processes packet",
        CombatTurnAction::DropAndDisconnect => "network drop",
        CombatTurnAction::ReconnectSync => "reconnect and resync",
        CombatTurnAction::EnemyTurnComplete => "enemy turn ends",
    }
}

pub mod continent_model;
pub mod gameplay_model;

#[cfg(test)]
mod free_world;
#[cfg(test)]
mod zone_handoff;

#[cfg(test)]
mod tests {
    use super::*;
    use stateright::Checker;

    #[test]
    fn tier_three_invariants_and_witnesses() {
        for name in [
            "auth_revocation_and_hotreload",
            "combat_lifecycle_v2",
            "dungeon_walkable_rooms",
            "paperdoll_craft_economy",
        ] {
            let report = verify(name).unwrap();
            assert!(report.passed, "{}", report.summary);
        }
    }

    #[test]
    fn combat_turn_protocol_passes_exhaustively() {
        let checker = CombatTurnModel::default().checker().spawn_bfs().join();
        checker.assert_properties();
        assert!(checker.unique_state_count() > 20);
    }

    #[test]
    fn break_the_fix_dropping_idempotency_guard_fails_loud() {
        let broken = CombatTurnModel {
            enforce_idempotency: false,
            max_seq: 3,
        };
        let checker = broken.checker().spawn_bfs().join();
        assert!(
            checker.discovery("no_double_cast_on_retry").is_some(),
            "expected counterexample when idempotency guard is disabled"
        );
    }

    #[test]
    fn free_world_session_invariants() {
        let checker = free_world::Room::new(free_world::Fault::None)
            .checker()
            .spawn_bfs()
            .join();
        checker.assert_properties();
        println!(
            "Valdoria session states explored: {}",
            checker.unique_state_count()
        );
        assert!(checker.unique_state_count() > 100);
    }

    #[test]
    fn free_world_break_the_fix_finds_each_counterexample() {
        use free_world::Fault;
        for (fault, property) in [
            (Fault::AcceptRetry, "monotonic_session_sequence"),
            (Fault::AdmitOverflow, "bounded_membership"),
            (Fault::SkipCollision, "legal_position_transition"),
        ] {
            let checker = free_world::Room::new(fault).checker().spawn_bfs().join();
            assert!(
                checker.discovery(property).is_some(),
                "no counterexample for {property}"
            );
        }
    }
}
