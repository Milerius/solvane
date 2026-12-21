//! Tick scheduling and revocation are independent per zone and run.
use super::{
    Arc, Duration, Event, FreeWorldActor, Instant, Node, Notify, PERIOD, Result, Routing,
    UNAVAILABLE, handoff::Batch,
};
use sim_core::{FreeWorld, FreeWorldClock};
use tokio::{sync::broadcast::error::RecvError, time};

enum Work {
    Install(Box<Batch>),
    Request(Event),
    Stop,
    Tick,
}

// Reserve reply credit before dequeuing a command. An account with a
// full FIFO waits for the next turn while others can still use their credits.
fn ready_for(
    event: &Event,
    routing: &Routing,
    links: &std::collections::BTreeMap<u64, super::Link>,
) -> bool {
    if !routing.ready(event) {
        return false;
    }
    match event {
        Event::Request(socket, ..) | Event::StreamBarrier(socket, _) => {
            links.get(socket).is_none_or(|link| link.out.reply_credit())
        }
        _ => true,
    }
}

impl Node {
    async fn receive(&self, ready: &Notify, routing: &Routing) -> Result<Work> {
        loop {
            {
                let mut d = self.cluster.lock()?;
                let stop = d.stop;
                let super::Directory { lanes, links, .. } = &mut *d;
                let lane = lanes.get_mut(&self.key).ok_or(UNAVAILABLE)?;
                if let Some(batch) = lane.transfers.pop_front() {
                    return Ok(Work::Install(Box::new(batch)));
                }
                if stop {
                    return Ok(Work::Stop);
                }
                if let Some(i) = lane
                    .requests
                    .iter()
                    .position(|event| ready_for(event, routing, links))
                {
                    return Ok(Work::Request(lane.requests.remove(i).ok_or(UNAVAILABLE)?));
                }
            }
            ready.notified().await;
        }
    }

    fn retire(&self) -> Result<bool> {
        let mut d = self.cluster.lock()?;
        let lane = d.lanes.get(&self.key).ok_or(UNAVAILABLE)?;
        if d.closing
            || d.load(self.key) > 0
            || !lane.requests.is_empty()
            || !lane.transfers.is_empty()
        {
            return Ok(false);
        }
        d.lanes.remove(&self.key);
        d.private = d.private.saturating_sub(1);
        self.cluster.report(&d);
        Ok(true)
    }

    fn configure(&self, room: &mut FreeWorldActor, bots: usize) {
        let now = self.cluster.clock();
        let delta = Duration::from_millis(now.saturating_add(1).saturating_mul(100));
        room.timer = time::interval_at(self.cluster.0.origin + delta, PERIOD);
        room.timer
            .set_missed_tick_behavior(time::MissedTickBehavior::Skip);
        room.world.resource_mut::<FreeWorldClock>().tick = now;
        if let Ok(d) = self.cluster.lock()
            && let Some((tick, skiff)) = d.skiff
        {
            room.world.resource_mut::<FreeWorldClock>().tick = tick;
            *room.world.resource_mut::<sim_core::SkiffState>() = skiff;
        }
        if bots > 0 {
            room.world.set_bot_count(bots);
        }
        room.routing.node = Some(self.clone());
    }
}

pub(super) async fn run(
    node: Node,
    restored: Option<FreeWorldActor>,
    bots: usize,
    ready: Arc<Notify>,
) -> Result {
    let mut room = restored.unwrap_or_else(|| FreeWorldActor::new(node.cluster.0.accounts.clone()));
    node.configure(&mut room, bots);
    let mut revocations = room.accounts.db.revocations();
    let mut last_live = Instant::now();
    let mut processed = 0;
    let mut ticked = false;
    loop {
        let work = tokio::select! {
            biased;
            notice = revocations.recv() => match notice {
                Ok((a, epoch)) => Work::Request(Event::RevokeAccount(a, epoch)),
                Err(RecvError::Lagged(_)) => {
                    revocations = revocations.resubscribe();
                    room.reconcile_sessions().await;
                    continue;
                }
                Err(RecvError::Closed) => return Err(UNAVAILABLE),
            },
            // After a tick, give ready work one turn even if the next tick is
            // overdue. Never disable the clock based on a stale credit check.
            item = node.receive(&ready, &room.routing), if ticked => item?,
            _ = room.timer.tick() => Work::Tick,
            item = node.receive(&ready, &room.routing), if !ticked && processed < 256 => item?,
        };
        ticked = matches!(work, Work::Tick);
        match work {
            Work::Stop => return room.drain().await,
            Work::Install(batch) => room.install(*batch).await?,
            Work::Request(event) => {
                processed += 1;
                let connected = if let Event::Connect(id, ..) = event {
                    Some(id)
                } else {
                    None
                };
                room.handle(event).await;
                if let Some(id) = connected
                    && !room.sessions.contains_key(&id)
                {
                    node.remove(id);
                }
            }
            Work::Tick => {
                processed = 0;
                room.tick(None);
                room.advance_walks().await;
                if node.key.shard.private()
                    && room.sessions.is_empty()
                    && last_live.elapsed() >= Duration::from_secs(60)
                {
                    room.flush_positions().await;
                    if room.flush_battles(true).await.is_ok()
                        && room.checkpoints.clean()
                        && node.retire()?
                    {
                        return Ok(());
                    }
                }
            }
        }
        if !room.sessions.is_empty() {
            last_live = Instant::now();
        }
        room.expire_turns().await;
        room.transfer_boundaries().await?;
        room.flush_positions().await;
        room.periodic_checkpoint().await;
    }
}
