//! ADR-0012 handoff protocol. A lease is a fresh battle index, never a mob ID.
//! An expired party forfeits the fight. Timeout abstracts passage of the entire
//! reconnect grace period, assuming the room clock runs. Disconnected parties
//! are frozen. Victory records the eligible party before any credit delivery.
//!
//! ```yaml
//! sync_commit: null # Shared workspace changes are uncommitted.
//! tool: stateright 0.31.0
//! command: cargo test -p protocol-models zone_handoff -- --nocapture
//! bounds: 2 players, 2 Valdoria mobs, 3 lease generations, 2 craft keys per player, arbitrary retries
//! covered_files:
//!   - crates/sim-core/src/world/combat/patrol.rs::challenge_mob
//!   - crates/sim-core/src/world/combat/patrol.rs::CombatRoom
//!   - crates/auth/src/store/progression.rs::craft_recipe
//!   - docs/adr/ADR-0012-deep-tactics-coop-altars-and-formal-proofs.md
//! exclusions: Disk and network failures, receipt eviction, level rollover, combat arithmetic.
//! ```

mod transitions;

use stateright::{Checker, Model};

const LEASES: usize = 3;
const CRAFTS: [(u16, u16); 2] = [(1, 20), (2, 40)]; // Sun Charm and Bell Crest.
const XP: u16 = 45;
const KAMAS: u16 = 25;
// Exercise insufficient seals and insufficient kamas independently from tick zero.
const OPENING: [(u16, u16); 2] = [(0, 20), (1, 0)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Player {
    #[default]
    FreeWorld,
    InPlacement(usize),
    InBattle(usize),
    Disconnected(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Mob {
    #[default]
    AliveFree,
    Reserved(usize),
    DefeatedCooldown,
}

use Mob::{AliveFree, DefeatedCooldown, Reserved};
use Player::{Disconnected, FreeWorld, InBattle, InPlacement};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Battle {
    mob: usize,
    // Independent of the socket table so duplicate or orphaned units are observable.
    units: [u8; 2],
    turn: u8, // 0 placement, 1 first turn, 2 later turn
}

impl Battle {
    fn connected(self) -> Player {
        if self.turn == 0 {
            InPlacement(self.mob)
        } else {
            InBattle(self.mob)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Ledger {
    // Character-scoped bit sets. Rewards use server-minted lease IDs, followed
    // by two client craft keys. Either key may carry either recipe on retry.
    victories: u8,
    credited_leases: u8,
    tx_ids: u8,
    unlocks: u8,
    xp: u16,
    seals: u16,
    seals_spent: u16,
    total_kamas: u16,
}

impl Ledger {
    fn credit(&mut self, lease: usize, fault: Fault) -> Option<()> {
        let tx = 1 << lease;
        if self.victories & tx == 0 || (fault != Fault::RepeatCredit && self.tx_ids & tx != 0) {
            return None;
        }
        self.tx_ids |= tx;
        self.credited_leases |= tx;
        self.xp += XP;
        self.seals += 1;
        self.total_kamas += KAMAS;
        Some(())
    }

    fn craft(&mut self, key: usize, recipe: usize, fault: Fault) -> Option<()> {
        let tx = 1 << (LEASES + key);
        let unlock = 1 << recipe;
        if fault != Fault::RepeatCraft && (self.tx_ids & tx != 0 || self.unlocks & unlock != 0) {
            return None;
        }
        let (seals, price) = CRAFTS[recipe];
        let remaining = self.seals.checked_sub(seals)?;
        self.total_kamas = self.total_kamas.checked_sub(price)?;
        self.seals = remaining;
        self.seals_spent += seals;
        self.tx_ids |= tx;
        self.unlocks |= unlock;
        Some(())
    }

    // Reconstruct earned and spent totals from unique receipts, independently
    // of the running balances. No subtraction in the conservation equations.
    fn conserved(&self, (initial_seals, initial_kamas): (u16, u16)) -> bool {
        let reward_ids = self.tx_ids & ((1 << LEASES) - 1);
        let wins = reward_ids.count_ones();
        let mut seals = 0;
        let mut kamas = 0;
        for (i, (cost, price)) in CRAFTS.iter().enumerate() {
            if self.unlocks & (1 << i) != 0 {
                seals += cost;
                kamas += price;
            }
        }
        self.credited_leases == reward_ids
            && (self.tx_ids >> LEASES).count_ones() == self.unlocks.count_ones()
            && reward_ids & !self.victories == 0
            && u32::from(self.xp) == wins * u32::from(XP)
            && self.seals_spent == seals
            && u32::from(self.seals) + u32::from(seals) == wins + u32::from(initial_seals)
            && u32::from(self.total_kamas) + u32::from(kamas)
                == wins * u32::from(KAMAS) + u32::from(initial_kamas)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct State {
    players: [Player; 2],
    mobs: [Mob; 2],
    battles: [Option<Battle>; LEASES],
    next_lease: usize,
    ledgers: [Ledger; 2],
}

impl State {
    fn initial() -> Self {
        Self {
            ledgers: OPENING.map(|(seals, total_kamas)| Ledger {
                seals,
                total_kamas,
                ..Ledger::default()
            }),
            ..Self::default()
        }
    }

    fn conserved(&self) -> bool {
        self.ledgers
            .iter()
            .zip(OPENING)
            .all(|(ledger, opening)| ledger.conserved(opening))
    }

    fn exclusive(&self) -> bool {
        let mut members = [0; 2];
        for (lease, slot) in self.battles.iter().enumerate() {
            let Some(b) = slot else { continue };
            if self.mobs[b.mob] != Reserved(lease) || b.units == [0, 0] {
                return false;
            }
            for (p, count) in members.iter_mut().enumerate() {
                *count += b.units[p];
                if b.units[p] > 0
                    && self.players[p] != b.connected()
                    && self.players[p] != Disconnected(b.mob)
                {
                    return false;
                }
            }
        }
        self.mobs.iter().enumerate().all(|(m, mob)| match *mob {
            Reserved(id) => self.battles[id].is_some_and(|b| b.mob == m),
            _ => true,
        }) && members == self.players.map(|p| u8::from(p != FreeWorld))
    }

    fn release(&mut self, lease: usize, victory: bool) {
        if let Some(b) = self.battles[lease].take() {
            self.mobs[b.mob] = if victory { DefeatedCooldown } else { AliveFree };
            for (p, count) in b.units.into_iter().enumerate() {
                if count > 0 {
                    self.players[p] = FreeWorld;
                    if victory {
                        self.ledgers[p].victories |= 1 << lease;
                    }
                }
            }
        }
    }

    fn reserve(&mut self, p: usize, mob: usize, fault: Fault) -> Option<()> {
        if self.players[p] != FreeWorld || self.next_lease == LEASES {
            return None;
        }
        if self.mobs[mob] != AliveFree
            && !(fault == Fault::IgnoreLock && matches!(self.mobs[mob], Reserved(_)))
        {
            return None;
        }
        let mut units = [0; 2];
        units[p] = 1;
        self.battles[self.next_lease] = Some(Battle {
            mob,
            units,
            turn: 0,
        });
        self.mobs[mob] = Reserved(self.next_lease);
        self.players[p] = InPlacement(mob);
        self.next_lease += 1;
        Some(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Challenge(usize, usize),
    Join(usize, usize),
    Ready(usize),
    Advance(usize),
    Disconnect(usize),
    Reconnect(usize),
    Timeout(usize),
    Victory(usize),
    Respawn(usize),
    Credit(usize, usize),
    Craft {
        player: usize,
        tx_id: usize,
        recipe: usize,
    },
}

use Action::{Advance, Challenge, Craft, Credit, Disconnect, Join, Ready, Reconnect, Victory};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    None,
    IgnoreLock,
    DuplicateUnit,
    RepeatCredit,
    RepeatCraft,
}

struct Handoff(Fault);

#[test]
fn handoff_exhaustive() {
    let checker = Handoff(Fault::None).checker().spawn_bfs().join();
    checker.assert_properties();
    println!(
        "Zone handoff BFS: {} unique states, {} including repeats, 3 invariants, 3 reachability checks",
        checker.unique_state_count(),
        checker.state_count()
    );
}

fn counterexample(fault: Fault, property: &'static str, witness: &[Action]) {
    let checker = Handoff(fault).checker().spawn_bfs().join();
    // Replay the same prefix on the guarded protocol. The final request must
    // leave the ledger and roster untouched, including a valid reconnection.
    let guarded = Handoff(Fault::None);
    let Some((last, prefix)) = witness.split_last() else {
        panic!("empty witness")
    };
    let Some(before) = prefix
        .iter()
        .try_fold(State::initial(), |s, &a| guarded.next_state(&s, a))
    else {
        panic!("unreachable witness prefix")
    };
    let after = guarded.next_state(&before, *last).unwrap_or(before);
    assert_eq!(after.ledgers, before.ledgers);
    assert_eq!(after.battles, before.battles);
    assert!(after.exclusive());
    checker.assert_discovery(property, witness.to_vec());
    println!("{fault:?} violates {property}: {witness:?}");
}

#[test]
fn break_the_fix_competing_leases() {
    counterexample(
        Fault::IgnoreLock,
        "exclusive_lease_and_units",
        &[Challenge(0, 0), Challenge(1, 0)],
    );
}

#[test]
fn break_the_fix_duplicate_on_reconnect() {
    counterexample(
        Fault::DuplicateUnit,
        "exclusive_lease_and_units",
        &[
            Challenge(0, 0),
            Join(1, 0),
            Ready(0),
            Advance(0),
            Disconnect(1),
            Reconnect(1),
        ],
    );
}

#[test]
fn break_the_fix_replayed_credit() {
    counterexample(
        Fault::RepeatCredit,
        "escrow_conserved",
        &[
            Challenge(0, 0),
            Ready(0),
            Victory(0),
            Credit(0, 0),
            Credit(0, 0),
        ],
    );
}

#[test]
fn break_the_fix_replayed_craft() {
    // Two victories leave enough resources for the bad debit to succeed.
    let buy = Craft {
        player: 0,
        tx_id: 0,
        recipe: 0,
    };
    counterexample(
        Fault::RepeatCraft,
        "escrow_conserved",
        &[
            Challenge(0, 0),
            Ready(0),
            Victory(0),
            Credit(0, 0),
            Challenge(0, 1),
            Ready(1),
            Victory(1),
            Credit(0, 1),
            buy,
            buy,
        ],
    );
}

/// Put a hero beside the marker of the first pack, wherever the map has it now.
fn meet(world: &mut bevy_ecs::world::World, id: kernel::CharId) {
    let marker = world.resource::<sim_core::CombatRoom>().mobs()[0].pos;
    let mut heroes = world.query::<(&sim_core::ActorIdentity, &mut sim_core::WorldTransform)>();
    for (_, mut hero) in heroes.iter_mut(world).filter(|h| h.0.char_id == id) {
        hero.pos = marker;
    }
}

/// Replay the competing challenges and co-op reconnect on the real patrol clock.
#[test]
fn live_room_rejects_second_lease_and_restores_exact_party() -> Result<(), &'static str> {
    use kernel::{CharId, ClassId};
    use sim_core::{
        BattleAction::{CombatEndTurn, CombatReady},
        CombatRoom, add_free_player, challenge_mob, join_battle, remove_free_player,
        spawn_valdoria_world, step_free_world,
    };

    let (leader, ally) = (CharId(1), CharId(2));
    let mut world = spawn_valdoria_world();
    for player in [leader, ally] {
        add_free_player(&mut world, player, "Hero".into(), ClassId::AEGISWARDEN);
        meet(&mut world, player);
    }
    challenge_mob(&mut world, leader, 0, 1)?;
    assert_eq!(
        challenge_mob(&mut world, ally, 0, 1),
        Err("combat_unavailable")
    );
    join_battle(&mut world, ally, 0, 1)?;
    let room = world.resource_mut::<CombatRoom>().into_inner();
    let round_two = room
        .battle(leader)
        .ok_or("lost lease")?
        .after_for(leader, CombatReady)?
        .after_for(leader, CombatEndTurn)?
        .after_for(ally, CombatEndTurn)?;
    assert_eq!(round_two.turn(), 2);
    room.commit(round_two.clone());

    remove_free_player(&mut world, ally);
    step_free_world(&mut world, 29_999);
    add_free_player(&mut world, ally, "Hero".into(), ClassId::AEGISWARDEN);
    step_free_world(&mut world, 1);
    for player in [leader, ally] {
        assert_eq!(
            world.resource::<CombatRoom>().battle(player),
            Some(&round_two)
        );
    }

    // A reconnect must cancel only that character's timer.
    remove_free_player(&mut world, leader);
    remove_free_player(&mut world, ally);
    step_free_world(&mut world, 29_999);
    add_free_player(&mut world, leader, "Hero".into(), ClassId::AEGISWARDEN);
    assert_eq!(
        world.resource::<CombatRoom>().battle(leader),
        Some(&round_two)
    );
    step_free_world(&mut world, 1);
    let room = world.resource::<CombatRoom>();
    assert!(room.battle(leader).is_none() && room.battle(ally).is_none());
    let mob = room.mobs()[0];
    assert!(mob.alive && !mob.in_combat);
    meet(&mut world, leader);
    challenge_mob(&mut world, leader, 0, 1)
}
