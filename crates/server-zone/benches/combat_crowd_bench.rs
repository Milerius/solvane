//! Headless server tick including all viewer and combat frame encodes.
//! One dense public room plus 50 private instances on the same thread.
//! Stagger initial rounds before timing. A fresh instance replaces each
//! finished fight inside the timed interval, including deployment and ready.
//! Excludes sockets, account persistence and the independent replay.

use std::time::{Duration, Instant};

use bevy_ecs::world::World;
use kernel::{CharId, ClassId};
use proto::{WorldServerEnvelope as Frame, encode_world_server};
use sim_core::{
    ActiveBattle, BattleAction, BattlePhase, BattleStatus, CombatRoom, FreeWorldClock,
    ROAMING_MOBS, SkiffState, SpatialIndex, WorldTransform, add_free_player, challenge_mob,
    set_player_run_mode, set_player_steering, snapshot_free_world, spawn_valdoria_world,
    step_free_world,
};

const WALKERS: u64 = 200;
const BATTLES: u64 = 50;
const TICKS: usize = 200;
const STEP_MS: u16 = 100;
const LIMIT: Duration = Duration::from_millis(16);
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Frames = Vec<Vec<u8>>;

fn walking_room() -> World {
    let mut world = spawn_valdoria_world();
    for id in 1..=WALKERS {
        add_free_player(
            &mut world,
            CharId(id),
            format!("Walker{id}"),
            ClassId::AEGISWARDEN,
        );
        set_player_run_mode(&mut world, CharId(id), false);
    }
    world
}

fn walk(world: &mut World, frames: &mut Frames) -> Result<()> {
    let clock = world.resource::<FreeWorldClock>().tick;
    for id in 1..=WALKERS {
        // Walk both lanes of the bridge, with staggered turnaround points.
        let leg = 12 + id % 23;
        let lane = if id.is_multiple_of(2) { 1 } else { -1 };
        let phase = clock % (2 * leg + 4);
        let (x, z) = if phase < leg {
            (1, 0)
        } else if phase < leg + 2 {
            (0, lane)
        } else if phase < 2 * leg + 2 {
            (-1, 0)
        } else {
            (0, -lane)
        };
        set_player_steering(world, CharId(id), x, z);
    }
    step_free_world(world, STEP_MS);
    let tick = world.resource::<FreeWorldClock>().tick;
    let peers = snapshot_free_world(world);
    assert_eq!(peers.len() as u64, WALKERS);
    let index = SpatialIndex::new(&peers);
    let mobs = world.resource::<CombatRoom>().mobs();
    let skiff = world.resource::<SkiffState>().into();
    for peer in &peers {
        assert!(
            peer.moving,
            "walker {:?} stalled at tick {tick}",
            peer.char_id
        );
        let players = index.snapshot_for_viewer(peer.char_id);
        assert!(players.len() <= 32 && players[0].char_id == peer.char_id);
        frames.push(encode_world_server(&Frame::Snapshot {
            total_online: u16::try_from(peers.len())?,
            server_tick_us: 0,
            last_seq: tick + 1,
            tick,
            skiff,
            players,
            satchel: [0; 3],
            harvest_ready_mask: 4095,
            emotes: vec![],
            mobs: mobs.clone(),
        })?);
    }
    Ok(())
}

struct Instance {
    world: World,
    hero: CharId,
}

impl Instance {
    fn open(hero: CharId, mob: u8) -> Result<Self> {
        let mut world = spawn_valdoria_world();
        add_free_player(
            &mut world,
            hero,
            format!("Mage{}", hero.0),
            ClassId::RIFTWEAVER,
        );
        let pos = world.resource::<CombatRoom>().mobs()[usize::from(mob)].pos;
        // Seed the challenger in reach, then use the normal lease and deployment checks.
        world
            .query::<&mut WorldTransform>()
            .iter_mut(&mut world)
            .next()
            .ok_or("missing mage")?
            .pos = pos;
        challenge_mob(&mut world, hero, mob, 1)?;
        let mut instance = Self { world, hero };
        let ready = instance
            .battle()?
            .after_for(hero, BattleAction::CombatReady)?;
        instance.world.resource_mut::<CombatRoom>().commit(ready);
        Ok(instance)
    }

    fn battle(&self) -> Result<&ActiveBattle> {
        self.world
            .resource::<CombatRoom>()
            .battle(self.hero)
            .ok_or_else(|| "missing battle".into())
    }

