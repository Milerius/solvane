const MARKUP: &str = concat!(
    include_str!("../../index.html"),
    include_str!("../../static/js/templates/atelier.js"),
    include_str!("../../static/js/templates/atlas.js"),
    include_str!("../../static/js/templates/battle.js"),
    include_str!("../../static/js/templates/dialogs.js"),
    include_str!("../../static/js/templates/ledgers.js"),
    include_str!("../../static/js/templates/screens.js"),
    include_str!("../../static/js/templates/social.js"),
    include_str!("../../static/js/templates/spellbook.js"),
    include_str!("../../static/js/templates/symbols.js"),
);
use super::map::{pin, project};
use super::*;

#[test]
fn bubble_substitution_preserves_localized_text_and_repeated_markers() {
    for locale in [Locale::En, Locale::Fr, Locale::Es, Locale::Pt, Locale::Ja] {
        let class = translate(locale, "hero_hearthdruid");
        for key in [
            "bubble_wave",
            "bubble_bow",
            "bubble_over_here",
            "bubble_greeting",
        ] {
            let text = translate(locale, key);
            assert_eq!(bubble_label(text, class), text.replace("{class}", class));
        }
    }
    assert_eq!(bubble_label("¡{class} {class}!", "星"), "¡星 星!");
}

#[test]
fn lore_requires_a_visible_guide_in_range_and_respects_the_cooldown() {
    let (mut client, _) = crate::world_state::tests::joined();
    let mut s = client.state_mut();
    for (id, pos, _, _) in s.view().sites().take(LORE.len()).collect::<Vec<_>>() {
        let view = Frustum::new(crate::camera::Camera::new(pos).view_proj(1.));
        let mut lore = Ambient::default();
        s.hero.local.pos = pos + Vec3::X * 8.01;
        assert_eq!(lore.speaker(&s.view(), &view, 0.), None);
        s.hero.local.pos = pos + Vec3::X * 7.99;
        assert_eq!(
            lore.speaker(&s.view(), &Frustum::new(Mat4::IDENTITY), 1.),
            None
        );
        let speaker = Some((usize::from(id), pos));
        assert_eq!(lore.speaker(&s.view(), &view, 2.), speaker);
        assert_eq!(lore.speaker(&s.view(), &view, 5.9), speaker);
        assert_eq!(lore.speaker(&s.view(), &view, 6.), None);
        assert_eq!(lore.speaker(&s.view(), &view, 31.9), None);
        assert_eq!(lore.speaker(&s.view(), &view, 32.), speaker);
    }
}

#[test]
fn hud_element_ids_are_unique_across_overlays() {
    let html = MARKUP;
    let mut ids = std::collections::BTreeSet::new();
    for attr in html.split(" id=\"").skip(1) {
        let id = attr.split('"').next().unwrap_or_default();
        assert!(
            !id.is_empty() && ids.insert(id),
            "duplicate or empty id {id}"
        );
    }
    for key in CONTROLS {
        assert!(ids.contains(key), "unmounted HUD control {key}");
    }
}

#[test]
fn labels_resolve_in_every_locale() {
    let html = MARKUP;
    let dynamic = [
        "action_enter_shrine",
        "action_exit_shrine",
        "action_board_skiff",
        "action_disembark_skiff",
        "action_warp_waystone",
        "waystone_attuned",
        "shrine_interior_title",
        "gait_walk",
        "gait_run",
        "surface_wood",
        "surface_grass",
        "surface_stone",
        "surface_bridge",
        "region_status_attuned",
        "region_status_here",
        "region_status_explore",
        "skiff_docked_solmere",
        "skiff_docked_aethelwood",
        "skiff_sailing",
        "hero_aegiswarden",
        "hero_riftweaver",
        "action_harvest",
        "bubble_wave",
        "bubble_bow",
        "bubble_over_here",
        "bubble_greeting",
        "auth_google_unconfigured",
        "accounts_unavailable",
        "invalid_appearance",
        "emote_cooldown",
        "harvest_cooldown",
        "audio_muted",
        "audio_on",
        "poi_oak_title",
        "poi_waterfall_title",
        "world_online",
        "fps",
        "load_error",
    ];
    for locale in [Locale::En, Locale::Fr, Locale::Es, Locale::Pt, Locale::Ja] {
        let attrs = ["data-key=\"", "data-label=\""]
            .into_iter()
            .flat_map(|attr| {
                html.split(attr)
                    .skip(1)
                    .filter_map(|s| s.split_once('"').map(|(key, _)| key))
            });
        for key in attrs.chain(dynamic).chain(LORE) {
            assert_ne!(translate(locale, key), "", "{locale:?} missing {key}");
        }
    }
}

#[test]
fn bubbles_project_in_css_pixels_and_clip_behind_the_camera() {
    let head = Vec3::Y * 1.45;
    let mut camera = crate::camera::Camera::new(head);
    for angle in [1., 1., -1.] {
        camera.turn(angle);
        camera.follow(head, 3.);
        let vp = camera.view_proj(2.);
        assert_eq!(head_pixel(vp, Vec3::ZERO, 1200, 600), Some((600, 300)));
        assert_eq!(head_pixel(vp, (camera.eye() - head) * 2., 1200, 600), None);
        assert_eq!(head_pixel(vp, Vec3::Y * 120., 1200, 600), None);
    }
}

#[test]
fn map_uses_north_up_and_distinct_room_coordinates() {
    let mut buf = String::new();
    let (x, z, scale) = crate::zone_view::projection(crate::zone_view::MAINLAND);
    assert_eq!(
        pin(&mut buf, project(Vec3::ZERO, 0., crate::zone_view::ISLE)),
        "translate(840 740) rotate(180)"
    );
    assert_eq!(
        pin(
            &mut buf,
            project(Vec3::ZERO, 0., crate::zone_view::MAINLAND)
        ),
        format!("translate({x:.0} {z:.0}) rotate(180)")
    );
    assert_eq!(
        pin(
            &mut buf,
            project(
                Vec3::X,
                std::f32::consts::FRAC_PI_2,
                crate::zone_view::MAINLAND
            )
        ),
        format!("translate({:.0} {z:.0}) rotate(90)", x + scale)
    );
    assert_eq!(
        pin(&mut buf, project(Vec3::ZERO, 0., crate::zone_view::SHRINE)),
        "translate(1260 300) rotate(180)"
    );
}
