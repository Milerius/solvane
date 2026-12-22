//! A single persistent schedule per world. No system relies on entity allocation order.

use super::{
    ActorIdentity, CharId, CombatLease, CombatRoom, EmoteKind, EmoteLedger, FreeWorldClock,
    HarvestLedger, Locomotion, PeerQuery, RegionId, SkiffState, SpaceId, SpaceMembership,
    StagedHarvest, Travel, WorldPeerState, WorldTransform, bots,
};
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
use kernel::MatchId;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct WorldTick;

/// Strict simulation phase order.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimSet {
    /// Advance the input clock and accept pending commands.
    Ingest,
    /// Advance shared transit.
    Transport,
    /// Plan bot routes and greetings.
    Ai,
    /// Ground travelers and move passengers.
    Locomotion,
    /// Resolve encounters and reconnect deadlines.
    Combat,
    /// Prepare a stable peer list for spatial queries.
    Interest,
    /// Release ended leases and rotate message buffers.
    BusFlush,
}

/// Accepted transitions in authoritative command and tick order.
#[derive(Message, Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum WorldEvent {
    /// An actual crossing between coordinate systems.
    ZoneChanged {
        /// Traveler.
        char_id: CharId,
        /// Departure space.
        from: SpaceId,
        /// Arrival space.
        to: SpaceId,
    },
    /// A validated gathering action for the room to persist.
    NodeHarvested {
        /// Gatherer.
        char_id: CharId,
        /// Site space.
        space: SpaceId,
        /// Site biome.
        region: RegionId,
        /// Stable site key.
        node_id: u16,
    },
    /// A new encounter, emitted once regardless of party size.
    BattleStarted {
        /// Unique room reservation.
        battle_id: MatchId,
        /// Encounter space.
        space: SpaceId,
    },
    /// Final result, including retreat and expired reconnect leases.
    BattleEnded {
        /// Reservation to release.
        battle_id: MatchId,
        /// Encounter space.
        space: SpaceId,
        /// True only for a win.
        victory: bool,
    },
    /// A new visible phrase from a human or bot.
    EmoteTriggered {
        /// Speaker.
        char_id: CharId,
        /// Wire code.
        emote: u8,
    },
}

#[derive(Resource, Default)]
struct Step(u16);

#[derive(Resource, Default)]
struct Peers(Vec<WorldPeerState>);

pub(super) fn install(world: &mut World) {
    world.init_resource::<Step>();
    world.init_resource::<Peers>();
    world.init_resource::<Messages<WorldEvent>>();
    world.add_schedule(build_world_schedule());
}

/// Build the ordered schedule installed by both world constructors.
pub fn build_world_schedule() -> Schedule {
    let mut schedule = Schedule::new(WorldTick);
    schedule.set_executor(SingleThreadedExecutor::new());
    schedule.configure_sets(
        (
            SimSet::Ingest,
            SimSet::Transport,
            SimSet::Ai,
            SimSet::Locomotion,
            SimSet::Combat,
            SimSet::Interest,
            SimSet::BusFlush,
        )
            .chain(),
    );
    schedule.add_systems((
        // Release completed command leases before the first post-battle move.
        (publish_commits, release_leases, ingest)
            .chain()
            .in_set(SimSet::Ingest),
        transport.in_set(SimSet::Transport),
        (plan_bots, super::routines::step_npc_routines)
            .chain()
            .in_set(SimSet::Ai),
        locomotion.in_set(SimSet::Locomotion),
        (
            super::combat::sync_encounters.in_set(SimSet::Combat),
            combat.in_set(SimSet::Combat),
            super::combat::sync_encounters.in_set(SimSet::Combat),
        )
            .chain(),
        interest.in_set(SimSet::Interest),
        (release_leases, rotate).chain().in_set(SimSet::BusFlush),
    ));
    schedule
}

/// Run one fixed integer step using Bevy's world-owned schedule.
pub fn step_free_world(world: &mut World, dt_ms: u16) {
    world.resource_mut::<Step>().0 = dt_ms;
    world.run_schedule(WorldTick);
}

