//! Apply realm, party, private run and coordinate boundaries before ranking.
use super::{CharId, CombatRoom, Session, SocketId, WorldPeerState};
use crate::aoi::{Allies, Grid, Scope, Visibility};
use std::collections::BTreeMap;

pub(super) struct Views<'a>(Grid<'a>);

impl<'a> Views<'a> {
    pub fn new(
        players: &'a [WorldPeerState],
        sessions: &BTreeMap<SocketId, Session>,
        combat: &CombatRoom,
    ) -> Self {
        let realms: BTreeMap<_, _> = sessions
            .values()
            .filter_map(|s| Some((s.character?, s.realm_id)))
            .collect();
        let resident_realm = realms
            .values()
            .next()
            .copied()
            .filter(|&realm| realms.values().all(|&id| id == realm))
            .unwrap_or(auth::DEFAULT_REALM_ID);
        let mut grid = Grid::default();
        for peer in players {
            let id = peer.char_id;
            let realm = if sim_core::is_bot_id(id) {
                resident_realm
            } else if let Some(&realm) = realms.get(&id) {
                realm
            } else {
                continue;
            };
            let battle = combat.battle(id);
            let run = battle.map_or(0, |b| b.dungeon().run);
            let allies = Allies {
                party: (run != 0).then_some(run),
                battle: battle.map(sim_core::ActiveBattle::battle_id),
            };
            grid.insert(
                peer,
                Scope {
                    realm,
                    run,
                    space: peer.space,
                },
                allies,
            );
        }
        Self(grid)
    }

    pub fn adjacent(mut self, neighbors: &'a super::cluster::Neighbors) -> Self {
        for page in &neighbors.pages {
            for p in page.iter() {
                self.0.insert(
                    p,
                    Scope {
                        realm: neighbors.realm,
                        space: p.space,
                        run: 0,
                    },
                    Allies::default(),
                );
            }
        }
        self
    }

    pub fn view(&self, viewer: CharId, history: &mut Visibility) -> Vec<WorldPeerState> {
        self.0.view(viewer, history)
    }

    #[cfg(test)]
    pub fn snapshot_for_viewer(&self, viewer: CharId) -> Vec<WorldPeerState> {
        self.view(viewer, &mut Visibility::default())
    }
}

pub(super) fn visible_emotes(
    active: &[sim_core::ActiveEmote],
    players: &[WorldPeerState],
    private: &std::collections::BTreeSet<CharId>,
) -> Vec<sim_core::ActiveEmote> {
    active
        .iter()
        .copied()
        .filter(|e| {
            players.iter().any(|p| p.char_id == e.char_id)
                && (!private.contains(&e.char_id)
                    || players.first().is_some_and(|p| p.char_id == e.char_id))
        })
        .collect()
}
