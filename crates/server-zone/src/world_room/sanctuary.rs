//! Starter interactions and one-time victory receipts. No mainland seals or win counters.

use super::{FreeWorldActor, saved_character};
use crate::quests;
use kernel::{AccountId, CharId};
use sim_core::{CRYPT_REHEARSAL, SILENT_CRYPT, dawnbreak_map as isle};

impl FreeWorldActor {
    /// Reading a page uses the same reach as every other story prop.
    pub(super) fn stands_at(
        &mut self,
        owner: AccountId,
        epoch: u64,
        saved: CharId,
        sites: &[(kernel::SpaceId, (i32, i32))],
    ) -> bool {
        let Ok(id) = super::live_character(saved) else {
            return false;
        };
        let joined = self
            .sessions
            .values()
            .any(|s| s.character == Some(id) && s.owner == Some(owner) && s.epoch == epoch);
        let tick = self.world.resource::<sim_core::FreeWorldClock>().tick;
        joined
            && sim_core::player_state(&mut self.world, id).is_some_and(|p| {
                sites.iter().any(|&(space, at)| {
                    p.space == space
                        && sim_core::story_in_reach(
                            space,
                            at,
                            p.pos,
                            tick,
                            sim_core::STORY_GRACE_MM,
                        )
                })
            })
    }

    pub(super) async fn craft(
        &mut self,
        owner: AccountId,
        epoch: u64,
        saved: CharId,
        recipe: String,
        station: u8,
        request: Option<u64>,
    ) -> super::CraftResult {
        let id = super::live_character(saved)?;
        if !self
            .sessions
            .values()
            .any(|s| s.character == Some(id) && s.owner == Some(owner))
        {
            return Err("world_join_first");
        }
        sim_core::workshop_in_reach(&mut self.world, id, station)?;
        let accounts = self.accounts.clone();
        let db = accounts.db.for_session(owner, epoch);
        let request = db.craft_order(owner, saved, recipe, station, request);
        let result = self.wait_for_db(Some(id), accounts.write(request)).await?;
        self.restore_satchel(id, &result.0.inventory, &result.0.milestones);
        Ok(result)
    }

    pub(super) async fn workshop(
        &mut self,
        owner: Option<AccountId>,
        character: CharId,
        station: u8,
    ) -> Result<(), &'static str> {
        let owner = owner.ok_or("invalid_session")?;
        let key = sim_core::workshop_in_reach(&mut self.world, character, station)?;
        let lesson = quests::workshop(key).ok_or("harvest_unknown_node")?;
        let accounts = self.accounts.clone();
        let saved = saved_character(character);
        let sheet = self
            .wait_for_db(Some(character), accounts.db.character_sheet(owner, saved))
            .await?;
        let found = sheet
            .milestones
            .get("dawnbreak_gathered_sites")
            .copied()
            .unwrap_or_default();
        let has_material = isle::RESOURCES
            .iter()
            .enumerate()
            .any(|(i, &resource)| resource == lesson.resource && found & (1 << i) != 0);
        if !has_material {
            return Err("item_not_owned");
        }
        let request = accounts
            .db
            .record_milestone(owner, saved, lesson.receipt.into(), 1);
        self.wait_for_db(Some(character), accounts.write(request))
            .await?;
        Ok(())
    }
}

pub(super) fn credit_key(mob: u8) -> Option<&'static str> {
    Some(match mob {
        6 => quests::WIN,
        17 => "dawnbreak_meadow_practice",
        18 => "dawnbreak_bridge_practice",
        7 => "dawnbreak_echo_wisp",
        8 => "dawnbreak_thorn_sprout",
        9 => "dawnbreak_briarback",
        10 => "dawnbreak_bell_pup",
        11 => "dawnbreak_wild_bell_hound",
        12 => "dawnbreak_chalk_beetle",
        13 => "dawnbreak_cloister_sentinel",
        SILENT_CRYPT => "dawnbreak_crypt_clear",
        CRYPT_REHEARSAL => "dawnbreak_crypt_rehearsal",
        _ => return None,
    })
}