/// Peers prepared by the last completed tick, ordered by character ID.
pub fn tick_peers(world: &World) -> &[WorldPeerState] {
    &world.resource::<Peers>().0
}

/// Take pending messages once. Drain after each tick, before the next buffer rotation.
pub fn drain_world_events(world: &mut World) -> Vec<WorldEvent> {
    world
        .resource_mut::<Messages<WorldEvent>>()
        .drain()
        .collect()
}

fn publish_commits(room: Option<ResMut<CombatRoom>>, mut writer: MessageWriter<WorldEvent>) {
    if let Some(mut room) = room {
        writer.write_batch(room.events());
    }
}

type Human = (Without<bots::BotBrain>, With<CombatLease>);

fn ingest(
    mut clock: ResMut<FreeWorldClock>,
    ledger: Option<ResMut<EmoteLedger>>,
    mut inputs: Query<&mut Locomotion, (Human, Changed<Locomotion>)>,
) {
    for mut gait in &mut inputs {
        if let Some((x, z)) = gait.pending_steer {
            gait.steer(x, z);
        }
    }
    clock.tick += 1;
    if let Some(mut ledger) = ledger {
        ledger.expire(clock.tick);
    }
}

fn transport(step: Res<Step>, mut skiff: ResMut<SkiffState>) {
    skiff.advance(step.into_inner().0);
}

fn plan_bots(
    mut paths: Local<super::navigation::PathScratch>,
    mut phrases: Local<Vec<(CharId, EmoteKind)>>,
    mut bots: Query<(
        &ActorIdentity,
        &mut bots::BotBrain,
        &mut WorldTransform,
        &mut Locomotion,
    )>,
    step: Res<Step>,
    clock: Res<FreeWorldClock>,
    ledger: Option<ResMut<EmoteLedger>>,
    mut writer: MessageWriter<WorldEvent>,
) {
    let Some(mut ledger) = ledger else { return };
    let step = step.into_inner();
    let clock = clock.into_inner();
    phrases.clear();
    for (actor, mut brain, mut pose, mut gait) in &mut bots {
        if let Some(emote) = brain.plan(&mut pose, &mut gait, &mut paths, step.0) {
            phrases.push((actor.char_id, emote));
        }
    }
    phrases.sort_unstable_by_key(|&(id, _)| id);
    for &(char_id, emote) in &phrases {
        if ledger.trigger_emote(char_id, emote, clock.tick).is_ok() {
            writer.write(WorldEvent::EmoteTriggered {
                char_id,
                emote: emote as u8,
            });
        }
    }
}

fn locomotion(
    mut actors: Query<(
        &mut SpaceMembership,
        &mut WorldTransform,
        &mut Locomotion,
        &CombatLease,
    )>,
    step: Res<Step>,
    skiff: Res<SkiffState>,
) {
    let step = step.into_inner();
    let skiff = skiff.into_inner();
    for (mut zone, mut pose, mut gait, lease) in &mut actors {
        // Every entry path already dismounts. This also covers shard handoffs.
        if gait.ride.mounted
            && (lease.battle_id.is_some() || gait.aboard_skiff || zone.space != SpaceId::Exterior)
        {
            gait.dismount();
        }
        if lease.battle_id.is_some() {
            continue;
        }
        let mut travel = Travel {
            zone: &mut zone,
            pose: &mut pose,
            gait: &mut gait,
        };
        if travel.gait.aboard_skiff {
            travel.ride(*skiff);
            travel.update_region();
        } else {
            travel.step_on_foot(step.0);
        }
    }
}

fn combat(
    step: Res<Step>,
    mut encounters: Query<(&mut super::ActiveEncounter, &mut super::EncounterBinding)>,
    room: Option<ResMut<CombatRoom>>,
    mut writer: MessageWriter<WorldEvent>,
) {
    if let Some(mut room) = room {
        let dt = step.into_inner().0;
        room.step_encounters(dt, &mut encounters);
        room.advance(dt);
        writer.write_batch(room.events());
    }
}

