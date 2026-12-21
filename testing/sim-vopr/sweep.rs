//! Deterministic two-seat patrols. All time, transport and treasury state is local.
#![forbid(unsafe_code)]

mod invariants;
mod network;

use bevy_ecs::world::World;
use invariants::Ledger;
use kernel::{CellCoord, CharId, ClassId, Team};
use network::{Network, Random, Traffic};
use proto::{Deployment, TacticalIntent::Deploy, WorldClientIntent as Intent};
use sim_core::{
    ActiveBattle, ActorIdentity, BattleAction as Action, BattlePhase, BattlePreview, BattleStatus,
    CombatLease, CombatRoom, EncounterBinding, HeroStats, TileMark, WorldTransform,
    add_free_player, challenge_mob, commit_encounter, join_battle, player_state,
    remove_free_player, set_player_steering, spawn_valdoria_world, step_free_world,
};

type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;
const IDS: [CharId; 2] = [CharId(101), CharId(102)];
const MOB: u8 = 1;

#[derive(Default, Debug, PartialEq, Eq)]
struct Trace {
    ticks: u32,
    hits: u32,
    stale: u32,
    casts: u32,
    timeouts: u32,
    expired: bool,
    victory: bool,
    snapshots: Vec<Vec<u8>>,
}

struct Run {
    world: World,
    net: Network,
    rng: Random,
    ledger: Ledger,
    trace: Trace,
}

fn connect(world: &mut World, id: CharId) {
    add_free_player(world, id, format!("Mage{}", id.0), ClassId::RIFTWEAVER);
}

fn ready(b: &ActiveBattle) -> Intent {
    Intent::Tactics(Deploy(b.battle_id(), b.pack().revision, Deployment::Ready))
}

fn choose(b: &ActiveBattle) -> Check<Intent> {
    let actor = b.units()[usize::from(b.active_unit())];
    let spell = actor.equipped_spell(0).ok_or("missing bolt")?;
    if actor.ap < spell.ap_cost {
        return Ok(Intent::CombatEndTurn);
    }
    let enemies = b
        .units()
        .iter()
        .filter(|u| u.team == Team::Enemy && u.hp > 0);
    let aim = BattlePreview::for_view(b, Some(spell));
    if let Some(target) = enemies
        .clone()
        .find(|u| aim.mark(u.pos) == TileMark::SpellValidTarget)
    {
        return Ok(Intent::CombatCast {
            spell_slot: 0,
            gx: target.pos.x.try_into()?,
            gz: target.pos.y.try_into()?,
        });
    }
    let moves = BattlePreview::for_view(b, None);
    let cell = (0..169)
        .map(|p| CellCoord::new(p % 13, p / 13))
        .filter(|&p| moves.mark(p) == TileMark::MoveReachable)
        .min_by_key(|p| {
            enemies
                .clone()
                .map(|u| u.pos.x.abs_diff(p.x) + u.pos.y.abs_diff(p.y))
                .min()
        });
    match cell {
        Some(p) => Ok(Intent::CombatMove {
            gx: p.x.try_into()?,
            gz: p.y.try_into()?,
        }),
        None => Ok(Intent::CombatEndTurn),
    }
}

impl Run {
    fn new(seed: u64) -> Self {
        let mut world = spawn_valdoria_world();
        world.resource_mut::<CombatRoom>().independent_seats();
        for id in IDS {
            connect(&mut world, id);
        }
        Self {
            world,
            net: Network::new(seed),
            rng: Random(seed ^ 0xabcd),
            ledger: Ledger::new(),
            trace: Trace::default(),
        }
    }

    fn battle(&self) -> Check<&ActiveBattle> {
        self.world
            .resource::<CombatRoom>()
            .reservation(MOB)
            .ok_or("no patrol".into())
    }

