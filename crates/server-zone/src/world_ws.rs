//! Authenticated world.v8 upgrade and bounded transport for the continent actor.
use crate::{
    auth_http::{Auth, bearer, now},
    delivery::{self, Inbox, STALL},
    limits::SocketLimits,
    world_room::{Event, Mailbox, rejected},
};
use auth::SessionClaims;
use axum::{
    body::Bytes,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode, header},
    response::Response,
};
use proto::{
    WORLD_SUBPROTOCOL, WorldServerEnvelope as Reply, decode_world_client, encode_world_server,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::broadcast,
    time::{Instant, timeout},
};

type Failure = (StatusCode, &'static str);
const INVALID: Failure = (StatusCode::UNAUTHORIZED, "invalid_session");
const HEARTBEAT: Duration = Duration::from_secs(10);
const IDLE_TIMEOUT: Duration = Duration::from_secs(30);
pub(super) const FRAME_BYTES: usize = 4096;

pub(super) async fn upgrade(
    State((room, auth)): State<(Mailbox, Arc<Auth>)>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, Failure> {
    if auth.production() && !same_origin(&headers) {
        return Err((StatusCode::FORBIDDEN, "invalid_origin"));
    }
    // Subscribe before checking the database. A commit between this check and
    // actor admission must also wake an upgrade blocked on a socket send.
    let revocations = auth.accounts.db.revocations();
    let claims = if let Some(token) = session_token(&headers)? {
        let c = auth.claims(token)?;
        if auth.accounts.db.session_epoch(c.account_id).await != Ok(c.session_epoch) {
            return Err(INVALID);
        }
        Some(c)
    } else if auth.production() {
        return Err(INVALID);
    } else {
        None
    };
    let limits = SocketLimits::new(auth.accounts.runtime.clone(), claims.map(|c| c.account_id));
    let stop = auth.accounts.runtime.sockets.register();
    let fence = invalidated(revocations, auth.accounts.db.clone(), claims);
    Ok(ws
        .protocols([WORLD_SUBPROTOCOL])
        .max_message_size(FRAME_BYTES)
        .max_frame_size(FRAME_BYTES)
        .on_upgrade(move |socket| connection(socket, room, claims, limits, stop, fence)))
}

pub(super) async fn invalidated(
    mut events: broadcast::Receiver<(kernel::AccountId, u64)>,
    db: server_db::DbReactor,
    claims: Option<SessionClaims>,
) {
    let Some(c) = claims else {
        return std::future::pending().await;
    };
    loop {
        match events.recv().await {
            Ok((owner, epoch)) if c.account_id == owner && c.session_epoch < epoch => return,
            Ok(_) => {}
            Err(broadcast::error::RecvError::Lagged(_)) => {
                // Subscribe first so a commit racing the catch-up read cannot
                // slip between the saved epoch and the next live notification.
                events = events.resubscribe();
                if !matches!(timeout(STALL,db.session_epoch(c.account_id)).await,
                    Ok(Ok(epoch)) if epoch==c.session_epoch)
                {
                    return;
                }
            }
            Err(broadcast::error::RecvError::Closed) => return,
        }
    }
}

fn same_origin(headers: &HeaderMap) -> bool {
    if [header::HOST, header::ORIGIN]
        .iter()
        .any(|key| headers.get_all(key).iter().count() != 1)
    {
        return false;
    }
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("https://"));
    matches!((host,origin),(Some(h),Some(o)) if !h.is_empty()
        && h.bytes().all(|c| c.is_ascii_alphanumeric() || b".-:[]".contains(&c))
        && h.eq_ignore_ascii_case(o))
}

pub(super) fn session_token(headers: &HeaderMap) -> Result<Option<&str>, Failure> {
    // Browsers cannot set Authorization on an upgrade. Only echo the public protocol.
    let authorization = headers.contains_key(header::AUTHORIZATION);
    if let Some(protocols) = headers.get(header::SEC_WEBSOCKET_PROTOCOL) {
        if headers
            .get_all(header::SEC_WEBSOCKET_PROTOCOL)
            .iter()
            .count()
            != 1
        {
            return Err(INVALID);
        }
        let offered = protocols.to_str().map_err(|_| INVALID)?;
        if authorization && offered.trim() == WORLD_SUBPROTOCOL {
            return bearer(headers).map(Some);
        }
        let (protocol, token) = offered.split_once(',').ok_or(INVALID)?;
        if protocol.trim() != WORLD_SUBPROTOCOL || authorization {
            return Err(INVALID);
        }
        let raw = token.trim().strip_prefix("session.").ok_or(INVALID)?;
        if raw.is_empty() || raw.bytes().any(|b| b.is_ascii_whitespace() || b == b',') {
            return Err(INVALID);
        }
        return Ok(Some(raw));
    }
    authorization.then(|| bearer(headers)).transpose()
}

pub(super) fn next_id() -> u64 {
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

async fn connection(
    mut socket: WebSocket,
    room: Mailbox,
    claims: Option<SessionClaims>,
    mut limits: SocketLimits,
    mut stop: tokio::sync::watch::Receiver<bool>,
    invalidated: impl Future<Output = ()>,
) {
    let id = next_id();
    let (out, mut replies) = delivery::channel(32);
    let mut close = replies.close.clone();
    // A saturated room must not accumulate unadmitted upgrade tasks outside
    // its bounded mailbox, especially during a logout or shutdown.
    if room.try_send(Event::Connect(id, out, claims)).is_err() {
        limits.overload();
        let _ = timeout(STALL, async {
            if let Ok(bytes) = encode_world_server(&rejected(0, "world_full")) {
                let _ = socket.send(Message::Binary(bytes.into())).await;
            }
            let _ = socket.send(Message::Close(None)).await;
        })
        .await;
        return;
    }
    let lifetime = claims.map_or(Duration::MAX, |c| {
        Duration::from_secs(c.expires_at_secs.saturating_sub(now().unwrap_or(u64::MAX)))
    });
    let revoked = async {
        if close.wait_for(|&stop| stop).await.is_err() {
            // Admission may return one final world_full rejection before dropping its sender.
            std::future::pending::<()>().await;
        }
    };
    tokio::select! {
        biased;
        () = revoked => {},
        () = invalidated => {},
        _ = stop.wait_for(|done| *done) => {},
        _ = timeout(lifetime, drive(&mut socket, &room, id, &mut replies, &mut limits)) => {}
    }
    // If even Leave cannot be queued the actor observes the closed outbox
    // on its next tick and runs the same leave/checkpoint path.
    drop(replies);
    let _ = room.try_send(Event::Leave(id));
    let _ = timeout(STALL, socket.send(Message::Close(None))).await;
}

// Keep the two most recent malformed frames. The third in any ten-second
// interval ends the connection. Rate-limited valid intents do not count.
#[derive(Default)]
struct Malformed([Option<Instant>; 2]);

impl Malformed {
    fn exceeded(&mut self, now: Instant) -> bool {
        let [first, second] = self.0;
        self.0 = [second, Some(now)];
        first.is_some_and(|at| now.duration_since(at) < Duration::from_secs(10))
    }
}

async fn write(socket: &mut WebSocket, message: Message) -> bool {
    matches!(timeout(STALL, socket.send(message)).await, Ok(Ok(())))
}

// A count bound on nearby characters is not a byte bound on UTF-8 names.
// In the exceptional oversized case retain the longest nearest-first prefix
// that fits. The recipient is first. Never shorten a battle or receipt.
pub(super) fn encode_reply(reply: &Reply) -> Option<Vec<u8>> {
    encode_bounded(reply, FRAME_BYTES)
}
pub(super) fn encode_bounded(reply: &Reply, limit: usize) -> Option<Vec<u8>> {
    let bytes = encode_world_server(reply).ok()?;
    if bytes.len() <= limit {
        return Some(bytes);
    }
    let mut over = match reply {
        Reply::Welcome { players, .. } | Reply::Snapshot { players, .. } => players.len(),
        _ => return None,
    };
    let mut fit = 0;
    let mut best = None;
    while over > fit + 1 {
        let count = usize::midpoint(fit, over);
        let mut candidate = reply.clone();
        if let Reply::Welcome {
            players, emotes, ..
        }
        | Reply::Snapshot {
            players, emotes, ..
        } = &mut candidate
        {
            players.truncate(count);
            emotes.retain(|e| players.iter().any(|p| p.char_id == e.char_id));
        }
        let trial = encode_world_server(&candidate).ok()?;
        if trial.len() <= limit {
            best = Some(trial);
            fit = count;
        } else {
            over = count;
        }
    }
    best
}

async fn drive(
    socket: &mut WebSocket,
    room: &Mailbox,
    id: u64,
    replies: &mut Inbox,
    limits: &mut SocketLimits,
) {
    let mut malformed = Malformed::default();
    // Outbound snapshots say nothing about whether the browser is still
    // reachable. Use WebSocket control frames so even a pre-Join connection
    // has a deadline, without adding an application message to world.v8.
    let mut last_input = Instant::now();
    let mut pulse = tokio::time::interval_at(last_input + HEARTBEAT, HEARTBEAT);
    pulse.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        let reply = tokio::select! {
            _ = pulse.tick() => {
                if last_input.elapsed() >= IDLE_TIMEOUT
                    || !write(socket, Message::Ping(Bytes::new())).await {
                    break;
                }
                continue;
            }
            reply = replies.recv() => match reply { Some(frame) => frame, None => break },
            incoming = socket.recv() => {
                let Some(Ok(message)) = incoming else { break };
                last_input = Instant::now();
                pulse.reset_at(last_input + HEARTBEAT);
                match message {
                    Message::Binary(bytes) => match decode_world_client(&bytes) {
                        Ok(frame) => {
                            let seq = frame.seq;
                            if limits.accept(&frame.intent) {
                                match room.try_send(Event::Request(id, frame, last_input)) {
                                    Ok(()) => continue,
                                    Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => break,
                                    Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => limits.overload(),
                                }
                            }
                            rejected(seq, "rate_limited")
                        }
                        Err(_) if malformed.exceeded(Instant::now()) => break,
                        Err(_) => rejected(0, "bad_frame"),
                    },
                    Message::Text(_) if malformed.exceeded(Instant::now()) => break,
                    Message::Text(_) => rejected(0, "bad_frame"),
                    Message::Ping(_) | Message::Pong(_) => continue,
                    Message::Close(_) => break,
                }
            }
        };
        let mut reply = reply;
        // world.v8 clients retain their original 32-slot projection.
        if let Reply::Snapshot {
            players, emotes, ..
        }
        | Reply::Welcome {
            players, emotes, ..
        } = &mut reply
            && players.len() > 32
        {
            players.truncate(32);
            emotes.retain(|e| players.iter().any(|p| p.char_id == e.char_id));
        }
        let Some(bytes) = encode_reply(&reply) else {
            break;
        };
        if !write(socket, Message::Binary(bytes.into())).await {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[tokio::test]
    async fn overflow_rechecks_committed_epochs_and_keeps_listening_for_the_next_logout()
    -> Result<(), Box<dyn std::error::Error>> {
        let db = server_db::DbReactor::in_memory()?;
        let (owner, _) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
        let claims = |session_epoch| {
            Some(SessionClaims {
                account_id: owner,
                session_epoch,
                expires_at_secs: u64::MAX,
            })
        };
        let (tx, stale) = broadcast::channel(1);
        let latest = tx.subscribe();
        let missing = tx.subscribe();
        assert_eq!(db.revoke_sessions(owner).await?, 1);
        for n in 1..4 {
            tx.send((kernel::AccountId(60), n))?;
        }
        timeout(STALL, invalidated(stale, db.clone(), claims(0))).await?;
        timeout(
            STALL,
            invalidated(
                missing,
                db.clone(),
                Some(SessionClaims {
                    account_id: kernel::AccountId(500),
                    session_epoch: 0,
                    expires_at_secs: u64::MAX,
                }),
            ),
        )
        .await?;
        let active = invalidated(latest, db.clone(), claims(1));
        tokio::pin!(active);
        for notice in [(owner, 1), (kernel::AccountId(60), 9)] {
            tokio::select! {
                biased;
                () = &mut active => panic!("a live session closed during reconciliation"),
                epoch=db.session_epoch(owner) => assert_eq!(epoch?,1),
            }
            tx.send(notice)?;
        }
        let epoch = db.revoke_sessions(owner).await?;
        tx.send((owner, epoch))?;
        timeout(STALL, active).await?;
        let closed = tx.subscribe();
        drop(tx);
        timeout(STALL, invalidated(closed, db.clone(), claims(epoch))).await?;
        db.close().await?;
        Ok(())
    }

    #[test]
    fn malformed_frames_expire_on_a_sliding_boundary() {
        let mut errors = Malformed::default();
        let start = Instant::now();
        for seconds in [0, 7, 10] {
            assert!(!errors.exceeded(start + Duration::from_secs(seconds)));
        }
        assert!(errors.exceeded(start + Duration::from_secs(16)));
    }

    #[test]
    fn production_requires_one_matching_secure_origin_with_the_same_port() {
        let mut h = HeaderMap::new();
        h.insert(header::HOST, HeaderValue::from_static("One.example:444"));
        assert!(!same_origin(&h));
        for origin in [
            "null",
            "http://one.example:444",
            "https://one.example",
            "https://one.example:444/",
            "https://one.example:444@other.example",
            "https://other.example:444",
        ] {
            h.insert(header::ORIGIN, HeaderValue::from_static(origin));
            assert!(!same_origin(&h));
        }
        let origin = HeaderValue::from_static("https://one.example:444");
        h.insert(header::ORIGIN, origin.clone());
        assert!(same_origin(&h));
        h.append(header::ORIGIN, origin);
        assert!(!same_origin(&h));
        h.insert(header::HOST, HeaderValue::from_static("[::1]"));
        h.insert(header::ORIGIN, HeaderValue::from_static("https://[::1]"));
        assert!(same_origin(&h));
    }

    #[test]
    fn duplicate_ambiguous_malformed_and_mixed_credentials_are_rejected() {
        let mut h = HeaderMap::new();
        assert_eq!(session_token(&h), Ok(None));
        for bad in [
            "world.v8",
            "world.v7, session.abc",
            "world.v8, abc",
            "world.v8, session.",
            "world.v8, session.ab cd",
            "world.v8, session.a, session.b",
        ] {
            h.insert(
                header::SEC_WEBSOCKET_PROTOCOL,
                HeaderValue::from_static(bad),
            );
            assert_eq!(session_token(&h), Err(INVALID));
        }
        let sub = HeaderValue::from_static("world.v8, session.abc");
        h.insert(header::SEC_WEBSOCKET_PROTOCOL, sub.clone());
        assert_eq!(session_token(&h), Ok(Some("abc")));
        h.append(header::SEC_WEBSOCKET_PROTOCOL, sub.clone());
        assert_eq!(session_token(&h), Err(INVALID));
        h.insert(header::SEC_WEBSOCKET_PROTOCOL, sub);
        let auth = HeaderValue::from_static("Bearer abc");
        h.insert(header::AUTHORIZATION, auth.clone());
        assert_eq!(session_token(&h), Err(INVALID));
        h.insert(
            header::SEC_WEBSOCKET_PROTOCOL,
            HeaderValue::from_static("world.v8"),
        );
        assert_eq!(session_token(&h), Ok(Some("abc")));
        h.remove(header::SEC_WEBSOCKET_PROTOCOL);
        assert_eq!(session_token(&h), Ok(Some("abc")));
        h.append(header::AUTHORIZATION, auth);
        assert_eq!(session_token(&h), Err(INVALID));
    }
}
