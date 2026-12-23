//! Prioritize committed revocations over game requests, including pre-join sockets.

#[cfg(test)]
use super::Mailbox;
use super::{AccountId, Event, FreeWorldActor, SocketId};
use crate::delivery::Outbox;
use auth::SessionClaims;
#[cfg(test)]
use sim_core::FreeWorld;
use std::sync::atomic::Ordering;
#[cfg(test)]
use tokio::sync::{broadcast, mpsc};

#[cfg(test)]
pub(in crate::world_room) fn spawn(mut room: FreeWorldActor, development: bool) -> Mailbox {
    let (tx, rx) = mpsc::channel(128);
    let revocations = room.accounts.db.revocations();
    if development && !cfg!(test) {
        room.world.set_bot_count(16);
    }
    tokio::spawn(run(room, rx, revocations));
    tx
}

#[cfg(test)]
async fn run(
    mut room: FreeWorldActor,
    mut rx: mpsc::Receiver<Event>,
    mut revocations: broadcast::Receiver<(AccountId, u64)>,
) {
    let mut ticked = false;
    loop {
        // Even when an overloaded tick eats its whole budget, service a
        // waiting mailbox item before taking another one. Fences go first.
        let may_tick = !rx.is_closed() && (!ticked || rx.is_empty());
        let event = tokio::select! {
            biased;
            notice = revocations.recv() => match notice {
                Ok((owner, epoch)) => Some(Event::RevokeAccount(owner,epoch)),
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    revocations = revocations.resubscribe();
                    room.reconcile_sessions().await;
                    continue;
                }
                Err(broadcast::error::RecvError::Closed) => break,
            },
            _ = room.timer.tick(), if may_tick => {
                room.tick(None);
                room.advance_walks().await;
                None
            },
            event = rx.recv() => match event {
                Some(event) => Some(event),
                None => break,
            }
        };
        ticked = event.is_none();
        if let Some(event) = event
            && let Some(reply) = room.handle(event).await
        {
            rx.close();
            let result = room.drain().await;
            drop(room);
            let _ = reply.send(result);
            return;
        }
        room.flush_positions().await;
        room.periodic_checkpoint().await;
        room.expire_turns().await;
    }
}

