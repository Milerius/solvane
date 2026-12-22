use super::*;
#[test]
fn dye_modulates_only_rgb_of_its_own_material() {
    let mut m = Material {
        dye_zone: 0,
        base: [0.5, 0.75, 1., 0.4],
        rough_metal: [0.4, 0.2],
        emission: [0.; 3],
        blend: false,
    };
    let dyes = [[0.1; 3], [0.2; 3], [0.3; 3], [0.4; 3]];
    assert_eq!(tint(&m, Some(&dyes)), m.base);
    for zone in 1..=4 {
        m.dye_zone = zone;
        let c = dyes[usize::from(zone - 1)][0];
        assert_eq!(tint(&m, Some(&dyes)), [0.5 * c, 0.75 * c, c, 0.4]);
        assert_eq!(tint(&m, None), m.base);
    }
    assert_eq!(crate::swatches().len(), 672);
}

#[test]
fn crypt_never_overlays_island_botany_in_any_display_mode() {
    use crate::{
        world_state::tests::{encounter, joined},
        zone_view::ISLE,
    };
    let (mut client, _) = joined();
    let mut b = encounter();
    b.mob_id = sim_core::SILENT_CRYPT;
    b.origin = sim_core::spine::origin(1);
    b.board_id = kernel::BoardId(15);
    b.dungeon_room = 1;
    b.units[1].kind = Some(sim_core::MobKind::EchoWisp);
    client.receive(crate::Reply::BattleUpdate(Some(b)), 0);
    let mut s = client.state_mut();
    s.zone.space = ISLE;
    for _ in 0..3 {
        assert!(!botanical::visible(&s.view()));
        s.combat.tactics.cycle_tactical();
    }
}
