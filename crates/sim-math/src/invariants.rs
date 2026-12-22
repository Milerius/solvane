use super::*;

#[kani::proof]
fn mastery_facing_resistance_pipeline() {
    let (base, mastery, resist): (u32, u16, i16) = kani::any();
    let (x, y, a, b, f) = kani::any();
    let face = facing_multiplier_permille(x, y, a, b, f);
    let result = elemental_strike(base, mastery, face, resist);
    assert!(matches!(face, 1000 | 1100 | 1250));
    assert!(base != 0 || result == 0);
    assert!(resist < 75 || result <= u32::MAX / 4);
}

#[kani::proof]
fn monotone_scale_step() {
    // At base b let b*k = d*q + r. The next numerator is d*q + r + k.
    // Quantifying over the decomposition avoids multiplying correlated inputs
    // twice. Lean proves the quotient identity and composition for every base.
    let (q, r, k, percent): (u64, u16, u16, bool) = kani::any();
    let d = if percent { 100 } else { 1000 };
    kani::assume(q <= u64::from(u32::MAX) * 3 && r < d);
    kani::assume(if percent {
        (25..=150).contains(&k)
    } else {
        (1000..=2500).contains(&k)
    });
    let increment = (r + k) / d;
    let next = q + u64::from(increment);
    assert!(capped_damage(q) <= capped_damage(next));
    assert!(increment <= 3);
    // Every intermediate entering this lemma is a scaled u32, at most
    // 2.5 times its input. Check that the quotient bound covers that range.
    let max_numerator = u64::from(u32::MAX) * u64::from(k);
    assert!(max_numerator / u64::from(d) <= u64::from(u32::MAX) * 3);
}

#[kani::proof]
fn validated_slots_and_budget() {
    let (slot, grade, level, heavy) = kani::any();
    let budget = slot_budget(slot, grade, level, heavy);
    let valid = slot < 12 && grade <= 6 && (1..=45).contains(&level) && (!heavy || slot == 2);
    assert_eq!(budget.is_some(), valid);
    if let Some(b) = budget {
        assert!(b <= 64 && (b == 0) == (slot == 11));
    }
    let factor = rarity_factor(grade);
    assert_eq!(factor.is_some(), grade <= 6);
    if let Some(f) = factor {
        assert!((100..=170).contains(&f));
        let ordinary = u32::from(grade.min(4));
        let chase = u32::from(grade.saturating_sub(4));
        assert_eq!(f, 100 + 10 * ordinary + 15 * chase);
    }
}

#[kani::proof]
fn final_equipment_exact() {
    let (slots, r, e, heavy, rings): (u16, u16, u16, bool, [u8; 2]) = kani::any();
    let limited = |bits: u16| bits == 0 || bits.is_power_of_two();
    let valid = slots <= 4095
        && limited(r)
        && limited(e)
        && slots & r == r
        && slots & e == e
        && r & e == 0
        && (!heavy || (slots & 4 != 0 && slots & 8 == 0))
        && ((slots >> 8) & 3) == u16::from(rings[0] > 0) + 2 * u16::from(rings[1] > 0)
        && (rings[1] == 0 || rings[1] != rings[0]);
    assert_eq!(legal_paperdoll(slots, r, e, heavy, rings), valid);
}

#[kani::proof]
fn row_partition_and_coordinates() {
    let (floor, pillar, pit, x, y) = kani::any();
    let [a, b, c] = arena_row(floor, pillar, pit);
    assert_eq!((a & b) | (a & c) | (b & c), 0);
    assert_eq!(a | b | c, (floor | pillar | pit) & 8191);
    let cell = arena_cell(x, y);
    assert_eq!(cell.is_some(), x <= 12 && y <= 12);
    if let Some((row, bit)) = cell {
        assert!(row == y && bit <= 4096 && bit.is_power_of_two());
        assert_eq!(b & bit, pillar & bit);
        assert!(13 * row + x < 169);
    }
}

#[kani::proof]
fn ray_stays_inside_endpoint_rectangle() {
    let (dx, dy, x, y) = kani::any();
    let step = ray_step(dx, dy, x, y);
    assert_eq!(
        step.is_some(),
        dx <= 12 && dy <= 12 && x <= dx && y <= dy && x + y < dx + dy
    );
    if let Some((i, j)) = step {
        assert!(x <= i && y <= j && i <= dx && j <= dy);
        assert!(i - x <= 1 && j - y <= 1 && i + j > x + y);
    }
}

