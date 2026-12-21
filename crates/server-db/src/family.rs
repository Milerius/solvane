//! Bound materials and family recipes.
use super::{HERB, PEARL, Recipe, SHARD};
macro_rules! family {
    ($id:literal,$stand:expr,$job:expr,$first:expr,$second:expr) => {
        Recipe {
            recipe_id: concat!("family/", $id),
            output: $id,
            station_id: $stand,
            profession_id: $job,
            ingredients: [$first, $second],
            minimum_level: 1,
            xp: 40,
        }
    };
}
/// Renewable family recipes and token redemptions.
#[rustfmt::skip]
pub static FAMILY_RECIPES:[Recipe;40]=[
family!("helm_thistledown",1,2,("mat_meadow_down",1),(HERB,1)),
family!("boots_hopstep",1,2,("mat_meadow_down",1),(HERB,1)),
family!("belt_pollen",1,2,("mat_meadow_down",1),(HERB,1)),
family!("ring_first_chime",1,2,("mat_meadow_down",1),(HERB,1)),
family!("helm_sun_crest",4,2,("mat_bridge_bell",1),(SHARD,1)),
family!("weapon_crescent_blades",4,2,("mat_bridge_bell",1),(SHARD,1)),
family!("cloak_warden_cape",4,2,("mat_bridge_bell",2),(SHARD,1)),
family!("boots_dawnbreak",4,2,("mat_bridge_bell",2),(SHARD,1)),
family!("helm_astral_crown",6,3,("mat_dew_filament",2),(PEARL,1)),
family!("offhand_spirit_orb",6,3,("mat_dew_filament",2),(PEARL,1)),
family!("cloak_guild_mantle",6,3,("mat_dew_filament",2),(PEARL,2)),
family!("amulet_sun_dew",6,3,("mat_dew_filament",2),(PEARL,2)),
family!("belt_crypt",3,3,("mat_echo_shell",2),(HERB,1)),
family!("ring_echo",3,3,("mat_echo_shell",2),(HERB,2)),
family!("boots_mender",3,3,("mat_echo_shell",2),(HERB,2)),
family!("plate_resonance",3,3,("mat_echo_shell",2),(HERB,2)),
family!("helm_ranger_hood",4,2,("mat_tally_brass",2),(SHARD,2)),
family!("weapon_bell_hammer",4,2,("mat_tally_brass",2),(SHARD,3)),
family!("offhand_sun_buckler",4,2,("mat_tally_brass",2),(SHARD,2)),
family!("belt_vanguard",4,2,("mat_tally_brass",2),(SHARD,2)),
family!("boots_vanguard",4,2,("mat_tally_brass",2),(SHARD,2)),
family!("charm_watch_knot",4,2,("mat_tally_brass",2),(SHARD,3)),
family!("weapon_astral_staff",4,3,("mat_muted_bronze",2),(SHARD,2)),
family!("offhand_aegis_tower",4,3,("mat_muted_bronze",2),(SHARD,3)),
family!("cloak_rune_pack",4,3,("mat_muted_bronze",3),(SHARD,3)),
family!("plate_carillon",4,3,("mat_muted_bronze",3),(SHARD,3)),
family!("weapon_eddy_crook",6,3,("mat_reef_thread",2),(PEARL,3)),
family!("boots_salt_skip",6,3,("mat_reef_thread",2),(PEARL,3)),
family!("ring_foam_seal",6,3,("mat_reef_thread",2),(PEARL,3)),
family!("ring_ebb_loop",6,3,("mat_reef_thread",3),(PEARL,4)),
family!("cloak_wake_silk",6,3,("mat_reef_thread",3),(PEARL,4)),
family!("helm_amber_bough",5,2,("mat_sap_braid",2),(SHARD,4)),
family!("plate_heartwood",5,2,("mat_sap_braid",2),(SHARD,4)),
family!("belt_sun_graft",5,2,("mat_sap_braid",3),(SHARD,4)),
family!("weapon_canopy_maul",5,2,("mat_sap_braid",3),(SHARD,5)),
family!("charm_resonance_shard",5,2,("mat_sap_braid",3),(SHARD,5)),
    chase("chase/amulet_unrung_heart","amulet_unrung_heart",4,10,("",0)),
    chase("chase/ring_stillness","ring_stillness",4,6,("",0)),
    chase("chase/charm_tideglass","charm_tideglass",6,10,("mat_reef_thread",5)),
    chase("chase/offhand_bark_sun","offhand_bark_sun",5,6,("mat_sap_braid",5)),
];
const fn chase(
    recipe_id: &'static str,
    output: &'static str,
    station_id: u8,
    qty: u32,
    other: (&'static str, u32),
) -> Recipe {
    Recipe {
        recipe_id,
        output,
        station_id,
        profession_id: 3,
        ingredients: [("token_boss_relic", qty), other],
        minimum_level: 1,
        xp: 0,
    }
}

#[test]
fn token_redemptions_have_no_profession_xp_and_only_the_expected_costs() {
    for (row, (tokens, other)) in FAMILY_RECIPES[36..].iter().zip([
        (10, ("", 0)),
        (6, ("", 0)),
        (10, ("mat_reef_thread", 5)),
        (6, ("mat_sap_braid", 5)),
    ]) {
        let actual = chase(row.recipe_id, row.output, row.station_id, tokens, other);
        assert_eq!(row.recipe_id, format!("chase/{}", row.output));
        assert_eq!(row.ingredients, actual.ingredients);
        assert_eq!(actual.profession_id, 3);
        assert_eq!((actual.minimum_level, actual.xp), (1, 0));
    }
}
