use super::*;
use kernel::{ClassId, RegionId, SurfaceKind};

pub(crate) fn peer(id: u64, x_mm: i32, z_mm: i32) -> Peer {
    Peer {
        char_id: CharId(id),
        name: format!("Player{id:03}"),
        class: ClassId::AEGISWARDEN,
        appearance: [0; 12],
        equipment: [0; 4],
        pos: WorldPos {
            x_mm,
            y_mm: 80,
            z_mm,
        },
        space: SpaceId::Exterior,
        region: RegionId::Valdoria,
        attuned_mask: 1,
        aboard_skiff: false,
        yaw_mrad: 0,
        surface: SurfaceKind::Bridge,
        moving: true,
        ride: kernel::mount::Ride::default(),
        regalia: kernel::regalia::Regalia::default(),
    }
}

pub(crate) const PLAZA: Scope = Scope {
    realm: "orelia",
    run: 0,
    space: SpaceId::Exterior,
};

#[test]
fn signed_cells_and_exact_hysteresis_survive_repeated_band_crossings() {
    let me = peer(1, -16_001, -1);
    assert_eq!(cell(me.pos), (-2, -1));
    let mut history = Visibility::default();
    let mut visible = |offset, domain| {
        let other = peer(2, me.pos.x_mm + offset, -1);
        let mut grid = Grid::default();
        grid.insert(&me, PLAZA, Allies::default());
        grid.insert(&other, domain, Allies::default());
        grid.view(me.char_id, &mut history).len() == 2
    };
    assert!(!visible(35_001, PLAZA));
    assert!(visible(35_000, PLAZA));
    for _ in 0..100 {
        for d in [35_001, 41_999, 35_800, 42_000, 34_999] {
            assert!(visible(d, PLAZA));
        }
    }
    assert!(!visible(42_001, PLAZA));
    assert!(!visible(36_000, PLAZA));
    assert!(visible(-35_000, PLAZA));
    assert!(!visible(-36_000, Scope { run: 1, ..PLAZA }));
    assert!(!visible(-36_000, PLAZA));
    assert!(distance(peer(2, i32::MIN, 0).pos, peer(3, i32::MAX, 0).pos).is_none());
}

#[test]
fn crowded_cap_party_then_combat_then_distance_and_stable_id() {
    let peers: Vec<_> = (1..=200)
        .map(|id| peer(id, if id >= 199 { 34_999 } else { 0 }, 0))
        .collect();
    let mut grid = Grid::default();
    for p in peers.iter().rev() {
        let allies = Allies {
            party: matches!(p.char_id.0, 1 | 200).then_some(9),
            battle: matches!(p.char_id.0, 1 | 199).then_some(MatchId(12)),
        };
        grid.insert(p, PLAZA, allies);
    }
    let view = grid.view(CharId(1), &mut Visibility::default());
    let ids = view.into_iter().map(|p| p.char_id.0).collect::<Vec<_>>();
    assert_eq!(ids.len(), 49);
    assert_eq!(ids[..3], [1, 200, 199]);
    assert!(ids[3..].iter().copied().eq(2..=47));
}

#[test]
fn randomized_grid_matches_exhaustive_reference_across_realms_and_instances() {
    let mut seed = 272_u64;
    let mut coord = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        i32::try_from((seed >> 17) % 150_000).unwrap() - 75_000
    };
    let mut peers: Vec<_> = (1..=512).map(|i| peer(i, coord(), coord())).collect();
    let scope = |p: &Peer| Scope {
        realm: if p.char_id.0.is_multiple_of(11) {
            "kaelis"
        } else {
            "orelia"
        },
        run: u64::from(p.char_id.0.is_multiple_of(7)),
        space: p.space,
    };
    let mut histories = (0..peers.len())
        .map(|_| Visibility::default())
        .collect::<Vec<_>>();
    for _ in 0..6 {
        let mut grid = Grid::default();
        for p in &peers {
            grid.insert(p, scope(p), Allies::default());
        }
        for (p, known) in peers.iter().zip(&mut histories) {
            let mut reference = Vec::new();
            for q in &peers {
                if scope(q) != scope(p) || p.char_id == q.char_id {
                    continue;
                }
                let d = (i128::from(p.pos.x_mm) - i128::from(q.pos.x_mm)).pow(2)
                    + (i128::from(p.pos.z_mm) - i128::from(q.pos.z_mm)).pow(2);
                let r = if known.peers.contains(&q.char_id) {
                    42_000_i128
                } else {
                    35_000
                };
                if d <= r * r {
                    reference.push((d, q.char_id));
                }
            }
            reference.sort_unstable();
            let view = grid.view(p.char_id, known);
            assert!(
                view.iter()
                    .skip(1)
                    .map(|p| p.char_id)
                    .eq(reference.iter().take(REMOTE).map(|q| q.1))
            );
        }
        for p in &mut peers {
            p.pos.x_mm += coord() / 25;
            p.pos.z_mm += coord() / 25;
        }
    }
}

