//! Bind a socket to a saved character and synchronize appearance and satchel edits.

use super::{FreeWorldActor, SocketId, live_character, saved_character};
use crate::quests;
use kernel::{AccountId, CharId, ClassId, mount::Mount, regalia::Regalia};
use proto::WorldServerEnvelope as Reply;
use sim_core::{
    ActiveBattle, CombatRoom, HarvestLedger, add_roster_player, set_player_appearance,
    validate_player_appearance,
};
use std::collections::BTreeMap;

// Preserve the dyes of saved orders that do not yet have a playable rig.
fn playable_appearance(appearance: &kernel::CharacterAppearance) -> [u8; 12] {
    let mut bytes = appearance.to_bytes();
    if !appearance.class.playable() {
        bytes[0] = ClassId::AEGISWARDEN.0;
    }
    bytes
}

fn validated_name(name: &str, class: ClassId, appearance: [u8; 12]) -> Result<&str, &'static str> {
    if class.0 != appearance[0] {
        return Err("invalid_class");
    }
    if name.contains(char::is_control) {
        return Err("invalid_name");
    }
    let name = name.trim();
    validate_player_appearance(appearance, Some(name))?;
    Ok(name)
}

impl FreeWorldActor {
    /// The live ID of a saved hero who has a socket in this room.
    fn connected(&self, saved: CharId) -> Option<CharId> {
        let id = live_character(saved).ok()?;
        self.sessions
            .values()
            .any(|session| session.character == Some(id))
            .then_some(id)
    }

    /// Show neighbors what the wardrobe has just saved.
    pub(super) async fn refresh_regalia(&mut self, owner: AccountId, saved: CharId) {
        let Some(id) = self.connected(saved) else {
            return;
        };
        let db = self.accounts.db.clone();
        if let Ok(worn) = self.wait_for_db(Some(id), db.regalia(owner, saved)).await {
            sim_core::set_regalia(&mut self.world, id, worn);
        }
    }

    pub(super) async fn refresh_satchel(&mut self, owner: AccountId, saved: CharId) {
        if let Some(id) = self.connected(saved) {
            let db = self.accounts.db.clone();
            if let Ok(hero) = self
                .wait_for_db(Some(id), db.character_sheet(owner, saved))
                .await
            {
                self.restore_satchel(id, &hero.inventory, &hero.milestones);
            }
        }
    }

    pub(super) fn restore_satchel(
        &mut self,
        id: CharId,
        inventory: &BTreeMap<String, u32>,
        milestones: &BTreeMap<String, u32>,
    ) {
        let counts = quests::SAMPLES.map(|item| {
            u16::try_from(inventory.get(item).copied().unwrap_or_default()).unwrap_or(u16::MAX)
        });
        let samples = milestones
            .get("dawnbreak_sample_mask")
            .copied()
            .unwrap_or_default();
        self.world
            .resource_mut::<HarvestLedger>()
            .restore(id, counts, samples);
    }