impl FreeWorldActor {
    pub(super) async fn handle(
        &mut self,
        event: Event,
    ) -> Option<tokio::sync::oneshot::Sender<Result<(), &'static str>>> {
        match event {
            Event::Drain(reply) => return Some(reply),
            Event::Build(owner, epoch, id, edit, reply) => {
                let _ = reply.send(self.edit_build(owner, epoch, id, edit).await);
            }
            Event::Connect(id, out, claims) => self.admit(id, out, claims).await,
            Event::Request(id, frame, arrival) => {
                if self.accounts.runtime.draining.load(Ordering::Acquire) {
                    return None;
                }
                self.observe(id, &frame, arrival);
                let db = self.accounts.db.clone();
                if let Some(s) = self.sessions.get(&id)
                    && let Some(owner) = s.owner
                {
                    self.accounts.db = s.lease.map_or_else(
                        || db.for_session(owner, s.epoch),
                        |lease| db.for_shard(lease),
                    );
                }
                self.request(id, frame).await;
                self.accounts.db = db;
            }
            Event::StreamBarrier(id, done) => {
                if self
                    .sessions
                    .get(&id)
                    .is_some_and(|s| s.character.is_some() && !s.out.stalled())
                {
                    let _ = done.send(());
                }
            }
            Event::Leave(id) => self.leave(id),
            Event::RevokeAccount(owner, epoch) => self.revoke(owner, epoch),
            Event::ChatPermission {
                owner,
                epoch,
                saved,
                realm,
                reply,
            } => {
                let live = self.sessions.values().any(|s| {
                    s.owner == Some(owner)
                        && s.epoch == epoch
                        && s.realm_id == realm
                        && s.character.map(super::saved_character) == Some(saved)
                        && !s.out.stalled()
                });
                let _ = reply.send(live && !self.accounts.runtime.draining.load(Ordering::Acquire));
            }
            Event::Reach {
                owner,
                epoch,
                saved,
                sites,
                reply,
            } => {
                let _ = reply.send(self.stands_at(owner, epoch, saved, &sites));
            }
            Event::Craft {
                owner,
                epoch,
                saved,
                recipe,
                station,
                request,
                reply,
            } => {
                let _ = reply.send(
                    self.craft(owner, epoch, saved, recipe, station, request)
                        .await,
                );
            }
            Event::RefreshSatchel(owner, saved) => self.refresh_satchel(owner, saved).await,
            Event::RefreshRegalia(owner, saved) => self.refresh_regalia(owner, saved).await,
            Event::Bots(count, reply) => {
                let _ = reply.send(self.crowd(count));
            }
        }
        None
    }

    fn observe(
        &mut self,
        id: SocketId,
        frame: &proto::WorldClientEnvelope,
        arrival: tokio::time::Instant,
    ) {
        if let Some(s) = self.sessions.get_mut(&id)
            && frame.seq > s.last_seq
            && s.character.is_some()
        {
            if let Some(owner) = s.owner {
                self.accounts
                    .runtime
                    .antibot
                    .observe(owner, &frame.intent, arrival);
            }
            if let Some(input) = &s.out.steering
                && matches!(
                    frame.intent,
                    proto::WorldClientIntent::MoveTo { .. }
                        | proto::WorldClientIntent::TravelDawnbreak { .. }
                        | proto::WorldClientIntent::WarpWaystone(_)
                        | proto::WorldClientIntent::ToggleShrineDoor
                        | proto::WorldClientIntent::ToggleSkiff
                        | proto::WorldClientIntent::EngagePack { .. }
                )
            {
                input.invalidate();
            }
        }
    }

    async fn admit(&mut self, id: SocketId, out: Outbox, claims: Option<SessionClaims>) {
        // A logout can commit between HTTP upgrade and dispatch of Connect.
        if self.accounts.runtime.draining.load(Ordering::Acquire) || out.stalled() {
            out.close();
            return;
        }
        if let Some(c) = claims
            && (self.accounts.db.session_epoch(c.account_id).await != Ok(c.session_epoch)
                || !crate::auth_http::now().is_ok_and(|at| c.expires_at_secs > at))
        {
            out.close();
            return;
        }
        self.connect(id, out, claims.map(|c| c.account_id));
        if let Some(session) = self.sessions.get_mut(&id)
            && let Some(claims) = claims
        {
            session.epoch = claims.session_epoch;
        }
    }

    fn revoke(&mut self, owner: AccountId, epoch: u64) {
        let stale: Vec<_> = self
            .sessions
            .iter()
            .filter_map(|(&socket, s)| {
                (s.owner == Some(owner) && s.epoch < epoch).then_some(socket)
            })
            .collect();
        for socket in stale {
            self.leave(socket);
        }
    }

    pub(super) async fn reconcile_sessions(&mut self) {
        let owners = self.sessions.values().filter_map(|s| s.owner).collect();
        let valid = self
            .accounts
            .db
            .session_epochs(owners)
            .await
            .unwrap_or_default();
        let stale: Vec<_> = self
            .sessions
            .iter()
            .filter_map(|(&socket, s)| (valid.get(&s.owner?) != Some(&s.epoch)).then_some(socket))
            .collect();
        for socket in stale {
            self.leave(socket);
        }
    }

    pub(super) fn evict_stalled(&mut self) {
        let stalled: Vec<_> = self
            .sessions
            .iter()
            .filter_map(|(&socket, s)| s.out.stalled().then_some(socket))
            .collect();
        for socket in stalled {
            self.leave(socket);
        }
    }
}

