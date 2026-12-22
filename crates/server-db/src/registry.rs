//! Act I. Only visual model numbers cross the public pose boundary.
use kernel::{
    mount::Mount,
    paperdoll::{Grants, Slot},
};
use serde::Serialize;

/// Immutable equipment recipe output.
#[derive(Clone, Copy, Serialize, Debug)]
pub struct Item {
    /// Stable numeric key.
    pub code: u8,
    /// Inventory key.
    pub id: &'static str,
    /// English label.
    pub name: &'static str,
    /// Preferred position. Ring 8 also accepts position 9.
    pub slot_id: u8,
    /// Requires an empty offhand.
    pub two_handed: bool,
    /// Required level.
    pub level: u16,
    /// Numeric rarity.
    pub rarity_id: u8,
    /// Legacy visual variant.
    pub piece_index: u8,
    /// Panoply index.
    pub set: Option<usize>,
    /// Piece contribution.
    pub stats: Grants,
}
macro_rules! entry {
    ($c:expr,$id:expr,$name:expr,$slot:expr,$two:expr,$level:expr,$r:expr,$model:expr,$set:expr,[$hp:expr,$l:expr,$d:expr,$s:expr,$t:expr,$g:expr,$root:expr,$ap:expr,$mp:expr,$sig:expr]) => {
        Item {
            code: $c,
            id: $id,
            name: $name,
            slot_id: $slot,
            two_handed: $two,
            level: $level,
            rarity_id: $r,
            piece_index: $model,
            set: $set,
            stats: Grants {
                max_hp: $hp,
                lock: $l,
                dodge: $d,
                elements: [$s, $t, $g, $root],
                ap: $ap,
                mp: $mp,
                riders: $sig,
                resist: [0; 4],
                mastery: 0,
                initiative: 0,
            },
        }
    };
}
// Vitality is flat health, speed is turn priority. The ground speed bonus
// belongs to `kernel::mount::Mount`.
const fn mount(
    code: u8,
    mount: Mount,
    name: &'static str,
    rarity_id: u8,
    [max_hp, initiative, mastery]: [u16; 3],
) -> Item {
    Item {
        code,
        id: mount.key(),
        name,
        slot_id: Slot::Mount as u8,
        two_handed: false,
        level: 1,
        rarity_id,
        piece_index: mount as u8,
        set: None,
        stats: Grants {
            max_hp: max_hp as u32,
            initiative,
            mastery,
            lock: 0,
            dodge: 0,
            ap: 0,
            mp: 0,
            elements: [0; 4],
            resist: [0; 4],
            riders: 0,
        },
    }
}
/// All live pieces including four starter alternatives and three mounts.
#[rustfmt::skip]
pub static GEAR:[Item;47]=[
entry!(21,"helm_thistledown","Thistledown Cap",0,false,1,0,1,Some(4),[15, 0, 0, 0, 0, 2, 0, 0, 0, 0]),
entry!(22,"boots_hopstep","Hopstep Boots",7,false,2,0,0,Some(4),[0, 0, 4, 0, 0, 2, 0, 0, 0, 0]),
entry!(23,"belt_pollen","Pollen Sash",6,false,4,1,0,Some(4),[15, 0, 0, 2, 0, 0, 0, 0, 0, 0]),
entry!(24,"ring_first_chime","First Chime",8,false,6,1,0,Some(4),[0, 0, 0, 2, 0, 3, 0, 0, 0, 0]),
entry!(10,"helm_sun_crest","Helm Sun Crest",0,false,5,1,1,Some(0),[9, 0, 0, 5, 0, 0, 0, 0, 0, 0]),
entry!(9,"weapon_crescent_blades","Crescent Blades",2,false,7,1,3,Some(0),[0, 0, 0, 6, 0, 3, 0, 0, 0, 0]),
entry!(2,"cloak_warden_cape","Warden Cape",1,false,8,2,1,Some(0),[18, 0, 0, 3, 0, 0, 0, 0, 0, 0]),
entry!(25,"boots_dawnbreak","Dawnbreak Boots",7,false,10,2,0,Some(0),[0, 0, 4, 6, 0, 0, 0, 0, 0, 0]),
entry!(7,"helm_astral_crown","Astral Crown",0,false,8,2,2,Some(1),[0, 0, 4, 0, 6, 0, 0, 0, 0, 0]),
entry!(15,"offhand_spirit_orb","Spirit Orb",3,false,10,2,3,Some(1),[0, 0, 0, 0, 6, 0, 3, 0, 0, 0]),
entry!(12,"cloak_guild_mantle","Guild Mantle",1,false,12,2,2,Some(1),[18, 0, 0, 0, 4, 0, 0, 0, 0, 0]),
entry!(26,"amulet_sun_dew","Sun-Dew Amulet",4,false,14,2,0,Some(1),[0, 0, 0, 0, 6, 4, 0, 0, 0, 0]),
entry!(27,"belt_crypt","Crypt Belt",6,false,10,2,0,Some(5),[9, 6, 0, 0, 0, 0, 0, 0, 0, 0]),
entry!(28,"ring_echo","Echo Ring",8,false,11,2,0,Some(5),[0, 0, 0, 0, 2, 5, 0, 0, 0, 0]),
entry!(29,"boots_mender","Mender Boots",7,false,13,3,0,Some(5),[0, 0, 8, 0, 4, 0, 0, 0, 0, 0]),
entry!(30,"plate_resonance","Resonance Breastplate",5,false,15,3,0,Some(5),[33, 6, 0, 0, 0, 0, 0, 0, 0, 0]),
entry!(3,"helm_ranger_hood","Ranger Hood",0,false,15,2,3,Some(2),[0, 5, 0, 0, 0, 0, 8, 0, 0, 0]),
entry!(8,"weapon_bell_hammer","Bell Hammer",2,true,22,3,1,Some(2),[0, 0, 0, 12, 0, 0, 20, 0, 0, 0]),
entry!(14,"offhand_sun_buckler","Sun Buckler",3,false,18,2,2,Some(2),[21, 4, 0, 0, 0, 0, 0, 0, 0, 0]),
entry!(31,"belt_vanguard","Vanguard Belt",6,false,16,2,0,Some(2),[0, 7, 0, 0, 0, 0, 4, 0, 0, 0]),
entry!(32,"boots_vanguard","Vanguard Greaves",7,false,19,3,0,Some(2),[27, 0, 0, 0, 0, 0, 6, 0, 0, 0]),
entry!(33,"charm_watch_knot","Watch Knot",10,false,21,3,0,Some(2),[0, 4, 0, 0, 0, 0, 7, 0, 0, 0]),
entry!(4,"weapon_astral_staff","Astral Staff",2,false,20,3,2,Some(3),[0, 0, 0, 0, 6, 10, 0, 0, 0, 0]),
entry!(5,"offhand_aegis_tower","Aegis Tower",3,false,21,3,1,Some(3),[24, 5, 0, 0, 0, 0, 0, 0, 0, 0]),
entry!(13,"cloak_rune_pack","Rune Pack",1,false,23,4,3,Some(3),[0, 0, 11, 0, 0, 6, 0, 0, 0, 0]),
entry!(34,"plate_carillon","Carillon Breastplate",5,false,25,4,0,Some(3),[45, 0, 0, 0, 0, 10, 0, 0, 0, 0]),
entry!(35,"amulet_unrung_heart","Heart of the Unrung Bell",4,false,25,6,0,None,[15, 0, 0, 9, 0, 0, 0, 1, 0, 1]),
entry!(36,"ring_stillness","Clapper-Ring of Stillness",8,false,24,5,0,None,[0, 0, 3, 0, 0, 5, 0, 0, 1, 2]),
entry!(37,"weapon_eddy_crook","Eddy Crook",2,false,25,2,2,Some(6),[0, 0, 0, 0, 11, 7, 0, 0, 0, 0]),
entry!(38,"boots_salt_skip","Salt-Skip Boots",7,false,27,3,0,Some(6),[0, 0, 11, 0, 0, 6, 0, 0, 0, 0]),
entry!(39,"ring_foam_seal","Foam Seal",8,false,29,3,0,Some(6),[0, 0, 4, 0, 8, 0, 0, 0, 0, 0]),
entry!(40,"ring_ebb_loop","Ebb Loop",8,false,32,4,0,Some(6),[0, 0, 0, 0, 5, 9, 0, 0, 0, 0]),
entry!(41,"cloak_wake_silk","Wake Silk",1,false,35,4,2,Some(6),[24, 0, 0, 0, 14, 0, 0, 0, 0, 0]),
entry!(42,"helm_amber_bough","Amber Bough",0,false,35,3,3,Some(7),[27, 0, 0, 0, 0, 0, 14, 0, 0, 0]),
entry!(43,"plate_heartwood","Heartwood Cuirass",5,false,37,3,0,Some(7),[54, 11, 0, 0, 0, 0, 0, 0, 0, 0]),
entry!(44,"belt_sun_graft","Sun-Graft Belt",6,false,40,4,0,Some(7),[0, 0, 0, 14, 0, 0, 8, 0, 0, 0]),
entry!(45,"weapon_canopy_maul","Canopy Maul",2,true,43,4,1,Some(7),[0, 0, 0, 20, 0, 0, 32, 0, 0, 0]),
entry!(46,"charm_resonance_shard","Resonance Shard",10,false,45,4,0,Some(7),[0, 8, 0, 0, 0, 0, 12, 0, 0, 0]),
entry!(47,"charm_tideglass","Tideglass Prism",10,false,35,6,0,None,[0, 0, 0, 0, 10, 6, 0, 0, 1, 4]),
entry!(48,"offhand_bark_sun","Bark Sun",3,false,45,5,1,None,[0, 8, 0, 0, 0, 0, 12, 1, 0, 8]),
entry!(58,"weapon_practice_mallet","Practice Mallet",2,true,1,0,1,None,[24, 0, 0, 4, 0, 0, 0, 0, 0, 0]),
entry!(59,"weapon_reed_rod","Reed Rod",2,false,1,0,2,None,[6, 0, 0, 0, 5, 0, 0, 0, 0, 0]),
entry!(60,"weapon_ferry_knife","Ferry Knife",2,false,1,0,3,None,[0, 0, 2, 0, 0, 5, 0, 0, 0, 0]),
entry!(61,"offhand_pier_board","Pier Board",3,false,1,0,2,None,[9, 2, 0, 0, 0, 0, 0, 0, 0, 0]),
mount(49,Mount::SunStrider,"Sun Strider",2,[60, 20, 10]),
mount(50,Mount::ReefSkimmer,"Reef Skimmer",3,[80, 15, 15]),
mount(51,Mount::SkyDrake,"Sky Drake",4,[90, 25, 20]),
];
/// An ordered set of incremental, cumulative thresholds.
#[derive(Clone, Copy, Serialize)]
pub struct Panoply {
    /// Registry slug.
    pub id: &'static str,
    /// Label.
    pub name: &'static str,
    /// All eligible ids including mutually exclusive hands.
    pub pieces: &'static [&'static str],
    /// Add each row once at counts 2,3,4,5.
    pub thresholds: [Grants; 4],
}
const fn grant(
    [
        hp,
        lock,
        dodge,
        ap,
        mp,
        mastery,
        solar,
        tide,
        gale,
        root,
        rs,
        rt,
        rg,
        rr,
        riders,
    ]: [u8; 15],
) -> Grants {
    Grants {
        max_hp: hp as u32,
        lock: lock as u16,
        dodge: dodge as u16,
        ap,
        mp,
        mastery: mastery as u16,
        elements: [solar as u16, tide as u16, gale as u16, root as u16],
        resist: [rs, rt, rg, rr],
        riders,
        initiative: 0,
    }
}
#[test]
fn all_panoply_columns_map_to_their_named_stats() {
    let distinct = grant([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
    assert_eq!(
        distinct,
        Grants {
            max_hp: 1,
            lock: 2,
            dodge: 3,
            ap: 4,
            mp: 5,
            mastery: 6,
            elements: [7, 8, 9, 10],
            resist: [11, 12, 13, 14],
            riders: 15,
            initiative: 0,
        }
    );
}

/// Panoplies in stable order.
#[rustfmt::skip]
pub static PANOPLIES:[Panoply;8]=[
Panoply{id:"dawnbreak_initiate",name:"Dawnbreak Initiate",pieces:&["helm_sun_crest", "weapon_crescent_blades", "cloak_warden_cape", "boots_dawnbreak"],thresholds:[grant([15, 0, 4, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 1, 5, 6, 0, 0, 0, 8, 0, 0, 0, 16]),grant([0, 0, 4, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]},
Panoply{id:"sun_dew_artisan",name:"Sun-Dew Artisan",pieces:&["helm_astral_crown", "offhand_spirit_orb", "cloak_guild_mantle", "amulet_sun_dew"],thresholds:[grant([0, 0, 6, 0, 0, 6, 0, 6, 0, 0, 0, 0, 0, 0, 0]),grant([18, 0, 0, 0, 1, 0, 0, 6, 0, 0, 0, 8, 0, 0, 32]),grant([12, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]},
Panoply{id:"valdoria_vanguard",name:"Valdoria Vanguard",pieces:&["helm_ranger_hood", "weapon_bell_hammer", "offhand_sun_buckler", "belt_vanguard", "boots_vanguard", "charm_watch_knot"],thresholds:[grant([25, 8, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0]),grant([0, 8, 0, 1, 0, 4, 0, 0, 0, 6, 0, 0, 0, 8, 0]),grant([15, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 6, 0, 0, 0, 0])]},
Panoply{id:"bell_archon_relic",name:"Bell-Archon Relic",pieces:&["weapon_astral_staff", "offhand_aegis_tower", "cloak_rune_pack", "plate_carillon"],thresholds:[grant([0, 6, 0, 0, 0, 8, 0, 0, 6, 0, 0, 0, 0, 0, 0]),grant([20, 0, 8, 1, 0, 0, 0, 0, 6, 0, 0, 0, 8, 0, 0]),grant([0, 6, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]},
Panoply{id:"sun_meadow_kin",name:"Sun-Meadow Kin",pieces:&["helm_thistledown", "boots_hopstep", "belt_pollen", "ring_first_chime"],thresholds:[grant([6, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]),grant([0, 0, 4, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0]),grant([6, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]},
Panoply{id:"hollow_echo",name:"Hollow Echo",pieces:&["belt_crypt", "ring_echo", "boots_mender", "plate_resonance"],thresholds:[grant([0, 8, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 8, 0, 0, 0]),grant([12, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]},
Panoply{id:"solmere_tide_caller",name:"Solmere Tide-Caller",pieces:&["weapon_eddy_crook", "boots_salt_skip", "ring_foam_seal", "ring_ebb_loop", "cloak_wake_silk"],thresholds:[grant([0, 0, 5, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 8, 0, 0]),grant([0, 0, 6, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 1, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0])]},
Panoply{id:"aethelwood_root_woven",name:"Aethelwood Root-Woven",pieces:&["helm_amber_bough", "plate_heartwood", "belt_sun_graft", "weapon_canopy_maul", "charm_resonance_shard"],thresholds:[grant([15, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0]),grant([0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 8, 0]),grant([0, 10, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0]),grant([0, 0, 0, 1, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0])]},
];
