use super::*;
#[test]
fn studio_hides_the_entire_hero_and_loops_poses_in_place() -> Result<(), &'static str> {
    let mut client = ClientWorld::backdrop()?;
    let mut s = client.state_mut();
    let eye = s.camera.eye();
    let feet = position(sim::SPAWN_POS);
    s.set_studio(true, &[], &[], -0.2, 0, 1.6)?;
    assert!(s.view().in_studio());
    assert_eq!(
        s.view()
            .visible_heroes(&crate::camera::Frustum::new(s.camera.view_proj(1.6)))
            .count(),
        0
    );
    for _ in 0..20 {
        s.backdrop_frame(0.1);
    }
    let pedestal = s.camera.view_proj(1.6).project_point3(feet);
    assert!((pedestal.x + 0.2).abs() < 0.001 && pedestal.y.abs() < 0.1);

    let class = ClassId::GOLEMSMITH;
    let look = kernel::dye_catalog::default_appearance(class).to_bytes();
    let gear = kernel::dye_catalog::default_equipment(class).to_bytes();
    s.set_studio(true, &look, &gear, 0., 1, 1.6)?;
    assert_eq!(
        s.view()
            .visible_heroes(&crate::camera::Frustum::new(s.camera.view_proj(1.6)))
            .count(),
        1
    );
    assert_eq!(s.view().look(&s.hero.local), look);
    assert_eq!(s.view().equip(&s.hero.local), gear);
    s.backdrop_frame(0.1);
    let step = s.hero.local.phase;
    s.backdrop_frame(0.1);
    assert!(s.hero.local.phase > step && s.hero.local.stride > 0.5);

    s.set_studio(true, &look, &gear, 0., 2, 1.6)?;
    for _ in 0..17 {
        s.backdrop_frame(0.1);
    }
    let age = s.hero.local.wave.ok_or("missing wave")?.1;
    assert!((age - 0.3).abs() < 0.001);
    s.set_studio(true, &look, &[0; 4], 0.2, 2, 1.6)?;
    assert_eq!(s.hero.local.wave, Some((0, age)));
    s.set_studio(true, &look, &gear, 0., 0, 1.6)?;
    s.backdrop_frame(0.1);
    assert!(s.hero.local.wave.is_none() && s.hero.local.stride < 0.001);
    assert_eq!(s.hero.local.pos, feet);
    assert_eq!(s.motion.steer, (0, 0));
    assert_eq!(s.peers.emotes, [] as [sim::ActiveEmote; 0]);

    s.set_studio(true, &[], &[], 0., 0, 1.6)?;
    assert_eq!(s.view().heroes().count(), 0);
    s.set_studio(false, &[], &[], 0., 0, 1.6)?;
    assert!(!s.view().in_studio());
    assert!(s.hero.preview.is_none() && s.hero.preview_equipment.is_none());
    assert_eq!(s.view().heroes().count(), 1);
    assert!(s.camera.eye().distance(eye) < 0.001);
    s.backdrop_frame(0.1);
    assert!(s.camera.eye().distance(eye) > 0.001);
    Ok(())
}

#[test]
fn studio_rejects_bad_edits_without_changing_the_previous_hero() -> Result<(), &'static str> {
    let mut client = ClientWorld::backdrop()?;
    let mut s = client.state_mut();
    let look = kernel::dye_catalog::default_appearance(ClassId::RIFTWEAVER).to_bytes();
    let gear = [1, 2, 3, 0];
    s.set_studio(true, &look, &gear, 0., 2, 1.6)?;
    for (bytes, items, x, pose) in [
        (&look[..11], &gear[..], 0., 1),
        (&[0; 12], &gear[..3], 0., 1),
        (&[0; 12], &[4; 4], 0., 1),
        (&[0; 12], &gear, f32::NAN, 1),
        (&[0; 12], &gear, 0., 3),
        (&[5; 12], &gear, 0., 1),
    ] {
        assert!(s.set_studio(true, bytes, items, x, pose, 1.6).is_err());
        assert_eq!(s.hero.preview, Some(look));
        assert_eq!(s.hero.preview_equipment, Some(gear));
        assert!(s.hero.local.wave.is_some());
    }
    Ok(())
}

#[test]
fn backdrop_drops_shrine_and_preview_but_keeps_preferences_for_next_hero()
-> Result<(), &'static str> {
    let (mut client, mut player) = joined();
    player.space = crate::zone_view::SHRINE;
    player.pos = sim::SHRINE_SPAWN_POS;
    snapshot(&mut client, vec![player], 1);
    let mut s = client.state_mut();
    assert_eq!(s.zone.space, crate::zone_view::SHRINE);
    s.ui.locale = Locale::Ja;
    s.ui.muted = true;
    s.ui.volume = 0.25;
    s.hero.preview = Some(s.hero.local.appearance);
    s.hero.preview_equipment = Some(s.hero.local.equipment);
    s.camera.fit(0., bevy_math::Vec2::X, 1.);
    s.hero.progression.kamas = 200;

    client.disconnect();
    client.replace(ClientWorld::backdrop()?);
    let s = client.state();
    assert!(!s.net.online);
    assert_eq!(s.zone.space, crate::zone_view::MAINLAND);
    assert_eq!(s.zone.region, RegionId::Valdoria);
    assert_eq!(s.hero.local.pos, position(sim::SPAWN_POS));
    assert_eq!(s.hero.preview, None);
    assert_eq!(s.hero.preview_equipment, None);
    assert_eq!(s.hero.progression.kamas, 0);
    assert!(s.camera.eye().y > 10.);

    let look = kernel::dye_catalog::default_appearance(ClassId::RIFTWEAVER).to_bytes();
    client.replace(ClientWorld::new("Nora".into(), look)?);
    let s = client.state();
    assert_eq!(s.hero.local.name, "Nora");
    assert_eq!(s.hero.local.appearance, look);
    assert_eq!(s.camera.target, focus(s.hero.local.pos));
    assert_eq!(s.ui.locale, Locale::Ja);
    assert!(s.ui.muted);
    assert!((s.ui.volume - 0.25).abs() < f32::EPSILON);
    Ok(())
}

