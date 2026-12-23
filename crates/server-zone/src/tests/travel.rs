use super::*;

#[tokio::test(start_paused = true)]
async fn walk_causeway_attune_solmere_and_warp_back() -> TestResult {
    use sim_core::WAYSTONES;
    let mut socket = WorldSocket::open(routes()).await?;
    let (_, spawn) = socket.join("Mira").await?;
    assert_eq!(spawn[0].attuned_mask, RegionId::Valdoria.bit());
    let solmere = Intent::WarpWaystone(RegionId::Solmere);
    socket
        .rejected(2, solmere.clone(), "waystone_locked")
        .await?;
    socket.send(3, Intent::SetRunMode(false)).await?;
    socket
        .rejected(3, Intent::SetRunMode(true), "duplicate_seq")
        .await?;
    socket.move_to(4, WAYSTONES[1].1).await?;
    let mut crossed = false;
    let mut attuned = false;
    for tick in 1..=3000 {
        let (_, players) = socket.snapshot(4).await?;
        let p = &players[0];
        if tick == 1 {
            let distance = ((p.pos.x_mm - SPAWN_POS.x_mm).pow(2)
                + (p.pos.z_mm - SPAWN_POS.z_mm).pow(2))
            .isqrt();
            assert!(distance.abs_diff(260) <= 1);
        }
        assert!(p.surface.is_walkable());
        crossed |= p.surface == SurfaceKind::Bridge;
        if p.attuned_mask & RegionId::Solmere.bit() != 0 {
            assert_eq!(p.region, RegionId::Solmere);
            let arch = WAYSTONES[1].1;
            assert!(
                (p.pos.x_mm - arch.x_mm).pow(2) + (p.pos.z_mm - arch.z_mm).pow(2)
                    <= 3200_i32.pow(2)
            );
            attuned = true;
            break;
        }
    }
    assert!(crossed && attuned);
    socket.rejected(2, solmere.clone(), "duplicate_seq").await?;
    socket
        .send(5, Intent::WarpWaystone(RegionId::Valdoria))
        .await?;
    let (_, players) = socket.snapshot(5).await?;
    let home = &players[0];
    assert_eq!(home.region, RegionId::Valdoria);
    assert_eq!(home.attuned_mask, 3);
    assert!(!home.moving && home.surface.is_walkable());
    assert_eq!(home.pos.x_mm, WAYSTONES[0].1.x_mm);
    socket.send(6, solmere).await?;
    assert_eq!(socket.snapshot(6).await?.1[0].region, RegionId::Solmere);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn shrine_separates_both_views_and_restores_exact_doorstep() -> TestResult {
    use kernel::SpaceId;
    use sim_core::{SHRINE_ENTRANCE_POS, SHRINE_SPAWN_POS};
    let app = routes();
    let mut inside = WorldSocket::open(app.clone()).await?;
    let (id, _) = inside.join("Mira").await?;
    inside
        .rejected(2, Intent::ToggleShrineDoor, "travel_too_far")
        .await?;
    inside.move_to(3, SHRINE_ENTRANCE_POS).await?;
    // Interrupt the route short of the center so rounding the return anchor fails.
    let doorstep = loop {
        let pos = inside.snapshot(3).await?.1[0].pos;
        let gap = |a: i32, b: i32| a.abs_diff(b);
        if gap(pos.x_mm, SHRINE_ENTRANCE_POS.x_mm).max(gap(pos.z_mm, SHRINE_ENTRANCE_POS.z_mm))
            < 1500
        {
            break pos;
        }
    };
    assert_ne!(doorstep, SHRINE_ENTRANCE_POS);
    inside.send(4, Intent::ToggleShrineDoor).await?;
    let (_, hall) = inside.snapshot(4).await?;
    assert_eq!(hall[0].space, SpaceId::ShrineInterior);
    assert_eq!(hall[0].pos, SHRINE_SPAWN_POS);
    assert!(!hall[0].moving);
    let mut outside = WorldSocket::open(app).await?;
    let (other, welcome) = outside.join("Lune").await?;
    assert_eq!(welcome.len(), 1);
    assert_eq!(welcome[0].char_id, other);
    // Wait at the doorstep. On a large map the arrival point is out of sight.
    outside.move_to(2, SHRINE_ENTRANCE_POS).await?;
    let waiting = loop {
        inside.snapshot(4).await?;
        let players = outside.snapshot(2).await?.1;
        if !players[0].moving {
            break players;
        }
    };
    assert_eq!(waiting.len(), 1);
    inside
        .rejected(
            5,
            Intent::WarpWaystone(RegionId::Valdoria),
            "waystone_locked",
        )
        .await?;
    inside
        .rejected(
            6,
            Intent::MoveTo {
                x_mm: 13_000,
                z_mm: 0,
            },
            "world_out_of_bounds",
        )
        .await?;
    assert_eq!(inside.snapshot(6).await?.1, hall);
    assert_eq!(outside.snapshot(2).await?.1, waiting);
    inside.send(7, Intent::ToggleShrineDoor).await?;
    let (_, joined) = inside.snapshot(7).await?;
    assert_eq!(joined.len(), 2);
    assert_eq!(joined[0].char_id, id);
    assert_eq!(joined[0].space, SpaceId::Exterior);
    assert_eq!(joined[0].pos, doorstep);
    assert_eq!(outside.snapshot(2).await?.1[1], joined[0]);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn ride_suntide_skiff_between_piers_and_reject_midsea_toggles() -> TestResult {
    use kernel::SkiffPhase;
    use sim_core::{SKIFF_AETHELWOOD_DOCK, SKIFF_SOLMERE_DOCK};
    let mut socket = WorldSocket::open(routes()).await?;
    socket.send(1, join_intent("Mira")).await?;
    let Reply::Welcome { skiff, .. } = socket.next().await? else {
        return Err("missing welcome".into());
    };
    assert_eq!(skiff.phase, SkiffPhase::DockedSolmere);
    assert_eq!(skiff.dock_remaining_ms, 4000);
    socket
        .rejected(2, Intent::ToggleSkiff, "travel_too_far")
        .await?;
    let players = socket.arrive(3, SKIFF_SOLMERE_DOCK).await?;
    assert_eq!(players[0].pos, SKIFF_SOLMERE_DOCK);
    while socket.ride_snapshot(3).await?.1.phase != SkiffPhase::SailingToAethelwood {}
    socket
        .rejected(4, Intent::ToggleSkiff, "skiff_sailing")
        .await?;
    while socket.ride_snapshot(4).await?.1.phase != SkiffPhase::DockedSolmere {}
    socket
        .rejected(4, Intent::ToggleSkiff, "duplicate_seq")
        .await?;
    socket.send(5, Intent::ToggleSkiff).await?;
    socket.send(6, Intent::Steer { dir_x: 1, dir_z: 1 }).await?;
    socket
        .rejected(
            7,
            Intent::WarpWaystone(RegionId::Valdoria),
            "waystone_locked",
        )
        .await?;
    let mut seq = 7;
    for tick in 1..=160 {
        let (p, boat) = socket.ride_snapshot(seq).await?;
        assert!(p.aboard_skiff && !p.moving);
        assert_eq!(p.surface, SurfaceKind::Wood);
        assert_eq!(
            p.pos,
            kernel::WorldPos {
                y_mm: boat.pos.y_mm + 250,
                ..boat.pos
            }
        );
        assert_eq!(p.yaw_mrad, boat.yaw_mrad);
        if tick < 40 {
            assert_eq!(boat.dock_remaining_ms, 4000 - tick * 100);
        } else if tick < 160 {
            assert_eq!(boat.phase, SkiffPhase::SailingToAethelwood);
            assert_eq!(boat.dock_remaining_ms, 0);
        } else {
            assert_eq!(boat.phase, SkiffPhase::DockedAethelwood);
            assert_eq!(p.region, RegionId::Aethelwood);
        }
        if tick == 90 {
            seq += 1;
            socket
                .rejected(seq, Intent::ToggleSkiff, "skiff_sailing")
                .await?;
        }
    }
    socket.send(9, Intent::ToggleSkiff).await?;
    let (landed, _) = socket.ride_snapshot(9).await?;
    assert_eq!(landed.pos, SKIFF_AETHELWOOD_DOCK);
    assert!(!landed.aboard_skiff && !landed.moving && landed.surface.is_walkable());
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn exterior_peers_remain_visible_across_the_causeway_and_warp() -> TestResult {
    let app = routes();
    let mut stationary = WorldSocket::open(app.clone()).await?;
    let mut traveler = WorldSocket::open(app).await?;
    let (home, _) = stationary.join("Mira").await?;
    let (away, _) = traveler.join("Lune").await?;
    // Meet where the journey home will end.
    for socket in [&mut stationary, &mut traveler] {
        socket.move_to(2, sim_core::WAYSTONES[0].1).await?;
    }
    let mut moving = true;
    while moving {
        let (_, a) = stationary.snapshot(2).await?;
        let (_, b) = traveler.snapshot(2).await?;
        moving = a[0].moving || b[0].moving;
    }
    traveler.move_to(3, sim_core::WAYSTONES[2].1).await?;
    let mut arrived = false;
    for _ in 0..3000 {
        let (tick, a) = stationary.snapshot(2).await?;
        let (other, b) = traveler.snapshot(3).await?;
        assert_eq!(tick, other);
        assert_eq!((a[0].char_id, b[0].char_id), (home, away));
        // Seams and decks never hide a peer. Only a distance of six 4 m buckets does.
        let gap = |axis: fn(kernel::WorldPos) -> i32| axis(a[0].pos).abs_diff(axis(b[0].pos));
        if gap(|p| p.x_mm).max(gap(|p| p.z_mm)) <= 20_000 {
            assert_eq!(a[1].char_id, away);
            assert_eq!(b[1].char_id, home);
        }
        if b[0].pos == sim_core::WAYSTONES[2].1
            || !b[0].moving && b[0].region == RegionId::Aethelwood
        {
            arrived = true;
            break;
        }
    }
    assert!(arrived);
    traveler
        .send(4, Intent::WarpWaystone(RegionId::Valdoria))
        .await?;
    assert_eq!(stationary.snapshot(2).await?.1[1].char_id, away);
    assert_eq!(traveler.snapshot(4).await?.1[1].char_id, home);
    Ok(())
}

// The halfway sample is the midpoint of the central Catmull-Rom span.
// Its chord midpoint plus the endpoint tangent correction is independent
// of the polynomial evaluation used by the simulation.
fn check_midpoint(skiff: proto::SkiffSnapshot) {
    use sim_core::SKIFF_WAYPOINTS;
    use sim_math::lerp_i32_permille;
    let midpoint = |axis: fn(kernel::WorldPos) -> i32| {
        let [_, a, b, c, d, _] = SKIFF_WAYPOINTS.map(axis);
        lerp_i32_permille(b, c, 500) + (b + c - a - d) / 16
    };
    assert!(skiff.pos.x_mm.abs_diff(midpoint(|p| p.x_mm)) <= 2);
    assert!(skiff.pos.z_mm.abs_diff(midpoint(|p| p.z_mm)) <= 2);
}

#[tokio::test(start_paused = true)]
async fn skiff_broadcasts_symmetric_crossings_with_opposite_headings() -> TestResult {
    let mut socket = WorldSocket::open(routes()).await?;
    socket.join("Mira").await?;
    for _ in 1..100 {
        socket.snapshot(1).await?;
    }
    let (_, outbound) = socket.ride_snapshot(1).await?;
    check_midpoint(outbound);
    for _ in 101..260 {
        socket.snapshot(1).await?;
    }
    let (_, inbound) = socket.ride_snapshot(1).await?;
    assert_eq!(outbound.pos, inbound.pos);
    assert_eq!(outbound.yaw_mrad.abs_diff(inbound.yaw_mrad), 3142);
    Ok(())
}
