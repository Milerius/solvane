//! A real process, two real sockets and the production switch.
use super::support::{Fixture, Result, Socket, join, send};
use futures_util::StreamExt;
use kernel::{
    AccountId, CharId, SpaceId,
    mount::{Mount, Ride},
};
use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use serde_json::json;
use server_db::{DbReactor, SavedPosition};
use std::time::Duration;

async fn until(socket: &mut Socket, hero: CharId, mounted: bool) -> Result<Ride> {
    tokio::time::timeout(Duration::from_secs(3), async {
        while let Some(frame) = socket.next().await {
            let bytes = frame?.into_data();
            assert!(bytes.len() <= 4096);
            if let Frame::Snapshot { players, .. } = proto::decode_world_server(&bytes)?
                && let Some(peer) = players.iter().find(|p| p.char_id == hero)
                && peer.ride.mounted == mounted
            {
                return Ok::<_, Box<dyn std::error::Error>>(peer.ride);
            }
        }
        Err("socket closed".into())
    })
    .await?
}

#[tokio::test]
async fn a_neighbor_watches_the_toggle_and_production_refuses_the_shortcut() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let tokens = [app.guest().await?, app.guest().await?];
    let db = DbReactor::open(fixture.0.join("test.db"), None)?;
    let spot = SavedPosition {
        space: SpaceId::Exterior,
        pos: sim_core::SPAWN_POS,
        yaw_mrad: 0,
        attuned: 1,
        mounted: false,
    };
    let rows = (1..=2).map(|i| (AccountId(i), CharId(i), spot, 0));
    db.save_positions(rows.collect()).await?;
    db.close().await?;
    let mut rider = app.socket(&tokens[0]).await?;
    join(&mut rider).await?;
    let mut watcher = app.socket(&tokens[1]).await?;
    join(&mut watcher).await?;
    let equip = json!({"char_id":1,"slot":11,"item_id":"sun_strider"});
    app.json("/api/character/equip", &tokens[0], Some(equip))
        .await?;
    send(&mut rider, 2, Intent::ToggleMount).await?;
    let ride = until(&mut watcher, CharId(1), true).await?;
    assert_eq!(ride.active(), Some(Mount::SunStrider));
    until(&mut rider, CharId(1), true).await?;
    let clear = json!({"char_id":1,"slot":11,"item_id":null});
    app.json("/api/character/equip", &tokens[0], Some(clear))
        .await?;
    assert_eq!(
        until(&mut watcher, CharId(1), false).await?,
        Ride::default()
    );
    drop((rider, watcher, app));

    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let reply = app
        .http("/api/dev/mounts", "", Some(json!({"char_id":1})))
        .await?;
    assert_eq!(reply.status(), 403);
    Ok(())
}
