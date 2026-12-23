//! No database, socket, room or capacity wait in steady-state routing.
use super::{
    CharId, Cluster, Event, Outbox, REQUESTS, Result, SocketId,
    admission::{self, Target},
};
use std::collections::{BTreeMap, VecDeque};
use tokio::{sync::mpsc, task::JoinSet};

struct Waiting {
    out: Outbox,
    claims: auth::SessionClaims,
    buffered: VecDeque<Event>,
}

pub(super) fn character(event: &Event) -> Option<CharId> {
    match event {
        Event::Build(_, _, id, ..)
        | Event::ChatPermission { saved: id, .. }
        | Event::Craft { saved: id, .. }
        | Event::Reach { saved: id, .. }
        | Event::RefreshSatchel(_, id)
        | Event::RefreshRegalia(_, id) => Some(*id),
        _ => None,
    }
}

pub(super) fn socket(event: &Event) -> Option<SocketId> {
    match event {
        Event::Connect(id, ..)
        | Event::Request(id, ..)
        | Event::StreamBarrier(id, _)
        | Event::Leave(id) => Some(*id),
        _ => None,
    }
}

impl Cluster {
    fn route(&self, event: Event) {
        let Ok(mut d) = self.lock() else { return };
        if let Event::Bots(None, reply) = event {
            let _ = reply.send(d.crowd());
            return;
        }
        if let Event::RevokeAccount(owner, epoch) = event {
            for lane in d.lanes.values_mut() {
                if lane.requests.len() < REQUESTS {
                    lane.requests.push_front(Event::RevokeAccount(owner, epoch));
                    lane.ready.notify_one();
                }
            }
            return;
        }
        let socket = socket(&event);
        let key = if let Some(id) = socket {
            let Some(link) = d.links.get(&id) else { return };
            link.key
        } else {
            character(&event)
                .and_then(|id| d.routes.seat(id))
                .map_or(self.0.home, |s| s.0)
        };
        if let Some(lane) = d.lanes.get_mut(&key)
            && lane.requests.len() < REQUESTS
        {
            lane.requests.push_back(event);
            lane.ready.notify_one();
        } else if let Some(link) = socket.and_then(|id| d.links.get(&id)) {
            link.out.close();
        }
    }

    fn complete(&self, id: SocketId, waiting: Waiting, target: Result<Target>) {
        let event = Event::Connect(id, waiting.out.clone(), Some(waiting.claims));
        if target
            .and_then(|target| self.connect(event, target))
            .is_err()
        {
            waiting.out.close();
            return;
        }
        for event in waiting.buffered {
            self.route(event);
        }
    }
}

pub(super) async fn run(cluster: Cluster, mut rx: mpsc::Receiver<Event>) {
    let mut pending = BTreeMap::<SocketId, Waiting>::new();
    let mut tasks = JoinSet::<(SocketId, Result<Target>)>::new();
    let reply = loop {
        let event = tokio::select! {
            biased;
            completed = tasks.join_next(), if !tasks.is_empty() => {
                if let Some(Ok((id, decision))) = completed && let Some(w) = pending.remove(&id) {
                    cluster.complete(id, w, decision);
                }
                continue;
            }
            next = rx.recv() => match next {
                Some(e) => e,
                None => break None,
            },
        };
        match event {
            Event::Drain(reply) => break Some(reply),
            Event::Connect(id, out, Some(claims)) => {
                if tasks.len() >= 256 || pending.contains_key(&id) {
                    out.close();
                    continue;
                }
                pending.insert(
                    id,
                    Waiting {
                        out,
                        claims,
                        buffered: VecDeque::new(),
                    },
                );
                let accounts = cluster.0.accounts.clone();
                tasks.spawn(async move { (id, admission::resolve(accounts, claims).await) });
            }
            Event::Connect(id, out, None) => {
                let target = Target {
                    key: cluster.0.home,
                    saved: None,
                    fixed: false,
                };
                if cluster
                    .connect(Event::Connect(id, out.clone(), None), target)
                    .is_err()
                {
                    out.close();
                }
            }
            e => {
                if let Some(id) = socket(&e)
                    && let Some(w) = pending.get_mut(&id)
                {
                    if matches!(e, Event::Leave(_)) || w.buffered.len() >= 64 {
                        w.out.close();
                        pending.remove(&id);
                    } else {
                        w.buffered.push_back(e);
                    }
                    continue;
                }
                cluster.route(e);
            }
        }
    };
    rx.close();
    for w in pending.into_values() {
        w.out.close();
    }
    tasks.shutdown().await;
    let result = cluster.shutdown().await;
    if let Some(reply) = reply {
        let _ = reply.send(result);
    }
}