fn interest(actors: Query<PeerQuery>, mut peers: ResMut<Peers>) {
    let mut count = 0;
    for actor in &actors {
        if let Some(slot) = peers.0.get_mut(count) {
            *slot = WorldPeerState::from_row(actor, std::mem::take(&mut slot.name));
        } else {
            peers.0.push(actor.into());
        }
        count += 1;
    }
    peers.0.truncate(count);
    peers.0.sort_unstable_by_key(|peer| peer.char_id);
}

// Independent Bevy readers handle mailbox completions before movement and
// reconnect expirations after combat. Matching the ID protects a new reservation.
fn release_leases(mut reader: MessageReader<WorldEvent>, mut leases: Query<&mut CombatLease>) {
    for event in reader.read() {
        if let WorldEvent::BattleEnded { battle_id, .. } = *event {
            for mut lease in &mut leases {
                if lease.battle_id == Some(battle_id) {
                    lease.battle_id = None;
                }
            }
        }
    }
}

fn rotate(mut messages: ResMut<Messages<WorldEvent>>) {
    messages.update();
}

// Commands that need a synchronous reply run as cached Bevy systems in mailbox order.
/// Validate gathering without publishing it. Rejected and pending requests
/// leave every ledger entry, readiness bit and event untouched.
pub fn stage_harvest(
    world: &mut World,
    char_id: CharId,
    node: u8,
) -> Result<StagedHarvest, &'static str> {
    world
        .run_system_cached_with(inspect, (char_id, node))
        .map_err(|_| "world_join_first")?
}

fn inspect(
    In((char_id, node)): In<(CharId, u8)>,
    actors: Query<(&ActorIdentity, &SpaceMembership, &WorldTransform), Human>,
    ledger: Res<HarvestLedger>,
    clock: Res<FreeWorldClock>,
) -> Result<StagedHarvest, &'static str> {
    let (_, zone, pose) = actors
        .iter()
        .find(|(actor, ..)| actor.char_id == char_id)
        .ok_or("world_join_first")?;
    let (space, tick) = (zone.space, clock.into_inner().tick);
    let ledger = ledger.into_inner();
    Ok(StagedHarvest {
        outcome: ledger.check(char_id, pose.pos, space, node, tick)?,
        char_id,
        space,
        tick,
    })
}

/// Publish a staged gather once its durable receipt exists.
pub fn commit_harvest(world: &mut World, staged: &StagedHarvest) {
    let outcome = &staged.outcome;
    world
        .resource_mut::<HarvestLedger>()
        .commit(staged.char_id, outcome, staged.tick);
    world.write_message(WorldEvent::NodeHarvested {
        char_id: staged.char_id,
        space: staged.space,
        region: outcome.region,
        node_id: u16::from(outcome.node_id),
    });
}

/// Validate a human phrase and publish it only on success.
pub fn trigger_emote(
    world: &mut World,
    char_id: CharId,
    emote: EmoteKind,
) -> Result<(), &'static str> {
    world
        .run_system_cached_with(speak, (char_id, emote))
        .map_err(|_| "world_join_first")?
}

fn speak(
    In((char_id, emote)): In<(CharId, EmoteKind)>,
    actors: Query<&ActorIdentity, Human>,
    clock: Res<FreeWorldClock>,
    mut ledger: ResMut<EmoteLedger>,
    mut writer: MessageWriter<WorldEvent>,
) -> Result<(), &'static str> {
    if !actors.iter().any(|a| a.char_id == char_id) {
        return Err("world_join_first");
    }
    ledger.trigger_emote(char_id, emote, clock.into_inner().tick)?;
    writer.write(WorldEvent::EmoteTriggered {
        char_id,
        emote: emote as u8,
    });
    Ok(())
}

#[cfg(test)]
mod tests;
