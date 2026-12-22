//! Checkpoint only poses observed by the room.
use crate::DbReactor;
use crate::sql::CachedSql;
use auth::StoreError;
use kernel::{AccountId, CharId, SpaceId, WorldPos};
use rusqlite::{OptionalExtension, params};

/// One owned return point, including travel progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SavedPosition {
    /// Authoritative coordinate space.
    pub space: SpaceId,
    /// Ground pose.
    pub pos: WorldPos,
    /// Facing in milliradians.
    pub yaw_mrad: i16,
    /// Unlocked waystones.
    pub attuned: u8,
    /// In the saddle. Receipts written before mounts were on foot.
    #[serde(default)]
    pub mounted: bool,
}

/// An actor records the submitting generation with the pose, before any I/O.
#[derive(Clone, Copy, Debug)]
pub struct PositionCheckpoint {
    /// Roster owner.
    pub owner: AccountId,
    /// Saved roster ID.
    pub saved: CharId,
    /// A legacy unleased pose is only admissible before the first claim.
    pub lease: Option<crate::ShardLease>,
    /// Last safe, unboarded pose.
    pub position: SavedPosition,
    /// Newly visited places.
    pub visits: u32,
}

impl PositionCheckpoint {
    fn current(self, db: &rusqlite::Connection) -> crate::DbResult<bool> {
        if self.lease != crate::travel::current(db, self.saved)? {
            return Ok(false);
        }
        let Some(lease) = self.lease else {
            return Ok(true);
        };
        Ok(self.owner == lease.owner && crate::identities::epoch(db, self.owner)? == lease.epoch)
    }
}

impl DbReactor {
    /// Superseded checkpoints are obsolete. Skip them without rolling back
    /// valid peers in the same writer batch or retrying old positions later.
    pub async fn save_checkpoints(&self, poses: Vec<PositionCheckpoint>) -> Result<(), StoreError> {
        const MAX_POSES: usize = 128;
        if poses.is_empty() {
            return Ok(());
        }
        if poses.len() <= MAX_POSES {
            return self.checkpoint_batch(poses).await;
        }
        for chunk in poses.chunks(MAX_POSES) {
            self.checkpoint_batch(chunk.to_vec()).await?;
        }
        Ok(())
    }

    async fn checkpoint_batch(&self, rows: Vec<PositionCheckpoint>) -> Result<(), StoreError> {
        self.write(move |db| {
            let mut valid = Vec::with_capacity(rows.len());
            for p in rows {
                if p.current(db)? {
                    valid.push((p.owner, p.saved, p.position, p.visits));
                }
            }
            save(db, valid)
        })
        .await
    }

    /// Coalesce one tick's checkpoints into one transaction.
    pub async fn save_positions(
        &self,
        poses: Vec<(AccountId, CharId, SavedPosition, u32)>,
    ) -> Result<(), StoreError> {
        self.save_checkpoints(
            poses
                .into_iter()
                .map(|(owner, saved, position, visits)| PositionCheckpoint {
                    owner,
                    saved,
                    position,
                    visits,
                    lease: None,
                })
                .collect(),
        )
        .await
    }

    /// Missing and deleted characters cannot inherit an old location.
    pub async fn position(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<Option<SavedPosition>, StoreError> {
        self.read(move |db| read(db, owner, id)).await
    }
}

pub(super) fn save(
    db: &rusqlite::Connection,
    poses: impl IntoIterator<Item = (AccountId, CharId, SavedPosition, u32)>,
) -> crate::DbResult<()> {
    let mut query = db.prepare_cached(
        "INSERT INTO character_positions
            (char_id,space_id,x_mm,y_mm,z_mm,yaw_mrad,attuned,mounted,updated_at)
            SELECT char_id,?,?,?,?,?,?,?,unixepoch() FROM characters WHERE char_id=? AND account_id=?
            ON CONFLICT(char_id) DO UPDATE SET space_id=excluded.space_id,x_mm=excluded.x_mm,
            y_mm=excluded.y_mm,z_mm=excluded.z_mm,yaw_mrad=excluded.yaw_mrad,
            attuned=excluded.attuned,mounted=excluded.mounted,updated_at=excluded.updated_at",
    )?;
    for (owner, id, p, visits) in poses {
        if query.execute(params![
            p.space as u8,
            p.pos.x_mm,
            p.pos.y_mm,
            p.pos.z_mm,
            p.yaw_mrad,
            p.attuned,
            p.mounted,
            id.0,
            owner.0
        ])? != 0
            && visits != 0
        {
            crate::gameplay::edit(db, owner, id, |hero| {
                *hero.milestones.entry("_success:visits".into()).or_default() |= visits;
                Ok(())
            })?;
        }
    }
    Ok(())
}

pub(super) fn read(
    db: &rusqlite::Connection,
    owner: AccountId,
    id: CharId,
) -> crate::DbResult<Option<SavedPosition>> {
    Ok(db
        .row_cached(
            "SELECT space_id,x_mm,y_mm,z_mm,yaw_mrad,attuned,mounted FROM character_positions
               JOIN characters USING(char_id) WHERE account_id=? AND char_id=?",
            params![owner.0, id.0],
            |r| {
                let space = match r.get::<_, u8>(0)? {
                    0 => SpaceId::Exterior,
                    1 => SpaceId::ShrineInterior,
                    2 => SpaceId::Dawnbreak,
                    _ => return Err(rusqlite::Error::InvalidQuery),
                };
                Ok(SavedPosition {
                    space,
                    pos: WorldPos {
                        x_mm: r.get(1)?,
                        y_mm: r.get(2)?,
                        z_mm: r.get(3)?,
                    },
                    yaw_mrad: r.get(4)?,
                    attuned: r.get(5)?,
                    mounted: r.get(6)?,
                })
            },
        )
        .optional()?)
}
