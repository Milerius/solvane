//! Resolve one active roster outside the gateway. Revalidate it at Join and
//! claim a fresh writer generation before publishing Welcome.
use super::{
    CharId, Cluster, Directory, Event, FULL, FreeWorldActor, Link, Node, Result, Shard, ShardKey,
    SocketId, UNAVAILABLE, Zone,
};
use crate::{accounts::Accounts, quests};
use kernel::AccountId;
use server_db::{DbReactor, ShardLease};
use sim_core::FreeWorldMap;

#[derive(Clone, Copy)]
pub(super) struct Target {
    pub key: ShardKey,
    pub saved: Option<CharId>,
    pub fixed: bool,
}

fn home_zone(p: server_db::SavedPosition) -> Zone {
    Zone::from_pose(p.space, FreeWorldMap::region_at_mm(p.pos.x_mm, p.pos.z_mm))
}

pub(super) async fn placement(
    db: &DbReactor,
    owner: AccountId,
    saved: CharId,
    island: bool,
) -> Result<(Shard, bool)> {
    if let Some(lease) = db.shard_lease(saved).await.map_err(|_| UNAVAILABLE)? {
        if owner != lease.owner {
            return Err(UNAVAILABLE);
        }
        return Ok((Shard::decode(lease.shard).ok_or(UNAVAILABLE)?, true));
    }
    if let Some(descent) = db
        .saved_descent(owner, saved)
        .await
        .map_err(|_| UNAVAILABLE)?
    {
        return Ok((Shard::Dungeon(descent.run), true));
    }
    let zone = db
        .position(owner, saved)
        .await
        .map_err(|_| UNAVAILABLE)?
        .map_or(
            if island {
                Zone::Dawnbreak
            } else {
                Zone::Valdoria
            },
            home_zone,
        );
    Ok((Shard::Field(zone, 0), false))
}

pub(super) async fn resolve(accounts: Accounts, claims: auth::SessionClaims) -> Result<Target> {
    let owner = claims.account_id;
    let db = accounts.db.for_session(owner, claims.session_epoch);
    let saved = db.active_character(owner).await.map_err(|_| UNAVAILABLE)?;
    let realm = auth::find_realm(&saved.realm_id)
        .filter(|r| accounts.deployment.hosts(r.id))
        .ok_or(UNAVAILABLE)?
        .id;
    let island = [quests::BOARD, "battle_wins"]
        .iter()
        .all(|k| saved.milestones.get(*k).copied().unwrap_or_default() == 0);
    let (shard, fixed) = placement(&db, owner, saved.id, island).await?;
    Ok(Target {
        key: ShardKey { realm, shard },
        saved: Some(saved.id),
        fixed,
    })
}

impl Cluster {
    pub(super) fn connect(&self, event: Event, target: Target) -> Result {
        let Event::Connect(socket, ref out, _) = event else {
            return Err(UNAVAILABLE);
        };
        let mut d = self.lock()?;
        if d.closing || out.stalled() || d.links.contains_key(&socket) {
            return Err(UNAVAILABLE);
        }
        let mut key = target.key;
        let prior = target.saved.and_then(|id| d.routes.seat(id));
        if let Some((live, _)) = prior {
            key = live;
        } else if !target.fixed
            && let Shard::Field(zone, copy) = key.shard
        {
            key = d.field(key.realm, zone, copy)?;
        }
        if prior.is_none() && d.load(key) >= key.capacity()
            || key.shard.private()
                && !d.lanes.contains_key(&key)
                && d.private + d.allocated >= super::INSTANCES
        {
            return Err(FULL);
        }
        self.open(&mut d, key, None)?;
        let lane = d.lanes.get_mut(&key).ok_or(UNAVAILABLE)?;
        if lane.requests.len() >= super::REQUESTS {
            return Err(FULL);
        }
        lane.admissions += 1;
        let link = Link {
            key,
            out: out.clone(),
            expected: target.saved,
            joined: false,
        };
        lane.requests.push_back(event);
        lane.ready.notify_one();
        d.links.insert(socket, link);
        Ok(())
    }
}

impl super::Routing {
    pub(in crate::world_room) fn belongs_here(
        &self,
        socket: SocketId,
        saved: CharId,
        realm: &str,
    ) -> bool {
        self.node.as_ref().is_none_or(|node| {
            node.cluster
                .lock()
                .is_ok_and(|d| node.check(&d, socket, saved, realm).is_ok())
        })
    }
}

impl Node {
    fn check(&self, d: &Directory, socket: SocketId, saved: CharId, realm: &str) -> Result {
        let link = d.links.get(&socket).ok_or(UNAVAILABLE)?;
        if d.closing
            || self.key.realm != realm
            || self.key != link.key
            || link.joined
            || link.expected.is_some_and(|id| id != saved)
            || link.out.stalled()
            || d.routes.seat(saved).is_some_and(|(key, _)| key != self.key)
        {
            return Err(UNAVAILABLE);
        }
        Ok(())
    }

    pub(in crate::world_room) async fn claim(
        &self,
        room: &FreeWorldActor,
        socket: SocketId,
        owner: AccountId,
        saved: CharId,
        realm: &str,
        position: Option<server_db::SavedPosition>,
    ) -> Result<ShardLease> {
        self.check(&*self.cluster.lock()?, socket, saved, realm)?;
        let db = &room.accounts.db;
        let epoch = room.sessions.get(&socket).ok_or(UNAVAILABLE)?.epoch;
        let code = self.key.shard.code().ok_or(UNAVAILABLE)?;
        let home = if self.key.shard.private() {
            if let Some(prior) = db.shard_lease(saved).await.map_err(|_| UNAVAILABLE)? {
                prior.home
            } else {
                Shard::Field(position.map_or(Zone::Valdoria, home_zone), 0)
                    .code()
                    .ok_or(UNAVAILABLE)?
            }
        } else {
            code
        };
        let lease = db
            .claim_shard(owner, saved, epoch, code, home)
            .await
            .map_err(|_| UNAVAILABLE)?;
        let mut d = self.cluster.lock()?;
        self.check(&d, socket, saved, realm)?;
        let link = d.links.get_mut(&socket).ok_or(UNAVAILABLE)?;
        link.joined = true;
        link.expected = Some(saved);
        let lane = d.lanes.get_mut(&self.key).ok_or(UNAVAILABLE)?;
        lane.admissions = lane.admissions.saturating_sub(1);
        d.routes.bind(saved, self.key, socket);
        Ok(lease)
    }
}
