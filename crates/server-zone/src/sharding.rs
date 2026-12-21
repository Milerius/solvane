//! Hosting location is independent of the character's gameplay coordinates.
//! Explicit placement admits only the realm whose ledger is hosted here.
use kernel::{RegionId, SpaceId};
use std::{env, io};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Region {
    UsEast,
    #[default]
    EuWest,
    ApNortheast,
}

impl Region {
    pub fn name(self) -> &'static str {
        match self {
            Self::UsEast => "us-east",
            Self::EuWest => "eu-west",
            Self::ApNortheast => "ap-northeast",
        }
    }

    pub fn realm(self) -> &'static str {
        match self {
            Self::UsEast => "vespera",
            Self::EuWest => "orelia",
            Self::ApNortheast => "kaelis",
        }
    }

    pub fn of(realm: &str) -> Option<Self> {
        [Self::UsEast, Self::EuWest, Self::ApNortheast]
            .into_iter()
            .find(|r| r.realm() == realm)
    }
}

#[derive(Default, Clone)]
pub(super) struct Deployment {
    pub region: Region,
    pub dedicated: bool,
    pub enforce: bool,
    /// Never show a stranger which of their inputs moved a detector.
    pub production: bool,
    pub transport: crate::webtransport::Descriptor,
    endpoints: std::sync::Arc<BTreeMap<&'static str, String>>,
}

impl Deployment {
    pub fn from_env() -> io::Result<Self> {
        let region = match env::var("SOLVANE_REGION") {
            Err(env::VarError::NotPresent) => return Ok(Self::default()),
            Ok(s) if s == "us-east" => Region::UsEast,
            Ok(s) if s == "eu-west" => Region::EuWest,
            Ok(s) if s == "ap-northeast" => Region::ApNortheast,
            _ => return Err(io::Error::other("invalid SOLVANE_REGION")),
        };
        let mut endpoints = BTreeMap::new();
        for (remote, key) in [
            (Region::UsEast, "SOLVANE_US_EAST_ENDPOINT"),
            (Region::EuWest, "SOLVANE_EU_WEST_ENDPOINT"),
            (Region::ApNortheast, "SOLVANE_AP_NORTHEAST_ENDPOINT"),
        ] {
            if remote == region {
                continue;
            }
            if let Some(value) = env::var_os(key) {
                let value = value
                    .into_string()
                    .map_err(|_| io::Error::other("invalid regional endpoint"))?;
                let valid = value
                    .strip_prefix("https://")
                    .and_then(|s| s.strip_suffix("/wt/world"))
                    .or_else(|| {
                        value
                            .strip_prefix("wss://")
                            .and_then(|s| s.strip_suffix("/ws/world"))
                    });
                let authority =
                    valid.ok_or_else(|| io::Error::other("invalid regional endpoint"))?;
                crate::webtransport::authority(authority)?;
                endpoints.insert(remote.realm(), value);
            }
        }
        Ok(Self {
            region,
            dedicated: true,
            endpoints: std::sync::Arc::new(endpoints),
            ..Self::default()
        })
    }

    pub fn hosts(&self, realm: &str) -> bool {
        Region::of(realm).is_some_and(|r| !self.dedicated || self.region == r)
    }