#[test]
fn all_spell_and_patrol_keys_resolve_in_every_locale() -> Result<(), &'static str> {
    for locale in [Locale::En, Locale::Fr, Locale::Es, Locale::Pt, Locale::Ja] {
        for class in ClassId::PLAYABLE {
            for spell in sim::class_spells(class).ok_or("missing kit")? {
                assert_ne!(i18n::translate(locale, spell.key), "", "{}", spell.key);
            }
        }
        for spec in sim::ROAMING_MOBS {
            assert_ne!(i18n::translate(locale, spec.key), "", "{}", spec.key);
        }
    }
    Ok(())
}

#[test]
fn dais_welcome_frames_the_vista_before_the_first_frame() -> Result<(), &'static str> {
    let mut client = ClientWorld::new("Mira".into(), [0; 12])?;
    let hero = sim::add_roster_player(
        &mut sim::spawn_valdoria_world(),
        CharId(3),
        "Mira".into(),
        [0; 12],
        None,
        true,
    )?;
    welcome(&mut client, &hero);
    let camera = &client.state().camera;
    let yaw = camera.yaw;
    let vp = camera.view_proj(16. / 9.);
    let spawn = position(sim::dawnbreak_map::SPAWN_POS);
    assert_eq!(camera.target, focus(spawn));
    assert!(spawn.distance(Vec3::new(-63.75, 8., 48.25)) < 0.00001);
    let elder = position(sim::dawnbreak_map::NPCS[0].pos);
    let screen = vp.project_point3(focus(elder));
    assert!((0.3..0.6).contains(&screen.x) && (0.5..0.9).contains(&screen.y));
    let (eye, ray) = camera.screen_ray(0., 0., 16. / 9.);
    let (x, z) =
        crate::camera::pick_terrain(crate::zone_view::ISLE, eye, ray).ok_or("missed dais")?;
    let picked = ground(crate::zone_view::ISLE, (x, z));
    assert_eq!(picked.y, 8.);
    assert!(picked.distance(spawn) < 2.);
    assert!((yaw.to_degrees() - 37.).abs() < 0.001);
    client.frame(0.1);
    assert!((client.state().camera.yaw - yaw).abs() < 0.001);
    client.state_mut().camera.turn(1.);
    snapshot(&mut client, vec![hero], 1);
    client.frame(0.1);
    assert!(client.state().camera.yaw > yaw + 0.5);
    Ok(())
}

#[test]
fn preview_stays_local_across_snapshots_and_published_edits_wait_for_ack() {
    let (mut client, p) = joined();
    let mut other = p.clone();
    other.char_id = CharId(4);
    other.appearance[7] = 52;
    other.equipment = [2, 1, 0, 3];
    let equipment = [0, 3, 0, 0];
    let mut look = kernel::dye_catalog::default_appearance(ClassId::GOLEMSMITH).to_bytes();
    look[8] = 15;
    client.state_mut().hero.preview = Some(look);
    client.state_mut().hero.preview_equipment = Some(equipment);
    snapshot(&mut client, vec![p.clone(), other.clone()], 1);
    let state = client.state();
    assert_eq!(state.look(&state.hero.local), look);
    assert_eq!(state.equip(&state.hero.local), equipment);
    assert_eq!(state.equip(&state.peers.remotes[0]), other.equipment);
    assert_eq!(state.heroes().count(), 1);
    assert_eq!(state.look(&state.peers.remotes[0]), other.appearance);
    assert_eq!(state.hero.local.appearance, p.appearance);
    client.state_mut().hero.preview = None;
    client.state_mut().hero.preview_equipment = None;
    assert_eq!(
        client.state().equip(&client.state().hero.local),
        p.equipment
    );
    assert_eq!(client.state().heroes().count(), 2);
    assert_eq!(
        client.state().look(&client.state().hero.local),
        p.appearance
    );
    client.predict(
        4,
        Intent::SetAppearance {
            appearance: look,
            equipment,
            name: "Calico".into(),
        },
    );
    snapshot(&mut client, vec![p.clone()], 3);
    assert_eq!(client.state().hero.local.appearance, look);
    assert_eq!(client.state().hero.local.equipment, equipment);
    assert_eq!(client.state().hero.local.name, "Calico");
    snapshot(&mut client, vec![p.clone()], 4);
    assert_eq!(client.state().hero.local.appearance, p.appearance);
    assert_eq!(client.state().hero.local.equipment, p.equipment);
    assert_eq!(client.state().hero.local.name, p.name);
}

#[test]
fn travel_ack_does_not_replace_a_newer_equipment_edit() {
    let (mut client, mut peer) = joined();
    client.predict(2, Intent::ToggleShrineDoor);
    let gear = [2, 1, 3, 0];
    client.predict(
        3,
        Intent::SetAppearance {
            appearance: peer.appearance,
            equipment: gear,
            name: "Mira".into(),
        },
    );
    peer.space = crate::zone_view::SHRINE;
    peer.pos = sim::SHRINE_SPAWN_POS;
    snapshot(&mut client, vec![peer.clone()], 2);
    assert_eq!(client.state().zone.space, peer.space);
    assert_eq!(client.state().hero.local.equipment, gear);
    snapshot(&mut client, vec![peer.clone()], 3);
    assert_eq!(client.state().hero.local.equipment, peer.equipment);
}
