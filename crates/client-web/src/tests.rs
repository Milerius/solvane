use super::*;

#[test]
fn studio_spells_pack_each_orders_four_localized_slots() -> Result<(), &'static str> {
    for class in kernel::ClassId::PLAYABLE {
        let kit = sim_core::class_spells(class).ok_or("missing kit")?;
        let bytes = class_spell_previews(class.0);
        assert_eq!(bytes.len(), 32);
        let records = bytes.as_chunks::<8>().0;
        for (slot, (record, sp)) in (0_u8..).zip(records.iter().zip(kit)) {
            let key = class_spell_name_key(class.0, slot);
            assert_eq!(key, sp.key);
            for lang in ["en", "fr", "es", "pt", "ja"] {
                assert_ne!(translate(lang, &key), "");
            }
            assert_eq!(
                record[..7],
                [
                    slot,
                    sp.ap_cost,
                    sp.lp_cost,
                    sp.min_range,
                    sp.max_range,
                    sp.element as u8,
                    effect_code(sp.effect)
                ]
            );
            assert_eq!(u16::from(record[7]), sp.damage.max(sp.shield).max(sp.heal));
        }
        assert_eq!(class_spell_name_key(class.0, 4), "");
    }
    for class in [5, 7, u8::MAX] {
        assert_eq!(class_spell_previews(class), [] as [u8; 0]);
        assert_eq!(class_spell_name_key(class, 0), "");
    }
    Ok(())
}

#[test]
fn frontend_labels_resolve_before_game_initialization() {
    assert_eq!(
        translate("en", "game_subtitle"),
        "Chronicle of the Broken Chorus"
    );
    assert_eq!(translate("FR", "auth_signin_btn"), "Se connecter");
    assert_eq!(translate("es", "realms_title"), "Elige tu reino");
    assert_eq!(translate("pt", "realm_switch"), "Trocar de reino");
    assert_eq!(translate("ja", "menu_resume"), "ゲームに戻る");
    assert_eq!(translate("unknown", "auth_guest_btn"), "Play as Guest");
}

#[test]
fn downlink_counts_complete_windows_including_idle_and_delayed_frames() {
    let mut meter = Downlink::default();
    meter.bytes += 1200;
    assert_eq!(meter.advance(0.75), None);
    meter.bytes += 900;
    assert_eq!(meter.advance(0.25), Some(2100));
    assert_eq!(meter.advance(1.), Some(0));
    meter.bytes += 2700;
    assert_eq!(meter.advance(1.5), Some(1800));
}
