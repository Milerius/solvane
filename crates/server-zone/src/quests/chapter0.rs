use super::{BOARD, Objective, Quest, WIN};
use server_db::QuestGrant;

pub(super) const QUESTS: &[Quest] = &[
    Quest {
        grant: QuestGrant {
            id: "Q0.1",
            prereq: None,
            milestone_id: "dawnbreak_talk_elder",
            xp_reward: 10,
            sunmarks_reward: 0,
        },
        chapter: 0,
        title: "Two Knocks on Limestone",
        summary: "Walk to the Elder Bellkeeper and talk.",
        npc_id: "elder_bellkeeper",
        npc_name: "Elder Bellkeeper",
        guide_id: "Npc_ElderBellkeeper",
        region: "Dawnbreak Isle",
        objective: Objective::Talk,
        dialogue: &[
            (
                "Elder",
                "Feel those two knocks through your boots? Come put your hand here.",
            ),
            (
                "Elder",
                "There should be a third. I used to be much too quick about hearing it.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q0.2",
            prereq: Some("Q0.1"),
            milestone_id: "dawnbreak_gather_three",
            xp_reward: 20,
            sunmarks_reward: 0,
        },
        chapter: 0,
        title: "Threads of the Morning",
        summary: "Gather a Ley Herb, a Tide Pearl and an Amber Shard.",
        npc_id: "elder_bellkeeper",
        npc_name: "Elder Bellkeeper",
        guide_id: "Npc_ElderBellkeeper",
        region: "Dawnbreak Isle",
        objective: Objective::Gather,
        dialogue: &[
            (
                "Elder",
                "We need a loop, a pivot and a dab of amber. Leave the roots their breakfast.",
            ),
            (
                "Elder",
                "Dry feet, please. That brook goes all the way down.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q0.3",
            prereq: Some("Q0.2"),
            milestone_id: WIN,
            xp_reward: 45,
            sunmarks_reward: 25,
        },
        chapter: 0,
        title: "The Faultless Echo",
        summary: "Win a practice bout in the Resonance Ring.",
        npc_id: "elder_bellkeeper",
        npc_name: "Elder Bellkeeper",
        guide_id: "Npc_ElderBellkeeper",
        region: "Dawnbreak Isle",
        objective: Objective::WinRing,
        dialogue: &[
            (
                "Elder",
                "Hear the splash before the paw comes down? Ring both little bells and we'll put that right.",
            ),
            ("Elder", "That one was yours."),
            (
                "Elder",
                "He's brought you a present. Check it for teeth marks.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q0.4",
            prereq: Some("Q0.3"),
            milestone_id: "dawnbreak_forge_charm",
            xp_reward: 25,
            sunmarks_reward: 0,
        },
        chapter: 0,
        title: "Your Own Answer",
        summary: "Equip your drop and forge the Initiate Charm.",
        npc_id: "tally_forge",
        npc_name: "Initiate Tally Forge",
        guide_id: "Npc_ElderBellkeeper",
        region: "Dawnbreak Isle",
        objective: Objective::Forge,
        dialogue: &[
            (
                "Elder",
                "Try it on. The brass lid makes a fair mirror if you stand very still.",
            ),
            (
                "Elder",
                "Set the pearl in the loop. Leave the little fellow room to swing.",
            ),
            (
                "Elder",
                "One step, then a chime. Nobody else walks quite like you.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q0.5",
            prereq: Some("Q0.4"),
            milestone_id: BOARD,
            xp_reward: 0,
            sunmarks_reward: 0,
        },
        chapter: 0,
        title: "The Lantern Below",
        summary: "Take the Dawn-Skiff to Valdoria.",
        npc_id: "dawn_skiff",
        npc_name: "Dawn-Skiff",
        guide_id: "Npc_ElderBellkeeper",
        region: "Dawnbreak Isle",
        objective: Objective::Evidence(&[(BOARD, 1)]),
        dialogue: &[
            (
                "Elder",
                "See that patched glove by the light? Ask what became of the other half of my rope.",
            ),
            (
                "Keeper",
                "Mind the wet step. I painted it twice and it still gets everybody.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q0.C",
            prereq: Some("Q0.4"),
            milestone_id: "dawnbreak_crypt_knot",
            xp_reward: 0,
            sunmarks_reward: 0,
        },
        chapter: 0,
        title: "The Silent Crypt",
        summary: "Rehearse after forging your charm or clear the three rooms at level 4. Step off Latchback's stripe.",
        npc_id: "crypt_gate",
        npc_name: "Silent Crypt Gate",
        guide_id: "Npc_ElderBellkeeper",
        region: "Dawnbreak Isle",
        objective: Objective::Evidence(&[("dawnbreak_crypt_won", 1)]),
        dialogue: &[
            (
                "Elder",
                "We buried our old tools with a bit of slack. Somebody keeps tidying up.",
            ),
            ("Elder", "Well, there's one hammock spoken for."),
        ],
    },
];
