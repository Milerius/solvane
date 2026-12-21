//! One actor per field copy or dungeon. Only that actor may mutate its ECS.

mod actions;
mod cluster;
mod combat;
mod driver;
mod dungeon;
mod exploration;
mod hooks;
mod journal;
mod lobby;
mod persistence;
mod roster;
mod sanctuary;
mod story;
mod visibility;
use visibility::visible_emotes;

use crate::{accounts::Accounts, auth_http::store_error};
use auth::StoreError;
use bevy_ecs::world::World;
use kernel::{AccountId, CharId, MatchId, SpaceId};
use proto::{
    BattleSnapshot, ProgressionSnapshot, WORLD_PROTOCOL_VERSION, WorldClientEnvelope,
    WorldServerEnvelope as Reply,
};
use sim_core::{
    BOT_ID_START, CombatRoom, EmoteLedger, FreeWorld, FreeWorldClock, HarvestLedger, MAX_BOTS,
    SkiffState, WorldEvent, WorldPeerState, drain_world_events, remove_free_player,
    snapshot_free_world, spawn_valdoria_world, step_free_world, tick_peers,
};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use tokio::{
    sync::{mpsc, oneshot},
    time,
};

const MAX_SESSIONS: usize = 512;
use sim_core::world_time::TICK_MS;
// Disk saves evolve independently from the world.v8 envelope.
const SAVE_SCHEMA: u16 = 1;
type SocketId = u64;

pub(super) type Mailbox = mpsc::Sender<Event>;

pub(super) struct Crowd {
    pub count: usize,
    pub total_online: u16,
    pub online_by_realm: BTreeMap<&'static str, u16>,
    pub server_tick_us: u16,
}

type CraftResult = Result<(auth::CharacterSummary, server_db::Profession), &'static str>;

pub(super) enum BuildEdit {
    Deck(kernel::deck::Deck),
    Equip(server_db::EquipmentOrder),
    Points(String, u16),
}
pub(super) enum Event {
    Build(
        AccountId,
        u64,
        CharId,
        BuildEdit,
        oneshot::Sender<Result<server_db::Build, StoreError>>,
    ),
    Craft {
        owner: AccountId,
        epoch: u64,
        saved: CharId,
        recipe: String,
        request: Option<u64>,
        station: u8,
        reply: oneshot::Sender<CraftResult>,
    },
    Connect(
        SocketId,
        crate::delivery::Outbox,
        Option<auth::SessionClaims>,
    ),
    RevokeAccount(AccountId, u64),
    ChatPermission {
        owner: AccountId,
        epoch: u64,
        saved: CharId,
        realm: &'static str,
        reply: oneshot::Sender<bool>,
    },
    Drain(oneshot::Sender<Result<(), &'static str>>),
    Request(SocketId, WorldClientEnvelope, time::Instant),
    StreamBarrier(SocketId, oneshot::Sender<()>),
    Leave(SocketId),
    Bots(Option<usize>, oneshot::Sender<Crowd>),
    RefreshSatchel(AccountId, CharId),
}

struct Session {
    out: crate::delivery::Outbox,
    epoch: u64,
    lease: Option<server_db::ShardLease>,
    visibility: crate::aoi::Visibility,
    last_seq: u64,
    owner: Option<AccountId>,
    character: Option<CharId>,
    realm_id: &'static str,
    campaign: bool,
    cove_voyage: bool,
    crossing: bool,
    battle_id: Option<MatchId>,
}

struct FreeWorldActor {
    world: World,
    routing: cluster::Routing,
    sessions: BTreeMap<SocketId, Session>,
    accounts: Accounts,
    timer: time::Interval,
    disconnected: BTreeMap<CharId, (AccountId, &'static str)>,
    checkpoints: persistence::Checkpoints,
    walks: BTreeMap<CharId, exploration::Route>,
    floors: BTreeMap<u64, bevy_ecs::entity::Entity>,
    lobbies: BTreeMap<MatchId, lobby::Lobby>,
    receipt_room: Option<i64>,
    journal: journal::Journal,
    hooks: hooks::Hooks,
    island_peers: std::collections::BTreeSet<CharId>,
    private_emotes: std::collections::BTreeSet<CharId>,
    server_tick_us: u16,
}

#[cfg(test)]
pub(super) fn spawn(accounts: Accounts, development: bool) -> Mailbox {
    driver::spawn(FreeWorldActor::new(accounts), development)
}

pub(super) async fn recover(accounts: Accounts, development: bool) -> std::io::Result<Mailbox> {
    cluster::start(accounts, development)
        .await
        .map_err(std::io::Error::other)
}

// Durable roster IDs are sequential. Skip the entire reserved live range even
// when no bots are present so reconnects and combat leases keep the same ID.
fn live_character(saved: CharId) -> Result<CharId, &'static str> {
    if saved.0 < BOT_ID_START {
        return Ok(saved);
    }
    saved
        .0
        .checked_add(MAX_BOTS as u64)
        .map(CharId)
        .ok_or("world_full")
}

fn saved_character(live: CharId) -> CharId {
    if live.0 < BOT_ID_START {
        live
    } else {
        CharId(live.0 - MAX_BOTS as u64)
    }
}

pub(super) fn rejected(seq: u64, reason: &str) -> Reply {
    Reply::Rejected {
        seq,
        reason: reason.into(),
    }
}

fn error_key(error: StoreError) -> &'static str {
    store_error(error).1
}

