//! Separate futures drive the stream reader, stream writer and unreliable lanes.
//! A stalled stream cannot hold a room tick or prevent datagram processing.
use super::{
    Steering,
    budget::Budget,
    wire::{self, Result},
};
use crate::{
    auth_http::{Auth, now},
    delivery::{self, Inbox},
    delta::Codec,
    limits::SocketLimits,
    quota::Flood,
    world_room::{Event, Mailbox, rejected},
    world_ws,
};
use auth::SessionClaims;
use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Reply};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::{broadcast, mpsc, oneshot, watch},
    time::{Instant, timeout},
};
use wtransport::{Connection, RecvStream, SendStream};

struct Records {
    frames: Vec<Vec<u8>>,
    written: Option<oneshot::Sender<()>>,
}

pub(super) struct Client {
    tx: SendStream,
    rx: RecvStream,
    token: String,
    claims: SessionClaims,
    changes: broadcast::Receiver<(kernel::AccountId, u64)>,
}

pub(super) async fn authenticate(conn: &Connection, auth: &Auth) -> Result<Client> {
    let (mut tx, mut rx) = conn.accept_bi().await.map_err(|_| ())?;
    let message = wire::read(&mut rx).await?;
    let token = wire::hello(&message)?;
    let changes = auth.accounts.db.revocations();
    let claims = auth.claims(token).map_err(|_| ())?;
    if auth.accounts.runtime.draining.load(Ordering::Acquire)
        || auth.accounts.db.session_epoch(claims.account_id).await != Ok(claims.session_epoch)
        || !auth.accounts.runtime.session(claims.account_id)
    {
        return Err(());
    }
    let [lo, hi] = proto::WORLD_PROTOCOL_VERSION.to_le_bytes();
    wire::write(&mut tx, &mut Vec::new(), &[128, lo, hi]).await?;
    Ok(Client {
        tx,
        rx,
        token: token.to_owned(),
        claims,
        changes,
    })
}

#[derive(Default)]
struct StreamView {
    codec: Codec,
    generation: u64,
}

struct Link<'a> {
    id: u64,
    owner: kernel::AccountId,
    room: Mailbox,
    conn: &'a Connection,
    auth: &'a Arc<Auth>,
    limits: Mutex<SocketLimits>,
    joined: AtomicBool,
    seen: Mutex<Instant>,
    queue: mpsc::Sender<Records>,
    view: Mutex<StreamView>,
    steering: Steering,
}

pub(super) async fn run(conn: &Connection, client: Client, auth: &Arc<Auth>, room: Mailbox) {
    let Client {
        tx,
        rx,
        token,
        claims,
        changes,
    } = client;
    let (mut out, mut inbox) = delivery::channel(32);
    let steering = Steering::default();
    out.steering = Some(steering.clone());
    let (cue_tx, cues) = mpsc::channel(2);
    out.cues = Some(cue_tx);
    let id = world_ws::next_id();
    if room
        .try_send(Event::Connect(id, out, Some(claims)))
        .is_err()
    {
        return;
    }
    let (queue, queued) = mpsc::channel(2);
    let limits = SocketLimits::new(auth.accounts.runtime.clone(), Some(claims.account_id));
    let link = Link {
        id,
        owner: claims.account_id,
        room,
        conn,
        auth,
        queue,
        limits: Mutex::new(limits),
        joined: AtomicBool::new(false),
        seen: Mutex::new(Instant::now()),
        view: Mutex::default(),
        steering,
    };
    let mut close = inbox.close.clone();
    let poses = inbox.poses();
    let ttl = Duration::from_secs(
        claims
            .expires_at_secs
            .saturating_sub(now().unwrap_or(u64::MAX)),
    );
    tokio::select! {
        biased;
        () = world_ws::invalidated(changes, auth.accounts.db.clone(), Some(claims)) => {},
        _ = close.wait_for(|done| *done) => {},
        _ = conn.closed() => {},
        _ = conn.accept_bi() => {},
        _ = conn.accept_uni() => {},
        _ = timeout(ttl, link.watchdog()) => {},
        _ = link.input(rx, &token) => {},
        _ = link.output(tx, &mut inbox, queued, cues) => {},
        _ = link.motion() => {},
        _ = link.replicate(poses) => {},
    }
    drop(inbox);
    let _ = link.room.try_send(Event::Leave(id));
}

fn world(reply: &Reply) -> Result<Vec<Vec<u8>>> {
    let body = world_ws::encode_bounded(reply, 4095).ok_or(())?;
    let mut bytes = Vec::with_capacity(body.len() + 1);
    bytes.push(wire::WORLD | 128);
    bytes.extend_from_slice(&body);
    Ok(vec![bytes])
}

