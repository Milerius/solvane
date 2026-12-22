use super::*;

#[test]
fn escape_costs_step_at_each_threshold_and_never_wrap() {
    for (diff, loss) in [
        (0, (0, 0)),
        (1, (0, 1)),
        (24, (0, 1)),
        (25, (0, 2)),
        (34, (0, 2)),
        (35, (1, 2)),
        (50, (1, 3)),
        (105, (3, 3)),
        (140, (4, 3)),
        (6400, (4, 3)),
        (u16::MAX, (4, 3)),
    ] {
        assert_eq!(lock_dodge_loss(0, diff), loss);
        assert_eq!(lock_dodge_loss(diff, 0), (0, 0));
    }
}

#[test]
fn resistance_truncates_clamps_and_saturates() {
    assert_eq!(apply_elemental_resist(24, -15), 27);
    assert_eq!(apply_elemental_resist(24, 15), 20);
    assert_eq!(apply_elemental_resist(7, i16::MIN), 10);
    assert_eq!(apply_elemental_resist(7, i16::MAX), 1);
    assert_eq!(apply_elemental_resist(u32::MAX, 75), u32::MAX / 4);
    assert_eq!(apply_elemental_resist(u32::MAX, 0), u32::MAX);
    assert_eq!(apply_elemental_resist(u32::MAX, -50), u32::MAX);
}

#[test]
fn facing_uses_the_forward_half_plane_even_on_diagonals() {
    for (f, x, y) in [(0, 0, 1), (1, 1, 0), (2, 0, -1), (3, -1, 0)] {
        assert_eq!(facing_multiplier_permille(x + y, y - x, 0, 0, f), 1000);
        assert_eq!(facing_multiplier_permille(-x, -y, 0, 0, f), 1250);
        assert_eq!(facing_multiplier_permille(y, x, 0, 0, f), 1100);
        assert_eq!(facing_multiplier_permille(0, 0, 0, 0, f), 1000);
    }
    assert_eq!(
        facing_multiplier_permille(i16::MIN, 0, i16::MAX, 0, 1),
        1250
    );
}

#[test]
fn damage_and_xp_round_down_without_wrapping() {
    for base in [0, 1, 27, 2048, u32::MAX / 2, u32::MAX] {
        for mult in [0, 999, 1000, 1100, 1250, u16::MAX] {
            let expected = u64::from(base) * u64::from(mult) / 1000;
            assert_eq!(
                scale_damage_permille(base, mult),
                u32::try_from(expected).unwrap_or(u32::MAX)
            );
        }
    }
    assert_eq!(xp_for_next_level(0), 100);
    assert_eq!(xp_for_next_level(2), 200);
    assert_eq!(xp_for_next_level(u16::MAX), 6_553_500);
}

#[test]
fn damage_absorbs_shield_before_hp() {
    let out = apply_damage(100, 15, 40);
    assert_eq!(out.shield_after, 0);
    assert_eq!(out.hp_lost, 25);
    assert_eq!(out.hp_after, 75);
}

#[test]
fn transfer_conserves_supply_and_rejects_overdraft() {
    assert_eq!(transfer_kamas(50, 10, 60), None);
    assert_eq!(transfer_kamas(50, 10, 20), Some((30, 30)));
}

#[test]
fn buckets_floor_across_the_origin_and_cover_extreme_distances() {
    assert_eq!(spatial_bucket(-4001, 4000), -2);
    assert_eq!(spatial_bucket(-4000, 4000), -1);
    assert_eq!(spatial_bucket(-1, 4000), -1);
    assert_eq!(spatial_bucket(3999, 4000), 0);
    assert_eq!(spatial_bucket(4000, 4000), 1);
    assert_eq!(spatial_bucket(i32::MIN, -1), 0);
    assert_eq!(spatial_bucket(1, 0), 0);
    assert!(buckets_within_range(-1, 1, 0, 0, 1));
    assert!(!buckets_within_range(0, 0, 1, 2, 1));
    assert!(buckets_within_range(i32::MIN, 0, i32::MAX, 0, u32::MAX));
    assert!(!buckets_within_range(
        0,
        i32::MIN,
        0,
        i32::MAX,
        u32::MAX - 1
    ));
}