#[kani::proof]
fn arena_metric() {
    let [x, y, a, b, u, v]: [i16; 6] = kani::any();
    kani::assume((0..13).contains(&x) && (0..13).contains(&y));
    kani::assume((0..13).contains(&a) && (0..13).contains(&b));
    kani::assume((0..13).contains(&u) && (0..13).contains(&v));
    let d = manhattan_distance(x, y, u, v);
    assert!(d <= 24 && d == manhattan_distance(u, v, x, y));
    assert!(d <= manhattan_distance(x, y, a, b) + manhattan_distance(a, b, u, v));
}

#[kani::proof]
fn resource_debits_exact() {
    let (stock, cost) = kani::any();
    let paid = spend_resources(stock, cost);
    assert_eq!(
        paid.is_some(),
        stock[0] >= cost[0] && stock[1] >= cost[1] && stock[2] >= cost[2]
    );
    if let Some(after) = paid {
        let i: usize = kani::any();
        kani::assume(i < 3);
        assert_eq!(after[i] + cost[i], stock[i]);
    }
}

#[kani::proof]
fn cast_limits_and_cooldowns() {
    let (n, limit, remaining, delay) = kani::any();
    let result = register_cast(n, limit, remaining, delay);
    assert_eq!(result.is_some(), remaining == 0 && n < limit);
    if let Some((next, lock)) = result {
        assert!(next > n && next <= limit && next - n == 1);
        assert_eq!(
            u16::from(lock),
            (u16::from(delay) + u16::from(delay > 0)).min(255)
        );
    }
    assert_eq!(
        tick_cooldown(remaining),
        if remaining == 0 { 0 } else { remaining - 1 }
    );
}

#[kani::proof]
fn proof_lock_dodge_loss_bounds() {
    let (dodge, lock) = kani::any();
    let (ap, mp) = lock_dodge_loss(dodge, lock);
    assert!(ap <= 4 && mp <= 3);
    if dodge >= lock {
        assert_eq!((ap, mp), (0, 0));
    } else {
        assert_eq!(u16::from(ap), ((lock - dodge) / 35).min(4));
        assert_eq!(u16::from(mp), ((lock - dodge) / 25 + 1).min(3));
    }
}

#[kani::proof]
fn proof_elemental_resist_clamped_and_safe() {
    let (damage, resist): (u32, i16) = kani::any();
    let factor = elemental_factor(resist);
    assert_eq!(factor, (100 - resist.clamp(-50, 75)).unsigned_abs());
    assert!((25..=150).contains(&factor));
    // Verify narrowing independently for every possible widened quotient.
    let scaled: u64 = kani::any();
    assert_eq!(
        u64::from(capped_damage(scaled)),
        scaled.min(u64::from(u32::MAX))
    );
    // Exercise the complete calculation with overflow checks enabled.
    let result = apply_elemental_resist(damage, resist);
    assert!(damage != 0 || result == 0);
    assert!(resist > -50 || damage != u32::MAX || result == u32::MAX);
}

#[kani::proof]
fn proof_facing_multiplier_bounds_and_damage_monotone() {
    let (ax, ay, tx, ty, facing) = kani::any();
    let factor = facing_multiplier_permille(ax, ay, tx, ty, facing);
    assert!(matches!(factor, 1000 | 1100 | 1250));
    let (base, multiplier, level) = kani::any();
    let damage = scale_damage_permille(base, multiplier);
    // Check both sides of the permille scale independently and the exact
    // identity at 1000 for every base. Lean proves the quotient split.
    assert_eq!(
        scale_damage_permille(1000, multiplier),
        u32::from(multiplier)
    );
    assert_eq!(scale_damage_permille(base, 1000), base);
    assert!(multiplier < 1000 || damage >= base);
    assert_eq!(xp_for_next_level(level), 100 * u32::from(level.max(1)));
}

#[kani::proof]
fn proof_buckets_within_range_symmetric_and_reflexive() {
    let (x, z, u, v, r) = kani::any();
    assert!(buckets_within_range(x, z, x, z, r));
    assert_eq!(
        buckets_within_range(x, z, u, v, r),
        buckets_within_range(u, v, x, z, r)
    );
}

#[kani::proof]
fn proof_spatial_bucket_monotonic() {
    let (x, y): (i32, i32) = kani::any();
    kani::assume(x <= y);
    // General positive-width monotonicity is proved unboundedly in
    // testing/lean-spec/GamingProofs/ContinentMath.lean; Kani checks
    // the runtime 4000 mm (8x8 cell) spatial bucket plus invalid widths.
    assert!(spatial_bucket(x, 4000) <= spatial_bucket(y, 4000));
    let invalid_w: i32 = kani::any();
    kani::assume(invalid_w <= 0);
    assert_eq!(spatial_bucket(x, invalid_w), 0);
}

#[kani::proof]
fn proof_lerp_i32_permille_bounds_and_endpoints() {
    let (a, b, t) = kani::any();
    let result = lerp_i32_permille(a, b, t);
    assert!(a.min(b) <= result && result <= a.max(b));
    if t == 0 {
        assert_eq!(result, a);
    }
    if t >= 1000 {
        assert_eq!(result, b);
    }
}