    fn cast(&self) -> Result<ActiveBattle> {
        let battle = self.battle()?;
        assert_eq!(battle.phase(), BattlePhase::Active);
        for enemy in battle
            .units()
            .iter()
            .filter(|u| u.kind.is_some() && u.hp > 0)
        {
            if let Ok(hit) = battle.after_for(
                self.hero,
                BattleAction::CombatCast {
                    spell_slot: 0,
                    target: enemy.pos,
                },
            ) {
                return Ok(hit);
            }
        }
        // Mend while the AI closes range or moves out of cover.
        Ok(battle.after_for(
            self.hero,
            BattleAction::CombatCast {
                spell_slot: 2,
                target: battle.units()[0].pos,
            },
        )?)
    }

    fn publish(&mut self, next: ActiveBattle, frames: &mut Frames) -> Result<BattleStatus> {
        let status = next.status();
        frames.push(encode_world_server(&Frame::BattleUpdate(Some(
            (&next).into(),
        )))?);
        self.world.resource_mut::<CombatRoom>().commit(next);
        Ok(status)
    }

    fn turn(&mut self, frames: &mut Frames) -> Result<bool> {
        step_free_world(&mut self.world, STEP_MS);
        let cast = self.cast()?;
        let mob = cast.mob_id();
        let ai_turn = self.publish(cast, frames)? == BattleStatus::Active;
        if ai_turn {
            let next = self
                .battle()?
                .after_for(self.hero, BattleAction::CombatEndTurn)?;
            if self.publish(next, frames)? == BattleStatus::Active {
                return Ok(true);
            }
        }
        *self = Self::open(self.hero, mob)?;
        Ok(ai_turn)
    }
}

struct Workload {
    walkers: World,
    fights: Vec<Instance>,
    ai_turns: usize,
}

impl Workload {
    fn new() -> Result<Self> {
        let mut fights = Vec::new();
        for (i, spec) in (1..=BATTLES).zip(ROAMING_MOBS.iter().cycle()) {
            let mut fight = Instance::open(CharId(WALKERS + i), spec.id)?;
            // Spread repeated copies of each encounter over different rounds.
            for _ in 0..fights.len() / ROAMING_MOBS.len() {
                fight.turn(&mut Frames::new())?;
            }
            fights.push(fight);
        }
        assert_eq!(fights.len() as u64, BATTLES);
        Ok(Self {
            walkers: walking_room(),
            fights,
            ai_turns: 0,
        })
    }

    fn tick(&mut self) -> Result<Frames> {
        let mut frames = Frames::with_capacity(usize::try_from(WALKERS + 2 * BATTLES)?);
        walk(&mut self.walkers, &mut frames)?;
        let before = self.ai_turns;
        for fight in &mut self.fights {
            self.ai_turns += usize::from(fight.turn(&mut frames)?);
        }
        // A killing cast is terminal. Every other fight must resolve enemy AI.
        assert!(self.ai_turns > before);
        Ok(frames)
    }
}

fn main() -> Result<()> {
    let mut run = Workload::new()?;
    let mut replay = Workload::new()?;
    let mut samples = Vec::with_capacity(TICKS);
    let mut compared = 0;
    for tick in 1..=TICKS {
        let start = Instant::now();
        let expected = run.tick()?;
        samples.push(start.elapsed());
        // Compare in lockstep to bound retained payloads to a single tick.
        let actual = replay.tick()?;
        assert_eq!(actual.len(), expected.len());
        for (i, (a, b)) in actual.iter().zip(&expected).enumerate() {
            assert_eq!(a, b, "replay diverged at tick {tick}, frame {i}");
            compared += 1;
        }
    }
    let casts = run.fights.len() * TICKS;
    assert_eq!(run.ai_turns, replay.ai_turns);
    assert_eq!(
        compared,
        usize::try_from(WALKERS)? * TICKS + casts + run.ai_turns
    );
    println!(
        "{TICKS} ticks x {STEP_MS} ms, {WALKERS} walkers, {BATTLES} battles, {casts} casts, {} AI turns",
        run.ai_turns
    );
    println!("Replay PASS: {compared} byte-identical frames");

    samples.sort_unstable();
    let rank = |p: usize| samples[(p * TICKS).div_ceil(100) - 1];
    for p in [50, 95, 99] {
        println!("p{p} = {:.6} ms", rank(p).as_secs_f64() * 1000.0);
    }
    assert!(rank(99) < LIMIT, "p99 reached the 16 ms tick budget");
    Ok(())
}