    fn dispatch(&mut self, peer: usize, intent: Intent) -> Check {
        let id = IDS[peer];
        if let Intent::Steer { dir_x, dir_z } = intent {
            if self.world.resource::<CombatRoom>().battle(id).is_none() {
                set_player_steering(&mut self.world, id, dir_x, dir_z);
            }
            return Ok(());
        }
        let Some(b) = self.world.resource::<CombatRoom>().battle(id) else {
            return Ok(());
        };
        let action = match intent {
            Intent::Tactics(Deploy(key, revision, Deployment::Ready)) => {
                // Mirror the stamped branch of server-zone world_room/lobby.rs.
                if (b.battle_id(), b.pack().revision, b.phase())
                    != (key, revision, BattlePhase::Placement)
                {
                    self.trace.stale += 1;
                    return Ok(());
                }
                Action::CombatReady
            }
            Intent::CombatCast { spell_slot, gx, gz } => Action::CombatCast {
                spell_slot,
                target: CellCoord::new(gx.into(), gz.into()),
            },
            Intent::CombatMove { gx, gz } => {
                Action::CombatMove(CellCoord::new(gx.into(), gz.into()))
            }
            Intent::CombatEndTurn => Action::CombatEndTurn,
            _ => return Err("unhandled test intent".into()),
        };
        let result = b.after_for(id, action);
        if b.phase() == BattlePhase::Active
            && b.units()[usize::from(b.active_unit())].owner != Some(id)
        {
            assert!(result.is_err(), "non-owner acted");
        }
        if let Ok(next) = result {
            self.trace.casts += u32::from(matches!(action, Action::CombatCast { .. }));
            self.commit(id, next)?;
        }
        Ok(())
    }

    fn commit(&mut self, id: CharId, next: ActiveBattle) -> Check {
        self.trace.hits += invariants::damage(self.battle()?, &next);
        self.trace.snapshots.push(invariants::snapshot(&next, id)?);
        if let BattleStatus::Victory(loot) = next.status() {
            assert!(!self.trace.victory);
            self.trace.victory = true;
            self.ledger.settle(&next, loot.kamas_gained);
            self.ledger.settle(&next, loot.kamas_gained);
            assert!(next.after_for(id, Action::CombatEndTurn).is_err());
        }
        commit_encounter(&mut self.world, next);
        Ok(())
    }

    fn tick(&mut self, ms: u16) -> Check {
        self.trace.ticks += 1;
        for (peer, intent) in self.net.receive()? {
            self.dispatch(peer, intent)?;
        }
        step_free_world(&mut self.world, ms);
        for (id, action) in self.world.resource::<CombatRoom>().due() {
            match action {
                Action::CombatEndTurn => self.trace.timeouts += 1,
                Action::CombatRetreat => self.trace.expired = true,
                _ => return Err("unexpected timeout".into()),
            }
            self.commit(id, self.battle()?.after_for(id, action)?)?;
        }
        for b in self.world.resource::<CombatRoom>().battles() {
            invariants::bounds(b);
        }
        let from = usize::try_from(self.rng.below(2))?;
        self.ledger.pay(from, 1 - from, 1 + self.rng.below(125));
        self.ledger.check();
        Ok(())
    }

    fn drain(&mut self) -> Check {
        while self.net.pending() {
            self.tick(20)?;
        }
        Ok(())
    }

    fn approach(&mut self) -> Check {
        let origin = self.world.resource::<CombatRoom>().mobs()[usize::from(MOB)].pos;
        for (actor, mut pose) in self
            .world
            .query::<(&ActorIdentity, &mut WorldTransform)>()
            .iter_mut(&mut self.world)
        {
            if IDS.contains(&actor.char_id) {
                pose.pos = origin;
            }
        }
        for _ in 0..12 {
            for peer in 0..2 {
                let dir_x = if peer == 0 { 1 } else { -1 };
                self.net.send(peer, Intent::Steer { dir_x, dir_z: 0 })?;
            }
            self.tick(20)?;
        }
        self.drain()?;
        for id in IDS {
            assert_ne!(
                player_state(&mut self.world, id).ok_or("absent")?.pos.x_mm,
                origin.x_mm
            );
        }
        Ok(())
    }

    fn place(&mut self) -> Check {
        let stats = HeroStats {
            level: 25,
            damage_pct: 50,
            mastery: [100; 4],
            ..Default::default()
        };
        challenge_mob(&mut self.world, IDS[0], MOB, stats)?;
        let old = ready(self.battle()?);
        self.net.delayed(0, old, 1)?;
        join_battle(&mut self.world, IDS[1], MOB, stats)?;
        let current = ready(self.battle()?);
        self.drain()?;
        assert_eq!(self.trace.stale, 1);
        assert_eq!(self.battle()?.dungeon().ready, 0);
        for _ in 0..20 {
            for peer in 0..2 {
                self.net.send(peer, current.clone())?;
            }
            self.tick(20)?;
            if self.battle()?.phase() == BattlePhase::Active {
                return self.drain();
            }
        }
        Err("placement stalled".into())
    }

