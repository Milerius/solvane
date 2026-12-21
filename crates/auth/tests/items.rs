//! Catalog, progression and additive combat contracts.
use auth::{
    AccountStore, CharacterSummary, ITEM_CATALOG, ItemKind, deterministic_loot_drop, find_item,
    item_for_slot_piece, starter_items_for_class,
};
use kernel::{
    ClassId, RegionId,
    dye_catalog::{default_appearance, default_equipment},
};
use std::collections::BTreeSet;

#[test]
fn kits_cover_every_nonempty_socket_and_one_unique_backup() {
    for class in ClassId::PLAYABLE {
        let kit = starter_items_for_class(class);
        let gear = default_equipment(class).to_bytes();
        let unique: BTreeSet<_> = kit.iter().copied().collect();
        assert_eq!(unique.len(), gear.iter().filter(|&&b| b != 0).count() + 1);
        assert_eq!(kit.len(), unique.len());
        for item in ITEM_CATALOG {
            if let Some(slot) = item.slot {
                assert_eq!(item_for_slot_piece(slot, item.piece_index), Some(&item));
                if gear[slot as usize] == item.piece_index {
                    assert!(unique.contains(item.id));
                }
            }
        }
    }
}

#[test]
fn victories_finish_the_local_set_before_dropping_materials() {
    for (region, name, material) in [
        (0, "Valdoria", "mat_ley_herb"),
        (1, "Solmere", "mat_tide_pearl"),
        (2, "Aethelwood", "mat_amber_shard"),
    ] {
        let mut owned = BTreeSet::new();
        for seed in [42, 42, 0, u64::MAX] {
            let id = deterministic_loot_drop(region, seed, &owned);
            let def = find_item(id).unwrap();
            assert_eq!(def.drop_region, Some(name));
            assert_eq!(def.kind, ItemKind::Gear);
            assert!(owned.insert(id.to_owned()));
        }
        assert_eq!(deterministic_loot_drop(region, 77, &owned), material);
    }
}

#[test]
fn level_hp_never_enters_combat_modifiers() {
    let mut store = AccountStore::new();
    let owner = store.create_guest().unwrap();
    let hero = store
        .create_character(owner, 1, "Mira", default_appearance(ClassId::AEGISWARDEN))
        .unwrap();
    store
        .award_battle_reward(hero, 300, 20, RegionId::Valdoria)
        .unwrap();
    let summary: CharacterSummary = store.craft_recipe(owner, hero, "sun_charm", "1").unwrap();
    let s = summary.stats;
    assert_eq!(
        (s.level, s.unspent_points, s.ap, s.mp, s.lp),
        (3, 10, 6, 3, 6)
    );
    assert_eq!((s.max_hp, s.damage_pct, s.lock, s.dodge), (219, 9, 42, 29));
    assert_eq!((s.solar_pct, s.root_pct), (8, 6));
    let b = s.combat_bonus;
    assert_eq!((b.max_hp, b.damage_pct, b.lock, b.dodge), (55, 9, 12, 4));
}