#[test]
fn dense_neighbors_match_exact_priority_with_similar_ids_and_negative_positions() {
    let affiliation = |id: u64| Allies {
        party: (id % 4 < 2).then_some((id % 43) * 64 + 2),
        battle: (id % 7 < 2).then_some(MatchId(id % 19)),
    };
    let peers: Vec<_> = (1_u64..=512)
        .map(|id| {
            let x = i32::try_from((id * 719) % 16000).unwrap() - 16000;
            let z = i32::try_from((id * 3197) % 16000).unwrap();
            peer(id, x, z)
        })
        .collect();
    let mut grid = Grid::default();
    for p in peers.iter().rev() {
        grid.insert(p, PLAZA, affiliation(p.char_id.0));
    }
    let mut inspections = 0;
    for me in &peers {
        let a = affiliation(me.char_id.0);
        let mut reference = Vec::new();
        for other in peers.iter().filter(|q| q.char_id != me.char_id) {
            let b = affiliation(other.char_id.0);
            let d = distance(me.pos, other.pos).unwrap();
            reference.push((
                a.party.is_none() || a.party != b.party,
                a.battle.is_none() || a.battle != b.battle,
                d,
                other.char_id,
            ));
        }
        reference.sort_unstable();
        let (view, inspected) = grid.select(me.char_id, &mut Visibility::default());
        inspections += inspected;
        assert!(
            view.iter()
                .skip(1)
                .map(|p| p.char_id)
                .eq(reference[..REMOTE].iter().map(|r| r.3))
        );
    }
    println!(
        "Dense 512-player cell, {inspections} candidates of {} possible",
        512 * 512
    );
    assert!(inspections < 512 * 175);
}

#[test]
fn identical_positions_need_only_the_first_ranked_leaves_even_in_a_full_copy() {
    let peers: Vec<_> = (1..=512).map(|id| peer(id, 1, 1)).collect();
    let mut grid = Grid::default();
    for p in peers.iter().rev() {
        grid.insert(p, PLAZA, Allies::default());
    }
    let mut total = 0;
    for me in &peers {
        let (result, inspected) = grid.select(me.char_id, &mut Visibility::default());
        total += inspected;
        assert_eq!(result.len(), 49);
        assert!(
            result[1..].iter().map(|p| p.char_id).eq((1..=512)
                .map(CharId)
                .filter(|id| *id != me.char_id)
                .take(REMOTE))
        );
        assert!(inspected <= 60);
    }
    println!(
        "512 coincident peers examined {total} rows for 512 queries, versus 262144 exhaustive"
    );
}

#[test]
fn shared_party_and_battle_use_one_priority_pass_without_double_counting() {
    let peers: Vec<_> = (1..=512).map(|id| peer(id, 1, 1)).collect();
    let mut grid = Grid::default();
    let together = Allies {
        party: Some(23),
        battle: Some(MatchId(47)),
    };
    for p in peers.iter().rev() {
        grid.insert(p, PLAZA, together);
    }
    for me in &peers {
        let (result, inspected) = grid.select(me.char_id, &mut Visibility::default());
        let keys = result.iter().map(|p| p.char_id).collect::<BTreeSet<_>>();
        assert_eq!(keys.len(), REMOTE + 1);
        assert!(inspected <= 60);
    }
}
