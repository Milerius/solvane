//! Writer-owned identity links. Never merge by email, wallet or display name.

use crate::sql::CachedSql;
use crate::{DbReactor, DbResult, repository};
use auth::{StoreError, privy::VerifiedPrivy};
use kernel::AccountId;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// A linked sign-in method visible to the account owner.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Identity {
    /// Lowercase provider code.
    pub provider: String,
    /// Provider-scoped durable identity.
    pub provider_subject: String,
    /// Verified address, when supplied by the issuer.
    pub email: Option<String>,
    /// Canonical EVM address, unique across all accounts.
    pub wallet_address: Option<String>,
    /// First successful link time in Unix milliseconds.
    pub linked_at_ms: u64,
}

pub(super) fn epoch(db: &Connection, owner: AccountId) -> DbResult<u64> {
    db.prepare_cached("SELECT session_epoch FROM accounts WHERE account_id=?")?
        .query_row([owner.0], |row| Ok(row.get::<_, i64>(0)?.cast_unsigned()))
        .optional()?
        .ok_or_else(|| StoreError::UnknownAccount.into())
}

pub(super) fn revoke(db: &Connection, owner: AccountId) -> DbResult<u64> {
    let next = epoch(db, owner)?
        .checked_add(1)
        .ok_or(StoreError::IdExhausted)?;
    db.execute_cached(
        "UPDATE accounts SET session_epoch=? WHERE account_id=?",
        params![next.cast_signed(), owner.0],
    )?;
    Ok(next)
}

fn lookup(db: &Connection, provider: &str, subject: &str) -> DbResult<Option<AccountId>> {
    Ok(db
        .prepare_cached(
            "SELECT account_id FROM account_identities
            WHERE provider=? AND provider_subject=?",
        )?
        .query_row([provider, subject], |r| Ok(AccountId(r.get(0)?)))
        .optional()?)
}

fn bind(
    db: &Connection,
    owner: AccountId,
    provider: &str,
    subject: &str,
    email: Option<&str>,
    wallet: Option<&str>,
    now_ms: u64,
) -> DbResult<()> {
    // A changed wallet requires a separate replacement proof and policy.
    if let Some(address) = wallet
        && db
            .prepare_cached(
                "SELECT 1 FROM account_identities WHERE wallet_address=?
            AND (account_id<>? OR provider_subject<>?)",
            )?
            .exists(params![address, owner.0, subject])?
    {
        return Err(StoreError::AccountAlreadyLinked.into());
    }
    let affected = db.prepare_cached(
        "INSERT INTO account_identities(account_id,provider,provider_subject,email,wallet_address,linked_at_ms)
         VALUES(?,?,?,?,?,?)
         ON CONFLICT(provider,provider_subject) DO UPDATE SET
            email=COALESCE(excluded.email,email),
            wallet_address=COALESCE(excluded.wallet_address,wallet_address)
         WHERE account_id=excluded.account_id AND (wallet_address IS NULL OR
            excluded.wallet_address IS NULL OR wallet_address=excluded.wallet_address)"
    )?.execute(params![owner.0,provider,subject,email,wallet,now_ms])?;
    if affected != 1 {
        return Err(StoreError::AccountAlreadyLinked.into());
    }
    Ok(())
}

impl DbReactor {
    /// Cheap indexed epoch check for handshakes and the ingress fence.
    pub async fn session_epoch(&self, owner: AccountId) -> Result<u64, StoreError> {
        self.read(move |db| epoch(db, owner)).await
    }

    /// Catch up a lagged room in one writer read. An absent account has no
    /// valid epoch and can never inherit a newly created guest's epoch zero.
    pub async fn session_epochs(
        &self,
        owners: BTreeSet<AccountId>,
    ) -> Result<BTreeMap<AccountId, u64>, StoreError> {
        self.read(move |db| {
            let mut active = BTreeMap::new();
            for owner in owners {
                match epoch(db, owner) {
                    Ok(value) => {
                        active.insert(owner, value);
                    }
                    Err(crate::DbError::Domain(StoreError::UnknownAccount)) => {}
                    Err(e) => return Err(e),
                }
            }
            Ok(active)
        })
        .await
    }

    /// List only this owner's links, in first-link order.
    pub async fn identities(&self, owner: AccountId) -> Result<Vec<Identity>, StoreError> {
        self.read(move |db| {
            let mut query = db.prepare_cached(
                "SELECT provider,provider_subject,email,wallet_address,
                linked_at_ms FROM account_identities WHERE account_id=? ORDER BY id",
            )?;
            Ok(query
                .query_map([owner.0], |r| {
                    Ok(Identity {
                        provider: r.get(0)?,
                        provider_subject: r.get(1)?,
                        email: r.get(2)?,
                        wallet_address: r.get(3)?,
                        linked_at_ms: r.get(4)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?)
        })
        .await
    }

    /// Resolve a verified DID, or explicitly attach it to the authenticated owner.
    /// The caller's epoch is rechecked in the same savepoint as every link.
    pub async fn privy_account(
        &self,
        proof: VerifiedPrivy,
        link: Option<(AccountId, u64)>,
        now_ms: u64,
    ) -> Result<AccountId, StoreError> {
        self.identity_write(move |db| {
            let existing = lookup(db, "privy", proof.subject())?;
            let mut fence = None;
            let owner = if let Some((id, expected)) = link {
                let account = repository::account(db, id)?;
                if account.session_epoch != expected {
                    return Err(StoreError::UnknownAccount.into());
                }
                if existing.is_some_and(|other| other != id) {
                    return Err(StoreError::AccountAlreadyLinked.into());
                }
                if account.is_guest() {
                    fence = Some((id, revoke(db, id)?));
                }
                id
            } else if let Some(id) = existing {
                id
            } else {
                repository::edit_roster(db, None, auth::AccountStore::create_guest)?
            };
            bind(
                db,
                owner,
                "privy",
                proof.subject(),
                proof.email(),
                proof.wallet(),
                now_ms,
            )?;
            for (provider, subject) in proof.social() {
                bind(db, owner, provider, subject, None, None, now_ms)?;
            }
            Ok((owner, fence))
        })
        .await
    }
}
