use super::{Objective, Quest};
use server_db::QuestGrant;

pub(super) const QUESTS: &[Quest] = &[
    Quest {
        grant: QuestGrant {
            id: "Q1.1",
            prereq: Some("Q0.5"),
            milestone_id: "span_read_map",
            xp_reward: 200,
            sunmarks_reward: 0,
        },
        chapter: 1,
        title: "The Other Half",
        summary: "Meet the Bellkeeper and trace the west rail at the Guild Shrine Map Table.",
        npc_id: "bellkeeper",
        npc_name: "Bellkeeper",
        guide_id: "Npc_Bellkeeper",
        region: "Valdoria",
        objective: Objective::Evidence(&[("span_map_talk", 1), ("span_line_seen", 1)]),
        dialogue: &[
            (
                "Keeper",
                "You know this knot? The other half has been trying to teach me patience for years.",
            ),
            (
                "Keeper",
                "The Elder heard two knocks come back and let go. A hound caught the line in its teeth.",
            ),
            (
                "Keeper",
                "That blue line ought to go under the falls. Why's it curling back under my feet?",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q1.2",
            prereq: Some("Q1.1"),
            milestone_id: "span_clear_hounds",
            xp_reward: 455,
            sunmarks_reward: 0,
        },
        chapter: 1,
        title: "Good Dogs, Wrong Bridge",
        summary: "Clear the Bell Hounds and loosen the empty rescue line.",
        npc_id: "bellkeeper",
        npc_name: "Bellkeeper",
        guide_id: "Npc_Bellkeeper",
        region: "Valdoria",
        objective: Objective::Evidence(&[("span_patrol_won", 1), ("span_line_released", 1)]),
        dialogue: &[
            (
                "Keeper",
                "They've heard somebody falling for three nights. Look where the rope ends.",
            ),
            ("Keeper", "Easy, both of you. Nobody's on the end today."),
            (
                "Keeper",
                "Look at that. The bridge has been pulling its own alarm.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q1.3",
            prereq: Some("Q1.2"),
            milestone_id: "span_attune_arch",
            xp_reward: 700,
            sunmarks_reward: 15,
        },
        chapter: 1,
        title: "A Bell Underfoot",
        summary: "Attune your charm at the Valdoria Waystone Arch and follow its reply to the Belfry.",
        npc_id: "bellkeeper",
        npc_name: "Bellkeeper",
        guide_id: "Npc_Bellkeeper",
        region: "Valdoria",
        objective: Objective::Evidence(&[("span_arch_answered", 1), ("span_hatch_seen", 1)]),
        dialogue: &[
            (
                "Keeper",
                "The arch knows where you live. Let it hear how you walk.",
            ),
            (
                "Keeper",
                "The Dawn-Clapper's up in the sky. What's its voice doing under the bridge?",
            ),
            (
                "Keeper",
                "One seal for the span, one for the tide, one for the roots. I'll take the lower rope when you come back.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q1.S1",
            prereq: Some("Q1.1"),
            milestone_id: "span_mend_glove",
            xp_reward: 60,
            sunmarks_reward: 8,
        },
        chapter: 1,
        title: "A Thumb for Sunday",
        summary: "Gather three Ley Herbs and mend the Keeper's spare glove.",
        npc_id: "bellkeeper",
        npc_name: "Bellkeeper",
        guide_id: "Npc_Bellkeeper",
        region: "Valdoria",
        objective: Objective::Evidence(&[("span_patch_count", 3), ("span_patch_shape", 1)]),
        dialogue: &[
            (
                "Keeper",
                "I've patched every finger twice. I'd quite like a thumb for Sunday.",
            ),
            ("Keeper", "A little long. Good, I can point farther."),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q1.S2",
            prereq: Some("Q1.2"),
            milestone_id: "span_feed_watch",
            xp_reward: 90,
            sunmarks_reward: 12,
        },
        chapter: 1,
        title: "A Seat for the Watch",
        summary: "Lay out breakfast for the two hounds and their keeper.",
        npc_id: "bellkeeper",
        npc_name: "Bellkeeper",
        guide_id: "Npc_Bellkeeper",
        region: "Valdoria",
        objective: Objective::Evidence(&[("span_tray_taken", 1), ("span_place_mask", 7)]),
        dialogue: &[
            (
                "Keeper",
                "Two bowls on the floor, one on the bench. That's the arrangement we keep discussing.",
            ),
            ("Keeper", "I'll take the floor, then."),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q2.1",
            prereq: Some("Q1.3"),
            milestone_id: "tide_land_abbey",
            xp_reward: 400,
            sunmarks_reward: 10,
        },
        chapter: 2,
        title: "A Boatful of Stars",
        summary: "Board the Suntide Skiff at Aethelwood's cove and disembark in Solmere.",
        npc_id: "ferrymaster",
        npc_name: "Ferrymaster",
        guide_id: "Npc_Ferrymaster",
        region: "Solmere",
        objective: Objective::Evidence(&[
            ("tide_cove_boarded", 1),
            ("tide_quay_arrived", 1),
            ("tide_ferry_met", 1),
        ]),
        dialogue: &[
            (
                "Ferry",
                "Bring the pearl in your charm up to your ear. If you hear spoons, we're over the kitchen.",
            ),
            (
                "Ferry",
                "The long note is the abbey. That little clink is somebody setting one more place.",
            ),
            (
                "Ferry",
                "The Cantor lost a fork down there. Two Sentinels have been trying to tune a staircase with it.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q2.2",
            prereq: Some("Q2.1"),
            milestone_id: "tide_return_fork",
            xp_reward: 645,
            sunmarks_reward: 0,
        },
        chapter: 2,
        title: "How Deep Is Supper?",
        summary: "Recover the Tide-Cantor's tuning fork and sound the shallow step.",
        npc_id: "tide_cantor",
        npc_name: "Tide-Cantor",
        guide_id: "Npc_TideCantor",
        region: "Solmere",
        objective: Objective::Evidence(&[
            ("tide_cantor_met", 1),
            ("tide_patrol_won", 1),
            ("tide_fork_taken", 1),
            ("tide_step_sounded", 1),
            ("tide_fork_returned", 1),
        ]),
        dialogue: &[
            (
                "Cantor",
                "Yesterday you needed a boat to reach that stair. Today you could go in slippers.",
            ),
            (
                "Cantor",
                "Try the step with barnacles on just one side. That's where the water changed its mind.",
            ),
            ("Cantor", "Hear the gap? Somebody tried to lift the brake."),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q2.3",
            prereq: Some("Q2.2"),
            milestone_id: "root_read_growth",
            xp_reward: 400,
            sunmarks_reward: 10,
        },
        chapter: 2,
        title: "The Nail in the Orchard",
        summary: "Cross the ancient span north and read the growth rings at the Watchtower.",
        npc_id: "grove_archivist",
        npc_name: "Grove Archivist",
        guide_id: "Npc_GroveArchivist",
        region: "Aethelwood",
        objective: Objective::Evidence(&[
            ("root_span_crossed", 1),
            ("root_archivist_met", 1),
            ("root_rubbing_matched", 1),
        ]),
        dialogue: &[
            (
                "Cantor",
                "Follow the stone road home. Take the north span when the planks turn green.",
            ),
            (
                "Archivist",
                "Our oldest tree swallowed a nail the day the stones went up. I've been waiting three hundred rings for it to spit.",
            ),
            (
                "Archivist",
                "There's new wood over the head. Something was growing while the world stood still.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q2.4",
            prereq: Some("Q2.3"),
            milestone_id: "root_quiet_wisps",
            xp_reward: 535,
            sunmarks_reward: 0,
        },
        chapter: 2,
        title: "Room for One More Ring",
        summary: "Quiet the Thorn Wisps and give the oldest root room to grow.",
        npc_id: "root_warden",
        npc_name: "Root-Warden",
        guide_id: "Npc_RootWarden",
        region: "Aethelwood",
        objective: Objective::Evidence(&[
            ("root_warden_met", 1),
            ("root_patrol_won", 1),
            ("root_peg_freed", 1),
        ]),
        dialogue: &[
            (
                "Warden",
                "Those lights are carrying a warning. The tree got the message three centuries ago.",
            ),
            (
                "Warden",
                "The peg's in last year's hole. Move it out one notch.",
            ),
            (
                "Warden",
                "Look at the shape on your charm. Three hands can open what one hand closed.",
            ),
        ],
    },
    Quest {
        grant: QuestGrant {
            id: "Q3.1",
            prereq: Some("Q2.4"),
            milestone_id: "belfry_free_answer",
            xp_reward: 900,
            sunmarks_reward: 40,
        },
        chapter: 3,
        title: "The Hand Under the Bell",
        summary: "Descend the Sunken Belfry, stop the Bell-Archon and answer the Keeper.",
        npc_id: "bellkeeper",
        npc_name: "Bellkeeper",
        guide_id: "Npc_Bellkeeper",
        region: "Valdoria",
        objective: Objective::Evidence(&[
            ("span_attune_arch", 1),
            ("tide_return_fork", 1),
            ("root_quiet_wisps", 1),
            ("belfry_room_clear", 3),
            ("belfry_cleared", 1),
        ]),
        dialogue: &[
            ("Keeper", "I'll go underneath. You'll have the heavy end."),
            (
                "Keeper",
                "Water's pulling the rope sideways. Step clear of the stripe.",
            ),
            (
                "Keeper",
                "See the brass eye on the wall? Give it a tap and watch the line go slack.",
            ),
            ("Tender", "Span occupied. Holding for the hand below."),
            ("Tender", "Two knocks received. Two knocks returned."),
            (
                "Tender",
                "Hand below, please answer. Hand below, please answer.",
            ),
            ("Wax", "It's growing round the nail. Let go of the brake!"),
            (
                "Keeper",
                "The split runs right over the cut. The Archon tried to let go before the Bell broke.",
            ),
            ("Keeper", "I'm still here."),
            ("Keeper", "There it is. I can let go."),
            (
                "Keeper",
                "I'll tell the Elder myself. You can hold the ladder.",
            ),
            (
                "Ferry",
                "A green shoot just came up through the abbey tiles. The nail in it has tomorrow's tide mark.",
            ),
        ],
    },
];