    pub(super) async fn save(
        &mut self,
        owner: Option<AccountId>,
        character: CharId,
        appearance: [u8; 12],
        equipment: [u8; 4],
        name: String,
    ) -> Result<(), &'static str> {
        validate_player_appearance(appearance, Some(&name))?;
        let owner = owner.ok_or("invalid_session")?;
        let accounts = self.accounts.clone();
        let request = accounts.db.update_character(
            owner,
            saved_character(character),
            name.clone(),
            appearance,
            Some(equipment),
        );
        let equipment = self
            .wait_for_db(Some(character), accounts.write(request))
            .await?
            .equipment_bytes;
        set_player_appearance(
            &mut self.world,
            character,
            appearance,
            equipment,
            Some(name),
        )
    }

    async fn join_owner(
        &mut self,
        socket: SocketId,
        name: &str,
        class: ClassId,
        appearance: [u8; 12],
        equipment: Option<[u8; 4]>,
    ) -> Result<AccountId, &'static str> {
        let accounts = self.accounts.clone();
        let owner = if let Some(owner) = self.sessions[&socket].owner {
            owner
        } else {
            let equipment = sim_core::equipment_for_join(class, equipment);
            let request = accounts.db.create_guest_in_realm(
                accounts.deployment.region.realm(),
                self.sessions[&socket].last_seq,
                name.into(),
                appearance,
                Some(equipment),
            );
            let (owner, _) = self.wait_for_db(None, accounts.write(request)).await?;
            owner
        };
        Ok(owner)
    }

    pub(super) async fn join(
        &mut self,
        socket: SocketId,
        name: &str,
        class: ClassId,
        appearance: [u8; 12],
        equipment: Option<[u8; 4]>,
    ) -> Result<Reply, &'static str> {
        let name = validated_name(name, class, appearance)?;
        let session = self.sessions.get(&socket).ok_or("world_join_first")?;
        let authenticated = session.owner.is_some();
        let accounts = self.accounts.clone();
        let owner = self
            .join_owner(socket, name, class, appearance, equipment)
            .await?;
        // Always bind the saved roster, even on the first guest connection.
        let saved = self
            .wait_for_db(None, accounts.db.active_character(owner))
            .await?;
        let char_id = live_character(saved.id)?;
        let realm = auth::find_realm(&saved.realm_id).ok_or("unknown_realm")?;
        if !accounts.deployment.hosts(realm.id)
            || !self.routing.belongs_here(socket, saved.id, realm.id)
        {
            return Err("world_unavailable");
        }
        let progression = crate::auth_http::progression(&saved);
        let bytes = playable_appearance(&saved.appearance);
        let checkpoint = self
            .return_point(owner, saved.id, char_id, realm.id)
            .await?;
        let (mount, regalia) = self.wardrobe(owner, saved.id).await?;
        let lease = if let Some(node) = &self.routing.node {
            Some(
                node.claim(self, socket, owner, saved.id, realm.id, checkpoint)
                    .await?,
            )
        } else {
            None
        };
        self.restore_satchel(char_id, &saved.inventory, &saved.milestones);
        let on_isle = authenticated
            && [quests::BOARD, "battle_wins"]
                .iter()
                .all(|key| saved.milestones.get(*key).copied().unwrap_or_default() == 0);
        let session = self.sessions.get_mut(&socket).ok_or("world_join_first")?;
        let mut player = add_roster_player(
            &mut self.world,
            char_id,
            saved.name,
            bytes,
            Some(saved.equipment_bytes),
            on_isle,
        )?;
        sim_core::set_regalia(&mut self.world, char_id, regalia);
        player.regalia = regalia;
        let player = checkpoint
            .and_then(|p| {
                sim_core::restore_position(
                    &mut self.world,
                    char_id,
                    p.space,
                    p.pos,
                    p.yaw_mrad,
                    p.attuned,
                )
            })
            .unwrap_or(player);
        let mounted = checkpoint.is_some_and(|p| p.mounted);
        sim_core::restore_ride(&mut self.world, char_id, mount, mounted);
        self.disconnected.remove(&char_id);
        session.lease = lease;
        session.owner = Some(owner);
        session.character = Some(char_id);
        session.realm_id = realm.id;
        session.battle_id = self
            .world
            .resource::<CombatRoom>()
            .battle(char_id)
            .filter(|b| !b.walking())
            .map(ActiveBattle::battle_id);
        self.checkpoint_socket(socket);
        Ok(self.welcome(&player, progression))
    }

    /// Slot 11 and the cosmetics over the name, as saved at the join boundary.
    async fn wardrobe(
        &mut self,
        owner: AccountId,
        saved: CharId,
    ) -> Result<(Option<Mount>, Regalia), &'static str> {
        let db = self.accounts.db.clone();
        let mount = self.wait_for_db(None, db.mount(owner, saved)).await?;
        let regalia = self.wait_for_db(None, db.regalia(owner, saved)).await?;
        Ok((mount, regalia))
    }

    async fn return_point(
        &mut self,
        owner: AccountId,
        saved: CharId,
        char_id: CharId,
        realm: &'static str,
    ) -> Result<Option<server_db::SavedPosition>, &'static str> {
        let accounts = self.accounts.clone();
        // Refresh can race the previous socket's close. Only one socket owns a character.
        if let Some((&previous, _)) = self
            .sessions
            .iter()
            .find(|(_, s)| s.character == Some(char_id))
        {
            self.leave(previous);
        }
        if self
            .world
            .resource::<CombatRoom>()
            .battle(char_id)
            .is_none()
            && let Some(data) = self
                .wait_for_db(None, accounts.db.saved_descent(owner, saved))
                .await?
        {
            if self
                .routing
                .node
                .as_ref()
                .is_some_and(|node| node.key.shard != crate::sharding::Shard::Dungeon(data.run))
            {
                return Err("world_unavailable");
            }
            self.resume_descent(data, realm).await?;
        }
        self.flush_positions().await;
        self.wait_for_db(None, accounts.db.position(owner, saved))
            .await
    }

    async fn resume_descent(
        &mut self,
        data: server_db::SavedDescent,
        realm: &'static str,
    ) -> Result<(), &'static str> {
        const INVALID: &str = "combat_unavailable";
        let (schema, saved): (u16, sim_core::DescentCheckpoint) =
            serde_json::from_str(&data.checkpoint).map_err(|_| INVALID)?;
        let mut battle = saved.into_battle()?;
        let d = battle.dungeon();
        if (d.run, d.revision, battle.mob_id(), d.tier)
            != (data.run, data.revision, data.mob, data.tier)
            || battle.progress().is_some_and(|(_, chest)| chest.is_some()) != data.settled
        {
            return Err(INVALID);
        }
        let mut scripts = None;
        let expected = match schema {
            12 | 13 | super::dungeon::NATIVE_SAVE_SCHEMA
                if battle.rules() == &sim_core::BattleRules::default() =>
            {
                None
            }
            super::SAVE_SCHEMA if battle.content_version() != 0 => {
                let (rates, pin) = self
                    .accounts
                    .content
                    .recover_pin(&self.accounts.db, battle.rules())
                    .await?;
                scripts = Some(pin);
                Some(super::journal::terms(&battle, rates))
            }
            _ => return Err(INVALID),
        };
        if data.terms != expected {
            return Err(INVALID);
        }
        let mut owners = Vec::with_capacity(data.seats.len());
        for live in battle.participants().collect::<Vec<_>>() {
            let saved = saved_character(live);
            if live_character(saved)? != live {
                return Err(INVALID);
            }
            match data.seats.get(&saved) {
                Some(&(account, opened)) => {
                    if opened {
                        battle.mark_open(live);
                    }
                    owners.push((live, (account, realm)));
                }
                None if data.settled => battle.leave_visit(live),
                None => return Err(INVALID),
            }
        }
        if owners.len() != data.seats.len() {
            return Err(INVALID);
        }
        let battle_id = battle.battle_id();
        if let Some(progress) = data.progress {
            let (format, saved): (u16, sim_core::DescentProgress) =
                serde_json::from_str(&progress).map_err(|_| INVALID)?;
            if format != super::SAVE_SCHEMA {
                return Err(INVALID);
            }
            saved.restore(&mut self.world, battle)?;
        } else {
            sim_core::restore_descent(&mut self.world, battle)?;
        }
        if let Some(pin) = scripts {
            self.hooks.pins.insert(battle_id, pin);
        }
        self.disconnected.extend(owners);
        Ok(())
    }
}