#[cfg(test)]
mod tests {
    mod epoch;
    use super::*;
    use crate::{accounts::Accounts, delivery, world_room::BuildEdit};
    use tokio::sync::oneshot;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[tokio::test]
    async fn a_lagging_driver_reconciles_every_owner_before_dispatch_and_loses_no_followup_fence()
    -> TestResult {
        let db = server_db::DbReactor::in_memory()?;
        let (a, _) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
        let (b, _) = db.create_guest(2, "Lune".into(), [0; 12], None).await?;
        let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
        let (out, stale) = delivery::channel(2);
        room.connect(4, out, Some(a));
        let (out, fresh) = delivery::channel(2);
        room.connect(7, out, Some(b));
        let (notices, receipts) = broadcast::channel(1);
        notices.send((a, db.revoke_sessions(a).await?))?;
        notices.send((AccountId(909), 1))?;
        let (tx, rx) = mpsc::channel(2);
        let (first, ack) = oneshot::channel();
        tx.try_send(Event::Bots(None, first))?;
        let driver = tokio::spawn(run(room, rx, receipts));
        ack.await?;
        assert!(*stale.close.borrow());
        assert!(!*fresh.close.borrow());
        notices.send((b, db.revoke_sessions(b).await?))?;
        let (second, ack) = oneshot::channel();
        tx.try_send(Event::Bots(None, second))?;
        ack.await?;
        assert!(*fresh.close.borrow());
        drop(notices);
        driver.await?;
        assert!(tx.is_closed());
        db.close().await?;
        Ok(())
    }

    #[tokio::test]
    async fn fenced_admission_denies_inflight_upgrades_and_never_revokes_fresh_sessions()
    -> TestResult {
        let db = server_db::DbReactor::in_memory()?;
        let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
        let (b, _) = db.create_guest(2, "Sage".into(), [0; 12], None).await?;
        let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
        let claims = |account_id, session_epoch| SessionClaims {
            account_id,
            session_epoch,
            expires_at_secs: u64::MAX,
        };
        let mut sockets = vec![];
        for (i, owner) in [(1, a), (2, a), (3, b)] {
            let (out, rx) = delivery::channel(2);
            room.admit(i, out, Some(claims(owner, 0))).await;
            sockets.push(rx);
        }
        let epoch = db.revoke_sessions(a).await?;
        let (out, old) = delivery::channel(2);
        room.admit(4, out, Some(claims(a, 0))).await;
        assert!(*old.close.borrow());
        let (out, fresh) = delivery::channel(2);
        room.admit(5, out, Some(claims(a, epoch))).await;
        let (out, expired) = delivery::channel(2);
        room.admit(
            6,
            out,
            Some(SessionClaims {
                expires_at_secs: 0,
                ..claims(a, epoch)
            }),
        )
        .await;
        assert!(*expired.close.borrow());
        let _ = room.handle(Event::RevokeAccount(a, epoch)).await;
        assert!(*sockets[0].close.borrow());
        assert!(*sockets[1].close.borrow());
        assert!(!*sockets[2].close.borrow());
        assert!(!*fresh.close.borrow());
        assert_eq!(room.sessions.keys().copied().collect::<Vec<_>>(), [3, 5]);
        let (tx, rx) = oneshot::channel();
        let _ = room
            .handle(Event::Build(
                a,
                0,
                c,
                BuildEdit::Points("force".into(), 1),
                tx,
            ))
            .await;
        assert!(matches!(rx.await?, Err(auth::StoreError::UnknownAccount)));
        db.revoke_sessions(b).await?;
        room.reconcile_sessions().await;
        assert!(!*fresh.close.borrow());
        db.revoke_sessions(a).await?;
        room.reconcile_sessions().await;
        assert!(*fresh.close.borrow());
        assert!(*sockets[2].close.borrow());
        db.close().await?;
        Ok(())
    }

    #[tokio::test]
    async fn drain_stops_admissions_and_requests_before_the_last_flush() -> TestResult {
        let db = server_db::DbReactor::in_memory()?;
        let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
        let (out, active) = delivery::channel(2);
        room.admit(1, out, None).await;
        room.accounts
            .runtime
            .draining
            .store(true, Ordering::Release);
        let (out, late) = delivery::channel(2);
        room.admit(2, out, None).await;
        assert!(*late.close.borrow());
        let frame = proto::WorldClientEnvelope {
            version: proto::WORLD_PROTOCOL_VERSION,
            seq: 1,
            intent: proto::WorldClientIntent::CombatEndTurn,
        };
        let _ = room
            .handle(Event::Request(1, frame, tokio::time::Instant::now()))
            .await;
        assert_eq!(room.sessions[&1].last_seq, 0);
        room.drain().await?;
        assert!(*active.close.borrow());
        db.close().await?;
        Ok(())
    }
}
