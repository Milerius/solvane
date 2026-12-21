//! A short regional routing lock protects only addresses, bounded queues and
//! reservations. Every actor owns its own ECS, clock and durable command path.
mod actor;
mod admission;
mod gateway;
mod handoff;
mod replicas;
#[cfg(test)]
mod tests;
pub(super) use handoff::Routing;
pub(super) use replicas::Neighbors;

use super::{Accounts, CharId, Crowd, Event, FreeWorldActor, Mailbox, SocketId, saved_character};
use crate::{
    delivery::Outbox,
    sharding::{Region, Shard, ShardKey, Zone, ZoneShardRouter},
};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex, MutexGuard, atomic::Ordering},
    time::Duration,
};
use tokio::{
    sync::{Notify, mpsc},
    task::JoinHandle,
    time::Instant,
};

const FULL: &str = "world_full";
const UNAVAILABLE: &str = "world_unavailable";
const REQUESTS: usize = 512;
const CONTROLS: usize = 16;
const INSTANCES: usize = 512;
const SPLIT: usize = 450;
const PERIOD: Duration = Duration::from_millis(super::TICK_MS as u64);
type Result<T = ()> = std::result::Result<T, &'static str>;

#[derive(Default)]
struct Lane {
    ready: Arc<Notify>,
    requests: VecDeque<Event>,
    transfers: VecDeque<handoff::Batch>,
    incoming: usize,
    admissions: usize,
    task: Option<JoinHandle<Result>>,
    replicas: replicas::Page,
    tick_us: u16,
}

struct Link {
    out: Outbox,
    key: ShardKey,
    expected: Option<CharId>,
    joined: bool,
}

#[derive(Default)]
struct Directory {
    lanes: BTreeMap<ShardKey, Lane>,
    links: BTreeMap<SocketId, Link>,
    routes: ZoneShardRouter,
    closing: bool,
    stop: bool,
    inflight: usize,
    private: usize,
    allocated: usize,
    bots: usize,
    skiff: Option<(u64, sim_core::SkiffState)>,
    previous_skiff: Option<(u64, sim_core::SkiffState)>,
}

#[derive(Clone)]
struct Cluster(Arc<Shared>);

struct Shared {
    directory: Mutex<Directory>,
    idle: Notify,
    accounts: Accounts,
    home: ShardKey,
    origin: Instant,
}

#[derive(Clone)]
pub(super) struct Node {
    cluster: Cluster,
    pub(super) key: ShardKey,
}

impl Directory {
    fn load(&self, key: ShardKey) -> usize {
        self.routes.load(key)
            + self
                .lanes
                .get(&key)
                .map_or(0, |l| l.incoming + l.admissions)
    }

    fn field(&self, realm: &'static str, zone: Zone, preferred: u16) -> Result<ShardKey> {
        let first = ShardKey::field(realm, zone, preferred);
        if self.load(first) < SPLIT {
            return Ok(first);
        }
        (0..=u16::MAX)
            .map(|copy| ShardKey::field(realm, zone, copy))
            .find(|&key| self.load(key) < SPLIT)
            .ok_or(FULL)
    }

    fn crowd(&self) -> Crowd {
        let online_by_realm = self.routes.population();
        let humans = online_by_realm
            .values()
            .copied()
            .fold(0u16, u16::saturating_add);
        Crowd {
            count: self.bots,
            total_online: humans.saturating_add(u16::try_from(self.bots).unwrap_or_default()),
            online_by_realm,
            server_tick_us: self
                .lanes
                .values()
                .map(|l| l.tick_us)
                .max()
                .unwrap_or_default(),
        }
    }

    fn remove(&mut self, socket: SocketId) {
        if let Some(link) = self.links.remove(&socket) {
            if link.joined {
                if let Some(id) = link.expected {
                    self.routes.release(id, socket);
                    if let Ok(live) = super::live_character(id)
                        && let Some(lane) = self.lanes.get_mut(&link.key)
                    {
                        lane.replicas.revoke(std::iter::once(live));
                    }
                }
            } else if let Some(lane) = self.lanes.get_mut(&link.key) {
                lane.admissions = lane.admissions.saturating_sub(1);
            }
        }
    }
}

