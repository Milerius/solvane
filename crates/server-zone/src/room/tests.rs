use super::*;
use i18n::Locale;
use kernel::{CellCoord, SpellId};
use sim_core::MatchSnapshot;

#[test]
fn legacy_reasons_are_stable_across_server_and_simulation_changes() {
    use CommandError::{
        BlockedLineOfSight, InsufficientResources, InvalidCell, MatchFinished, NotYourTurn,
        OutOfRange, UnknownSpell,
    };
    for (error, key) in [
        (MatchFinished, "finished"),
        (NotYourTurn, "not_your_turn"),
        (InvalidCell, "invalid_cell"),
        (InsufficientResources, "no_points"),
        (OutOfRange, "out_of_range"),
        (BlockedLineOfSight, "blocked"),
        (UnknownSpell, "unknown_spell"),
    ] {
        assert_eq!(reason(error), key);
    }
}

#[tokio::test]
async fn invalid_names_double_join_and_closed_receivers_cannot_claim_a_seat() {
    let room = spawn();
    let mut client = Client::connect(&room, 15).await;
    let join = |name: &str| ClientIntent::Join {
        hero_name: name.into(),
        locale: Locale::En,
    };
    for (index, name) in [" ", "bad\nname", "this name is much too long"]
        .into_iter()
        .enumerate()
    {
        let seq = index as u64 + 1;
        client.send(seq, join(name)).await;
        assert_eq!(
            client.next().await,
            ServerEnvelope::Rejected {
                seq,
                reason: "invalid_name".into()
            }
        );
    }
    let hero = client.join(4, "Mira").await;
    assert_eq!(hero.units[0].name, "Mira");
    client.send(5, join("Someone")).await;
    assert_eq!(
        client.next().await,
        ServerEnvelope::Rejected {
            seq: 5,
            reason: "already_joined".into()
        }
    );
    client.replies.close();
    client.send(6, ClientIntent::Ping { client_ms: 4 }).await;
    client.send(7, ClientIntent::Reset).await;
    let mut peer = Client::connect(&room, 16).await;
    assert_eq!(peer.join(1, "Sage").await.units[0].name, "Sage");
}

struct Client {
    id: u64,
    room: Mailbox,
    replies: mpsc::Receiver<ServerEnvelope>,
}

impl Client {
    async fn connect(room: &Mailbox, id: u64) -> Self {
        let (out, replies) = mpsc::channel(16);
        assert!(room.send(Event::Connect(id, out)).await.is_ok());
        Self {
            id,
            room: room.clone(),
            replies,
        }
    }

    async fn send(&self, seq: u64, intent: ClientIntent) {
        let frame = ClientEnvelope {
            version: PROTOCOL_VERSION,
            seq,
            intent,
        };
        assert!(self.room.send(Event::Request(self.id, frame)).await.is_ok());
    }

    async fn next(&mut self) -> ServerEnvelope {
        let Ok(Some(reply)) =
            tokio::time::timeout(std::time::Duration::from_secs(2), self.replies.recv()).await
        else {
            panic!("missing room reply")
        };
        reply
    }

    async fn join(&mut self, seq: u64, name: &str) -> MatchSnapshot {
        self.send(
            seq,
            ClientIntent::Join {
                hero_name: name.into(),
                locale: Locale::Ja,
            },
        )
        .await;
        let ServerEnvelope::Welcome {
            version: PROTOCOL_VERSION,
            unit_id: HERO,
            snapshot,
        } = self.next().await
        else {
            panic!("expected welcome")
        };
        snapshot
    }

    async fn update(&mut self, seq: u64) -> MatchSnapshot {
        let ServerEnvelope::StateUpdate {
            last_seq, snapshot, ..
        } = self.next().await
        else {
            panic!("expected state update")
        };
        assert_eq!(last_seq, seq);
        snapshot
    }
}

fn movement() -> ClientIntent {
    ClientIntent::Command(CombatCommand::Move {
        actor: HERO,
        to: CellCoord::new(3, 3),
    })
}

#[tokio::test]
async fn combat_retry_enemy_phase_and_reset() {
    let room = spawn();
    let mut player = Client::connect(&room, 1).await;
    let start = player.join(1, "  Mira  ").await;
    assert_eq!(start.units[0].name, "Mira");
    player.send(2, movement()).await;
    let moved = player.update(2).await;
    assert_eq!(moved.units[0].pos, CellCoord::new(3, 3));
    assert_eq!(moved.units[0].mp, 1);
    let cast = ClientIntent::Command(CombatCommand::Cast {
        actor: HERO,
        spell: SpellId(0),
        target: CellCoord::new(5, 2),
    });
    player.send(3, cast.clone()).await;
    let hit = player.update(3).await;
    assert_eq!(hit.units[0].ap, 4);
    assert_eq!(hit.units[1].hp, 64);
    assert_eq!(hit.state.revision, 2);

    player.send(3, cast.clone()).await;
    player.send(2, cast).await;
    // A later join reads the actor's state after both retries, before AP refreshes.
    let mut peer = Client::connect(&room, 2).await;
    assert_eq!(peer.join(1, "Peer").await, hit);
    player
        .send(
            4,
            ClientIntent::Command(CombatCommand::EndTurn { actor: HERO }),
        )
        .await;
    let round = player.update(4).await;
    assert_eq!(round, peer.update(1).await);
    assert_eq!(round.state.round, 2);
    assert_eq!(round.state.turn_order[round.state.active_index], HERO);
    assert_eq!((round.units[0].ap, round.units[0].mp), (6, 3));
    assert!(round.units[0].hp < hit.units[0].hp);
    assert_ne!(round.units[1].pos, hit.units[1].pos);
    assert_ne!(round.units[2].pos, hit.units[2].pos);
    peer.send(2, ClientIntent::Reset).await;
    assert_eq!(peer.update(2).await, start);
    assert_eq!(player.update(4).await, start);
    player.send(4, movement()).await;
    player.send(5, ClientIntent::Ping { client_ms: 123 }).await;
    assert_eq!(player.next().await, ServerEnvelope::Pong { client_ms: 123 });
}

#[tokio::test]
async fn only_joined_sessions_can_control_the_hero_or_receive_state() {
    let room = spawn();
    let mut player = Client::connect(&room, 1).await;
    let mut other = Client::connect(&room, 2).await;
    other.send(1, ClientIntent::Reset).await;
    assert!(matches!(
        other.next().await,
        ServerEnvelope::Rejected { seq: 1, .. }
    ));
    player.join(1, "Mira").await;
    player
        .send(
            2,
            ClientIntent::Command(CombatCommand::EndTurn { actor: UnitId(2) }),
        )
        .await;
    assert!(matches!(
        player.next().await,
        ServerEnvelope::Rejected { seq: 2, .. }
    ));
    player
        .send(
            3,
            ClientIntent::Command(CombatCommand::Move {
                actor: HERO,
                to: CellCoord::new(3, 2),
            }),
        )
        .await;
    assert!(matches!(
        player.next().await,
        ServerEnvelope::Rejected { seq: 3, .. }
    ));
    player.send(4, movement()).await;
    let moved = player.update(4).await;
    assert_eq!(moved.state.revision, 1);
    assert_eq!(other.join(2, "Peer").await, moved);
}