#[kani::proof]
fn proof_equipment_bytes_bounds() {
    let bytes: [u8; 4] = kani::any();
    let in_catalog = matches!(bytes, [0..=3, 0..=3, 0..=3, 0..=3]);
    assert_eq!(is_valid_equipment_bytes(bytes), in_catalog);
}

#[kani::proof]
fn proof_appearance_bytes_validation_exact() {
    let bytes: [u8; 12] = kani::any();
    let in_catalog = matches!(
        bytes,
        [
            0..=7,
            0..=1,
            0..=5,
            0..=7,
            0..=3,
            0..=31,
            0..=63,
            0..=63,
            0..=63,
            0..=2,
            0..=3,
            0..=3
        ]
    );
    assert_eq!(is_valid_appearance_bytes(bytes), in_catalog);
}

#[kani::proof]
fn proof_damage_never_increases_hp_or_shield_and_conserves_absorption() {
    let hp: u32 = kani::any();
    let shield: u32 = kani::any();
    let dmg: u32 = kani::any();
    let out = apply_damage(hp, shield, dmg);
    assert!(out.hp_after <= hp);
    assert!(out.shield_after <= shield);
    assert_eq!(out.hp_after + out.hp_lost, hp);
    let absorbed = shield - out.shield_after;
    assert!(u64::from(absorbed) + u64::from(out.hp_lost) <= u64::from(dmg));
}

#[kani::proof]
fn proof_transfer_kamas_exact_conservation() {
    let from: u64 = kani::any();
    let to: u64 = kani::any();
    let amount: u64 = kani::any();
    if let Some((nf, nt)) = transfer_kamas(from, to, amount) {
        assert_eq!(
            u128::from(nf) + u128::from(nt),
            u128::from(from) + u128::from(to)
        );
        assert!(nf <= from);
        assert!(nt >= to);
    }
}

#[kani::proof]
fn spend_points_conserves_or_rejects() {
    let (balance, cost) = kani::any();
    match spend_points(balance, cost) {
        Some(after) => assert_eq!(after + cost, balance),
        None => assert!(cost > balance),
    }
}

#[kani::proof]
fn proof_bank_ap_reserve_respects_cap() {
    let reserve: u16 = kani::any();
    let unspent: u16 = kani::any();
    let cap: u16 = kani::any();
    let out = bank_ap_reserve(reserve, unspent, cap);
    assert_eq!(out, reserve.saturating_add(unspent).min(cap));
}

#[kani::proof]
fn proof_manhattan_symmetric() {
    let x0: i16 = kani::any();
    let y0: i16 = kani::any();
    let x1: i16 = kani::any();
    let y1: i16 = kani::any();
    assert_eq!(
        manhattan_distance(x0, y0, x1, y1),
        manhattan_distance(x1, y1, x0, y0)
    );
}

/// Any gait up to the 4.4 m/s run on each of the three stalls. The unit test
/// `ride_speed_rounds_down_for_every_base` enumerates the rest of the u16 range
/// and Lean proves order for arbitrary bonuses in `ride_speed_order`.
#[kani::proof]
fn ride_speed_is_bounded_by_its_bonus() {
    let base: u16 = kani::any();
    kani::assume(base <= 4400);
    let bonus = [400, 450, 550][usize::from(kani::any::<u8>() % 3)];
    let speed = ride_speed(base, bonus);
    assert!(speed >= base);
    assert!(speed <= 6820);
}

#[kani::proof]
fn dungeon_stride_and_landings() {
    let z: i16 = kani::any();
    let height = dungeon_height_mm(z);
    let north = dungeon_height_mm(z.saturating_sub(1));
    assert!((0..=3000).contains(&height));
    assert!((0..=280).contains(&(north - height)));
    if (-11..=-7).contains(&z) {
        assert_eq!(height, -1300 - 200 * i32::from(z));
    }
    if (-31..=-27).contains(&z) {
        assert_eq!(height, 1000 - 140 * (53 + 2 * i32::from(z)));
    }
    assert!(z < -6 || height == 0);
    assert!(!(-26..=-12).contains(&z) || height == 1000);
    assert!(!(-43..=-32).contains(&z) || height == 2400);
    assert!(z > -46 || height == 3000);
}

#[kani::proof]
fn dungeon_no_lane_bypasses_a_seal() {
    let (x, z): (i16, i16) = kani::any();
    let seals = dungeon_clears(x, z);
    assert_eq!(
        seals,
        u8::from(z < -6) + u8::from(z < -26) + u8::from(x == 0 && z == -48)
    );
}