#[test]
fn equipment_accepts_exactly_zero_through_three_per_slot() {
    assert!(is_valid_equipment_bytes([0; 4]));
    for slot in 0..4 {
        for value in 0..=u8::MAX {
            let mut bytes = [3; 4];
            bytes[slot] = value;
            assert_eq!(is_valid_equipment_bytes(bytes), value < 4);
        }
    }
}

#[test]
fn catalog_rejects_each_first_out_of_range_value() {
    let ceilings = [7, 1, 5, 7, 3, 31, 63, 63, 63, 2, 3, 3];
    assert!(is_valid_appearance_bytes(ceilings));
    for field in 0..ceilings.len() {
        let mut invalid = ceilings;
        invalid[field] += 1;
        assert!(!is_valid_appearance_bytes(invalid));
    }
}

#[test]
fn skiff_truncates_displacement_towards_departure_in_both_directions() {
    assert_eq!(lerp_i32_permille(i32::MIN, i32::MAX, 500), -1);
    assert_eq!(lerp_i32_permille(i32::MAX, i32::MIN, 500), 0);
    assert_eq!(lerp_i32_permille(24_000, -4000, 250), 17_000);
    assert_eq!(lerp_i32_permille(24_000, -4000, u16::MAX), -4000);
}

#[test]
fn exact_balances_and_caps() {
    assert_eq!(spend_points(3, 3), Some(0));
    assert_eq!(spend_points(3, 4), None);
    assert_eq!(spend_points(5, 2), Some(3));
    assert_eq!(bank_ap_reserve(1, 2, 4), 3);
    assert_eq!(bank_ap_reserve(2, 4, 5), 5);
    assert_eq!(bank_ap_reserve(u16::MAX, 1, 100), 100);
    assert_eq!(transfer_kamas(10, u64::MAX, 1), None);
    assert_eq!(
        apply_damage(2, 5, 4),
        DamageOutcome {
            hp_after: 2,
            shield_after: 1,
            hp_lost: 0
        }
    );
    assert_eq!(
        apply_damage(2, 5, 8),
        DamageOutcome {
            hp_after: 0,
            shield_after: 0,
            hp_lost: 2
        }
    );
    assert_eq!(manhattan_distance(-12, 4, 20, -7), 43);
    assert_eq!(
        manhattan_distance(i16::MIN, i16::MAX, i16::MAX, i16::MIN),
        131_070
    );
    assert_eq!(xp_for_next_level(1), 100);
    assert_eq!(lerp_i32_permille(-5, 7, 250), -2);
    assert_eq!(lerp_i32_permille(7, -5, 250), 4);
    assert_eq!(lerp_i32_permille(7, -5, 0), 7);
    assert_eq!(lerp_i32_permille(-5, 7, 1000), 7);
    assert!(!buckets_within_range(0, 0, 2, 0, 1));
    assert!(buckets_within_range(-1, 1, 0, 2, 1));
    assert!(buckets_within_range(1, 2, -1, 0, 2));
    assert_eq!(spatial_bucket(5, 1), 5);
    assert_eq!(facing_multiplier_permille(0, 1, 0, 0, 4), 1000);
}

#[test]
fn strike_matches_three_independent_rounded_products() {
    for base in [0, 1, 11, 101, 2_000_000_000, u32::MAX] {
        for mastery in [0, 1, 42, 149, 150, 151, u16::MAX] {
            for face in [1000, 1100, 1250] {
                for r in [i16::MIN, -50, -12, 0, 32, 75, i16::MAX] {
                    let scale = |n: u32, k: u16| {
                        u32::try_from(u64::from(n) * u64::from(k) / 1000).unwrap_or(u32::MAX)
                    };
                    let power = scale(base, 1000 + 10 * mastery.min(150));
                    let expected = scale(
                        scale(power, face),
                        (100 - r.clamp(-50, 75)).unsigned_abs() * 10,
                    );
                    assert_eq!(elemental_strike(base, mastery, face, r), expected);
                }
            }
        }
    }
}