    pub fn status(&self, realm: &str, draining: bool) -> &'static str {
        if !self.hosts(realm) {
            "remote"
        } else if draining {
            "draining"
        } else {
            "active"
        }
    }

    pub fn endpoint(&self, realm: &str) -> Option<&str> {
        if self.hosts(realm) {
            Some(self.transport.wt_url.as_deref().unwrap_or("/ws/world"))
        } else {
            self.endpoints.get(realm).map(String::as_str)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Zone {
    Dawnbreak,
    Valdoria,
    Solmere,
    Aethelwood,
}

impl Zone {
    pub const ALL: [Self; 4] = [
        Self::Dawnbreak,
        Self::Valdoria,
        Self::Solmere,
        Self::Aethelwood,
    ];

    pub fn from_pose(space: SpaceId, region: RegionId) -> Self {
        if space == SpaceId::Dawnbreak {
            return Self::Dawnbreak;
        }
        match region {
            RegionId::Valdoria => Self::Valdoria,
            RegionId::Solmere => Self::Solmere,
            RegionId::Aethelwood => Self::Aethelwood,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Shard {
    Field(Zone, u16),
    Dungeon(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct ShardKey {
    pub realm: &'static str,
    pub shard: Shard,
}

use kernel::{CharId, MatchId};
use server_db::{SavedPosition, ShardLease, TravelReceipt};
use std::collections::BTreeMap;

impl Shard {
    pub fn code(self) -> Option<i64> {
        match self {
            Self::Field(zone, copy) => Some(i64::from(copy) * 4 + zone as i64),
            Self::Dungeon(run) if run > 0 => i64::try_from(run).ok()?.checked_neg(),
            Self::Dungeon(_) => None,
        }
    }

    pub fn decode(code: i64) -> Option<Self> {
        if code < 0 {
            return code
                .checked_neg()
                .map(|_| Self::Dungeon(code.unsigned_abs()));
        }
        let zone = Zone::ALL.get(usize::try_from(code % 4).ok()?)?;
        Some(Self::Field(*zone, u16::try_from(code / 4).ok()?))
    }

    pub fn private(self) -> bool {
        matches!(self, Self::Dungeon(_))
    }
}

impl ShardKey {
    pub fn field(realm: &'static str, zone: Zone, copy: u16) -> Self {
        Self {
            realm,
            shard: Shard::Field(zone, copy),
        }
    }

    pub fn capacity(self) -> usize {
        if self.shard.private() { 4 } else { 512 }
    }
}

/// A receipt describes ownership, never an inventory credit. Its payload is
/// the writer's committed state paired with the original authenticated socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ShardHandoffReceipt {
    pub source: ShardKey,
    pub target: ShardKey,
    pub session_epoch: u64,
    pub position: SavedPosition,
    pub satchel: [u16; 3],
    pub samples: u32,
    pub combat_lease: Option<MatchId>,
    pub fence: ShardLease,
    pub version: u64,
}

impl ShardHandoffReceipt {
    pub fn committed(source: ShardKey, prior: ShardLease, receipt: TravelReceipt) -> Option<Self> {
        let next = receipt.lease;
        if prior.shard != source.shard.code()?
            || prior.generation.checked_add(1)? != next.generation
            || prior.owner != next.owner
            || prior.saved != next.saved
            || prior.epoch != next.epoch
            || prior.shard == next.shard
            || receipt.version == 0
        {
            return None;
        }
        let target = ShardKey {
            realm: source.realm,
            shard: Shard::decode(next.shard)?,
        };
        match target.shard {
            Shard::Dungeon(_)
                if source.shard.private()
                    || receipt.combat.is_none()
                    || prior.home != prior.shard
                    || next.home != prior.home =>
            {
                return None;
            }
            Shard::Field(..)
                if receipt.combat.is_some()
                    || next.home != next.shard
                    || source.shard.private() && prior.home != next.home =>
            {
                return None;
            }
            _ => {}
        }
        Some(Self {
            source,
            target,
            session_epoch: next.epoch,
            position: receipt.position,
            satchel: receipt.satchel,
            samples: receipt.samples,
            combat_lease: receipt.combat,
            fence: next,
            version: receipt.version,
        })
    }
}

/// Live saved-ID index. A change of owner replaces one entry while holding
/// the same short lock that moves queued input and the unique ECS bundle.
#[derive(Default)]
pub(crate) struct ZoneShardRouter {
    seats: BTreeMap<CharId, (ShardKey, u64)>,
    loads: BTreeMap<ShardKey, usize>,
}

impl ZoneShardRouter {
    pub fn seat(&self, id: CharId) -> Option<(ShardKey, u64)> {
        self.seats.get(&id).copied()
    }
    pub fn load(&self, key: ShardKey) -> usize {
        self.loads.get(&key).copied().unwrap_or_default()
    }
    pub fn bind(&mut self, id: CharId, key: ShardKey, socket: u64) {
        if let Some((old, _)) = self.seats.insert(id, (key, socket)) {
            self.debit(old);
        }
        *self.loads.entry(key).or_default() += 1;
    }
    fn debit(&mut self, key: ShardKey) {
        if let Some(n) = self.loads.get_mut(&key) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                self.loads.remove(&key);
            }
        }
    }
    pub fn release(&mut self, id: CharId, socket: u64) {
        if let Some((key, owner)) = self.seat(id)
            && owner == socket
        {
            self.seats.remove(&id);
            self.debit(key);
        }
    }
    pub fn population(&self) -> BTreeMap<&'static str, u16> {
        let mut totals = BTreeMap::<_, u16>::new();
        for (key, n) in &self.loads {
            let total = totals.entry(key.realm).or_default();
            *total = total.saturating_add(u16::try_from(*n).unwrap_or(u16::MAX));
        }
        totals
    }
}

#[cfg(test)]
mod tests;
