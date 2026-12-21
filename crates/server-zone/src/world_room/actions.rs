//! Sequence checks, intent dispatch and free-world interactions.

use super::{FreeWorldActor, SocketId, combat::is_combat, rejected, saved_character};
use crate::quests;
use bevy_ecs::world::World;
use kernel::{AccountId, CharId};
use proto::{WorldClientEnvelope, WorldClientIntent as Intent, WorldServerEnvelope as Reply};
use sim_core::{
    CombatRoom, HarvestLedger, harvest_node, set_player_class, set_player_run_mode,
    set_player_steering, toggle_shrine_door, trigger_emote, try_set_player_destination,
    warp_waystone,
};

impl FreeWorldActor {
    pub(super) async fn request(&mut self, id: SocketId, frame: WorldClientEnvelope) {
        let Some(session) = self.sessions.get_mut(&id) else {
            return;
        };
        let seq = frame.seq;
        let reply = if seq <= session.last_seq {
            rejected(seq, "duplicate_seq")
        } else {
            // Consume even rejected actions so retries cannot succeed after a state change.
            session.last_seq = seq;
            match (session.character, frame.intent) {
                (_, Intent::Ping { client_ms }) => Reply::Pong { client_ms },
                (Some(_), Intent::Join { .. }) => rejected(seq, "world_already_joined"),
                (
                    None,
                    Intent::Join {
                        name,
                        class,
                        appearance,
                        equipment,
                        ..
                    },
                ) => match self.join(id, &name, class, appearance, equipment).await {
                    Ok(welcome) => welcome,
                    Err(reason) => rejected(seq, reason),
                },
                (None, _) => rejected(seq, "world_join_first"),
                (Some(character), action)
                    if self
                        .world
                        .resource::<CombatRoom>()
                        .battle(character)
                        .is_some_and(sim_core::ActiveBattle::walking) =>
                {
                    match self.explore(character, action).await {
                        Ok(()) => return,
                        Err(reason) => rejected(seq, reason),
                    }
                }
                (Some(character), action) if is_combat(&action) => {
                    match self.combat(id, character, &action).await {
                        Ok(()) => return,
                        Err(reason) => rejected(seq, reason),
                    }
                }
                (Some(character), _)
                    if self
                        .world
                        .resource::<CombatRoom>()
                        .battle(character)
                        .is_some() =>
                {
                    rejected(seq, "combat_busy")
                }
                (
                    Some(character),
                    Intent::SetAppearance {
                        appearance,
                        equipment,
                        name,
                    },
                ) => {
                    let owner = session.owner;
                    match self
                        .save(owner, character, appearance, equipment, name)
                        .await
                    {
                        Ok(()) => return,
                        Err(reason) => rejected(seq, reason),
                    }
                }
                (Some(character), action) => {
                    let result = self.interact(id, character, action).await;
                    match result {
                        Ok(()) => return,
                        Err(reason) => rejected(seq, reason),
                    }
                }
            }
        };
        self.deliver(id, reply);
    }

    fn deliver(&mut self, id: SocketId, reply: Reply) {
        if let Reply::Rejected { reason, .. } = &reply
            && let Some(owner) = self.sessions.get(&id).and_then(|s| s.owner)
        {
            self.accounts.runtime.antibot.rejected(owner, reason);
        }
        let joining = matches!(reply, Reply::Welcome { .. });
        if self
            .sessions
            .get(&id)
            .is_some_and(|s| s.out.try_send(reply).is_err())
        {
            self.leave(id);
        } else if joining {
            self.resume_walk(id);
        }
    }