impl Link<'_> {
    async fn watchdog(&self) -> Result<()> {
        let mut pulse = tokio::time::interval(Duration::from_secs(5));
        pulse.tick().await;
        loop {
            pulse.tick().await;
            if !self.joined.load(Ordering::Acquire)
                || self.seen.lock().map_err(|_| ())?.elapsed() >= Duration::from_secs(30)
            {
                return Err(());
            }
        }
    }

    fn seen(&self) -> Result<()> {
        *self.seen.lock().map_err(|_| ())? = Instant::now();
        Ok(())
    }

    // Before changing from queued actor input to an inline RPC, wait for
    // preceding actions (including handoffs) on this same reliable stream.
    async fn barrier(&self) -> Result<()> {
        let (done, prior) = oneshot::channel();
        self.room
            .try_send(Event::StreamBarrier(self.id, done))
            .map_err(|_| ())?;
        timeout(delivery::STALL, prior)
            .await
            .map_err(|_| ())?
            .map_err(|_| ())
    }

    async fn input(&self, mut rx: RecvStream, token: &str) -> Result<()> {
        let mut budget = Budget::default();
        let mut pending = false;
        loop {
            // Complete each read in this future. select! never cancels a partial prefix
            // merely because an unrelated datagram or snapshot became available.
            let data = wire::read(&mut rx).await?;
            if !budget.record(data.len()) {
                return Err(());
            }
            self.seen()?;
            let (&tag, body) = data.split_first().ok_or(())?;
            if self.auth.accounts.runtime.draining.load(Ordering::Acquire) {
                return Err(());
            }
            let frames = if tag == wire::WORLD {
                let frame = proto::decode_world_client(body).map_err(|_| ())?;
                if matches!(frame.intent, Intent::Steer { .. }) {
                    return Err(());
                }
                let seq = frame.seq;
                if self.limits.lock().map_err(|_| ())?.accept(&frame.intent)
                    && self
                        .room
                        .try_send(Event::Request(self.id, frame, Instant::now()))
                        .is_ok()
                {
                    pending = true;
                    continue;
                }
                if pending {
                    self.barrier().await?;
                }
                world(&rejected(seq, "rate_limited"))?
            } else if self.joined.load(Ordering::Acquire) {
                if pending {
                    self.barrier().await?;
                }
                wire::rpc(self.auth, &self.room, token, tag, body).await?
            } else {
                return Err(());
            };
            pending = false;
            let (written, delivered) = oneshot::channel();
            self.queue
                .try_send(Records {
                    frames,
                    written: Some(written),
                })
                .map_err(|_| ())?;
            timeout(delivery::STALL, delivered)
                .await
                .map_err(|_| ())?
                .map_err(|_| ())?;
        }
    }

    async fn output(
        &self,
        mut tx: SendStream,
        inbox: &mut Inbox,
        mut queued: mpsc::Receiver<Records>,
        mut cues: mpsc::Receiver<crate::luau_host::Proposal>,
    ) -> Result<()> {
        let mut record = Vec::with_capacity(4098);
        loop {
            let (out, joined) = tokio::select! {
                biased;
                frame = inbox.reliable() => {
                    let reply = frame.ok_or(())?;
                    let out = Records { frames: world(&reply)?, written: None };
                    (out, matches!(reply, Reply::Welcome { .. }))
                }
                side = queued.recv() => (side.ok_or(())?, false),
                cue = cues.recv(), if self.joined.load(Ordering::Acquire) => {
                    (Records { frames: vec![cue.ok_or(())?.packet()], written: None }, false)
                }
            };
            for frame in out.frames {
                wire::write(&mut tx, &mut record, &frame).await?;
            }
            if let Some(done) = out.written {
                let _ = done.send(());
            }
            if joined {
                self.joined.store(true, Ordering::Release);
            }
        }
    }

    async fn motion(&self) -> Result<()> {
        let mut budget = Budget::default();
        let mut flood = Flood::default();
        let mut count = 0u8;
        loop {
            count = count.wrapping_add(1);
            if count.is_multiple_of(32) {
                tokio::task::yield_now().await;
            }
            let data = self.conn.receive_datagram().await.map_err(|_| ())?;
            // Excess motion is dropped below. A sender no display could drive
            // loses the connection, joined or not.
            if !flood.admit(data.len()) {
                self.auth.accounts.runtime.limited();
                return Err(());
            }
            if !self.joined.load(Ordering::Acquire) {
                continue;
            }
            if !matches!(
                (data.first().copied(), data.len()),
                (Some(wire::ACK), 9) | (Some(wire::STEER), 15)
            ) {
                return Err(());
            }
            if (data[0] == wire::ACK && !budget.ack())
                || (data[0] == wire::STEER && !budget.record(data.len()))
            {
                continue;
            }
            self.seen()?;
            let word = |i: usize| {
                data[i..i + 4]
                    .try_into()
                    .map(u32::from_le_bytes)
                    .map_err(|_| ())
            };
            let (view, tick) = (word(1)?, word(5)?);
            let mut state = self.view.lock().map_err(|_| ())?;
            state.codec.acknowledge(view, tick);
            if data[0] == wire::STEER && state.codec.installed(view) {
                let dir_x = i8::from_le_bytes([data[13]]);
                let dir_z = i8::from_le_bytes([data[14]]);
                let intent = Intent::Steer { dir_x, dir_z };
                if self.limits.lock().map_err(|_| ())?.accept(&intent)
                    && self
                        .steering
                        .submit(word(9)?, dir_x, dir_z, state.generation)
                {
                    self.auth
                        .accounts
                        .runtime
                        .antibot
                        .observe(self.owner, &intent, Instant::now());
                }
            }
        }
    }

    async fn replicate(&self, mut poses: watch::Receiver<Option<Reply>>) -> Result<()> {
        loop {
            poses.changed().await.map_err(|_| ())?;
            if !self.joined.load(Ordering::Acquire) {
                continue;
            }
            let (applied, generation) = self.steering.sample();
            let batch = {
                let mut state = self.view.lock().map_err(|_| ())?;
                if state.generation != generation {
                    state.generation = generation;
                    state.codec.reset();
                }
                let rules = &self.auth.accounts.content.current().rules;
                state.codec.content(rules.version(), rules.digest());
                let frame = poses.borrow_and_update();
                state
                    .codec
                    .publish(frame.as_ref().ok_or(())?, applied)
                    .map_err(|_| ())?
            };
            if !batch.reliable.is_empty() {
                self.queue
                    .try_send(Records {
                        frames: batch.reliable,
                        written: None,
                    })
                    .map_err(|_| ())?;
            }
            if let Some(bytes) = batch.datagram {
                self.conn.send_datagram(bytes).map_err(|_| ())?;
            }
        }
    }
}