impl Cluster {
    fn new(accounts: Accounts, development: bool) -> Self {
        let home = ShardKey::field(accounts.deployment.region.realm(), Zone::Valdoria, 0);
        let directory = Directory {
            bots: if development { 16 } else { 0 },
            ..Directory::default()
        };
        Self(Arc::new(Shared {
            accounts,
            home,
            origin: Instant::now(),
            directory: Mutex::new(directory),
            idle: Notify::new(),
        }))
    }

    fn lock(&self) -> Result<MutexGuard<'_, Directory>> {
        self.0.directory.lock().map_err(|_| UNAVAILABLE)
    }

    fn clock(&self) -> u64 {
        u64::try_from(self.0.origin.elapsed().as_millis() / PERIOD.as_millis()).unwrap_or_default()
    }

    fn open(&self, d: &mut Directory, key: ShardKey, restored: Option<FreeWorldActor>) -> Result {
        if let Some(lane) = d.lanes.get(&key) {
            return if lane.task.as_ref().is_some_and(JoinHandle::is_finished) {
                Err(UNAVAILABLE)
            } else {
                Ok(())
            };
        }
        if key.shard.private() {
            if d.private >= INSTANCES {
                return Err(FULL);
            }
            d.private += 1;
        }
        let node = Node {
            cluster: self.clone(),
            key,
        };
        let mut lane = Lane::default();
        let ready = lane.ready.clone();
        let bots = if key == self.0.home { d.bots } else { 0 };
        lane.task = Some(tokio::spawn(actor::run(node, restored, bots, ready)));
        d.lanes.insert(key, lane);
        self.report(d);
        Ok(())
    }

    fn report(&self, d: &Directory) {
        let metrics = &self.0.accounts.runtime;
        metrics
            .field_shards
            .store(d.lanes.len() - d.private, Ordering::Relaxed);
        metrics.dungeon_shards.store(d.private, Ordering::Relaxed);
    }

    async fn shutdown(&self) -> Result {
        self.lock()?.closing = true;
        while self.lock()?.inflight != 0 {
            self.0.idle.notified().await;
        }
        let tasks = {
            let mut d = self.lock()?;
            d.stop = true;
            d.lanes
                .values_mut()
                .filter_map(|l| {
                    l.ready.notify_one();
                    l.task.take()
                })
                .collect::<Vec<_>>()
        };
        let mut result = Ok(());
        for task in tasks {
            result = result.and(task.await.unwrap_or(Err(UNAVAILABLE)));
        }
        result
    }
}

impl Node {
    pub(super) fn remove(&self, id: SocketId) {
        if let Ok(mut d) = self.cluster.lock()
            && d.links.get(&id).is_some_and(|l| l.key == self.key)
        {
            d.remove(id);
        }
    }

    pub(super) fn crowd(&self, bots: usize) -> Option<Crowd> {
        let mut d = self.cluster.lock().ok()?;
        if self.key == self.cluster.0.home {
            d.bots = bots;
        }
        Some(d.crowd())
    }
}

pub(super) async fn start(accounts: Accounts, development: bool) -> Result<Mailbox> {
    let cluster = Cluster::new(accounts.clone(), development);
    let mut rooms = BTreeMap::new();
    for region in [Region::EuWest, Region::UsEast, Region::ApNortheast] {
        if accounts.deployment.hosts(region.realm()) {
            for zone in Zone::ALL {
                rooms.insert(ShardKey::field(region.realm(), zone, 0), None);
            }
        }
    }
    for (row, realm) in accounts
        .db
        .active_battles()
        .await
        .map_err(super::error_key)?
    {
        let realm = auth::find_realm(&realm)
            .filter(|r| accounts.deployment.hosts(r.id))
            .ok_or(UNAVAILABLE)?
            .id;
        let mut key = None;
        for &(saved, owner) in &row.seats {
            let (shard, _) = admission::placement(&accounts.db, owner, saved, false).await?;
            let next = ShardKey { realm, shard };
            if shard.private() || key.replace(next).is_some_and(|old| old != next) {
                return Err(UNAVAILABLE);
            }
        }
        let room = rooms
            .entry(key.ok_or(UNAVAILABLE)?)
            .or_default()
            .get_or_insert_with(|| FreeWorldActor::new(accounts.clone()));
        room.restore_battle(row, realm).await?;
    }
    {
        let mut d = cluster.lock()?;
        for (key, room) in rooms {
            cluster.open(&mut d, key, room)?;
        }
    }
    let (tx, rx) = mpsc::channel(4096);
    tokio::spawn(gateway::run(cluster, rx));
    Ok(tx)
}
