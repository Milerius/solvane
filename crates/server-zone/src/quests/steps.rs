//! Stable story actions. Only these server-bound interactions supply evidence.
use auth::{Character, StoreError};
use kernel::{SpaceId, WorldPos};
use serde_json::{Value, json};

pub(crate) struct Step {
    pub key: &'static str,
    required: &'static str,
    space: SpaceId,
    x: i32,
    z: i32,
}

const fn step(key: &'static str, required: &'static str, (x, z): (i32, i32)) -> Step {
    Step {
        key,
        required,
        space: if x == 0 && z == 0 {
            SpaceId::ShrineInterior
        } else {
            SpaceId::Exterior
        },
        x,
        z,
    }
}
const KEEPER: (i32, i32) = (5250, -250);
const MAP: (i32, i32) = (0, 0);
const RAIL: (i32, i32) = (-2750, -3250);
const ARCH: (i32, i32) = (-1750, -4680);
const ABBEY: (i32, i32) = (18250, 1750);
const STAIR: (i32, i32) = (19750, -3250);
const GROVE: (i32, i32) = (-5750, -18750);

pub(crate) const STEPS: &[Step] = &[
    step("span_map_talk", "quest_done:Q0.5", KEEPER),
    step("span_line_seen", "quest_done:Q0.5", MAP),
    step("span_line_released", "span_patrol_won", RAIL),
    step("span_arch_answered", "quest_done:Q1.2", ARCH),
    step("span_hatch_seen", "span_arch_answered", ARCH),
    step("tide_ferry_met", "tide_quay_arrived", (20250, -5750)),
    step("tide_cantor_met", "quest_done:Q2.1", ABBEY),
    step("tide_fork_taken", "tide_patrol_won", STAIR),
    step("tide_step_sounded", "tide_fork_taken", STAIR),
    step("tide_fork_returned", "tide_step_sounded", ABBEY),
    step("root_span_south", "quest_done:Q2.2", (-1750, -6250)),
    step("root_span_crossed", "root_span_south", (-1750, -14250)),
    step("root_archivist_met", "quest_done:Q2.2", (2750, -21250)),
    step(
        "root_rubbing_matched",
        "root_archivist_met",
        (-3250, -24750),
    ),
    step("root_warden_met", "quest_done:Q2.3", GROVE),
    step("root_peg_freed", "root_patrol_won", GROVE),
    step("span_patch_accepted", "quest_done:Q1.1", KEEPER),
    step("span_patch_round", "span_patch_accepted", KEEPER),
    step("span_patch_square", "span_patch_accepted", KEEPER),
    step("span_tray_taken", "quest_done:Q1.2", MAP),
    step("span_place_left", "span_tray_taken", RAIL),
    step("span_place_right", "span_tray_taken", RAIL),
    step("span_place_glove", "span_tray_taken", RAIL),
];

impl Step {
    pub(super) fn coords(&self) -> Value {
        super::metadata::coords(self.space, self.x, self.z, 'M')
    }

    /// Client reach plus the room's grace. `tick` places a walking guide.
    pub fn near(&self, space: SpaceId, pos: WorldPos, tick: u64) -> bool {
        self.within(space, pos, tick, sim_core::STORY_GRACE_MM)
    }

    pub fn within(&self, space: SpaceId, pos: WorldPos, tick: u64, grace: u16) -> bool {
        self.space == space && sim_core::story_in_reach(space, (self.x, self.z), pos, tick, grace)
    }

    pub fn apply(&self, hero: &mut Character) -> Result<(), StoreError> {
        let m = &mut hero.milestones;
        if m.get(self.required) != Some(&1) {
            return Err(StoreError::InvalidTransaction);
        }
        match self.key {
            "span_map_talk" => {
                m.insert("bellkeeper".into(), 1);
            }
            "span_patch_round" | "span_patch_square" => {
                if m.get("span_patch_count") != Some(&3) {
                    return Err(StoreError::InvalidTransaction);
                }
                m.entry("span_patch_shape".into())
                    .or_insert(if self.key == "span_patch_round" { 1 } else { 2 });
            }
            "span_place_left" | "span_place_right" | "span_place_glove" => {
                let bit = match self.key {
                    "span_place_left" => 1,
                    "span_place_right" => 2,
                    _ => 4,
                };
                *m.entry("span_place_mask".into()).or_default() |= bit;
            }
            _ => {}
        }
        m.insert(self.key.into(), 1);
        Ok(())
    }
}

pub(crate) fn catalog() -> Vec<Value> {
    STEPS
        .iter()
        .enumerate()
        .map(|(i, s)| {
            json!({
                "code":i+1,"key":s.key,"requires":s.required,"space_id":s.space as u8,
                "x_mm":s.x,"z_mm":s.z,"radius_mm":sim_core::zone_registry::story_reach_mm(s.space)
            })
        })
        .collect()
}

#[tokio::test]
async fn every_story_step_checks_prior_evidence_and_preserves_a_committed_choice()
-> Result<(), Box<dyn std::error::Error>> {
    let db = server_db::DbReactor::in_memory()?;
    let (owner, _) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let mut hero = db
        .get_account(owner)
        .await?
        .characters
        .pop()
        .ok_or("missing starter")?;
    let mut keys = std::collections::BTreeSet::new();
    for row in STEPS {
        assert!(keys.insert(row.key));
        assert!(super::reserved(row.key));
        let current = step(row.key, row.required, (row.x, row.z));
        let point = WorldPos {
            x_mm: row.x,
            y_mm: 0,
            z_mm: row.z,
        };
        assert!(current.near(row.space, point, 0));
        assert!(!current.near(SpaceId::Dawnbreak, point, 0));
        hero.milestones.remove(row.required);
        let before = hero.clone();
        assert_eq!(
            current.apply(&mut hero),
            Err(StoreError::InvalidTransaction)
        );
        assert_eq!(hero, before);
        hero.milestones.insert(row.required.into(), 1);
        if matches!(row.key, "span_patch_round" | "span_patch_square") {
            hero.milestones.insert("span_patch_count".into(), 2);
            assert_eq!(
                current.apply(&mut hero),
                Err(StoreError::InvalidTransaction)
            );
            hero.milestones.insert("span_patch_count".into(), 3);
        }
        current.apply(&mut hero)?;
        let after = hero.clone();
        current.apply(&mut hero)?;
        assert_eq!(hero, after);
        assert_eq!(hero.milestones.get(row.key), Some(&1));
    }
    assert_eq!(hero.milestones["span_patch_shape"], 1);
    assert_eq!(hero.milestones["span_place_mask"], 7);
    assert_eq!(hero.milestones["bellkeeper"], 1);
    db.close().await?;
    Ok(())
}