impl FreeWorldActor {
    fn new(accounts: Accounts) -> Self {
        let period = Duration::from_millis(u64::from(TICK_MS));
        let mut timer = time::interval_at(time::Instant::now() + period, period);
        timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
        let mut world = spawn_valdoria_world();
        world.resource_mut::<CombatRoom>().independent_seats();
        Self {
            timer,
            routing: cluster::Routing::default(),
            disconnected: BTreeMap::new(),
            checkpoints: persistence::Checkpoints::default(),
            walks: BTreeMap::new(),
            floors: BTreeMap::new(),
            lobbies: BTreeMap::new(),
            receipt_room: None,
            journal: journal::Journal::default(),
            hooks: hooks::Hooks::default(),
            island_peers: std::collections::BTreeSet::new(),
            private_emotes: std::collections::BTreeSet::new(),
            world,
            sessions: BTreeMap::new(),
            accounts,
            server_tick_us: 0,
        }
    }

    // Preserve mailbox order while the writer works, but keep the world moving.
    // Only the requester must wait for commit before seeing its sequence echoed.
    async fn wait_for_db<T>(
        &mut self,
        pending: Option<CharId>,
        command: impl Future<Output = Result<T, StoreError>>,
    ) -> Result<T, &'static str> {
        #[cfg(test)]
        let _clock = tests::hold_clock_for_writer();
        tokio::pin!(command);
        loop {
            tokio::select! {
                result = &mut command => return result.map_err(error_key),
                _ = self.timer.tick() => self.tick(pending),
            }
        }
    }

    fn total_online(&self) -> u16 {
        let humans = self
            .sessions
            .values()
            .filter(|s| s.character.is_some())
            .count();
        u16::try_from(humans + self.world.bot_count()).unwrap_or(u16::MAX)
    }

    fn crowd(&mut self, count: Option<usize>) -> Crowd {
        if let Some(count) = count {
            self.world.set_bot_count(count);
        }
        if let Some(crowd) = self
            .routing
            .node
            .as_ref()
            .and_then(|n| n.crowd(self.world.bot_count()))
        {
            return crowd;
        }
        let bots = u16::try_from(self.world.bot_count()).unwrap_or(u16::MAX);
        let mut online_by_realm = BTreeMap::from([(auth::DEFAULT_REALM_ID, bots)]);
        for session in self.sessions.values().filter(|s| s.character.is_some()) {
            *online_by_realm.entry(session.realm_id).or_default() += 1;
        }
        Crowd {
            count: self.world.bot_count(),
            total_online: self.total_online(),
            online_by_realm,
            server_tick_us: self.server_tick_us,
        }
    }

    fn connect(&mut self, id: SocketId, out: crate::delivery::Outbox, owner: Option<AccountId>) {
        if self.sessions.len() >= MAX_SESSIONS {
            let _ = out.try_send(rejected(0, "world_full"));
            return;
        }
        self.sessions.insert(
            id,
            Session {
                out,
                epoch: 0,
                lease: None,
                visibility: crate::aoi::Visibility::default(),
                last_seq: 0,
                owner,
                character: None,
                realm_id: auth::DEFAULT_REALM_ID,
                campaign: owner.is_some(),
                cove_voyage: false,
                crossing: false,
                battle_id: None,
            },
        );
    }

    fn leave(&mut self, id: SocketId) {
        self.checkpoint_socket(id);
        self.release(id);
    }

    fn release(&mut self, id: SocketId) {
        if let Some(live) = self.routing.cancel(id) {
            self.checkpoints.transferred(live);
        }
        if let Some(session) = self.sessions.get(&id) {
            session.out.close();
        }
        if let Some(node) = &self.routing.node {
            node.remove(id);
        }
        self.stop_watching(id);
        if let Some(s) = self.sessions.remove(&id)
            && let Some(character) = s.character
        {
            // Walking seats have no tactical overlay. They still belong to
            // a paid encounter and must retain the saved owner on disconnect.
            if let Some(owner) = s.owner
                && self
                    .world
                    .resource::<CombatRoom>()
                    .battle(character)
                    .is_some()
            {
                self.disconnected.insert(character, (owner, s.realm_id));
            }
            self.walks.remove(&character);
            self.checkpoints.forget(character);
            remove_free_player(&mut self.world, character);
        }
    }

    fn welcome(&mut self, player: &WorldPeerState, progression: ProgressionSnapshot) -> Reply {
        let char_id = player.char_id;
        let neighbors = self.routing.neighbors();
        let all = snapshot_free_world(&mut self.world);
        let index =
            visibility::Views::new(&all, &self.sessions, self.world.resource::<CombatRoom>())
                .adjacent(&neighbors);
        let mut history = crate::aoi::Visibility::default();
        let mut players = index.view(char_id, &mut history);
        if let Some(s) = self
            .sessions
            .values_mut()
            .find(|s| s.character == Some(char_id))
        {
            s.visibility = history;
        }
        Self::private_peers(
            self.world.resource::<CombatRoom>(),
            &self.walks,
            char_id,
            &mut players,
        );
        let tick = self.world.resource::<FreeWorldClock>().tick;
        let ledger = self.world.resource::<HarvestLedger>();
        let active = self.world.resource::<EmoteLedger>().active_emotes(tick);
        let combat = self.world.resource::<CombatRoom>();
        let mut battle = combat
            .battle(char_id)
            .filter(|b| !b.walking())
            .map(|b| BattleSnapshot::for_viewer(b, char_id));
        if let Some(b) = &mut battle {
            b.events.clear();
        }
        Reply::Welcome {
            total_online: self.total_online(),
            progression,
            battle,
            mobs: if combat.battle(char_id).is_some_and(|b| b.dungeon().run != 0) {
                vec![]
            } else {
                combat.mobs_for(char_id, player.space)
            },
            version: WORLD_PROTOCOL_VERSION,
            char_id,
            region: player.region,
            equipment: player.equipment,
            tick,
            skiff: self.world.resource::<SkiffState>().into(),
            satchel: ledger.satchel(char_id),
            harvest_ready_mask: ledger.ready_mask_in(char_id, tick, player.space),
            emotes: visible_emotes(&active, &players, &self.private_emotes),
            players,
        }
    }

    fn finish_encounters(&mut self, tick: u64) -> Vec<MatchId> {
        let ended = drain_world_events(&mut self.world)
            .into_iter()
            .filter_map(|event| {
                if let WorldEvent::BattleEnded { battle_id, .. } = event {
                    Some(battle_id)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        self.journal.tick(tick, &ended);
        for battle in &ended {
            self.close_lobby(*battle);
            self.hooks.pins.remove(battle);
        }
        ended
    }

    fn tick(&mut self, pending: Option<CharId>) {
        self.evict_stalled();
        let start = Instant::now();
        self.synchronize_clock();
        self.steer_datagrams();
        step_free_world(&mut self.world, TICK_MS);
        let tick = self.world.resource::<FreeWorldClock>().tick;
        let skiff = self.world.resource::<SkiffState>().into();
        self.publish_clock(tick);
        let ended = self.finish_encounters(tick);
        self.cosmetics(tick);
        let players = tick_peers(&self.world);
        let total_online = u16::try_from(players.len()).unwrap_or(u16::MAX);
        self.checkpoints
            .track_positions(&self.sessions, players, tick);
        let combat = self.world.resource::<CombatRoom>();
        self.routing.publish(players, combat);
        let neighbors = self.routing.neighbors();
        let index = visibility::Views::new(players, &self.sessions, combat).adjacent(&neighbors);
        let mobs = combat.mobs();
        let active = self.world.resource::<EmoteLedger>().active_emotes(tick);
        let active: BTreeMap<_, _> = active.into_iter().map(|e| (e.char_id, e)).collect();
        self.private_emotes.retain(|id| active.contains_key(id));
        let mut frames = Vec::with_capacity(self.sessions.len());
        for (&socket, session) in &mut self.sessions {
            let Some(id) = session.character else {
                continue;
            };
            // The partner's reconnect lease may have expired this tick.
            if session
                .battle_id
                .is_some_and(|battle| ended.contains(&battle))
            {
                session.battle_id = None;
                frames.push((socket, Reply::BattleUpdate(None)));
            }
            // A close has no sequence acknowledgement. Only the snapshot
            // must wait for the pending write, or the one-shot close is lost.
            if pending == Some(id) {
                continue;
            }
            let mut players = index.view(id, &mut session.visibility);
            if players
                .first()
                .is_some_and(|p| self.routing.crossing(socket, p))
            {
                continue;
            }
            Self::private_peers(combat, &self.walks, id, &mut players);
            let ledger = self.world.resource::<HarvestLedger>();
            let Some(space) = players.first().map(|p| p.space) else {
                continue;
            };
            let snapshot = Reply::Snapshot {
                total_online,
                server_tick_us: 0,
                mobs: if combat.battle(id).is_some_and(|b| b.dungeon().run != 0) {
                    vec![]
                } else if space == SpaceId::Exterior {
                    mobs.clone()
                } else {
                    self.world.resource::<CombatRoom>().mobs_for(id, space)
                },
                satchel: ledger.satchel(id),
                harvest_ready_mask: ledger.ready_mask_in(id, tick, space),
                emotes: players
                    .iter()
                    .filter(|p| p.char_id == id || !self.private_emotes.contains(&p.char_id))
                    .filter_map(|p| active.get(&p.char_id).copied())
                    .collect(),
                last_seq: session.last_seq,
                tick,
                skiff,
                players,
            };
            frames.push((socket, snapshot));
        }
        self.broadcast_snapshots(start, frames);
    }

    fn broadcast_snapshots(&mut self, start: Instant, frames: Vec<(SocketId, Reply)>) {
        // Include all interest queries in the same measurement for every viewer.
        self.server_tick_us = u16::try_from(start.elapsed().as_micros()).unwrap_or(u16::MAX);
        self.routing.record_tick(self.server_tick_us);
        for (socket, mut frame) in frames {
            if let Reply::Snapshot { server_tick_us, .. } = &mut frame {
                *server_tick_us = self.server_tick_us;
            }
            // A stalled socket must neither block a tick nor leave an orphaned player.
            if let Some(session) = self.sessions.get(&socket)
                && session.out.try_send(frame).is_err()
            {
                self.leave(socket);
            }
        }
    }
}

#[cfg(test)]
mod tests;