    fn grace(&mut self, seat: usize) -> Check<Option<u16>> {
        let binding = self
            .world
            .query::<&EncounterBinding>()
            .single(&self.world)?;
        Ok(binding.remaining_ms(seat))
    }

    fn disconnect(&mut self, expire: bool) -> Check {
        let before = self.battle()?.clone();
        let seat = usize::from(before.active_unit());
        let id = before.units()[seat].owner.ok_or("no owner")?;
        let peer = usize::from(id == IDS[1]);
        self.net.delayed(peer, Intent::CombatEndTurn, 2)?;
        self.net.close(peer);
        remove_free_player(&mut self.world, id);
        if expire {
            self.tick(19_999)?;
            assert_eq!(self.trace.timeouts, 0);
            self.tick(1)?;
            assert_eq!(self.trace.timeouts, 1);
            self.tick(9_999)?;
            assert_eq!(self.grace(seat)?, Some(1));
            assert!(!self.trace.expired);
            self.tick(1)?;
            assert!(self.trace.expired);
        } else {
            let delay = u16::try_from(1 + self.rng.below(19_999))?;
            self.tick(delay)?;
            assert_eq!(self.grace(seat)?, Some(30_000 - delay));
        }
        connect(&mut self.world, id);
        self.drain()?;
        assert_eq!(self.grace(seat)?, None);
        let resumed = self.world.resource::<CombatRoom>().battle(id);
        if expire {
            assert!(resumed.is_none());
        } else {
            let b = resumed.ok_or("lost seat")?;
            assert_eq!(b.battle_id(), before.battle_id());
            assert_eq!(b.units(), before.units());
            assert_eq!(b.turn(), before.turn());
            assert_eq!(b.active_unit(), before.active_unit());
        }
        Ok(())
    }

    fn fight(&mut self) -> Check {
        for _ in 0..180 {
            let b = self.battle()?;
            let id = b.units()[usize::from(b.active_unit())]
                .owner
                .ok_or("no active player")?;
            let peer = usize::from(id == IDS[1]);
            self.net.send(peer, choose(b)?)?;
            // A second socket can submit out of turn. Server order decides eligibility.
            self.net.send(1 - peer, Intent::CombatEndTurn)?;
            self.tick(50)?;
            if self.trace.victory {
                self.drain()?;
                assert!(self.battle().is_err());
                assert!(
                    self.world
                        .query::<&CombatLease>()
                        .iter(&self.world)
                        .all(|l| l.battle_id.is_none())
                );
                return Ok(());
            }
        }
        Err("fight stalled".into())
    }
}

fn run(seed: u64) -> Check<(Trace, Traffic, Ledger)> {
    let mut run = Run::new(seed);
    run.approach()?;
    run.place()?;
    run.disconnect(seed.is_multiple_of(5))?;
    run.fight()?;
    assert_eq!(run.net.traffic.stale_socket, 1);
    let t = &run.net.traffic;
    // One scripted stale Deploy is decoded. One old socket packet is discarded.
    assert_eq!(t.decoded, t.sent - t.dropped + t.replayed + 1);
    assert!(run.trace.casts > 0 && run.trace.hits > 0);
    if run.net.loss == 0 {
        assert_eq!(run.net.traffic.dropped, 0);
    }
    Ok((run.trace, run.net.traffic, run.ledger))
}

#[test]
fn seeded_patrols() -> Check {
    let mut totals = [0_u32; 7];
    for seed in 1..=100 {
        eprintln!("seed {seed}");
        let (trace, traffic, _) = run(seed).map_err(|e| format!("seed {seed}: {e}"))?;
        let counts = [
            trace.ticks,
            trace.hits,
            traffic.sent,
            traffic.dropped,
            traffic.reordered,
            traffic.replayed,
            traffic.corrupt,
        ];
        for (total, count) in totals.iter_mut().zip(counts) {
            *total += count;
        }
    }
    assert!(totals.iter().all(|&n| n > 0));
    println!("100 seeds, ticks/hits/sent/lost/reordered/replayed/corrupt = {totals:?}");
    Ok(())
}

#[test]
fn repeatable_wire_trace() -> Check {
    for seed in [1, 16, 100] {
        assert_eq!(run(seed)?, run(seed)?);
    }
    Ok(())
}