#[test]
fn all_catalog_budgets_in_live_slot_order() {
    let weights = [100, 90, 100, 80, 80, 120, 80, 90, 60, 60, 70, 0];
    let factors = [100, 110, 120, 130, 140, 155, 170];
    for slot in 0..=12_u8 {
        for grade in 0..=7_u8 {
            for level in 0..=46_u8 {
                for heavy in [true, false] {
                    let expected = match (
                        weights.get(usize::from(slot)),
                        factors.get(usize::from(grade)),
                    ) {
                        (Some(&w), Some(&f))
                            if (1..=45).contains(&level) && (!heavy || slot == 2) =>
                        {
                            Some(
                                (u32::from(level + 2) / 3 + 6) * f * if heavy { 180 } else { w }
                                    / 10000,
                            )
                        }
                        _ => None,
                    };
                    assert_eq!(slot_budget(slot, grade, level, heavy), expected);
                }
            }
        }
    }
}

#[test]
fn final_masks_include_ring_identity_and_occupied_slots() {
    for mask in [
        0,
        1,
        2,
        3,
        4,
        8,
        12,
        16,
        24,
        256,
        512,
        768,
        772,
        1024,
        2047,
        2048,
        4095,
        4096,
        u16::MAX,
    ] {
        for relic in [0, 1, 2, 3, 4, 8, 16, 256, 512] {
            for epic in [0, 1, 2, 3, 4, 8, 16, 256, 512] {
                for rings in [[0, 0], [1, 0], [0, 2], [1, 1], [1, 2]] {
                    for heavy in [false, true] {
                        let valid = mask <= 4095
                            && (relic == 0 || u16::is_power_of_two(relic))
                            && (epic == 0 || u16::is_power_of_two(epic))
                            && mask & relic == relic
                            && mask & epic == epic
                            && relic & epic == 0
                            && (!heavy || (mask & 4 != 0 && mask & 8 == 0))
                            && ((mask & 256 == 0) == (rings[0] == 0))
                            && ((mask & 512 == 0) == (rings[1] == 0))
                            && (rings[1] == 0 || rings[0] != rings[1]);
                        assert_eq!(legal_paperdoll(mask, relic, epic, heavy, rings), valid);
                    }
                }
            }
        }
    }
}

#[test]
fn row_precedence_and_symmetric_corner_crossings() {
    assert_eq!(arena_row_mask(), 8191);
    assert_eq!(arena_row(0xe003, 0xe006, 0xe00e), [1, 6, 8]);
    for x in 0..=14 {
        for y in 0..=14 {
            assert_eq!(
                arena_cell(x, y),
                if x <= 12 && y <= 12 {
                    Some((y, 1 << x))
                } else {
                    None
                }
            );
            for i in 0..=14 {
                for j in 0..=14 {
                    let expected = if x > 12 || y > 12 || i > x || j > y || (x, y) == (i, j) {
                        None
                    } else {
                        let a = u16::from(y) * u16::from(i * 2 + 1);
                        let b = u16::from(x) * u16::from(j * 2 + 1);
                        Some(match a.cmp(&b) {
                            std::cmp::Ordering::Less => (i + 1, j),
                            std::cmp::Ordering::Equal => (i + 1, j + 1),
                            std::cmp::Ordering::Greater => (i, j + 1),
                        })
                    };
                    assert_eq!(ray_step(x, y, i, j), expected);
                }
            }
        }
    }
}

#[test]
fn payment_and_recast_boundaries() {
    assert_eq!(spend_resources([2, 4, 6], [1, 3, 6]), Some([1, 1, 0]));
    for i in 0..3 {
        let mut cost = [1; 3];
        cost[i] = 2;
        assert_eq!(spend_resources([1; 3], cost), None);
    }
    assert_eq!(register_cast(1, 1, 0, 1), None);
    assert_eq!(register_cast(2, 1, 0, 1), None);
    assert_eq!(register_cast(0, 1, 1, 1), None);
    assert_eq!(register_cast(0, 1, 0, 0), Some((1, 0)));
    assert_eq!(register_cast(1, 2, 0, 1), Some((2, 2)));
    assert_eq!(register_cast(254, 255, 0, 255), Some((255, 255)));
    assert_eq!(tick_cooldown(0), 0);
    assert_eq!(tick_cooldown(7), 6);
}

