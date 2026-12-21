//! The canonical bundle is immutable. A rollback is a new numbered activation.
//! The writer commits both records before the zone can publish a pointer.

use crate::DbReactor;
use auth::StoreError;
use rusqlite::{OptionalExtension, params};

impl DbReactor {
    /// Last activated sequence and digest. An empty store has no generation yet.
    pub async fn content_head(&self) -> Result<Option<(u64, [u8; 32])>, StoreError> {
        self.read(|db| {
            let row = db
                .query_row(
                    "SELECT version,digest FROM content_versions ORDER BY version DESC LIMIT 1",
                    [],
                    |row| Ok((row.get(0)?, row.get::<_, Vec<u8>>(1)?)),
                )
                .optional()?;
            row.map(|(v, bytes)| {
                let digest = bytes
                    .try_into()
                    .map_err(|_| StoreError::StorageUnavailable)?;
                Ok((v, digest))
            })
            .transpose()
        })
        .await
    }

    /// Append exactly the next sequence. Stale concurrent publishers cannot win.
    pub async fn record_content(
        &self,
        version: u64,
        digest: [u8; 32],
        canonical: Vec<u8>,
    ) -> Result<(), StoreError> {
        if version == 0
            || version > i64::MAX.cast_unsigned()
            || !(1..=1_048_576).contains(&canonical.len())
            || auth::crypto::sha256(&canonical) != digest
        {
            return Err(StoreError::InvalidTransaction);
        }
        self.write(move |db| {
            db.execute(
                "INSERT INTO content_archives(digest,canonical) VALUES(?,?)
                 ON CONFLICT(digest) DO NOTHING",
                params![digest.as_slice(), canonical],
            )?;
            let saved = db.execute(
                "INSERT INTO content_versions(version,digest)
                 SELECT ?1,digest FROM content_archives
                 WHERE digest=?2 AND canonical=?3
                 AND ?1=(SELECT COALESCE(MAX(version),0)+1 FROM content_versions)",
                params![version, digest.as_slice(), canonical],
            )?;
            if saved != 1 {
                return Err(StoreError::InvalidTransaction.into());
            }
            Ok(())
        })
        .await
    }

    /// Load a referenced bundle. Never fall back to a later activation.
    pub async fn content_archive(
        &self,
        version: u64,
        digest: [u8; 32],
    ) -> Result<Vec<u8>, StoreError> {
        self.read(move |db| {
            db.query_row(
                "SELECT canonical FROM content_versions JOIN content_archives USING(digest)
                 WHERE version=? AND digest=?",
                params![version, digest.as_slice()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| StoreError::InvalidTransaction.into())
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use auth::crypto::sha256;

    #[tokio::test]
    async fn archive_is_immutable_and_numbered_even_when_reverting_to_a_prior_digest()
    -> Result<(), Box<dyn std::error::Error>> {
        let db = DbReactor::in_memory()?;
        let a = sha256(b"A");
        let b = sha256(b"B");
        assert_eq!(db.content_head().await?, None);
        for n in [0, 2, u64::MAX] {
            assert_eq!(
                db.record_content(n, a, vec![65]).await,
                Err(StoreError::InvalidTransaction)
            );
        }
        assert!(db.record_content(1, a, vec![]).await.is_err());
        assert!(db.record_content(1, a, vec![66]).await.is_err());
        assert_eq!(db.content_head().await?, None);
        db.record_content(1, a, vec![65]).await?;
        assert!(db.record_content(1, b, vec![66]).await.is_err());
        assert!(db.record_content(2, a, vec![66]).await.is_err());
        assert_eq!(db.content_head().await?, Some((1, a)));
        db.record_content(2, b, vec![66]).await?;
        db.record_content(3, a, vec![65]).await?;
        assert_eq!(db.content_head().await?, Some((3, a)));
        assert_eq!(db.content_archive(1, a).await?, [65]);
        assert_eq!(db.content_archive(2, b).await?, [66]);
        assert!(db.content_archive(2, a).await.is_err());
        let count = db
            .read(|conn| {
                Ok(
                    conn.query_row("SELECT count(*) FROM content_archives", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                )
            })
            .await?;
        assert_eq!(count, 2);
        db.close().await?;
        Ok(())
    }
}
