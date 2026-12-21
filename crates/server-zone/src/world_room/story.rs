//! The socket selects an interaction. Its live pose and uninterrupted travel
//! determine eligibility, and the writer rechecks permanent prerequisites.
use super::{FreeWorldActor, SocketId, saved_character};
use crate::quests::steps::STEPS;
use kernel::{CharId, SkiffPhase};
use sim_core::{SkiffState, player_state, toggle_skiff_boarding};

impl FreeWorldActor {
    pub(super) async fn story_step(
        &mut self,
        socket: SocketId,
        id: CharId,
        code: u8,
    ) -> Result<(), &'static str> {
        let step = code
            .checked_sub(1)
            .and_then(|i| STEPS.get(usize::from(i)))
            .ok_or("bad_frame")?;
        let owner = self.sessions[&socket].owner.ok_or("invalid_session")?;
        let hero = player_state(&mut self.world, id).ok_or("world_join_first")?;
        if hero.aboard_skiff || !step.near(hero.space, hero.pos) {
            return Err("travel_too_far");
        }
        if step.key == "root_span_crossed" && !self.sessions[&socket].crossing {
            return Err("quest_objective");
        }
        let accounts = self.accounts.clone();
        let change = accounts
            .db
            .story_action(owner, saved_character(id), move |h| step.apply(h));
        self.wait_for_db(Some(id), accounts.write(change)).await?;
        if let Some(session) = self.sessions.get_mut(&socket) {
            session.crossing = step.key == "root_span_south";
        }
        Ok(())
    }

    pub(super) async fn skiff(&mut self, socket: SocketId, id: CharId) -> Result<(), &'static str> {
        let dock = self.world.resource::<SkiffState>().phase;
        let aboard = toggle_skiff_boarding(&mut self.world, id)?;
        let session = self.sessions.get_mut(&socket).ok_or("invalid_session")?;
        let arrived = !aboard && session.cove_voyage && dock == SkiffPhase::DockedSolmere;
        session.cove_voyage = aboard && dock == SkiffPhase::DockedAethelwood;
        if arrived {
            let owner = session.owner.ok_or("invalid_session")?;
            let accounts = self.accounts.clone();
            let change = accounts
                .db
                .story_action(owner, saved_character(id), |hero| {
                    if hero.milestones.get("quest_done:Q1.3") == Some(&1) {
                        hero.milestones.insert("tide_cove_boarded".into(), 1);
                        hero.milestones.insert("tide_quay_arrived".into(), 1);
                    }
                    Ok(())
                });
            self.wait_for_db(Some(id), accounts.write(change)).await?;
        }
        Ok(())
    }
}