#[test]
fn translations_preserve_distances_and_facing() {
    assert_eq!(facing_multiplier_permille(4, 4, 5, 5, 0), 1250);
    assert_eq!(facing_multiplier_permille(4, 4, 5, 5, 1), 1250);
    assert_eq!(lock_dodge_loss(40, 55), (0, 1));
    assert!(buckets_within_range(4, 5, 5, 5, 1));
    assert!(buckets_within_range(-8, -9, -8, -9, 0));
}

#[test]
fn ride_speed_is_exact_and_saturates() {
    for (base, bonus, expected) in [
        (4400, 0, 4400),
        (4400, 400, 6160),
        (4400, 450, 6380),
        (4400, 550, 6820),
        (2600, 400, 3640),
        (3, 500, 4),
        (0, 550, 0),
        (65_535, 0, 65_535),
        (65_534, 1, 65_535),
        (u16::MAX, u16::MAX, u16::MAX),
    ] {
        assert_eq!(ride_speed(base, bonus), expected);
    }
}

#[test]
fn ride_speed_rounds_down_for_every_base() {
    for bonus in [0, 400, 450, 550] {
        for base in 0..=u16::MAX {
            let speed = u64::from(ride_speed(base, bonus));
            let exact = u64::from(base) * (1000 + u64::from(bonus));
            assert!(speed >= u64::from(base) && speed * 1000 <= exact);
            assert!(speed == u64::from(u16::MAX) || exact < (speed + 1) * 1000);
        }
    }
}

#[test]
fn half_turns_and_floods_match_a_cell_by_cell_reference() {
    // Independent pseudo-random mask with an uneven shape in every row.
    let floor: BoardRows = std::array::from_fn(|y| {
        let y = u64::try_from(y).unwrap_or_default();
        u16::try_from(mix_seed(y) & 8191).unwrap_or_default()
    });
    let has = |m: &BoardRows, x: i16, y: i16| {
        (0..13).contains(&x)
            && usize::try_from(y)
                .ok()
                .and_then(|y| m.get(y))
                .is_some_and(|row| row & (1 << x) != 0)
    };
    let turned = half_turn_rows(&floor);
    let mut seed = [0; 13];
    seed[0] = 1;
    seed[6] = 1 << 6;
    seed[12] = 1 << 12;
    let step = flood_step(&floor, &seed);
    let mut cut = floor;
    cut_pair(&mut cut, 2, 5);
    cut_pair(&mut cut, 13, 5);
    cut_pair(&mut cut, 5, 13);
    for y in 0..13 {
        for x in 0..13 {
            let (u, v) = half_turn_cell(x, y);
            assert_eq!(has(&turned, x, y), has(&floor, u, v));
            let near = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .any(|(dx, dy)| has(&seed, x + dx, y + dy));
            assert_eq!(has(&step, x, y), near && has(&floor, x, y));
            let removed = (x, y) == (2, 5) || (x, y) == (10, 7);
            assert_eq!(has(&cut, x, y), has(&floor, x, y) && !removed);
        }
    }
    assert_eq!(mirror_row(0xffff), 8191);
    assert_eq!(mirror_row(1), 1 << 12);
    assert_eq!(flood_row(0xe000, 0xe000, 0xe000, 0xffff), 1 << 12);
    // Sources that reach the same cell add up. They never cancel out.
    assert_eq!(flood_row(0, 0b11, 0, 8191), 0b111);
    assert_eq!(flood_row(0, 0b101, 0, 8191), 0b1111);
    assert_eq!(flood_row(1, 0b10, 0, 8191), 0b111);
    assert_eq!(flood_row(8, 0, 8, 8191), 8);
}

