//! Shutdown is an actor barrier, followed by socket and SQLite writer barriers.
use crate::{
    auth_http::Auth,
    world_room::{Event, Mailbox},
};
use std::{
    io,
    sync::{Arc, atomic::Ordering},
    time::Duration,
};
use tokio::{
    net::TcpListener,
    sync::{oneshot, watch},
    time::timeout,
};

pub(super) struct Sockets(watch::Sender<bool>);

impl Default for Sockets {
    fn default() -> Self {
        Self(watch::channel(false).0)
    }
}

impl Sockets {
    pub fn register(&self) -> watch::Receiver<bool> {
        self.0.subscribe()
    }

    async fn finish(&self) {
        self.0.send_replace(true);
        self.0.closed().await;
    }
}

#[cfg(unix)]
fn signals() -> io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => {},
            _ = terminate.recv() => {},
        }
    })
}

#[cfg(not(unix))]
fn signals() -> io::Result<impl Future<Output = ()>> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}

async fn drain(room: Mailbox) -> io::Result<()> {
    let (tx, rx) = oneshot::channel();
    room.send(Event::Drain(tx))
        .await
        .map_err(|_| io::Error::other("room unavailable"))?;
    rx.await
        .map_err(io::Error::other)?
        .map_err(io::Error::other)
}

async fn bounded_drain(barriers: impl Future<Output = io::Result<()>>) -> io::Result<()> {
    timeout(Duration::from_secs(30), barriers)
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "server drain exceeded 30 seconds"))?
}

pub(super) async fn serve(listener: TcpListener, auth: Arc<Auth>, room: Mailbox) -> io::Result<()> {
    let stop = signals()?;
    let db = auth.accounts.db.clone();
    let runtime = auth.accounts.runtime.clone();
    let app = crate::router(auth, room.clone())
        .into_make_service_with_connect_info::<std::net::SocketAddr>();
    let (shutdown, shutdown_rx) = oneshot::channel();
    println!(
        "Tactical Realm listening on http://{}",
        listener.local_addr()?
    );
    let server = async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = shutdown_rx.await;
            })
            .await
    };
    tokio::pin!(server);
    tokio::select! {
        result = &mut server => return result,
        () = stop => runtime.draining.store(true, Ordering::Release),
    }
    bounded_drain(async {
        let finish = async {
            let committed = drain(room).await;
            let _ = shutdown.send(());
            runtime.sockets.finish().await;
            committed
        };
        let (http, committed) = tokio::join!(&mut server, finish);
        let closed = db.close().await;
        http.and(committed).and(closed)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn development_socket_exits_with_a_close_frame_before_drain_finishes()
    -> Result<(), Box<dyn std::error::Error>> {
        use futures_util::StreamExt;
        use tokio_tungstenite::{client_async, tungstenite::Message};
        let auth = Arc::new(Auth::in_memory());
        let io = crate::tests::client_for(crate::routes_with_auth(auth.clone()));
        let (mut client, _) = client_async("ws://localhost/ws", io).await?;
        timeout(
            Duration::from_secs(2),
            auth.accounts.runtime.sockets.finish(),
        )
        .await?;
        assert_eq!(
            client.next().await.ok_or("no close frame")??,
            Message::Close(None)
        );
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn drain_propagates_missing_actor_lost_receipt_failed_commit_and_deadline() {
        let (room, rx) = mpsc::channel(1);
        drop(rx);
        assert_eq!(
            drain(room).await.unwrap_err().to_string(),
            "room unavailable"
        );
        for fail in [true, false] {
            let (room, mut rx) = mpsc::channel(1);
            let (result, ()) = tokio::join!(bounded_drain(drain(room)), async {
                let Some(Event::Drain(tx)) = rx.recv().await else {
                    panic!("no barrier");
                };
                if fail {
                    let _ = tx.send(Err("commit failed"));
                }
            });
            let error = result.unwrap_err();
            if fail {
                assert_eq!(error.to_string(), "commit failed");
            } else {
                assert_eq!(error.kind(), io::ErrorKind::Other);
            }
        }
        let (room, _rx) = mpsc::channel(1);
        let start = tokio::time::Instant::now();
        let result = bounded_drain(drain(room)).await;
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert_eq!(start.elapsed(), Duration::from_secs(30));
    }

    #[tokio::test]
    async fn socket_barrier_observes_late_registration_and_waits_for_the_last_close() {
        let sockets = Sockets::default();
        let mut old = sockets.register();
        let done = sockets.finish();
        tokio::pin!(done);
        tokio::select! {
            () = &mut done => panic!("released active socket"),
            changed = old.changed() => assert!(changed.is_ok()),
        }
        assert!(*old.borrow());
        let late = sockets.register();
        assert!(*late.borrow());
        drop(old);
        tokio::select! {
            biased;
            () = &mut done => panic!("released late socket"),
            () = std::future::ready(()) => {}
        }
        drop(late);
        done.await;
    }
}