    async fn interact(
        &mut self,
        id: SocketId,
        character: CharId,
        action: Intent,
    ) -> Result<(), &'static str> {
        let session = self.sessions.get_mut(&id).ok_or("world_join_first")?;
        let owner = session.owner;
        if matches!(action, Intent::HarvestNode(_) | Intent::UseWorkshop(_))
            && self.accounts.deployment.enforce
            && owner.is_some_and(|o| {
                self.accounts
                    .runtime
                    .antibot
                    .backoff(o, tokio::time::Instant::now())
            })
        {
            // The normal next snapshot acknowledges the sequence. No grant was attempted.
            return Ok(());
        }
        let travel = matches!(
            action,
            Intent::WarpWaystone(_)
                | Intent::ToggleSkiff
                | Intent::ToggleShrineDoor
                | Intent::TravelDawnbreak { .. }
        );
        if travel {
            session.crossing = false;
        }
        // Anonymous mainland sessions use the existing exploration rules.
        if session.campaign
            && let Intent::WarpWaystone(target) = action
            && target != kernel::RegionId::Valdoria
            && self
                .combat_sheet(id, character)
                .await?
                .sheet
                .milestones
                .get("quest_done:Q1.3")
                != Some(&1)
        {
            return Err("waystone_locked");
        }
        if matches!(action, Intent::ToggleSkiff) {
            self.checkpoint_socket(id);
        }
        let result = match action {
            Intent::TriggerEmote(kind) => self.emote(owner, character, kind).await,
            Intent::StoryStep(code) => self.story_step(id, character, code).await,
            Intent::ToggleSkiff => self.skiff(id, character).await,
            Intent::HarvestNode(node) => self.harvest(owner, character, node).await,
            Intent::UseWorkshop(station) => self.workshop(owner, character, station).await,
            Intent::TravelDawnbreak { to_mainland } => {
                self.travel(owner, character, to_mainland).await
            }
            _ => apply_action(&mut self.world, character, &action),
        };
        if result.is_ok() && travel {
            self.checkpoint_socket(id);
            self.routing.mark(id);
        }
        result
    }

    async fn emote(
        &mut self,
        owner: Option<AccountId>,
        character: CharId,
        kind: sim_core::EmoteKind,
    ) -> Result<(), &'static str> {
        let owner = owner.ok_or("invalid_session")?;
        trigger_emote(&mut self.world, character, kind)?;
        let (private, new_mute) = self.accounts.chat.lock().await.emote(owner, kind);
        if new_mute {
            self.accounts
                .runtime
                .shadow_muted_total
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        if private || self.accounts.muted(owner) {
            self.private_emotes.insert(character);
        } else {
            self.private_emotes.remove(&character);
        }
        Ok(())
    }

    async fn travel(
        &mut self,
        owner: Option<AccountId>,
        id: CharId,
        to_mainland: bool,
    ) -> Result<(), &'static str> {
        if to_mainland {
            let owner = owner.ok_or("invalid_session")?;
            sim_core::prepare_dawn_skiff(&mut self.world, id, true)?;
            let accounts = self.accounts.clone();
            let request = accounts
                .db
                .story_action(owner, saved_character(id), |hero| {
                    if hero.milestones.get("quest_done:Q0.4") != Some(&1)
                        && hero.milestones.get(quests::BOARD) != Some(&1)
                    {
                        return Err(auth::StoreError::InvalidTransaction);
                    }
                    hero.milestones.insert(quests::BOARD.into(), 1);
                    Ok(())
                });
            // The actor processes no other input while waiting. The stationary
            // hero remains on the jetty for peers until the landing commits.
            self.wait_for_db(Some(id), accounts.write(request))
                .await
                .map_err(|reason| {
                    if reason == "invalid_tx_id" {
                        "quest_objective"
                    } else {
                        reason
                    }
                })?;
        }
        sim_core::travel_dawnbreak(&mut self.world, id, to_mainland)
    }

    pub(super) async fn harvest(
        &mut self,
        owner: Option<AccountId>,
        character: CharId,
        node: u8,
    ) -> Result<(), &'static str> {
        let owner = owner.ok_or("invalid_session")?;
        // Never publish the satchel change or consume a cooldown on a failed write.
        let previous = self.world.resource::<HarvestLedger>().clone();
        // The ECS system returns this action's validated site and material.
        // Other world messages cannot select the owner or the reward.
        let receipt = harvest_node(&mut self.world, character, node)?;
        let item = quests::SAMPLES[receipt.kind as usize];
        let accounts = self.accounts.clone();
        let saved = saved_character(character);
        let request = async {
            if sim_core::protected_sample(receipt.node_id) {
                accounts.db.gather_sample(owner, saved, item).await
            } else if let Some(index) = sim_core::renewable_island_site(receipt.node_id) {
                accounts
                    .db
                    .record_harvest_at(owner, saved, item.into(), 1, Some(index))
                    .await
            } else {
                accounts
                    .db
                    .record_harvest(owner, saved, item.into(), 1)
                    .await
            }
        };
        // Ticks may run during the write. Keep shared availability unchanged
        // for every viewer until the writer confirms the inventory credit.
        let staged = std::mem::replace(
            self.world.resource_mut::<HarvestLedger>().into_inner(),
            previous,
        );
        self.wait_for_db(Some(character), accounts.write(request))
            .await?;
        self.world.insert_resource(staged);
        Ok(())
    }
}

fn apply_action(world: &mut World, id: CharId, action: &Intent) -> Result<(), &'static str> {
    match *action {
        Intent::MoveTo { x_mm, z_mm } => {
            try_set_player_destination(world, id, x_mm, z_mm)?;
        }
        Intent::Steer { dir_x, dir_z } => set_player_steering(world, id, dir_x, dir_z),
        Intent::SwitchClass(class) if class.playable() => set_player_class(world, id, class),
        Intent::SwitchClass(_) => return Err("invalid_class"),
        Intent::SetRunMode(run) => set_player_run_mode(world, id, run),
        Intent::WarpWaystone(target) => warp_waystone(world, id, target)?,
        Intent::ToggleShrineDoor => {
            toggle_shrine_door(world, id)?;
        }

        _ => return Err("bad_frame"),
    }
    Ok(())
}

impl FreeWorldActor {
    pub(super) async fn edit_build(
        &mut self,
        owner: AccountId,
        epoch: u64,
        id: CharId,
        edit: super::BuildEdit,
    ) -> Result<server_db::Build, auth::StoreError> {
        use super::BuildEdit;
        let live = super::live_character(id).map_err(|_| auth::StoreError::UnknownCharacter)?;
        let busy = self.world.resource::<CombatRoom>().battle(live).is_some();
        if busy && !matches!(edit, BuildEdit::Equip(_)) {
            return Err(auth::StoreError::InvalidTransaction);
        }
        let accounts = self.accounts.clone();
        // The requesting HTTP connection can disappear while this edit is queued.
        let db = accounts.db.for_session(owner, epoch);
        let hand = matches!(edit, BuildEdit::Equip(..));
        let write = accounts.write(async {
            match edit {
                BuildEdit::Deck(deck) => db.set_deck(owner, id, deck).await,
                BuildEdit::Equip(order) => db.equipment_order(owner, id, order, busy).await,
                BuildEdit::Points(stat, points) => db.invest(owner, id, stat, points).await,
            }
        });
        tokio::pin!(write);
        let b = loop {
            tokio::select! {
                result=&mut write=>break result?,
                _=self.timer.tick()=>self.tick(Some(live)),
            }
        };
        if hand
            && !b.read_only
            && let Some(pose) = sim_core::player_state(&mut self.world, live)
        {
            let _ = sim_core::set_player_appearance(
                &mut self.world,
                live,
                pose.appearance,
                b.sheet.equipment_bytes,
                None,
            );
        }
        Ok(b)
    }
}