#[test]
fn seeds_avalanche_and_separation_covers_all_36_pairs() {
    // Published SplitMix64 outputs for the state sequence that starts at zero.
    assert_eq!(mix_seed(0), 0xE220_A839_7B1D_CDAF);
    assert_eq!(mix_seed(0x9E37_79B9_7F4A_7C15), 0x6E78_9E6A_A1B9_65F4);
    let mut seen = [0_u32; 7];
    for state in 0..7000 {
        seen[draw_below(state, 7) as usize] += 1;
    }
    assert!(seen.iter().all(|&n| (850..1150).contains(&n)), "{seen:?}");
    assert_eq!(draw_below(9, 1), 0);
    let blue = [(2, 6), (3, 4), (2, 8), (1, 5), (1, 7), (0, 6)];
    assert!(teams_separated(&blue, 7));
    // (3, 4) faces (9, 8) and (10, 4): the closest opposing pads are 7 apart.
    assert!(!teams_separated(&blue, 8));
    for i in 0..6 {
        let mut close = blue;
        close[i] = (6, 6);
        assert!(!teams_separated(&close, 7), "{i}");
    }
}

const SPRING: Damping = Damping {
    omega: 2.0,
    dt: 0.25,
    decay: 0.5,
};

#[test]
fn a_lens_axis_follows_the_exact_critically_damped_step() {
    let axis = |state, goal, spring, span| spring_axis(state, goal, spring, span);
    let wide = [-10.0, 10.0];
    assert_eq!(axis([2.0, 3.0], 5.0, SPRING, wide), [3.125, 2.25]);
    // A closed span or goal wins over the spring, and speed stays bounded.
    assert_eq!(axis([2.0, 3.0], 50.0, SPRING, [0.0, 3.0]), [2.625, 1.25]);
    assert_eq!(axis([9.0, 40.0], 10.0, SPRING, wide), [10.0, 10.5]);
    assert_eq!(axis([0.0, 1.0e9], 0.0, SPRING, wide), [10.0, 100.0]);
    assert_eq!(axis([0.0, -1.0e9], 0.0, SPRING, wide), [-10.0, -100.0]);
    // A stalled tab integrates half a second, a stiff spring 20 rad/s.
    let stall = Damping {
        omega: 1.0e9,
        dt: 1.0e9,
        decay: 0.5,
    };
    assert_eq!(axis([1.0, 0.0], 0.0, stall, wide), [5.5, -100.0]);
    let rest = Damping {
        omega: -1.0,
        dt: -1.0,
        decay: 7.0,
    };
    assert_eq!(axis([1.0, 2.0], 0.0, rest, wide), [1.0, 2.0]);
}

#[test]
fn no_input_makes_the_lens_leave_its_span_or_lose_its_number() {
    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, 0.0];
    for a in odd {
        for b in odd {
            let spring = Damping {
                omega: a,
                dt: b,
                decay: a,
            };
            for goal in odd {
                let [pos, vel] = spring_axis([a, b], goal, spring, [-3.0, 4.0]);
                assert!((-3.0..=4.0).contains(&pos) && vel.is_finite());
            }
        }
    }
}

#[test]
fn the_fight_lens_bounds_every_axis_with_its_own_spring() {
    let still = Damping {
        dt: 0.0,
        decay: 1.0,
        ..SPRING
    };
    let lens = FightCamera {
        pos: [2.0, 4.0, 6.0, 20.0],
        vel: [3.0, 0.0, -3.0, 8.0],
    };
    let arena = [[0.0, 1.0, 5.0], [9.0, 8.0, 7.0]];
    let goal = [5.0, 2.0, 60.0, 90.0];
    let ground = lens.step(goal, [SPRING, still], arena);
    assert_eq!(ground.pos, [3.125, 3.5, 5.875, 20.0]);
    assert_eq!(ground.vel, [2.25, -1.0, -0.25, 8.0]);
    let zoom = lens.step(goal, [still, SPRING], arena);
    assert_eq!(zoom.pos, [2.0, 4.0, 6.0, 25.0]);
    assert_eq!(zoom.vel, [3.0, 0.0, -3.0, 10.0]);
}
