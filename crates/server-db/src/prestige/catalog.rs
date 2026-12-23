//! Volume 06 of the lore canon as data. Copy lives in `data/lore/locales`, never here.
use serde::Serialize;

/// The one receipt which makes a cosmetic wearable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A paid Success.
    Success(&'static str),
    /// A paid rung of the points ladder.
    Rung(&'static str),
    /// A finished errand. Nothing to claim.
    Quest(&'static str),
}

/// One canonical Success. XP is twice its points and Sunmarks match them.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Row {
    /// Immutable receipt identifier.
    pub id: &'static str,
    /// Root category in `CATEGORIES`.
    pub category: &'static str,
    /// Score, paid at claim.
    pub points: u32,
    /// The world can already produce its evidence.
    pub live: bool,
}

/// Six root categories, in tab order.
pub const CATEGORIES: [&str; 6] = [
    "dungeons",
    "chronicles",
    "bestiary",
    "library",
    "professions",
    "civic",
];

/// Rows whose evidence exists beyond the first 23 receipts.
pub(super) const NEW_LIVE: [&str; 4] = [
    "initiate_charm",
    "full_panoply_equipped",
    "chronicle_tomes_read",
    "meta_order_codices",
];

type Group = (&'static str, &'static [(&'static str, u32)]);

#[rustfmt::skip]
const GROUPS: [Group; 6] = [
    ("dungeons", &[
        ("crypt",20),("belfry",35),("resonance",50),
        ("vault1_dole",35),("vault2_ladle",40),("vault3_trestle",45),("frontier_dungeons_clear",50),("tactical_clean_sweeps",45),
        ("stele_crypt_1",30),("stele_crypt_2",30),("stele_crypt_3",30),("stele_belfry_1",30),("stele_belfry_2",30),("stele_belfry_3",30),
        ("stele_citadel_1",30),("stele_citadel_2",30),("stele_citadel_3",30),("stele_pagoda_1",30),("stele_pagoda_2",30),("stele_pagoda_3",30),
        ("meta_crypt_steles",50),("meta_belfry_steles",60),("meta_vault3_steles",60),("meta_school_steles",60),("meta_pagoda_steles",65),("meta_citadel_steles",65),
    ]),
    ("chronicles", &[
        ("prologue",15),("errands",20),("act1",40),
        ("initiate_charm",15),("valdoria_careful",20),("waterline_sailed",20),("low_ring_rubbings",25),("ice_print_home",25),("great_roll_settled",25),
        ("five_suppers_1_to_4",25),("five_suppers_5",30),("comfort_lifted_needle",30),("sunday_hand_supper",30),("six_shards_cast_order",25),("first_watch_complete",35),
        ("meta_valdoria",35),("meta_solmere_aethelwood",40),("meta_frostspire_cinderreach",45),("meta_four_lantern_mistveil",45),("meta_seven_tolls",45),
    ]),
    ("bestiary", &[
        ("group",10),("backstab",15),("challenges",20),("archmonster",30),("sun_meadow",15),("briar_thorn",20),("hollow",20),("clockwork",30),("salt_reef",25),
        ("gearwolves",20),("ink_spirits",20),("alchimeras",25),("kiln_and_shift",30),
        ("meta_trivet_experts",30),("meta_all_families",30),("meta_all_archmonsters",40),
    ]),
    ("library", &[
        ("districts",25),("valdoria",5),("solmere",10),("aethelwood",10),("skiff",10),
        ("frontier_landings",25),("kitchen_yard_notices",20),("field_scrolls_and_tomes",25),("chronicle_tomes_read",25),
        ("meta_order_codices",35),("meta_fifteen_leaves",45),("meta_library_complete",45),
    ]),
    ("professions", &[
        ("harvester",10),("crafts",15),("panoply",20),
        ("compass_commissioned_or_forged",20),("hull_plate_forged",25),("full_panoply_equipped",25),("workshop_artisan",25),("meta_panoply_wardrobe",40),
    ]),
    ("civic", &[
        ("dry_sling_home",20),("desk_three_panes",20),("cabbage_test_five",20),("hearing_empty_chair",20),("comfort_no_answer",20),("all_three_feet_down",20),
        ("meta_less_comb",30),("meta_everyday_grace",30),
    ]),
];

/// All 90 canonical rows. The first 23 live receipts keep their IDs and points.
pub fn rows() -> impl Iterator<Item = Row> {
    GROUPS.iter().flat_map(|&(category, list)| {
        list.iter().map(move |&(id, points)| Row {
            id,
            category,
            points,
            live: NEW_LIVE.contains(&id) || crate::ACHIEVEMENTS.iter().any(|a| a.id == id),
        })
    })
}

/// One milestone of the 13-rung ladder.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Rung {
    /// Receipt identifier, shared with Successes.
    pub id: &'static str,
    /// Claimed points needed.
    pub points: u32,
    /// Purse paid once with the rung.
    pub sunmarks: u64,
    /// A keepsake whose model has not shipped. The receipt holds its place.
    pub reserved: Option<&'static str>,
}

const fn rung(
    id: &'static str,
    points: u32,
    sunmarks: u64,
    reserved: Option<&'static str>,
) -> Rung {
    Rung {
        id,
        points,
        sunmarks,
        reserved,
    }
}

/// Volume 06, section 3.
pub const LADDER: [Rung; 13] = [
    rung("ladder_50", 50, 150, None),
    rung("ladder_100", 100, 0, None),
    rung("ladder_200", 200, 0, Some("apprentice_shawl")),
    rung("ladder_350", 350, 0, None),
    rung("ladder_500", 500, 0, Some("your_own_answer")),
    rung("ladder_750", 750, 0, None),
    rung("ladder_1000", 1000, 0, Some("six_seam_skins")),
    rung("ladder_1250", 1250, 0, None),
    rung("ladder_1500", 1500, 0, Some("boatful_of_stars")),
    rung("ladder_1750", 1750, 0, None),
    rung("ladder_2000", 2000, 0, None),
    rung("ladder_2250", 2250, 0, Some("loose_day_coat")),
    rung("ladder_2500", 2500, 0, None),
];

/// Stable title ID, its exact immutable text and the sole source.
pub type Title = (&'static str, &'static str, Source);

/// Ten live titles letter for letter, Volume 06's nineteen, and Kip's glove.
#[rustfmt::skip]
pub const TITLES: [Title; 30] = [
    ("isle_cartographer","Isle Cartographer",Source::Success("districts")),
    ("skyfarer","Skyfarer",Source::Success("skiff")),
    ("good_neighbor","Good Neighbor",Source::Success("errands")),
    ("hand_under_the_bell","Hand Under the Bell",Source::Success("act1")),
    ("shadowstep","Shadowstep",Source::Success("backstab")),
    ("gilded_hunter","Gilded Hunter",Source::Success("archmonster")),
    ("keeper_of_silence","Keeper of Silence",Source::Success("crypt")),
    ("chimebreaker","Chimebreaker",Source::Success("belfry")),
    ("resonant","Resonant",Source::Success("resonance")),
    ("outfitter","Outfitter",Source::Success("panoply")),
    ("road_sleeper","Road Sleeper",Source::Rung("ladder_50")),
    ("half_a_beat_late","Half a Beat Late",Source::Success("initiate_charm")),
    ("found_the_other_glove","Found the Other Glove",Source::Quest("quest_done:Q1.S1")),
    ("four_tacks_one_cabbage","Four Tacks, One Cabbage",Source::Success("cabbage_test_five")),
    ("half_the_bridge","Half the Bridge",Source::Success("meta_valdoria")),
    ("in_time_to_dry_the_spoons","In Time to Dry the Spoons",Source::Success("meta_solmere_aethelwood")),
    ("left_a_gap_for_the_goat","Left a Gap for the Goat",Source::Success("meta_solmere_aethelwood")),
    ("known_in_three_kitchens","Known in Three Kitchens",Source::Rung("ladder_1000")),
    ("up_for_the_small_cracks","Up for the Small Cracks",Source::Success("meta_frostspire_cinderreach")),
    ("absent_with_permission","Absent, With Permission",Source::Success("meta_four_lantern_mistveil")),
    ("walks_the_stove","Walks the Stove",Source::Success("meta_frostspire_cinderreach")),
    ("population_one","Population One",Source::Success("meta_four_lantern_mistveil")),
    ("load_bearing","Load-Bearing",Source::Success("meta_trivet_experts")),
    ("mind_the_other_shadow","Mind the Other Shadow",Source::Success("meta_all_archmonsters")),
    ("three_centuries_overdue","Three Centuries Overdue",Source::Success("meta_fifteen_leaves")),
    ("kept_it_hot","Kept It Hot",Source::Success("sunday_hand_supper")),
    ("brought_a_chair","Brought a Chair",Source::Success("hearing_empty_chair")),
    ("takes_the_late_watch","Takes the Late Watch",Source::Success("first_watch_complete")),
    ("could_do_with_less_comb","Could Do With Less Comb",Source::Success("meta_less_comb")),
    ("off_duty","Off Duty",Source::Rung("ladder_2500")),
];

/// Twelve canonical nameplate ornaments, then the two dossier crests.
#[rustfmt::skip]
pub const ORNAMENTS: [(&str, Source); 14] = [
    ("second_leaf",Source::Rung("ladder_100")),
    ("wet_step",Source::Success("meta_valdoria")),
    ("six_seams",Source::Success("meta_belfry_steles")),
    ("one_more_place",Source::Success("meta_solmere_aethelwood")),
    ("goats_share",Source::Success("meta_solmere_aethelwood")),
    ("room_to_sign",Source::Success("meta_four_lantern_mistveil")),
    ("ninth_tooth",Source::Success("meta_frostspire_cinderreach")),
    ("somebodys_laundry",Source::Success("meta_frostspire_cinderreach")),
    ("harbor_dues",Source::Success("meta_four_lantern_mistveil")),
    ("fine_outstanding",Source::Success("meta_library_complete")),
    ("half_a_step_behind",Source::Success("meta_all_archmonsters")),
    ("cup_under_the_table",Source::Rung("ladder_2500")),
    ("trivet_three_foot",Source::Success("meta_trivet_experts")),
    ("comfort_wax_seal",Source::Success("comfort_no_answer")),
];

/// Trivet's five hats, all from the ladder.
pub const HATS: [(&str, Source); 5] = [
    ("thimble", Source::Rung("ladder_350")),
    ("acorn_cap", Source::Rung("ladder_750")),
    ("cork", Source::Rung("ladder_1250")),
    ("teapot_lid", Source::Rung("ladder_1750")),
    ("captains_mustache", Source::Rung("ladder_2000")),
];

/// One page the traveler can pick up, and the receipt it waits for.
pub type LoreDoc = (&'static str, Gate);

/// When the world first lets a page be touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// On an open shelf.
    Open,
    /// After this settled quest.
    Quest(&'static str),
    /// Its chapter has not shipped. It stays behind a landmark hint.
    Later,
}

/// Every individually touched page. Scrolls and tome pages follow their leaves.
#[rustfmt::skip]
pub const LORE: [LoreDoc; 42] = [
    ("L01",Gate::Quest("quest_done:Q0.3")),("L02",Gate::Quest("quest_done:Q0.4")),("L03",Gate::Quest("quest_done:Q3.1")),
    ("L04",Gate::Later),("L05",Gate::Later),("L06",Gate::Later),("L07",Gate::Later),("L08",Gate::Later),("L09",Gate::Later),
    ("L10",Gate::Later),("L11",Gate::Later),("L12",Gate::Later),("L13",Gate::Later),("L14",Gate::Later),("L15",Gate::Later),
    ("notice_1",Gate::Quest("quest_done:Q0.4")),("notice_2",Gate::Quest("quest_done:Q1.S2")),("notice_3",Gate::Quest("quest_done:Q1.3")),
    ("notice_4",Gate::Later),("notice_5",Gate::Later),("notice_6",Gate::Later),("notice_7",Gate::Later),("notice_8",Gate::Later),("notice_9",Gate::Later),
    ("era_1",Gate::Open),("era_2",Gate::Quest("quest_done:Q1.1")),("era_3",Gate::Quest("quest_done:Q2.2")),("era_4",Gate::Quest("quest_done:Q3.1")),
    ("codex_aegiswarden",Gate::Open),("codex_riftweaver",Gate::Open),("codex_hearthdruid",Gate::Open),("codex_golemsmith",Gate::Open),
    ("codex_briarhex",Gate::Open),("codex_galeblade",Gate::Open),("codex_chronoseer",Gate::Open),("codex_oathbroker",Gate::Open),
    ("frontier_frostspire",Gate::Open),("frontier_four_lantern",Gate::Open),("frontier_cinderreach",Gate::Open),("frontier_mistveil",Gate::Open),
    ("dossier_trivet",Gate::Quest("quest_done:Q0.4")),("dossier_comfort",Gate::Quest("quest_done:Q0.5")),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_canon_totals_and_the_first_receipts_hold() {
        let list: Vec<_> = rows().collect();
        let ids: BTreeSet<_> = list.iter().map(|r| r.id).collect();
        assert_eq!((list.len(), ids.len()), (90, 90));
        assert_eq!(list.iter().map(|r| r.points).sum::<u32>(), 2650);
        let metas = list.iter().filter(|r| r.id.starts_with("meta_"));
        assert_eq!(metas.count(), 20);
        for (name, n, points) in [
            ("dungeons", 26, 1040),
            ("chronicles", 20, 590),
            ("bestiary", 16, 380),
            ("library", 12, 280),
            ("professions", 8, 180),
            ("civic", 8, 180),
        ] {
            let group = list.iter().filter(|r| r.category == name);
            assert_eq!(
                (group.clone().count(), group.map(|r| r.points).sum::<u32>()),
                (n, points),
                "{name}"
            );
        }
        for old in crate::ACHIEVEMENTS {
            let row = list.iter().find(|r| r.id == old.id);
            assert_eq!(row.map(|r| (r.points, r.live)), Some((old.points, true)));
            let title = TITLES.iter().find(|t| t.2 == Source::Success(old.id));
            assert_eq!(title.map(|t| t.1), old.title);
        }
        let live = list.iter().filter(|r| r.live);
        assert_eq!(live.map(|r| r.points).sum::<u32>(), 570);
    }

    #[test]
    fn every_cosmetic_has_one_reachable_source_and_every_id_is_unique() {
        let known = |source: Source| match source {
            Source::Success(id) => rows().any(|r| r.id == id),
            Source::Rung(id) => LADDER.iter().any(|r| r.id == id),
            Source::Quest(key) => key.starts_with("quest_done:Q"),
        };
        assert!(TITLES.iter().all(|t| known(t.2)));
        assert!(ORNAMENTS.iter().chain(&HATS).all(|o| known(o.1)));
        assert!(LADDER.windows(2).all(|w| w[0].points < w[1].points));
        assert!(
            LADDER
                .iter()
                .all(|r| r.id == format!("ladder_{}", r.points))
        );
        assert_eq!((LADDER[0].points, LADDER[12].points), (50, 2500));
        let names: BTreeSet<_> = TITLES.iter().flat_map(|t| [t.0, t.1]).collect();
        assert_eq!(names.len(), 60);
        assert_eq!(LORE.iter().map(|d| d.0).collect::<BTreeSet<_>>().len(), 42);
    }
}
