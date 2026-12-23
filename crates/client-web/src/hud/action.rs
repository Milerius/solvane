use super::{Hud, Id, JsResult, Poi, State, Write, translate};
impl Hud {
    pub(super) fn action(&self, s: &State, inside: bool, label: &mut String) -> JsResult {
        let tr = |key| translate(s.ui.locale, key);
        let action = s.interaction();
        let site = match action {
            Some(Poi::Workshop(id)) => sim_core::dawnbreak_map::WORKSHOPS[usize::from(id)].key,
            Some(Poi::Site(19)) => "belfry",
            Some(Poi::Site(18)) => "quest_board",
            Some(Poi::Site(id @ 9..=17)) => sim_core::dawnbreak_map::NPCS[usize::from(id - 8)].key,
            Some(Poi::Site(id)) => [
                "bellkeeper",
                "ferrymaster",
                "grove_archivist",
                "altar",
                "elder_bellkeeper",
                "tally_forge",
                "silent_crypt",
                "dawn_skiff",
                "dawnbreak_return",
            ][usize::from(id)],
            _ => "",
        };
        self.attr(Id::Interact, "data-site", site)?;
        label.clear();
        if let Some(Poi::Challenge(id) | Poi::Join(id)) = action {
            let _ = write!(label, "{id}");
        }
        self.attr(Id::Interact, "data-pack", label)?;
        let (key, detail) = match action {
            Some(Poi::ShrineDoor) if inside => ("action_exit_shrine", ""),
            Some(Poi::ShrineDoor) => ("action_enter_shrine", ""),
            Some(Poi::WaystoneArch) => ("action_warp_waystone", ""),
            Some(Poi::Skiff) if s.hero.local.aboard => ("action_disembark_skiff", ""),
            Some(Poi::Skiff) => ("action_board_skiff", ""),
            Some(Poi::Join(_)) => ("action_join_battle", ""),
            Some(Poi::Challenge(id)) if crate::zone_view::island(s.zone.space) => {
                let name = s
                    .combat
                    .mobs
                    .iter()
                    .find(|m| m.id == id)
                    .and_then(|m| crate::zone_view::species(m.kind));
                ("action_challenge", name.unwrap_or_default())
            }
            Some(Poi::Challenge(id)) => (
                "action_challenge",
                tr(sim_core::mainland_mob(id).map_or("", |m| m.key)),
            ),
            Some(Poi::Site(4..) | Poi::Workshop(_)) => return self.visible(Id::Interact, true),
            Some(Poi::Site(3)) => ("altar_title", ""),
            Some(Poi::Site(id)) => (
                "action_talk",
                tr(["npc_bellkeeper", "npc_ferrymaster", "npc_archivist"][usize::from(id)]),
            ),
            Some(Poi::Harvest(id @ 15..=43)) => (
                "action_harvest",
                sim_core::dawnbreak_map::RESOURCES[usize::from(id - 12)],
            ),
            Some(Poi::Harvest(id)) => {
                let item = sim_core::harvest_sites(s.zone.space)
                    .iter()
                    .find(|n| n.id == id)
                    .ok_or("unknown node")?
                    .kind as usize;
                (
                    "action_harvest",
                    tr(["harvest_herb", "harvest_pearl", "harvest_shard"][item]),
                )
            }
            _ => ("", ""),
        };
        label.clear();
        label.push_str(tr(key));
        if !detail.is_empty() {
            label.push_str(" · ");
            label.push_str(detail);
        }
        self.text(Id::ActionLabel, label);
        self.visible(Id::Interact, !key.is_empty())
    }
}
