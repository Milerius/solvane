//! Optional fieldwork. The protected lesson items are never spent here.

use super::{Objective, Quest};
use server_db::QuestGrant;

pub(crate) struct Workshop {
    pub key: &'static str,
    pub resource: &'static str,
    pub receipt: &'static str,
}

const fn lesson(key: &'static str, resource: &'static str, receipt: &'static str) -> Workshop {
    Workshop {
        key,
        resource,
        receipt,
    }
}

pub(super) const WORKSHOPS: [Workshop; 7] = [
    lesson("herbalist_still", "ley_herb", "dawnbreak_root_tonic"),
    lesson("farmers_mill", "sunwheat", "dawnbreak_vane_braid"),
    lesson("lumber_bench", "windwood", "dawnbreak_shrine_marker"),
    lesson("miners_sorter", "limestone", "dawnbreak_lift_weight"),
    lesson("smiths_anvil", "dawn_ore", "dawnbreak_lift_pin"),
    lesson("tailors_frame", "windwood", "dawnbreak_lamp_wick"),
    lesson("fishing_table", "skyfin", "dawnbreak_lamp_oil"),
];

pub(crate) fn workshop(key: &str) -> Option<&'static Workshop> {
    WORKSHOPS.iter().find(|w| w.key == key)
}

const fn errand(
    id: &'static str,
    milestone_id: &'static str,
    title: &'static str,
    summary: &'static str,
    (npc_id, npc_name, region): (&'static str, &'static str, &'static str),
    checks: &'static [(&'static str, u32)],
    dialogue: &'static [(&'static str, &'static str)],
) -> Quest {
    Quest {
        grant: QuestGrant {
            id,
            prereq: Some("Q0.1"),
            milestone_id,
            xp_reward: 20,
            sunmarks_reward: 5,
        },
        chapter: 0,
        title,
        summary,
        npc_id,
        npc_name,
        guide_id: npc_id,
        region,
        objective: Objective::Evidence(checks),
        dialogue,
    }
}

pub(super) const QUESTS: &[Quest] = &[
    errand(
        "Q0.S1",
        "dawnbreak_mill_mended",
        "Wind in the Wheat",
        "Harvest sunwheat and braid a replacement vane at the farmer's mill.",
        ("miller", "Miller", "Windmill Terraces"),
        &[(WORKSHOPS[1].receipt, 1)],
        &[
            (
                "Miller",
                "See that sail hanging loose? The wind pulled the last stitches out.",
            ),
            (
                "Miller",
                "Twist a handful of sunwheat at my mill and we'll catch the next gust.",
            ),
        ],
    ),
    errand(
        "Q0.S2",
        "dawnbreak_bank_replanted",
        "Roots Against the Current",
        "Gather a wild Ley Herb beyond the three samples and prepare rooting tonic at the still.",
        ("herbalist", "Herbalist", "Sun-Dew Brook"),
        &[(WORKSHOPS[0].receipt, 1)],
        &[
            ("Herbalist", "The last flood took half the bank with it."),
            (
                "Herbalist",
                "A drop from the still under each cutting will hold the soil till spring.",
            ),
        ],
    ),
    errand(
        "Q0.S3",
        "dawnbreak_shrine_found",
        "The Unmarked Turn",
        "Find windwood in the Grove and carve a shrine marker at the lumber bench.",
        ("forester", "Woodsman", "Whispering Blossom Grove"),
        &[(WORKSHOPS[2].receipt, 1)],
        &[
            ("Woodsman", "Look for a bell carved into the fallen log."),
            (
                "Woodsman",
                "Carve its twin at my bench so the next walker finds the shrine.",
            ),
        ],
    ),
    errand(
        "Q0.S4",
        "dawnbreak_lift_mended",
        "A Lift for Limestone",
        "Sort limestone at the miner's sorter and hammer a dawn ore pin at the smith's anvil.",
        ("smith", "Quarry Forewoman", "Limestone Quarry"),
        &[(WORKSHOPS[3].receipt, 1), (WORKSHOPS[4].receipt, 1)],
        &[
            ("Forewoman", "That bucket used to come back up on its own."),
            (
                "Forewoman",
                "One balanced weight and a fresh hinge pin should do it.",
            ),
        ],
    ),
    errand(
        "Q0.S5",
        "dawnbreak_drill_done",
        "A Moving Target",
        "Defeat the Echo Wisp on patrol outside the practice Ring.",
        ("drill_guide", "Ring Instructor", "Training Yard"),
        &[("dawnbreak_echo_wisp", 1)],
        &[
            ("Instructor", "The straw dummy never ducks."),
            (
                "Instructor",
                "Try that same strike on the wisp outside the rails.",
            ),
        ],
    ),
    errand(
        "Q0.S6",
        "dawnbreak_harbor_lit",
        "A Light for Late Sails",
        "Weave a windwood wick at the tailor's frame and press skyfin oil at the fishing table.",
        ("innkeeper", "Innkeeper", "Sky-Harbor Village"),
        &[(WORKSHOPS[5].receipt, 1), (WORKSHOPS[6].receipt, 1)],
        &[
            (
                "Innkeeper",
                "A skiff is due after dark and the lamps have gone out.",
            ),
            (
                "Innkeeper",
                "Bring a wick from the forge yard and press fresh oil down on the dock.",
            ),
        ],
    ),
];

#[test]
fn fieldwork_projections_preserve_protected_receipts_and_reward_terms() {
    let mut receipts = std::collections::BTreeSet::new();
    for workshop in WORKSHOPS {
        let row = lesson(workshop.key, workshop.resource, workshop.receipt);
        assert!(receipts.insert(row.receipt));
        assert!(super::reserved(row.receipt));
        assert_ne!(row.resource, "");
        assert_eq!(
            self::workshop(row.key).map(|w| w.receipt),
            Some(row.receipt)
        );
    }
    for q in QUESTS {
        let Objective::Evidence(checks) = &q.objective else {
            panic!("fieldwork must require evidence");
        };
        let row = errand(
            q.grant.id,
            q.grant.milestone_id,
            q.title,
            q.summary,
            (q.npc_id, q.npc_name, q.region),
            checks,
            q.dialogue,
        );
        assert_eq!(q.json(), row.json());
        assert_eq!((row.grant.xp_reward, row.grant.sunmarks_reward), (20, 5));
        assert_eq!(row.grant.prereq, Some("Q0.1"));
        assert_ne!(*checks, []);
        assert!(checks.iter().all(|(_, qty)| *qty > 0));
    }
}
